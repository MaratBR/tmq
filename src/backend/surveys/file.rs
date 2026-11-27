//! Files given as answers to file questions. Bytes live in the
//! server's file store; the database keeps what is described here.

use super::survey::limits;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FileId(pub i64);

/// A file as submitted, before it is stored.
#[derive(Clone, PartialEq, Eq)]
pub struct Upload {
    /// As sent by the browser; cleaned on submit.
    pub name: String,
    /// As sent by the browser; cleaned on submit.
    pub content_type: String,
    pub data: Vec<u8>,
}

impl fmt::Debug for Upload {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Upload")
            .field("name", &self.name)
            .field("content_type", &self.content_type)
            .field("bytes", &self.data.len())
            .finish()
    }
}

impl Upload {
    /// Clean name and content type for storing and serving back.
    pub(super) fn cleaned(self) -> Self {
        Self {
            name: clean_name(&self.name),
            content_type: clean_content_type(&self.content_type),
            data: self.data,
        }
    }
}

/// A stored file, without its bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileInfo {
    pub id: FileId,
    pub name: String,
    pub content_type: String,
    pub size: u64,
}

/// A stored file with its bytes, for the survey owner to download.
#[derive(Debug, Clone)]
pub struct Download {
    pub info: FileInfo,
    pub data: Vec<u8>,
}

/// Last path segment, no control chars, capped. Never empty.
fn clean_name(name: &str) -> String {
    let base = name.rsplit(['/', '\\']).next().unwrap_or_default();
    let base: String = base
        .chars()
        .filter(|c| !c.is_control())
        .take(limits::FILE_NAME)
        .collect();
    match base.trim() {
        "" | "." | ".." => "file".into(),
        s => s.to_owned(),
    }
}

/// Lowercase `type/subtype` without parameters, or a safe default.
fn clean_content_type(ct: &str) -> String {
    let essence = ct.split(';').next().unwrap_or_default().trim();
    let token = |s: &str| {
        !s.is_empty()
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"!#$&^_.+-".contains(&b))
    };
    match essence.split_once('/') {
        Some((t, sub)) if essence.len() <= limits::CONTENT_TYPE && token(t) && token(sub) => {
            essence.to_ascii_lowercase()
        }
        _ => "application/octet-stream".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(clean_name("C:\\Users\\me\\cv.pdf"), "cv.pdf");
        assert_eq!(clean_name("../../etc/passwd"), "passwd");
        assert_eq!(clean_name("a\u{0}b\n.txt "), "ab.txt");
        assert_eq!(clean_name("dir/"), "file");
        assert_eq!(clean_name(".."), "file");
        assert_eq!(clean_name(&"x".repeat(999)).len(), limits::FILE_NAME);
    }

    #[test]
    fn content_types() {
        assert_eq!(clean_content_type("Image/PNG"), "image/png");
        assert_eq!(
            clean_content_type("text/plain; charset=utf-8"),
            "text/plain"
        );
        for junk in ["", "text", "text/", "a/b/c", "text/html\r\nX: y"] {
            assert_eq!(clean_content_type(junk), "application/octet-stream");
        }
    }
}
