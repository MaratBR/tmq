#[derive(Debug, thiserror::Error)]
pub enum SurveyError {
    /// Bad input. Message is safe to show.
    #[error("{0}")]
    Invalid(String),
    /// Missing, or not visible to the caller.
    #[error("Survey not found.")]
    NotFound,
    #[error("Wrong survey password.")]
    WrongPassword,
    #[error("internal: {0}")]
    Internal(String),
}

impl SurveyError {
    pub(super) fn invalid(msg: impl Into<String>) -> Self {
        Self::Invalid(msg.into())
    }

    pub(super) fn uploads_off() -> Self {
        Self::invalid("File uploads are not available on this server.")
    }
}

impl From<std::io::Error> for SurveyError {
    fn from(e: std::io::Error) -> Self {
        Self::Internal(e.to_string())
    }
}

impl From<sqlx::Error> for SurveyError {
    fn from(e: sqlx::Error) -> Self {
        Self::Internal(e.to_string())
    }
}

impl From<crate::backend::crypto::CryptoError> for SurveyError {
    fn from(e: crate::backend::crypto::CryptoError) -> Self {
        Self::Internal(e.to_string())
    }
}
