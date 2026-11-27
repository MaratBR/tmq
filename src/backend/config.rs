//! Server config file (`tmq.toml`). Everything in it is optional.

use serde::Deserialize;
use std::path::PathBuf;

const DEFAULT_PATH: &str = "tmq.toml";

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// File uploads. Absent = file questions unavailable.
    pub files: Option<FilesConfig>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FilesConfig {
    /// Directory for uploaded files. Relative to the working dir.
    pub dir: PathBuf,
}

impl Config {
    /// Read `$TMQ_CONFIG`, else `tmq.toml` if it exists, else defaults.
    pub fn load() -> Result<Self, String> {
        let (path, must_exist) = match std::env::var("TMQ_CONFIG") {
            Ok(p) => (PathBuf::from(p), true),
            Err(_) => (PathBuf::from(DEFAULT_PATH), false),
        };
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if !must_exist && e.kind() == std::io::ErrorKind::NotFound => {
                return Ok(Self::default());
            }
            Err(e) => return Err(format!("{}: {e}", path.display())),
        };
        Self::parse(&text).map_err(|e| format!("{}: {e}", path.display()))
    }

    fn parse(text: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses() {
        assert!(Config::parse("").unwrap().files.is_none());
        let c = Config::parse("[files]\ndir = \".data/files\"").unwrap();
        assert_eq!(c.files.unwrap().dir, PathBuf::from(".data/files"));
        assert!(Config::parse("[files]\ndri = \"x\"").is_err());
    }

    #[test]
    fn dev_config_parses() {
        let c = Config::parse(include_str!("../../tmq.toml")).unwrap();
        assert!(c.files.is_some());
    }
}
