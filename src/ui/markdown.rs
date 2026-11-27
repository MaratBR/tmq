//! Markdown from users, rendered safe to put in the page with `inner_html`.

use pulldown_cmark::{CowStr, Event, Options, Parser, Tag, html};

/// Raw HTML is shown as text; links and images keep only
/// relative, http(s) and mailto urls.
pub fn to_html(md: &str) -> String {
    let events =
        Parser::new_ext(md, Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TABLES).map(|event| {
            match event {
                Event::Html(raw) | Event::InlineHtml(raw) => Event::Text(raw),
                Event::Start(Tag::Link {
                    link_type,
                    dest_url,
                    title,
                    id,
                }) => Event::Start(Tag::Link {
                    link_type,
                    dest_url: safe_url(dest_url),
                    title,
                    id,
                }),
                Event::Start(Tag::Image {
                    link_type,
                    dest_url,
                    title,
                    id,
                }) => Event::Start(Tag::Image {
                    link_type,
                    dest_url: safe_url(dest_url),
                    title,
                    id,
                }),
                other => other,
            }
        });
    let mut out = String::new();
    html::push_html(&mut out, events);
    out
}

fn safe_url(url: CowStr<'_>) -> CowStr<'_> {
    // browsers ignore whitespace and control chars inside a scheme
    let plain: String = url
        .chars()
        .filter(|c| !c.is_ascii_whitespace() && !c.is_control())
        .collect();
    let scheme = plain
        .split_once(':')
        .map(|(s, _)| s)
        .filter(|s| !s.contains(['/', '?', '#']));
    match scheme.map(str::to_ascii_lowercase).as_deref() {
        None | Some("http" | "https" | "mailto") => url,
        Some(_) => CowStr::Borrowed(""),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_markdown() {
        assert_eq!(
            to_html("**hi** `x`"),
            "<p><strong>hi</strong> <code>x</code></p>\n"
        );
    }

    #[test]
    fn escapes_html() {
        let out = to_html("<script>alert(1)</script>\n\nhi <img src=x onerror=alert(1)>");
        assert!(!out.contains("<script") && !out.contains("<img"), "{out}");
    }

    #[test]
    fn drops_unsafe_urls() {
        for md in [
            "[a](javascript:alert(1))",
            "[a](<java\tscript:alert(1)>)",
            "[a](JaVaScRiPt:alert(1))",
            "[a](&#106;avascript:alert(1))",
            "![a](data:image/svg+xml,x)",
        ] {
            let out = to_html(md);
            assert!(
                !out.to_ascii_lowercase().contains("script:") && !out.contains("data:"),
                "{md} -> {out}"
            );
        }
        assert!(to_html("[a](https://x.org/?q=a:b)").contains("href=\"https://x.org/?q=a:b\""));
        assert!(to_html("[a](/s/0#top)").contains("href=\"/s/0#top\""));
    }
}
