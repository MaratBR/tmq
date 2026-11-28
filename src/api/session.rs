//! Request plumbing: app state and cookies.

use super::ApiError;
use crate::backend::AppState;
use crate::backend::accounts::{SESSION_TTL_SECS, SessionToken, User};
use axum::http::{HeaderMap, HeaderValue, header, request::Parts};
use cookie::{Cookie, SameSite};
use leptos::prelude::*;

const SESSION_COOKIE: &str = "tmq_session";

pub fn state() -> Result<AppState, ApiError> {
    use_context::<AppState>().ok_or_else(|| ApiError::internal("AppState missing from context"))
}

/// Value of cookie `name` on the current request.
pub fn cookie(name: &str) -> Result<Option<String>, ApiError> {
    let parts = use_context::<Parts>()
        .ok_or_else(|| ApiError::internal("request Parts missing from context"))?;
    Ok(cookie_in(&parts.headers, name))
}

fn cookie_in(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(Cookie::split_parse)
        .filter_map(Result::ok)
        .find(|c| c.name() == name)
        .map(|c| c.value().to_owned())
}

pub fn token() -> Result<Option<SessionToken>, ApiError> {
    Ok(cookie(SESSION_COOKIE)?.map(SessionToken::from_cookie))
}

/// Signed-in admin of a request handled outside Leptos (no request context), if any.
pub async fn admin_in(state: &AppState, headers: &HeaderMap) -> Result<Option<User>, ApiError> {
    let Some(token) = cookie_in(headers, SESSION_COOKIE).map(SessionToken::from_cookie) else {
        return Ok(None);
    };
    let user = state.accounts.authenticate(&token).await?;
    Ok(user.filter(User::is_admin))
}

/// Signed-in user and their session, or `Unauthorized`.
pub async fn require_user(state: &AppState) -> Result<(User, SessionToken), ApiError> {
    let unauthorized = || ApiError::Unauthorized.reply();
    let token = token()?.ok_or_else(unauthorized)?;
    let user = state
        .accounts
        .authenticate(&token)
        .await?
        .ok_or_else(unauthorized)?;
    Ok((user, token))
}

/// Refuses a change unless `csrf` belongs to the request's session. Needed by every
/// server fn that changes something for a signed-in user: the session cookie goes
/// along with requests other sites trigger, the token does not.
pub async fn check_csrf(state: &AppState, csrf: &str) -> Result<(), ApiError> {
    let token = token()?.ok_or_else(|| ApiError::Unauthorized.reply())?;
    if state.accounts.check_csrf(&token, csrf).await? {
        Ok(())
    } else {
        let t = super::language::texts();
        Err(ApiError::Rejected(t.err_csrf.into()).reply())
    }
}

/// What the ui gets to know about the signed-in user.
pub async fn user_view(
    state: &AppState,
    user: User,
    token: &SessionToken,
) -> Result<super::UserView, ApiError> {
    Ok(super::UserView {
        admin: user.is_admin(),
        username: user.username.to_string(),
        csrf: state.accounts.csrf_token(token).await?,
    })
}

/// Signed-in admin, else `NotFound` worded as a missing page, so the admin
/// area looks absent to everyone else.
pub async fn require_admin(state: &AppState) -> Result<User, ApiError> {
    let (user, _) = require_user(state).await.map_err(|_| not_found())?;
    if user.is_admin() {
        Ok(user)
    } else {
        Err(not_found())
    }
}

/// The missing-page error, with its status set.
pub fn not_found() -> ApiError {
    let t = super::language::texts();
    ApiError::NotFound(t.page_not_found.into()).reply()
}

pub fn set_cookie(state: &AppState, token: &SessionToken) -> Result<(), ApiError> {
    write_cookie(
        state,
        SESSION_COOKIE,
        token.as_str().to_owned(),
        SESSION_TTL_SECS,
    )
}

pub fn clear_cookie(state: &AppState) -> Result<(), ApiError> {
    write_cookie(state, SESSION_COOKIE, String::new(), 0)
}

pub fn write_cookie(
    state: &AppState,
    name: &'static str,
    value: String,
    max_age_secs: i64,
) -> Result<(), ApiError> {
    let cookie = Cookie::build((name, value))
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
