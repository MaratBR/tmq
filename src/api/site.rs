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
}

#[cfg(feature = "ssr")]
impl From<crate::backend::site::Settings> for SiteView {
    fn from(s: crate::backend::site::Settings) -> Self {
        Self {
            name: s.site_name.to_string(),
            allow_sign_up: s.allow_sign_up,
            primary_color: s.primary_color.to_string(),
            survey_colors: s.survey_colors,
        }
    }
}

#[server]
pub async fn site_info() -> Result<SiteView, ApiError> {
    Ok(session::state()?.site.get().into())
}

/// Site name and color for the page being rendered. Without app state (route listing)
/// the defaults.
#[cfg(feature = "ssr")]
pub fn page_site() -> (String, String) {
    use crate::backend::color::Color;
    use_context::<crate::backend::AppState>().map_or_else(
        || ("tmq".into(), Color::DEFAULT_PRIMARY.to_string()),
        |s| {
            let s = s.site.get();
            (s.site_name.to_string(), s.primary_color.to_string())
        },
    )
}
