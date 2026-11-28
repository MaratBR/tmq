/// Data only, no wording: the api words errors for users.
#[derive(Debug, thiserror::Error)]
pub enum AccountError {
    /// Breaks `Username::parse` rules.
    #[error("invalid username")]
    InvalidUsername,
    /// Breaks `Password::parse` rules.
    #[error("invalid password")]
    InvalidPassword,
    #[error("username taken")]
    UsernameTaken,
    /// Sign in failed. Same error for unknown user and bad password.
    #[error("wrong username or password")]
    WrongCredentials,
    /// Right password, but an admin banned the account.
    #[error("account banned")]
    Banned,
    /// Signed-in user re-confirmed with a bad password.
    #[error("wrong password")]
    WrongPassword,
    /// Missing account, or an admin-only use case called by a non-admin.
    #[error("account not found")]
    NotFound,
    /// An admin tried to drop their own admin role.
    #[error("cannot demote yourself")]
    DemoteSelf,
    /// The change would leave the site without an admin.
    #[error("last admin")]
    LastAdmin,
    #[error("internal: {0}")]
    Internal(String),
}

impl From<crate::backend::crypto::CryptoError> for AccountError {
    fn from(e: crate::backend::crypto::CryptoError) -> Self {
        Self::Internal(e.to_string())
    }
}

impl From<sqlx::Error> for AccountError {
    fn from(e: sqlx::Error) -> Self {
        Self::Internal(e.to_string())
    }
}
