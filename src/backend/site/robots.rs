//! What search engines may index: `/robots.txt` and the `X-Robots-Tag` header.
//! Public pages are the home page and surveys (`/s/<key>`); the rest is internal.

/// Path prefixes kept out of search results: account and admin pages, the survey
/// editor, thank-you pages and server fns.
const INTERNAL: [&str; 7] = [
    "/admin",
    "/account",
    "/sign-in",
    "/sign-up",
    "/surveys",
    "/api/",
    "/s/*/done",
];

/// Body of `/robots.txt`.
pub fn robots_txt(hide_from_search: bool) -> String {
    if hide_from_search {
        return "User-agent: *\nDisallow: /\n".into();
    }
    let mut out = String::from("User-agent: *\n");
    for path in INTERNAL {
        out.push_str("Disallow: ");
        out.push_str(path);
        out.push('\n');
    }
    out
}

/// `X-Robots-Tag` for a response to `path`, if any.
pub fn robots_tag(path: &str, hide_from_search: bool) -> Option<&'static str> {
    if hide_from_search {
        Some("noindex, nofollow")
    } else if is_internal(path) {
        Some("noindex")
    } else {
        None
    }
}

fn is_internal(path: &str) -> bool {
    INTERNAL
        .iter()
        .any(|prefix| match prefix.split_once("/*/") {
            // "/s/*/done": one segment in place of the star
            Some((head, tail)) => path
                .strip_prefix(head)
                .and_then(|rest| rest.strip_prefix('/'))
                .and_then(|rest| rest.split_once('/'))
                .is_some_and(|(_, after)| after == tail || after.starts_with(&format!("{tail}/"))),
            None => {
                path == prefix.trim_end_matches('/')
                    || path.starts_with(prefix) && {
                        // "/admin" covers "/admin/x" but not "/administrators"
                        prefix.ends_with('/') || path[prefix.len()..].starts_with('/')
                    }
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hidden_site_disallows_everything() {
        assert_eq!(robots_txt(true), "User-agent: *\nDisallow: /\n");
        assert_eq!(robots_tag("/s/abc", true), Some("noindex, nofollow"));
        assert_eq!(robots_tag("/", true), Some("noindex, nofollow"));
    }

    #[test]
    fn public_site_disallows_internal_pages() {
        let txt = robots_txt(false);
        assert!(txt.contains("Disallow: /admin\n"));
        assert!(txt.contains("Disallow: /s/*/done\n"));
        assert!(!txt.contains("Disallow: /\n"));
    }

    #[test]
    fn tags_only_internal_paths() {
        for path in [
            "/admin",
            "/admin/x",
            "/account",
            "/surveys/abc/edit",
            "/api/x",
            "/s/abc/done",
        ] {
            assert_eq!(robots_tag(path, false), Some("noindex"), "{path}");
        }
        for path in ["/", "/s/abc", "/administrators", "/s/done", "/pkg/tmq.css"] {
            assert_eq!(robots_tag(path, false), None, "{path}");
        }
    }
}
