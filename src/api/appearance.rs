//! Appearance: light or dark mode, kept per browser in a cookie.

use super::ApiError;
#[cfg(feature = "ssr")]
use super::session;
use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use std::str::FromStr;

/// Light or dark. No choice means follow the OS.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ColorMode {
    Light,
    Dark,
}

impl ColorMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}

impl FromStr for ColorMode {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, ()> {
        match s {
            "light" => Ok(Self::Light),
            "dark" => Ok(Self::Dark),
            _ => Err(()),
        }
    }
}

#[cfg(feature = "ssr")]
const COOKIE_NAME: &str = "tmq_mode";
/// Browsers cap cookie lifetime at 400 days.
#[cfg(feature = "ssr")]
const COOKIE_MAX_AGE_SECS: i64 = 400 * 24 * 60 * 60;

/// Mode chosen in this browser, from the request being served.
#[cfg(feature = "ssr")]
pub fn chosen_color_mode() -> Option<ColorMode> {
    session::cookie(COOKIE_NAME).ok()??.parse().ok()
}

#[server]
pub async fn set_color_mode(mode: ColorMode) -> Result<ColorMode, ApiError> {
    let state = session::state()?;
    session::write_cookie(
        &state,
        COOKIE_NAME,
        mode.as_str().to_owned(),
        COOKIE_MAX_AGE_SECS,
    )?;
    Ok(mode)
}
