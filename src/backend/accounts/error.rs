use super::user::{Password, Username};

#[derive(Debug, thiserror::Error)]
pub enum AccountError {
    #[error(
        "Username must be {}–{} characters: letters, numbers, _ or -.",
        Username::MIN,
        Username::MAX
    )]
    InvalidUsername,
    #[error("Password must be {}–{} characters.", Password::MIN, Password::MAX)]
    InvalidPassword,
    #[error("That username is taken.")]
    UsernameTaken,
    /// Sign in failed. Same error for unknown user and bad password.
    #[error("Wrong username or password.")]
    WrongCredentials,
    /// Signed-in user re-confirmed with a bad password.
    #[error("Wrong password.")]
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
