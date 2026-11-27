//! SQLite persistence for the accounts context.

use super::error::AccountError;
use super::user::{PasswordHash, User, UserId, Username};
use sqlx::SqlitePool;

#[derive(Clone)]
pub(super) struct AccountStore {
    pool: SqlitePool,
}

type UserRow = (i64, String, String);

fn to_user((id, username, hash): UserRow) -> User {
    User {
        id: UserId(id),
        username: Username::from_trusted(username),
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

    /// Insert only while there are no users, in one statement so
    /// concurrent starts cannot both add one. `None` if users exist.
    pub async fn insert_first_user(
        &self,
        username: &Username,
        hash: &PasswordHash,
    ) -> Result<Option<UserId>, AccountError> {
        sqlx::query_scalar(
            "INSERT INTO users (username, password_hash)
             SELECT ?, ? WHERE NOT EXISTS (SELECT 1 FROM users) RETURNING id",
        )
        .bind(username.as_str())
        .bind(&hash.0)
        .fetch_optional(&self.pool)
        .await
        .map(|id| id.map(UserId))
        .map_err(map_unique)
    }

    /// Case-insensitive lookup (column is COLLATE NOCASE).
    pub async fn user_by_username(&self, username: &str) -> Result<Option<User>, AccountError> {
        let row: Option<UserRow> =
            sqlx::query_as("SELECT id, username, password_hash FROM users WHERE username = ?")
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
            "SELECT u.id, u.username, u.password_hash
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

    /// Sessions go too (ON DELETE CASCADE).
    pub async fn delete_user(&self, id: UserId) -> Result<(), AccountError> {
        sqlx::query("DELETE FROM users WHERE id = ?")
            .bind(id.0)
            .execute(&self.pool)
            .await?;
        Ok(())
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
