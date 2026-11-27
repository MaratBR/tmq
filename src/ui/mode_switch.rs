use crate::api::appearance::{COOKIE_MAX_AGE_SECS, COOKIE_NAME, ColorMode};
use crate::ui::lang_picker::texts;
use leptos::prelude::*;
use leptos::web_sys::HtmlDocument;
use leptos_meta::Html;
use wasm_bindgen::JsCast;

/// Light/dark switch. Puts the chosen mode on `<html data-mode>`; without one the OS decides.
/// Renders both options and css shows the one not in use,
/// since before a choice only the browser knows the OS mode.
#[component]
pub fn ModeSwitch() -> impl IntoView {
    let t = texts();
    let mode = RwSignal::new(chosen_mode());
    let pick = move |chosen: ColorMode| {
        remember(chosen);
        mode.set(Some(chosen));
    };

    view! {
        <Html {..} data-mode=move || mode.get().map(ColorMode::as_str)/>
        <div class="mode">
            <button type="button" class="mode__option mode__option--dark icon-button"
                aria-label=t.dark_mode title=t.dark_mode on:click=move |_| pick(ColorMode::Dark)>
                <svg width="20" height="20" viewBox="0 0 16 16" fill="none" stroke="currentColor"
                    stroke-width="1.75" stroke-linejoin="round" aria-hidden="true">
                    <path d="M13.75 9.5A6 6 0 0 1 6.5 2.25a6 6 0 1 0 7.25 7.25z"></path>
                </svg>
            </button>
            <button type="button" class="mode__option mode__option--light icon-button"
                aria-label=t.light_mode title=t.light_mode on:click=move |_| pick(ColorMode::Light)>
                <svg width="20" height="20" viewBox="0 0 16 16" fill="none" stroke="currentColor"
                    stroke-width="1.75" stroke-linecap="round" aria-hidden="true">
                    <circle cx="8" cy="8" r="2.75"></circle>
                    <path d="M8 1v1.5M8 13.5V15M1 8h1.5M13.5 8H15M3.05 3.05l1.06 1.06M11.89 11.89l1.06 1.06M3.05 12.95l1.06-1.06M11.89 4.11l1.06-1.06"></path>
                </svg>
            </button>
        </div>
    }
}

/// The server reads the cookie; the client reads what the server rendered.
fn chosen_mode() -> Option<ColorMode> {
    #[cfg(feature = "ssr")]
    {
        crate::api::appearance::chosen_color_mode()
    }
    #[cfg(not(feature = "ssr"))]
    {
        document()
            .document_element()?
            .get_attribute("data-mode")?
            .parse()
            .ok()
    }
}

/// Keeps the choice in a cookie, so the server renders later pages in this mode.
fn remember(mode: ColorMode) {
    let cookie = format!(
        "{COOKIE_NAME}={}; Path=/; Max-Age={COOKIE_MAX_AGE_SECS}; SameSite=Lax",
        mode.as_str()
    );
    if let Ok(doc) = document().dyn_into::<HtmlDocument>() {
        _ = doc.set_cookie(&cookie);
    }
}
