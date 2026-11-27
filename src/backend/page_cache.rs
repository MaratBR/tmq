//! HTTP caching of survey pages (`/s/{key}`).
//!
//! The browser keeps the page but asks every time (`private, no-cache`); while
//! nothing it depends on changed, the server answers `304 Not Modified` without
//! rendering. The page depends on the survey (its `updated_at`), the site
//! settings, the visitor (session, language and mode cookies, `Accept-Language`)
//! and this build's assets, so the `ETag` hashes all of them.

use super::AppState;
use super::surveys::AccessKey;
use axum::extract::Request;
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::LazyLock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Changes on every start, so a new release (new asset links) never matches an old tag.
static BOOT: LazyLock<u128> = LazyLock::new(|| {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos()
});

/// Axum middleware. Other paths and methods pass through untouched.
pub async fn survey_page(state: AppState, req: Request, next: Next) -> Response {
    let Some(key) = survey_key(req.method(), req.uri().path()) else {
        return next.run(req).await;
    };
    let updated_at = match state.surveys.updated_at(key).await {
        Ok(Some(t)) => t,
        // missing survey or db trouble: the page itself reports it, uncached
        _ => return next.run(req).await,
    };
    let etag = etag(&state, req.uri().to_string(), req.headers(), updated_at);
    let headers = cache_headers(&etag, updated_at);

    if matches(req.headers(), &etag) {
        return (StatusCode::NOT_MODIFIED, headers).into_response();
    }
    let mut res = next.run(req).await;
    if res.status() == StatusCode::OK {
        res.headers_mut().extend(headers);
    }
    res
}

/// Key of a survey page `GET /s/{key}`, else `None`.
fn survey_key(method: &Method, path: &str) -> Option<AccessKey> {
    if method != Method::GET {
        return None;
    }
    AccessKey::parse(path.strip_prefix("/s/")?)
}

fn etag(state: &AppState, uri: String, req: &HeaderMap, updated_at: i64) -> String {
    let mut h = DefaultHasher::new();
    BOOT.hash(&mut h);
    state.site.get().hash(&mut h);
    uri.hash(&mut h);
    updated_at.hash(&mut h);
    for name in [header::COOKIE, header::ACCEPT_LANGUAGE] {
        for v in req.get_all(name) {
            v.as_bytes().hash(&mut h);
        }
    }
    format!("\"{updated_at:x}-{:016x}\"", h.finish())
}

fn cache_headers(etag: &str, updated_at: i64) -> HeaderMap {
    let mut h = HeaderMap::new();
    // the page shows who is signed in: never in shared caches
    h.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("private, no-cache"),
    );
    h.insert(
        header::VARY,
        HeaderValue::from_static("Cookie, Accept-Language"),
    );
    if let Ok(v) = HeaderValue::from_str(etag) {
        h.insert(header::ETAG, v);
    }
    let modified = UNIX_EPOCH + Duration::from_millis(updated_at.try_into().unwrap_or(0));
    if let Ok(v) = HeaderValue::from_str(&httpdate::fmt_http_date(modified)) {
        h.insert(header::LAST_MODIFIED, v);
    }
    h
}

/// `If-None-Match` lists our tag (or `*`). `If-Modified-Since` alone is not trusted:
/// a date can't tell that site settings or the visitor changed.
fn matches(req: &HeaderMap, etag: &str) -> bool {
    req.get_all(header::IF_NONE_MATCH)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(','))
        .map(|t| t.trim().trim_start_matches("W/"))
        .any(|t| t == etag || t == "*")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_survey_page_gets() {
        let page = "/s/2X".to_owned();
        assert!(survey_key(&Method::GET, &page).is_some());
        assert!(survey_key(&Method::POST, &page).is_none());
        assert!(survey_key(&Method::GET, &format!("{page}/done")).is_none());
        assert!(survey_key(&Method::GET, "/surveys").is_none());
        assert!(survey_key(&Method::GET, "/s/").is_none());
    }

    #[test]
    fn if_none_match() {
        let mut h = HeaderMap::new();
        assert!(!matches(&h, "\"a\""));
        h.insert(
            header::IF_NONE_MATCH,
            HeaderValue::from_static("\"b\", W/\"a\""),
        );
        assert!(matches(&h, "\"a\""));
        assert!(!matches(&h, "\"c\""));
    }
}
