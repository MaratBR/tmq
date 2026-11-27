use leptos::server_fn::codec::JsonEncoding;
use leptos::server_fn::error::{FromServerFnError, ServerFnErrorErr};
use serde::{Deserialize, Serialize};

/// Error every server fn returns. `Display` is safe to show users.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, thiserror::Error)]
pub enum ApiError {
    /// Request refused for a reason the user can fix.
    #[error("{0}")]
    Rejected(String),
    #[error("Sign in to continue.")]
    Unauthorized,
    /// Missing, or not visible to the caller.
    #[error("{0}")]
    NotFound(String),
    /// Details are logged on the server, never sent.
    #[error("Something went wrong. Try again.")]
    Internal,
    #[error("Could not reach the server. Try again.")]
    Transport(ServerFnErrorErr),
}

impl FromServerFnError for ApiError {
    type Encoder = JsonEncoding;

    fn from_server_fn_error(e: ServerFnErrorErr) -> Self {
        Self::Transport(e)
    }
}

#[cfg(feature = "ssr")]
impl ApiError {
    pub(crate) fn internal(e: impl std::fmt::Display) -> Self {
        leptos::logging::error!("internal error: {e}");
        Self::Internal
    }

    /// Set the reply's HTTP status to match (Leptos defaults errors to 500).
    /// Server-side errors should pass through here.
    pub(crate) fn reply(self) -> Self {
        use axum::http::StatusCode;
        let status = match self {
            Self::Rejected(_) => StatusCode::BAD_REQUEST,
            Self::Unauthorized => StatusCode::UNAUTHORIZED,
            Self::NotFound(_) => StatusCode::NOT_FOUND,
            Self::Internal | Self::Transport(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };
        if let Some(res) = leptos::prelude::use_context::<leptos_axum::ResponseOptions>() {
            res.set_status(status);
        }
        self
    }
}

#[cfg(feature = "ssr")]
impl From<crate::backend::accounts::AccountError> for ApiError {
    fn from(e: crate::backend::accounts::AccountError) -> Self {
        use crate::backend::accounts::AccountError as E;
        match e {
            E::Internal(msg) => Self::internal(msg),
            // user vanished mid-request (e.g. deleted in another tab)
            E::NotFound => Self::Unauthorized,
            other => Self::Rejected(other.to_string()),
        }
        .reply()
    }
}

#[cfg(feature = "ssr")]
impl From<crate::backend::surveys::SurveyError> for ApiError {
    fn from(e: crate::backend::surveys::SurveyError) -> Self {
        use crate::backend::surveys::SurveyError as E;
        match e {
            E::Internal(msg) => Self::internal(msg),
            E::NotFound => Self::NotFound(e.to_string()),
            other => Self::Rejected(other.to_string()),
        }
        .reply()
    }
}
