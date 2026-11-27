use crate::api::appearance::COOKIE_MAX_AGE_SECS;
use crate::api::language::COOKIE_NAME;
use crate::i18n::{Lang, Texts};
use leptos::prelude::*;
use leptos::web_sys::HtmlDocument;
use wasm_bindgen::JsCast;

/// Texts in the page's language. `App` provides the language.
pub fn texts() -> &'static Texts {
    expect_context::<Lang>().texts()
}

/// The server picks per request; the client reads `<html lang>` the server rendered.
pub fn page_lang() -> Lang {
    #[cfg(feature = "ssr")]
    {
        crate::api::language::request_lang()
    }
    #[cfg(not(feature = "ssr"))]
    {
        document()
            .document_element()
            .and_then(|el| Lang::parse(&el.get_attribute("lang")?))
            .unwrap_or(Lang::FALLBACK)
    }
}

/// Globe button with a menu of languages, each named in itself.
/// Picking one keeps it in a cookie and reloads, so the server renders the page in it.
#[component]
pub fn LangPicker() -> impl IntoView {
    let t = texts();
    let current = expect_context::<Lang>();
    let options = Lang::ALL
        .into_iter()
        .map(|lang| {
            view! {
                <li>
                    <button type="button" class="lang__option" lang=lang.code()
                        aria-current=(lang == current).then_some("true")
                        on:click=move |_| pick(lang)>{lang.name()}</button>
                </li>
            }
        })
        .collect_view();

    view! {
        <details class="lang">
            <summary class="lang__toggle icon-button" aria-label=t.language title=t.language>
                <svg width="20" height="20" viewBox="0 0 16 16" fill="none" stroke="currentColor"
                    stroke-width="1.5" stroke-linecap="round" aria-hidden="true">
                    <circle cx="8" cy="8" r="6.25"></circle>
                    <path d="M1.75 8h12.5M8 1.75c-1.75 1.75-2.6 3.8-2.6 6.25s.85 4.5 2.6 6.25M8 1.75c1.75 1.75 2.6 3.8 2.6 6.25s-.85 4.5-2.6 6.25"></path>
                </svg>
            </summary>
            <ul class="lang__menu">{options}</ul>
        </details>
    }
}

fn pick(lang: Lang) {
    let cookie = format!(
        "{COOKIE_NAME}={}; Path=/; Max-Age={COOKIE_MAX_AGE_SECS}; SameSite=Lax",
        lang.code()
    );
    if let Ok(doc) = document().dyn_into::<HtmlDocument>() {
        _ = doc.set_cookie(&cookie);
    }
    _ = window().location().reload();
}
