//! Sessions as signed tokens: a JWT (HS256) in the session cookie, plus CSRF
//! tokens derived from it. Nothing per session is stored; a session ends when
//! the token expires, or for all of a user's browsers when their
//! `session_epoch` moves on (password change) or the user is deleted.

use super::user::UserId;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD as B64;
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;

pub const SESSION_TTL_SECS: i64 = 60 * 60 * 24 * 30;

/// Only header we issue or accept. Fixed, so a token can't pick its own algorithm.
const HEADER: &str = r#"{"alg":"HS256","typ":"JWT"}"#;

/// Session JWT as held in the cookie. Unverified until `SigningKey::verify`.
#[derive(Clone, PartialEq, Eq)]
pub struct SessionToken(String);

impl SessionToken {
    pub fn from_cookie(value: String) -> Self {
        Self(value)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Claims {
    /// User id.
    pub sub: i64,
    /// The user's `session_epoch` when issued.
    pub ver: i64,
    pub iat: i64,
    pub exp: i64,
}

/// HMAC-SHA256 key for session tokens and CSRF tokens. Made once per site, kept in the db.
#[derive(Clone)]
pub(super) struct SigningKey(Vec<u8>);

impl SigningKey {
    pub const LEN: usize = 32;

    pub fn new(bytes: Vec<u8>) -> Self {
        Self(bytes)
    }

    fn mac(&self, domain: &[u8]) -> Hmac<Sha256> {
        let mut mac = Hmac::<Sha256>::new_from_slice(&self.0).expect("hmac takes any key size");
        // separates session signatures from CSRF tokens
        mac.update(domain);
        mac
    }

    pub fn issue(&self, user: UserId, epoch: i64, now: i64) -> SessionToken {
        let claims = Claims {
            sub: user.0,
            ver: epoch,
            iat: now,
            exp: now + SESSION_TTL_SECS,
        };
        let payload = serde_json::to_vec(&claims).expect("claims serialize");
        let signed = format!("{}.{}", B64.encode(HEADER), B64.encode(payload));
        let mut mac = self.mac(b"jwt\0");
        mac.update(signed.as_bytes());
        let sig = B64.encode(mac.finalize().into_bytes());
        SessionToken(format!("{signed}.{sig}"))
    }

    /// Claims of a token this key signed that has not expired.
    pub fn verify(&self, token: &SessionToken, now: i64) -> Option<Claims> {
        let (signed, sig) = token.0.rsplit_once('.')?;
        let (header, payload) = signed.split_once('.')?;
        let mut mac = self.mac(b"jwt\0");
        mac.update(signed.as_bytes());
        mac.verify_slice(&B64.decode(sig).ok()?).ok()?;
        if B64.decode(header).ok()? != HEADER.as_bytes() {
            return None;
        }
        let claims: Claims = serde_json::from_slice(&B64.decode(payload).ok()?).ok()?;
        (claims.exp > now).then_some(claims)
    }

    /// CSRF token of a session: bound to that exact token, so it changes with it.
    pub fn csrf(&self, token: &SessionToken) -> String {
        let mut mac = self.mac(b"csrf\0");
        mac.update(token.0.as_bytes());
        B64.encode(mac.finalize().into_bytes())
    }

    /// Constant time.
    pub fn check_csrf(&self, token: &SessionToken, csrf: &str) -> bool {
        let Ok(given) = B64.decode(csrf) else {
            return false;
        };
        let mut mac = self.mac(b"csrf\0");
        mac.update(token.0.as_bytes());
        mac.verify_slice(&given).is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(b: u8) -> SigningKey {
        SigningKey::new(vec![b; SigningKey::LEN])
    }

    #[test]
    fn issue_and_verify() {
        let k = key(1);
        let t = k.issue(UserId(7), 3, 1000);
        let c = k.verify(&t, 1001).unwrap();
        assert_eq!((c.sub, c.ver, c.iat), (7, 3, 1000));
        assert_eq!(c.exp, 1000 + SESSION_TTL_SECS);
        // expired
        assert!(k.verify(&t, 1000 + SESSION_TTL_SECS).is_none());
        // another site's key
        assert!(key(2).verify(&t, 1001).is_none());
    }

    #[test]
    fn rejects_tampering() {
        let k = key(1);
        let t = k.issue(UserId(7), 0, 1000);
        let (head, rest) = t.0.split_once('.').unwrap();
        let (_, sig) = rest.split_once('.').unwrap();
        // payload swapped for another user, signature kept
        let forged = B64.encode(br#"{"sub":1,"ver":0,"iat":1000,"exp":9999999999}"#);
        let bad = SessionToken(format!("{head}.{forged}.{sig}"));
        assert!(k.verify(&bad, 1001).is_none());
        // unsigned ("alg":"none") token
        let none = B64.encode(r#"{"alg":"none","typ":"JWT"}"#);
        let bad = SessionToken(format!("{none}.{forged}."));
        assert!(k.verify(&bad, 1001).is_none());
        for junk in ["", "a.b", "a.b.c", "..."] {
            assert!(k.verify(&SessionToken(junk.into()), 1001).is_none());
        }
    }

    #[test]
    fn csrf_bound_to_session() {
        let k = key(1);
        let a = k.issue(UserId(7), 0, 1000);
        let b = k.issue(UserId(7), 0, 1001);
        let csrf = k.csrf(&a);
        assert!(k.check_csrf(&a, &csrf));
        assert!(!k.check_csrf(&b, &csrf));
        assert!(!k.check_csrf(&a, ""));
        assert!(!k.check_csrf(&a, "not base64!"));
        // a session signature is not a CSRF token
        assert!(!k.check_csrf(&a, a.0.rsplit_once('.').unwrap().1));
    }
}
