//! Admin area: site counts, settings, users, database download. Admins only;
//! everyone else gets the missing-page error.

use super::ApiError;
#[cfg(feature = "ssr")]
use super::session;
use super::site::SiteView;
use leptos::prelude::*;
use serde::{Deserialize, Serialize};

/// `GET`: the whole database as a file (`database_download`). Under `/admin`, so
/// search engines skip it.
pub const DATABASE_PATH: &str = "/admin/database";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CountsView {
    pub users: u64,
    pub surveys: u64,
    pub responses: u64,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RoleView {
    User,
    Admin,
    Banned,
}

impl RoleView {
    /// Form value of `set_role`.
    pub fn code(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Admin => "admin",
            Self::Banned => "banned",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AdminUserView {
    pub id: i64,
    pub username: String,
    pub role: RoleView,
    /// The admin looking at the list.
    pub you: bool,
}

/// One page of the user list, newest first.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UsersView {
    pub users: Vec<AdminUserView>,
    /// 1-based, within `1..=pages`.
    pub page: u32,
    pub pages: u32,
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
pub async fn admin_counts() -> Result<CountsView, ApiError> {
    let state = session::state()?;
    let admin = session::require_admin(&state).await?;
    let counts = state.site.counts(&admin).await?;
    Ok(CountsView {
        users: counts.users,
        surveys: counts.surveys,
        responses: counts.responses,
    })
}

#[server]
pub async fn admin_settings() -> Result<SettingsView, ApiError> {
    let state = session::state()?;
    session::require_admin(&state).await?;
    let settings = state.site.get();
    Ok(SettingsView {
        site_name: settings.site_name.to_string(),
        allow_sign_up: settings.allow_sign_up,
        hide_from_search: settings.hide_from_search,
        primary_color: settings.primary_color.to_string(),
        survey_colors: settings.survey_colors,
        theme: settings.theme.code().into(),
    })
}

/// Page `page` (1-based) of the users; one past the end gives the last.
#[server]
pub async fn admin_users(page: u32) -> Result<UsersView, ApiError> {
    use crate::backend::accounts::Role;
    let state = session::state()?;
    let admin = session::require_admin(&state).await?;
    let found = state
        .accounts
        .users(&admin, page.saturating_sub(1))
        .await
        .map_err(account_error)?;
    let users = found
        .users
        .into_iter()
        .map(|u| AdminUserView {
            id: u.id.0,
            role: match u.role {
                Role::User => RoleView::User,
                Role::Admin => RoleView::Admin,
                Role::Banned => RoleView::Banned,
            },
            you: u.id == admin.id,
            username: u.username.to_string(),
        })
        .collect();
    Ok(UsersView {
        users,
        page: found.page + 1,
        pages: found.pages,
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

/// Make a user admin or plain user, or ban them. `role` is a `RoleView::code`.
#[server]
pub async fn set_role(user_id: i64, role: String, csrf: String) -> Result<(), ApiError> {
    use crate::backend::accounts::{Role, UserId};
    let state = session::state()?;
    let actor = session::require_admin(&state).await?;
    session::check_csrf(&state, &csrf).await?;
    let role = match role.as_str() {
        "user" => Role::User,
        "admin" => Role::Admin,
        "banned" => Role::Banned,
        _ => return Err(ApiError::internal(format!("unknown role {role:?}"))),
    };
    state
        .accounts
        .set_role(&actor, UserId(user_id), role)
        .await
        .map_err(account_error)
}

/// Add an account. The `admin` checkbox is sent only when on.
#[server]
pub async fn create_user(
    username: String,
    password: String,
    admin: Option<String>,
    csrf: String,
) -> Result<(), ApiError> {
    use crate::backend::accounts::Role;
    let state = session::state()?;
    let actor = session::require_admin(&state).await?;
    session::check_csrf(&state, &csrf).await?;
    let role = if admin.is_some() {
        Role::Admin
    } else {
        Role::User
    };
    state
        .accounts
        .create_user(&actor, &username, password, role)
        .await
        .map_err(account_error)?;
    Ok(())
}

/// `GET DATABASE_PATH`, outside Leptos: the database as an SQLite file named after
/// the day. Not found for everyone but admins. A plain GET (no CSRF token): it
/// changes nothing, and another site cannot read the reply.
#[cfg(feature = "ssr")]
pub async fn database_download(
    state: crate::backend::AppState,
    headers: axum::http::HeaderMap,
) -> axum::response::Response {
    use axum::http::{StatusCode, header};
    use axum::response::IntoResponse;

    let admin = match session::admin_in(&state, &headers).await {
        Ok(Some(admin)) => admin,
        Ok(None) => return StatusCode::NOT_FOUND.into_response(),
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };
    match state.site.backup(&admin).await {
        Ok(backup) => (
            [
                (header::CONTENT_TYPE, "application/vnd.sqlite3".to_owned()),
                (
                    header::CONTENT_DISPOSITION,
                    format!("attachment; filename=\"tmq-{}.db\"", backup.date),
                ),
                (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_owned()),
                (header::CACHE_CONTROL, "no-store".to_owned()),
            ],
            backup.file,
        )
            .into_response(),
        Err(e) => {
            tracing::error!(error = %e, "database backup failed");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}
