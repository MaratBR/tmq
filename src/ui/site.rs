//! Site settings the shell shows: the site name in the header and page title.

use crate::api::admin::SaveSettings;
use leptos::prelude::*;

/// Site name plus the admin action that changes it; a successful save
/// updates the name in place.
#[derive(Clone, Copy)]
pub struct Site {
    pub name: RwSignal<String>,
    pub save: ServerAction<SaveSettings>,
}

impl Site {
    pub fn new() -> Self {
        let name = RwSignal::new(page_site_name());
        let save = ServerAction::<SaveSettings>::new();
        Effect::new(move |_| {
            if let Some(Ok(site)) = save.value().get() {
                name.set(site.name);
            }
        });
        Self { name, save }
    }
}

pub fn use_site() -> Site {
    expect_context()
}

/// The server reads its settings; the client reads the `application-name`
/// meta tag the server rendered.
fn page_site_name() -> String {
    #[cfg(feature = "ssr")]
    {
        crate::api::site::site_name()
    }
    #[cfg(not(feature = "ssr"))]
    {
        document()
            .query_selector("meta[name=application-name]")
            .ok()
            .flatten()
            .and_then(|el| el.get_attribute("content"))
            .unwrap_or_else(|| "tmq".into())
    }
}
