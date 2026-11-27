//! Server config file (`tmq.toml`). Everything in it is optional.

use crate::i18n::Lang;
use serde::Deserialize;
use std::path::PathBuf;

const DEFAULT_PATH: &str = "tmq.toml";

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Interface language code for visitors who picked none and whose browser
    /// asks for none we have. Absent or unknown = English.
    pub language: Option<String>,
    /// Starting value of the "hide from search engines" site setting, used
    /// once when the site's settings are first created. Admins change it after.
    #[serde(default)]
    pub hide_from_search_engines: bool,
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

    /// `language` as a `Lang`. An unknown code is logged and falls back.
    pub fn default_lang(&self) -> Lang {
        let Some(code) = &self.language else {
            return Lang::FALLBACK;
        };
        Lang::parse(code).unwrap_or_else(|| {
            let fallback = Lang::FALLBACK.code();
            tracing::error!(language = code, fallback, "config: unknown language");
            Lang::FALLBACK
        })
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
        assert!(!Config::parse("").unwrap().hide_from_search_engines);
        assert!(
            Config::parse("hide_from_search_engines = true")
                .unwrap()
                .hide_from_search_engines
        );
    }

    #[test]
    fn default_lang() {
        let lang = |toml: &str| Config::parse(toml).unwrap().default_lang();
        assert_eq!(lang(""), Lang::En);
        assert_eq!(lang("language = \"ru\""), Lang::Ru);
        assert_eq!(lang("language = \"xx\""), Lang::En);
    }

    #[test]
    fn dev_config_parses() {
        let c = Config::parse(include_str!("../../tmq.toml")).unwrap();
        assert!(c.files.is_some());
    }
}
