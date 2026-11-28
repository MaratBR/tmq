//! Admin page: site counts, settings, user roles. Admins only; everyone else
//! gets the missing-page error.

use super::ApiError;
#[cfg(feature = "ssr")]
use super::session;
use super::site::SiteView;
use leptos::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AdminView {
    pub users_count: u64,
    pub surveys_count: u64,
    pub responses_count: u64,
    pub settings: SettingsView,
    pub users: Vec<AdminUserView>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SettingsView {
    pub site_name: String,
    pub allow_sign_up: bool,
    pub hide_from_search: bool,
    /// `#rrggbb`.
    pub primary_color: String,
    pub survey_colors: bool,
    /// Theme code: `blocky`, `station`, `silk` or `pane`.
    pub theme: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AdminUserView {
    pub id: i64,
    pub username: String,
    pub admin: bool,
    /// The admin looking at the list.
    pub you: bool,
}

#[cfg(feature = "ssr")]
fn account_error(e: crate::backend::accounts::AccountError) -> ApiError {
    match e {
        // not an admin (any more), or no such user
        crate::backend::accounts::AccountError::NotFound => session::not_found(),
        e => e.into(),
    }
}

#[server]
pub async fn admin_overview() -> Result<AdminView, ApiError> {
    let state = session::state()?;
    let admin = session::require_admin(&state).await?;
    let counts = state.site.counts(&admin).await?;
    let settings = state.site.get();
    let users = state
        .accounts
        .users(&admin)
        .await
        .map_err(account_error)?
        .into_iter()
        .map(|u| AdminUserView {
            id: u.id.0,
            admin: u.is_admin(),
            you: u.id == admin.id,
            username: u.username.to_string(),
        })
        .collect();
    Ok(AdminView {
        users_count: counts.users,
        surveys_count: counts.surveys,
        responses_count: counts.responses,
        settings: SettingsView {
            site_name: settings.site_name.to_string(),
            allow_sign_up: settings.allow_sign_up,
            hide_from_search: settings.hide_from_search,
            primary_color: settings.primary_color.to_string(),
            survey_colors: settings.survey_colors,
            theme: settings.theme.code().into(),
        },
        users,
    })
}

/// Checkboxes are sent only when on, hence the options.
#[server]
pub async fn save_settings(
    site_name: String,
    allow_sign_up: Option<String>,
    hide_from_search: Option<String>,
    primary_color: String,
    survey_colors: Option<String>,
    theme: String,
    csrf: String,
) -> Result<SiteView, ApiError> {
    use crate::backend::site::NewSettings;
    let state = session::state()?;
    let admin = session::require_admin(&state).await?;
    session::check_csrf(&state, &csrf).await?;
    let new = NewSettings {
        site_name,
        allow_sign_up: allow_sign_up.is_some(),
        hide_from_search: hide_from_search.is_some(),
        primary_color,
        survey_colors: survey_colors.is_some(),
        theme,
    };
    Ok(state.site.update(&admin, new).await?.into())
}

/// Make a user admin (`admin` true) or take it back.
#[server]
pub async fn set_admin(user_id: i64, admin: bool, csrf: String) -> Result<(), ApiError> {
    use crate::backend::accounts::{Role, UserId};
    let state = session::state()?;
    let actor = session::require_admin(&state).await?;
    session::check_csrf(&state, &csrf).await?;
    let role = if admin { Role::Admin } else { Role::User };
    state
        .accounts
        .set_role(&actor, UserId(user_id), role)
        .await
        .map_err(account_error)
}
