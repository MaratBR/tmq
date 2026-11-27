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
}

#[cfg(feature = "ssr")]
impl From<crate::backend::site::Settings> for SiteView {
    fn from(s: crate::backend::site::Settings) -> Self {
        Self {
            name: s.site_name.to_string(),
            allow_sign_up: s.allow_sign_up,
        }
    }
}

#[server]
pub async fn site_info() -> Result<SiteView, ApiError> {
    Ok(session::state()?.site.get().into())
}

/// Site name for the page being rendered. Without app state (route listing) the default.
#[cfg(feature = "ssr")]
pub fn site_name() -> String {
    use_context::<crate::backend::AppState>()
        .map_or_else(|| "tmq".into(), |s| s.site.get().site_name.to_string())
}
