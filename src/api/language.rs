//! Interface language, kept per browser in a cookie.
//! The browser writes the cookie; the server reads it to render pages and word errors.

#[cfg(feature = "ssr")]
use crate::i18n::{Lang, Texts};

pub const COOKIE_NAME: &str = "tmq_lang";

/// Language of the request being served: the cookie, else the best match in
/// `Accept-Language`, else the server default (`tmq.toml`).
#[cfg(feature = "ssr")]
pub fn request_lang() -> Lang {
    use axum::http::{header, request::Parts};
    use leptos::prelude::use_context;

    if let Some(lang) = super::session::cookie(COOKIE_NAME)
        .ok()
        .flatten()
        .and_then(|c| Lang::parse(&c))
    {
        return lang;
    }
    let accepted = use_context::<Parts>().and_then(|p| {
        let header = p.headers.get(header::ACCEPT_LANGUAGE)?.to_str().ok()?;
        Lang::negotiate(header)
    });
    accepted.unwrap_or_else(|| {
        use_context::<crate::backend::AppState>().map_or(Lang::FALLBACK, |s| s.default_lang)
    })
}

/// Texts in the request's language.
#[cfg(feature = "ssr")]
pub fn texts() -> &'static Texts {
    request_lang().texts()
}
