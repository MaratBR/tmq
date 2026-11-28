//! Signed-in user managing their own account.

use super::ApiError;
#[cfg(feature = "ssr")]
use super::session;
use leptos::prelude::*;

#[server]
pub async fn change_username(username: String, csrf: String) -> Result<(), ApiError> {
    let state = session::state()?;
    let (user, _) = session::require_user(&state).await?;
    session::check_csrf(&state, &csrf).await?;
    state.accounts.change_username(&user, &username).await?;
    Ok(())
}

/// Also signs out every other device; this one gets a new session (and CSRF token).
#[server]
pub async fn change_password(
    current_password: String,
    new_password: String,
    csrf: String,
) -> Result<(), ApiError> {
    let state = session::state()?;
    let (user, _) = session::require_user(&state).await?;
    session::check_csrf(&state, &csrf).await?;
    let token = state
        .accounts
        .change_password(&user, current_password, new_password)
        .await?;
    session::set_cookie(&state, &token)?;
    Ok(())
}

#[server]
pub async fn delete_account(password: String, csrf: String) -> Result<(), ApiError> {
    let state = session::state()?;
    let (user, _) = session::require_user(&state).await?;
    session::check_csrf(&state, &csrf).await?;
    state.accounts.delete_account(&user, password).await?;
    session::clear_cookie(&state)?;
    leptos_axum::redirect("/");
    Ok(())
}
