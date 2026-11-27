//! Blob storage for uploaded files. Stub: one file per blob in a local
//! directory. Off unless configured (see `config`).

use crate::backend::crypto;
use std::io;
use std::path::PathBuf;

/// Name of a stored blob: 32 lowercase hex chars.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileKey(String);

impl FileKey {
    fn generate() -> io::Result<Self> {
        let bytes = crypto::random_bytes::<16>().map_err(io::Error::other)?;
        Ok(Self(bytes.iter().map(|b| format!("{b:02x}")).collect()))
    }

    /// `None` unless it looks like a generated key, so a key can never
    /// point outside the store directory.
    pub fn parse(s: &str) -> Option<Self> {
        (s.len() == 32 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')))
            .then(|| Self(s.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone)]
pub struct FileStore {
    dir: PathBuf,
}

impl FileStore {
    /// Use `dir`, creating it if missing.
    pub async fn open(dir: impl Into<PathBuf>) -> io::Result<Self> {
        let dir = dir.into();
        tokio::fs::create_dir_all(&dir).await?;
        Ok(Self { dir })
    }

    pub async fn put(&self, data: &[u8]) -> io::Result<FileKey> {
        let key = FileKey::generate()?;
        tokio::fs::write(self.path(&key), data).await?;
        Ok(key)
    }

    pub async fn get(&self, key: &FileKey) -> io::Result<Vec<u8>> {
        tokio::fs::read(self.path(key)).await
    }

    /// Gone already counts as deleted.
    pub async fn delete(&self, key: &FileKey) -> io::Result<()> {
        match tokio::fs::remove_file(self.path(key)).await {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }

    /// Best effort: log failures, keep going. For cleanup paths.
    pub async fn delete_all(&self, keys: &[FileKey]) {
        for key in keys {
            if let Err(e) = self.delete(key).await {
                tracing::error!(file = key.as_str(), error = %e, "delete file");
            }
        }
    }

    fn path(&self, key: &FileKey) -> PathBuf {
        self.dir.join(&key.0)
    }
}

/// Temp dir removed on drop.
#[cfg(test)]
pub(crate) struct TestDir(pub PathBuf);

#[cfg(test)]
impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Store in a fresh temp dir. Keep the `TestDir` alive while using it.
#[cfg(test)]
pub(crate) async fn test_store() -> (FileStore, TestDir) {
    let dir = std::env::temp_dir().join(format!(
        "tmq-test-{}",
        FileKey::generate().unwrap().as_str()
    ));
    (FileStore::open(&dir).await.unwrap(), TestDir(dir))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn put_get_delete() {
        let (store, _dir) = test_store().await;
        let key = store.put(b"hello").await.unwrap();
        assert_eq!(store.get(&key).await.unwrap(), b"hello");
        store.delete(&key).await.unwrap();
        store.delete(&key).await.unwrap();
        assert!(store.get(&key).await.is_err());
    }

    #[test]
    fn keys_stay_inside_dir() {
        let key = FileKey::generate().unwrap();
        assert_eq!(FileKey::parse(key.as_str()), Some(key));
        assert_eq!(FileKey::parse("../../../../../../../etc/passwd"), None);
        assert_eq!(FileKey::parse(&"A".repeat(32)), None);
    }
}
