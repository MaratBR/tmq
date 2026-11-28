//! Site settings the shell shows: the site name in the header and page title, the
//! primary color and the theme.

use crate::api::admin::SaveSettings;
use crate::api::site::PageSite;
use leptos::prelude::*;

/// Site name, primary color and theme plus the admin action that changes them; a
/// successful save updates them in place.
#[derive(Clone, Copy)]
pub struct Site {
    pub name: RwSignal<String>,
    /// `#rrggbb`.
    pub primary_color: RwSignal<String>,
    /// Theme code, set as `<html data-theme>`.
    pub theme: RwSignal<String>,
    pub save: ServerAction<SaveSettings>,
}

impl Site {
    pub fn new() -> Self {
        let page = page_site();
        let name = RwSignal::new(page.name);
        let primary_color = RwSignal::new(page.primary_color);
        let theme = RwSignal::new(page.theme);
        let save = ServerAction::<SaveSettings>::new();
        Effect::new(move |_| {
            if let Some(Ok(site)) = save.value().get() {
                name.set(site.name);
                primary_color.set(site.primary_color);
                theme.set(site.theme);
            }
        });
        Self {
            name,
            primary_color,
            theme,
            save,
        }
    }
}

/// Themes by code (`<html data-theme>`) and name. Names are proper names, the same in
/// every language.
pub const THEMES: [(&str, &str); 4] = [
    ("blocky", "Blocky"),
    ("station", "Station"),
    ("silk", "Silk"),
    ("pane", "Pane"),
];

pub fn use_site() -> Site {
    expect_context()
}

/// Sets the primary color token on an element (custom property only, so the theme
/// still decides how it is used).
pub fn color_style(color: &str) -> String {
    format!("--color-primary: {color}")
}

/// The server reads its settings; the client reads the `application-name` and
/// `theme-color` meta tags and `<html data-theme>` the server rendered.
fn page_site() -> PageSite {
    #[cfg(feature = "ssr")]
    {
        crate::api::site::page_site()
    }
    #[cfg(not(feature = "ssr"))]
    {
        let meta = |name: &str| {
            document()
                .query_selector(&format!("meta[name={name}]"))
                .ok()
                .flatten()
                .and_then(|el| el.get_attribute("content"))
        };
        let theme = document()
            .document_element()
            .and_then(|el| el.get_attribute("data-theme"));
        PageSite {
            name: meta("application-name").unwrap_or_else(|| "tmq".into()),
            primary_color: meta("theme-color").unwrap_or_else(|| "#2f5bea".into()),
            theme: theme.unwrap_or_else(|| "blocky".into()),
        }
    }
}
