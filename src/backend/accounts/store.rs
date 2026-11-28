//! SQLite persistence for the accounts context.

use super::error::AccountError;
use super::session::SigningKey;
use super::user::{PasswordHash, Role, User, UserId, Username};
use sqlx::SqlitePool;

#[derive(Clone)]
pub(super) struct AccountStore {
    pool: SqlitePool,
}

type UserRow = (i64, String, String, i64, i64);

/// Stored role codes (`users.role`). Never renumber.
const ROLE_USER: i64 = 0;
const ROLE_ADMIN: i64 = 1;
const ROLE_BANNED: i64 = 2;

fn role_code(role: Role) -> i64 {
    match role {
        Role::User => ROLE_USER,
        Role::Admin => ROLE_ADMIN,
        Role::Banned => ROLE_BANNED,
    }
}

/// Unknown codes read as the least privileged role.
fn role_from_code(code: i64) -> Role {
    match code {
        ROLE_USER => Role::User,
        ROLE_ADMIN => Role::Admin,
        _ => Role::Banned,
    }
}

fn to_user((id, username, hash, role, session_epoch): UserRow) -> User {
    User {
        id: UserId(id),
        username: Username::from_trusted(username),
        role: role_from_code(role),
        password_hash: PasswordHash(hash),
        session_epoch,
    }
}

fn map_unique(e: sqlx::Error) -> AccountError {
    match e {
        sqlx::Error::Database(ref d) if d.is_unique_violation() => AccountError::UsernameTaken,
        e => e.into(),
    }
}

impl AccountStore {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    #[cfg(test)]
    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }

    pub async fn insert_user(
        &self,
        username: &Username,
        hash: &PasswordHash,
        role: Role,
    ) -> Result<UserId, AccountError> {
        sqlx::query_scalar(
            "INSERT INTO users (username, password_hash, role) VALUES (?, ?, ?) RETURNING id",
        )
        .bind(username.as_str())
        .bind(&hash.0)
        .bind(role_code(role))
        .fetch_one(&self.pool)
        .await
        .map(UserId)
        .map_err(map_unique)
    }

    pub async fn has_users(&self) -> Result<bool, AccountError> {
        Ok(sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM users)")
            .fetch_one(&self.pool)
            .await?)
    }

    /// Insert an admin only while there are no users, in one statement so
    /// concurrent starts cannot both add one. `None` if users exist.
    pub async fn insert_first_user(
        &self,
        username: &Username,
        hash: &PasswordHash,
    ) -> Result<Option<UserId>, AccountError> {
        sqlx::query_scalar(
            "INSERT INTO users (username, password_hash, role)
             SELECT ?, ?, ? WHERE NOT EXISTS (SELECT 1 FROM users) RETURNING id",
        )
        .bind(username.as_str())
        .bind(&hash.0)
        .bind(ROLE_ADMIN)
        .fetch_optional(&self.pool)
        .await
        .map(|id| id.map(UserId))
        .map_err(map_unique)
    }

    /// Case-insensitive lookup (column is COLLATE NOCASE).
    pub async fn user_by_username(&self, username: &str) -> Result<Option<User>, AccountError> {
        let row: Option<UserRow> = sqlx::query_as(
            "SELECT id, username, password_hash, role, session_epoch FROM users WHERE username = ?",
        )
        .bind(username)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(to_user))
    }

    pub async fn user_by_id(&self, id: UserId) -> Result<Option<User>, AccountError> {
        let row: Option<UserRow> = sqlx::query_as(
            "SELECT id, username, password_hash, role, session_epoch FROM users WHERE id = ?",
        )
        .bind(id.0)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(to_user))
    }

    pub async fn rename_user(&self, id: UserId, username: &Username) -> Result<(), AccountError> {
        let res = sqlx::query("UPDATE users SET username = ? WHERE id = ?")
            .bind(username.as_str())
            .bind(id.0)
            .execute(&self.pool)
            .await
            .map_err(map_unique)?;
        if res.rows_affected() == 0 {
            return Err(AccountError::NotFound);
        }
        Ok(())
    }

    /// Set new hash and move the session epoch on, ending every session.
    /// Returns the new epoch.
    pub async fn set_password(&self, id: UserId, hash: &PasswordHash) -> Result<i64, AccountError> {
        sqlx::query_scalar(
            "UPDATE users SET password_hash = ?, session_epoch = session_epoch + 1
             WHERE id = ? RETURNING session_epoch",
        )
        .bind(&hash.0)
        .bind(id.0)
        .fetch_optional(&self.pool)
        .await?
        .ok_or(AccountError::NotFound)
    }

    /// Its session tokens stop matching any user. Refuses to remove the last admin,
    /// checked in the same statement so concurrent deletes cannot both pass.
    pub async fn delete_user(&self, id: UserId) -> Result<(), AccountError> {
        let res = sqlx::query(
            "DELETE FROM users WHERE id = ?1
             AND (role != ?2 OR EXISTS (SELECT 1 FROM users WHERE role = ?2 AND id != ?1))",
        )
        .bind(id.0)
        .bind(ROLE_ADMIN)
        .execute(&self.pool)
        .await?;
        if res.rows_affected() == 0 && self.exists(id).await? {
            return Err(AccountError::LastAdmin);
        }
        Ok(())
    }

    pub async fn count_users(&self) -> Result<u64, AccountError> {
        let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
            .fetch_one(&self.pool)
            .await?;
        Ok(u64::try_from(n).unwrap_or_default())
    }

    /// Users newest first, skipping `offset`.
    pub async fn users(&self, limit: u32, offset: u64) -> Result<Vec<User>, AccountError> {
        let rows: Vec<UserRow> = sqlx::query_as(
            "SELECT id, username, password_hash, role, session_epoch FROM users
             ORDER BY id DESC LIMIT ? OFFSET ?",
        )
        .bind(i64::from(limit))
        .bind(i64::try_from(offset).unwrap_or(i64::MAX))
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(to_user).collect())
    }

    /// Refuses to demote the last admin, checked in the same statement.
    /// A ban also ends every session of the user, so unbanning brings none back.
    pub async fn set_role(&self, id: UserId, role: Role) -> Result<(), AccountError> {
        let res = sqlx::query(
            "UPDATE users SET role = ?1, session_epoch = session_epoch + (?1 = ?4) WHERE id = ?2
             AND (?1 = ?3 OR EXISTS (SELECT 1 FROM users WHERE role = ?3 AND id != ?2))",
        )
        .bind(role_code(role))
        .bind(id.0)
        .bind(ROLE_ADMIN)
        .bind(ROLE_BANNED)
        .execute(&self.pool)
        .await?;
        if res.rows_affected() == 0 {
            return Err(if self.exists(id).await? {
                AccountError::LastAdmin
            } else {
                AccountError::NotFound
            });
        }
        Ok(())
    }

    async fn exists(&self, id: UserId) -> Result<bool, AccountError> {
        Ok(
            sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM users WHERE id = ?)")
                .bind(id.0)
                .fetch_one(&self.pool)
                .await?,
        )
    }

    /// The site's signing key, made on first use.
    pub async fn signing_key(&self) -> Result<SigningKey, AccountError> {
        let fresh = crate::backend::crypto::random_bytes::<{ SigningKey::LEN }>()?;
        sqlx::query("INSERT OR IGNORE INTO signing_key (id, key) VALUES (1, ?)")
            .bind(&fresh[..])
            .execute(&self.pool)
            .await?;
        let key: Vec<u8> = sqlx::query_scalar("SELECT key FROM signing_key WHERE id = 1")
            .fetch_one(&self.pool)
            .await?;
        Ok(SigningKey::new(key))
    }
}
