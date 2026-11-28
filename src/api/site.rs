//! Public site settings the ui needs on every page.

use super::ApiError;
#[cfg(feature = "ssr")]
use super::session;
use leptos::prelude::*;
use serde::{Deserialize, Serialize};

/// What any visitor may know about the site's settings.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SiteView {
    pub name: String,
    pub allow_sign_up: bool,
    /// Interface accent, `#rrggbb`.
    pub primary_color: String,
    /// Surveys may show their own color.
    pub survey_colors: bool,
    /// Theme code for `<html data-theme>`: `blocky`, `station`, `silk` or `pane`.
    pub theme: String,
}

/// What the shell of every page shows.
#[derive(Clone, Debug, PartialEq)]
pub struct PageSite {
    pub name: String,
    /// `#rrggbb`.
    pub primary_color: String,
    /// Theme code.
    pub theme: String,
}

#[cfg(feature = "ssr")]
impl From<crate::backend::site::Settings> for SiteView {
    fn from(s: crate::backend::site::Settings) -> Self {
        Self {
            name: s.site_name.to_string(),
            allow_sign_up: s.allow_sign_up,
            primary_color: s.primary_color.to_string(),
            survey_colors: s.survey_colors,
            theme: s.theme.code().into(),
        }
    }
}

#[server]
pub async fn site_info() -> Result<SiteView, ApiError> {
    Ok(session::state()?.site.get().into())
}

/// Site name, color and theme for the page being rendered. Without app state (route
/// listing) the defaults.
#[cfg(feature = "ssr")]
pub fn page_site() -> PageSite {
    use crate::backend::color::Color;
    use crate::backend::site::Theme;
    use_context::<crate::backend::AppState>().map_or_else(
        || PageSite {
            name: "tmq".into(),
            primary_color: Color::DEFAULT_PRIMARY.to_string(),
            theme: Theme::default().code().into(),
        },
        |s| {
            let s = s.site.get();
            PageSite {
                name: s.site_name.to_string(),
                primary_color: s.primary_color.to_string(),
                theme: s.theme.code().into(),
            }
        },
    )
}
