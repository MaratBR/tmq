//! SQLite persistence for the accounts context.

use super::error::AccountError;
use super::user::{PasswordHash, Role, User, UserId, Username};
use sqlx::SqlitePool;

#[derive(Clone)]
pub(super) struct AccountStore {
    pool: SqlitePool,
}

type UserRow = (i64, String, String, i64);

/// Stored role codes (`users.role`). Never renumber.
const ROLE_USER: i64 = 0;
const ROLE_ADMIN: i64 = 1;

fn role_code(role: Role) -> i64 {
    match role {
        Role::User => ROLE_USER,
        Role::Admin => ROLE_ADMIN,
    }
}

/// Unknown codes read as the least privileged role.
fn role_from_code(code: i64) -> Role {
    match code {
        ROLE_ADMIN => Role::Admin,
        _ => Role::User,
    }
}

fn to_user((id, username, hash, role): UserRow) -> User {
    User {
        id: UserId(id),
        username: Username::from_trusted(username),
        role: role_from_code(role),
        password_hash: PasswordHash(hash),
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

    pub async fn insert_user(
        &self,
        username: &Username,
        hash: &PasswordHash,
    ) -> Result<UserId, AccountError> {
        sqlx::query_scalar("INSERT INTO users (username, password_hash) VALUES (?, ?) RETURNING id")
            .bind(username.as_str())
            .bind(&hash.0)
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
            "SELECT id, username, password_hash, role FROM users WHERE username = ?",
        )
        .bind(username)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(to_user))
    }

    pub async fn user_by_session(
        &self,
        token_hash: &str,
        now: i64,
    ) -> Result<Option<User>, AccountError> {
        let row: Option<UserRow> = sqlx::query_as(
            "SELECT u.id, u.username, u.password_hash, u.role
             FROM sessions s JOIN users u ON u.id = s.user_id
             WHERE s.token_hash = ? AND s.expires_at > ?",
        )
        .bind(token_hash)
        .bind(now)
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

    /// Set new hash and end every session but `keep_hash`, atomically.
    pub async fn set_password(
        &self,
        id: UserId,
        hash: &PasswordHash,
        keep_hash: &str,
    ) -> Result<(), AccountError> {
        let mut tx = self.pool.begin().await?;
        let res = sqlx::query("UPDATE users SET password_hash = ? WHERE id = ?")
            .bind(&hash.0)
            .bind(id.0)
            .execute(&mut *tx)
            .await?;
        if res.rows_affected() == 0 {
            return Err(AccountError::NotFound);
        }
        sqlx::query("DELETE FROM sessions WHERE user_id = ? AND token_hash != ?")
            .bind(id.0)
            .bind(keep_hash)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(())
    }

    /// Sessions go too (ON DELETE CASCADE). Refuses to remove the last admin,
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

    /// Every user, oldest first.
    pub async fn users(&self) -> Result<Vec<User>, AccountError> {
        let rows: Vec<UserRow> =
            sqlx::query_as("SELECT id, username, password_hash, role FROM users ORDER BY id")
                .fetch_all(&self.pool)
                .await?;
        Ok(rows.into_iter().map(to_user).collect())
    }

    /// Refuses to demote the last admin, checked in the same statement.
    pub async fn set_role(&self, id: UserId, role: Role) -> Result<(), AccountError> {
        let res = sqlx::query(
            "UPDATE users SET role = ?1 WHERE id = ?2
             AND (?1 = ?3 OR EXISTS (SELECT 1 FROM users WHERE role = ?3 AND id != ?2))",
        )
        .bind(role_code(role))
        .bind(id.0)
        .bind(ROLE_ADMIN)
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

    /// Insert session, purging expired ones on the way.
    pub async fn insert_session(
        &self,
        token_hash: &str,
        user: UserId,
        now: i64,
        expires_at: i64,
    ) -> Result<(), AccountError> {
        sqlx::query("DELETE FROM sessions WHERE expires_at <= ?")
            .bind(now)
            .execute(&self.pool)
            .await?;
        sqlx::query("INSERT INTO sessions (token_hash, user_id, expires_at) VALUES (?, ?, ?)")
            .bind(token_hash)
            .bind(user.0)
            .bind(expires_at)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn delete_session(&self, token_hash: &str) -> Result<(), AccountError> {
        sqlx::query("DELETE FROM sessions WHERE token_hash = ?")
            .bind(token_hash)
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}
