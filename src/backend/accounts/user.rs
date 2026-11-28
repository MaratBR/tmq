use super::error::AccountError;
use crate::backend::crypto::{self, CryptoError};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UserId(pub i64);

/// Unique, case-insensitive login name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Username(String);

impl Username {
    pub const MIN: usize = 3;
    pub const MAX: usize = 32;

    pub fn parse(raw: &str) -> Result<Self, AccountError> {
        let name = raw.trim();
        let len_ok = (Self::MIN..=Self::MAX).contains(&name.chars().count());
        let chars_ok = name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
        if len_ok && chars_ok {
            Ok(Self(name.to_owned()))
        } else {
            Err(AccountError::InvalidUsername)
        }
    }

    /// Value already validated (e.g. read back from the db).
    pub(super) fn from_trusted(name: String) -> Self {
        Self(name)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Username {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Plaintext password that meets policy. Only used for new passwords.
pub struct Password(String);

impl Password {
    pub const MIN: usize = 8;
    /// Cap bounds hashing cost of a single request.
    pub const MAX: usize = 128;

    pub fn parse(raw: String) -> Result<Self, AccountError> {
        if Self::within_max(&raw) && raw.chars().count() >= Self::MIN {
            Ok(Self(raw))
        } else {
            Err(AccountError::InvalidPassword)
        }
    }

    /// Skips the policy. Only for the default admin.
    pub(super) fn unchecked(raw: &str) -> Self {
        Self(raw.to_owned())
    }

    pub fn within_max(raw: &str) -> bool {
        raw.chars().count() <= Self::MAX
    }

    pub(super) async fn hash(self) -> Result<PasswordHash, CryptoError> {
        crypto::hash_secret(self.0).await.map(PasswordHash)
    }
}

impl fmt::Debug for Password {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Password(***)")
    }
}

/// PHC-format hash string (argon2id).
#[derive(Clone)]
pub(super) struct PasswordHash(pub String);

impl PasswordHash {
    /// Over-long input is rejected without hashing.
    pub async fn matches(&self, raw: String) -> Result<bool, CryptoError> {
        if !Password::within_max(&raw) {
            return Ok(false);
        }
        crypto::verify_secret(raw, self.0.clone()).await
    }
}

/// What a user may do on the site. Admins change site settings and roles;
/// banned users may not sign in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    User,
    Admin,
    Banned,
}

/// User aggregate root.
#[derive(Clone)]
pub struct User {
    pub id: UserId,
    pub username: Username,
    pub role: Role,
    pub(super) password_hash: PasswordHash,
    /// Session tokens carry it; they stop working once it moves on.
    pub(super) session_epoch: i64,
}

/// One page of the user list, newest first.
pub struct UserPage {
    pub users: Vec<User>,
    /// 0-based, within `0..pages`.
    pub page: u32,
    /// At least 1, even with no users.
    pub pages: u32,
}

impl UserPage {
    pub const SIZE: u32 = 50;
}

impl User {
    pub fn is_admin(&self) -> bool {
        self.role == Role::Admin
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn username_rules() {
        assert_eq!(Username::parse("  bob_1-x ").unwrap().as_str(), "bob_1-x");
        assert!(Username::parse("ab").is_err());
        assert!(Username::parse(&"a".repeat(33)).is_err());
        assert!(Username::parse("bad name").is_err());
        assert!(Username::parse("émile").is_err());
    }

    #[test]
    fn password_rules() {
        assert!(Password::parse("1234567".into()).is_err());
        assert!(Password::parse("12345678".into()).is_ok());
        assert!(Password::parse("x".repeat(129)).is_err());
    }
}
