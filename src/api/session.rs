//! Request plumbing: app state and the session cookie.

use super::ApiError;
use crate::backend::AppState;
use crate::backend::accounts::{SESSION_TTL_SECS, SessionToken, User};
use axum::http::{HeaderMap, HeaderValue, header};
use cookie::{Cookie, SameSite};
use leptos::prelude::*;

const COOKIE_NAME: &str = "tmq_session";

pub fn state() -> Result<AppState, ApiError> {
    use_context::<AppState>().ok_or_else(|| ApiError::internal("AppState missing from context"))
}

pub async fn token() -> Result<Option<SessionToken>, ApiError> {
    let headers: HeaderMap = leptos_axum::extract().await.map_err(ApiError::internal)?;
    Ok(headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(Cookie::split_parse)
        .filter_map(Result::ok)
        .find(|c| c.name() == COOKIE_NAME)
        .map(|c| SessionToken::from_cookie(c.value().to_owned())))
}

/// Signed-in user and their session, or `Unauthorized`.
pub async fn require_user(state: &AppState) -> Result<(User, SessionToken), ApiError> {
    let unauthorized = || ApiError::Unauthorized.reply();
    let token = token().await?.ok_or_else(unauthorized)?;
    let user = state
        .accounts
        .authenticate(&token)
        .await?
        .ok_or_else(unauthorized)?;
    Ok((user, token))
}

pub fn set_cookie(state: &AppState, token: &SessionToken) -> Result<(), ApiError> {
    write_cookie(state, token.as_str().to_owned(), SESSION_TTL_SECS)
}

pub fn clear_cookie(state: &AppState) -> Result<(), ApiError> {
    write_cookie(state, String::new(), 0)
}

fn write_cookie(state: &AppState, value: String, max_age_secs: i64) -> Result<(), ApiError> {
    let cookie = Cookie::build((COOKIE_NAME, value))
        .path("/")
        .http_only(true)
        .same_site(SameSite::Lax)
        .secure(state.cookie_secure)
        .max_age(cookie::time::Duration::seconds(max_age_secs))
        .build();
    let value = HeaderValue::from_str(&cookie.to_string()).map_err(ApiError::internal)?;
    expect_context::<leptos_axum::ResponseOptions>().append_header(header::SET_COOKIE, value);
    Ok(())
}
