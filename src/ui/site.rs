//! Site settings the shell shows: the site name in the header and page title, and the
//! primary color.

use crate::api::admin::SaveSettings;
use leptos::prelude::*;

/// Site name and primary color plus the admin action that changes them; a successful
/// save updates both in place.
#[derive(Clone, Copy)]
pub struct Site {
    pub name: RwSignal<String>,
    /// `#rrggbb`.
    pub primary_color: RwSignal<String>,
    pub save: ServerAction<SaveSettings>,
}

impl Site {
    pub fn new() -> Self {
        let (name, color) = page_site();
        let name = RwSignal::new(name);
        let primary_color = RwSignal::new(color);
        let save = ServerAction::<SaveSettings>::new();
        Effect::new(move |_| {
            if let Some(Ok(site)) = save.value().get() {
                name.set(site.name);
                primary_color.set(site.primary_color);
            }
        });
        Self {
            name,
            primary_color,
            save,
        }
    }
}

pub fn use_site() -> Site {
    expect_context()
}

/// Sets the primary color token on an element (custom property only, so the theme
/// still decides how it is used).
pub fn color_style(color: &str) -> String {
    format!("--color-primary: {color}")
}

/// The server reads its settings; the client reads the `application-name` and
/// `theme-color` meta tags the server rendered.
fn page_site() -> (String, String) {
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
        (
            meta("application-name").unwrap_or_else(|| "tmq".into()),
            meta("theme-color").unwrap_or_else(|| "#2f5bea".into()),
        )
    }
}
