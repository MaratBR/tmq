//! Shared crypto: argon2id secret hashing and secure randomness.

use argon2::Argon2;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};

#[derive(Debug, thiserror::Error)]
#[error("crypto: {0}")]
pub struct CryptoError(String);

/// Hash a secret into a PHC string. CPU heavy, so runs on the blocking pool.
pub async fn hash_secret(secret: String) -> Result<String, CryptoError> {
    tokio::task::spawn_blocking(move || Argon2::default().hash_password(secret.as_bytes()))
        .await
        .map_err(|e| CryptoError(e.to_string()))?
        .map(|h| h.to_string())
        .map_err(|e| CryptoError(e.to_string()))
}

pub async fn verify_secret(secret: String, hash: String) -> Result<bool, CryptoError> {
    tokio::task::spawn_blocking(move || {
        Argon2::default()
            .verify_password(secret.as_bytes(), hash.as_str())
            .is_ok()
    })
    .await
    .map_err(|e| CryptoError(e.to_string()))
}

pub fn random_bytes<const N: usize>() -> Result<[u8; N], CryptoError> {
    let mut buf = [0u8; N];
    getrandom::fill(&mut buf).map_err(|e| CryptoError(e.to_string()))?;
    Ok(buf)
}
