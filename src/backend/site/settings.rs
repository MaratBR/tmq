use super::error::SiteError;
use crate::backend::color::Color;
use std::fmt;

/// Name shown as the header brand and page title: one line, trimmed.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SiteName(String);

impl SiteName {
    pub const MAX: usize = 60;

    pub fn parse(raw: &str) -> Result<Self, SiteError> {
        let name = raw.trim();
        let len = name.chars().count();
        if len == 0 || len > Self::MAX || name.chars().any(char::is_control) {
            return Err(SiteError::InvalidName { max: Self::MAX });
        }
        Ok(Self(name.to_owned()))
    }

    /// Value already validated (e.g. read back from the db).
    pub(super) fn from_trusted(name: String) -> Self {
        Self(name)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for SiteName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Current site-wide settings.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Settings {
    pub site_name: SiteName,
    /// Anyone may create an account.
    pub allow_sign_up: bool,
    /// Ask search engines not to index the site.
    pub hide_from_search: bool,
    /// Interface accent.
    pub primary_color: Color,
    /// Surveys may show their own color instead of `primary_color`.
    pub survey_colors: bool,
}

/// Settings as an admin submits them, before validation.
#[derive(Debug, Clone)]
pub struct NewSettings {
    pub site_name: String,
    pub allow_sign_up: bool,
    pub hide_from_search: bool,
    /// `#rrggbb`.
    pub primary_color: String,
    pub survey_colors: bool,
}

impl NewSettings {
    pub fn validate(self) -> Result<Settings, SiteError> {
        Ok(Settings {
            site_name: SiteName::parse(&self.site_name)?,
            allow_sign_up: self.allow_sign_up,
            hide_from_search: self.hide_from_search,
            primary_color: Color::parse(&self.primary_color).ok_or(SiteError::InvalidColor)?,
            survey_colors: self.survey_colors,
        })
    }
}

/// How much the site holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    pub users: u64,
    pub surveys: u64,
    pub responses: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn site_name_rules() {
        assert_eq!(
            SiteName::parse("  Team polls ").unwrap().as_str(),
            "Team polls"
        );
        assert_eq!(
            SiteName::parse(&"я".repeat(60))
                .unwrap()
                .as_str()
                .chars()
                .count(),
            60
        );
        assert!(SiteName::parse("   ").is_err());
        assert!(SiteName::parse(&"a".repeat(61)).is_err());
        assert!(SiteName::parse("two\nlines").is_err());
    }
}
