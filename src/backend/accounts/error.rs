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
    /// Signed-in user re-confirmed with a bad password.
    #[error("wrong password")]
    WrongPassword,
    #[error("account not found")]
    NotFound,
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
