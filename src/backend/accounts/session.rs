use crate::backend::crypto::{self, CryptoError};
use sha2::{Digest, Sha256};

pub const SESSION_TTL_SECS: i64 = 60 * 60 * 24 * 30;

/// Secret bearer token held in the session cookie.
/// The db stores only its sha256, so a leaked db cannot hijack sessions.
#[derive(Clone, PartialEq, Eq)]
pub struct SessionToken(String);

impl SessionToken {
    pub fn generate() -> Result<Self, CryptoError> {
        Ok(Self(hex(&crypto::random_bytes::<32>()?)))
    }

    /// Wrap token from a cookie. Unknown tokens simply match no session.
    pub fn from_cookie(value: String) -> Self {
        Self(value)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub(super) fn hash(&self) -> String {
        hex(&Sha256::digest(self.0.as_bytes()))
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
