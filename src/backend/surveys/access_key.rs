use crate::backend::crypto::{self, CryptoError};
use std::fmt;

const ALPHABET: &[u8; 62] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

/// Unguessable public survey id. Stored as a 63-bit int (8 bytes),
/// shown as base62 (up to 11 chars) in links.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccessKey(i64);

impl AccessKey {
    pub(super) fn generate() -> Result<Self, CryptoError> {
        let raw = u64::from_le_bytes(crypto::random_bytes::<8>()?);
        Ok(Self((raw >> 1) as i64))
    }

    /// Parse canonical base62 (as made by `Display`).
    pub fn parse(s: &str) -> Option<Self> {
        if s.is_empty() || s.len() > 11 || (s.len() > 1 && s.starts_with('0')) {
            return None;
        }
        let mut n: u64 = 0;
        for c in s.bytes() {
            let digit = ALPHABET.iter().position(|&a| a == c)? as u64;
            n = n.checked_mul(62)?.checked_add(digit)?;
        }
        i64::try_from(n).ok().map(Self)
    }

    pub(super) fn from_db(n: i64) -> Self {
        Self(n)
    }

    pub(super) fn to_db(self) -> i64 {
        self.0
    }
}

impl fmt::Display for AccessKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut n = self.0 as u64;
        let mut buf = [0u8; 11];
        let mut i = buf.len();
        loop {
            i -= 1;
            buf[i] = ALPHABET[(n % 62) as usize];
            n /= 62;
            if n == 0 {
                break;
            }
        }
        f.write_str(std::str::from_utf8(&buf[i..]).expect("ascii"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        for n in [0, 1, 61, 62, 123_456_789, i64::MAX] {
            let key = AccessKey(n);
            assert_eq!(AccessKey::parse(&key.to_string()), Some(key));
        }
        let key = AccessKey::generate().unwrap();
        assert_eq!(AccessKey::parse(&key.to_string()), Some(key));
    }

    #[test]
    fn rejects_junk() {
        assert_eq!(AccessKey::parse(""), None);
        assert_eq!(AccessKey::parse("01"), None);
        assert_eq!(AccessKey::parse("a-b"), None);
        assert_eq!(AccessKey::parse("zzzzzzzzzzz"), None); // > i64::MAX
    }
}
