use crate::api::appearance::{COOKIE_MAX_AGE_SECS, COOKIE_NAME, ColorMode};
use leptos::prelude::*;
use leptos::web_sys::HtmlDocument;
use leptos_meta::Html;
use wasm_bindgen::JsCast;

/// Light/dark switch. Puts the chosen mode on `<html data-mode>`; without one the OS decides.
/// Renders both options and css shows the one not in use,
/// since before a choice only the browser knows the OS mode.
#[component]
pub fn ModeSwitch() -> impl IntoView {
    let mode = RwSignal::new(chosen_mode());
    let pick = move |chosen: ColorMode| {
        remember(chosen);
        mode.set(Some(chosen));
    };

    view! {
        <Html {..} data-mode=move || mode.get().map(ColorMode::as_str)/>
        <div class="mode">
            <button type="button" class="mode__option mode__option--dark button button--link"
                on:click=move |_| pick(ColorMode::Dark)>"Dark mode"</button>
            <button type="button" class="mode__option mode__option--light button button--link"
                on:click=move |_| pick(ColorMode::Light)>"Light mode"</button>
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
