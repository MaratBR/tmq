#[cfg(feature = "ssr")]
use super::session;
use super::{ApiError, UserView};
use leptos::prelude::*;

#[server]
pub async fn current_user() -> Result<Option<UserView>, ApiError> {
    let state = session::state()?;
    let Some(token) = session::token()? else {
        return Ok(None);
    };
    Ok(state.accounts.authenticate(&token).await?.map(Into::into))
}

#[server]
pub async fn sign_up(username: String, password: String) -> Result<(), ApiError> {
    let state = session::state()?;
    // a site setting, not an account rule, so checked here
    if !state.site.get().allow_sign_up {
        let t = super::language::texts();
        return Err(ApiError::Rejected(t.sign_ups_closed.into()).reply());
    }
    let (_, token) = state.accounts.register(&username, password).await?;
    session::set_cookie(&state, &token)?;
    leptos_axum::redirect("/");
    Ok(())
}

#[server]
pub async fn sign_in(username: String, password: String) -> Result<(), ApiError> {
    let state = session::state()?;
    let (_, token) = state.accounts.sign_in(&username, password).await?;
    session::set_cookie(&state, &token)?;
    leptos_axum::redirect("/");
    Ok(())
}

#[server]
pub async fn sign_out() -> Result<(), ApiError> {
    let state = session::state()?;
    if let Some(token) = session::token()? {
        state.accounts.sign_out(&token).await?;
    }
    session::clear_cookie(&state)?;
    leptos_axum::redirect("/");
    Ok(())
}
