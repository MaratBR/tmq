//! Signed-in user managing their own account.

use super::ApiError;
#[cfg(feature = "ssr")]
use super::session;
use leptos::prelude::*;

#[server]
pub async fn change_username(username: String) -> Result<(), ApiError> {
    let state = session::state()?;
    let (user, _) = session::require_user(&state).await?;
    state.accounts.change_username(&user, &username).await?;
    Ok(())
}

/// Also signs out every other device.
#[server]
pub async fn change_password(
    current_password: String,
    new_password: String,
) -> Result<(), ApiError> {
    let state = session::state()?;
    let (user, token) = session::require_user(&state).await?;
    state
        .accounts
        .change_password(&user, &token, current_password, new_password)
        .await?;
    Ok(())
}

#[server]
pub async fn delete_account(password: String) -> Result<(), ApiError> {
    let state = session::state()?;
    let (user, _) = session::require_user(&state).await?;
    state.accounts.delete_account(&user, password).await?;
    session::clear_cookie(&state)?;
    leptos_axum::redirect("/");
    Ok(())
}
