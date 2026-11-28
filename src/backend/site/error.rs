/// Data only, no wording: the api words errors for users.
#[derive(Debug, thiserror::Error)]
pub enum SiteError {
    /// Admin-only use case called by a non-admin.
    #[error("not found")]
    NotFound,
    /// Breaks `SiteName::parse` rules.
    #[error("invalid site name")]
    InvalidName { max: usize },
    /// Not `#rrggbb`.
    #[error("invalid color")]
    InvalidColor,
    /// Not a known theme code.
    #[error("invalid theme")]
    InvalidTheme,
    #[error("internal: {0}")]
    Internal(String),
}

impl From<sqlx::Error> for SiteError {
    fn from(e: sqlx::Error) -> Self {
        Self::Internal(e.to_string())
    }
}
