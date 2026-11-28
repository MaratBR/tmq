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

/// Look of every page. Visitors still pick light or dark themselves.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Theme {
    /// Flat paper cards, 2px ink borders, square corners.
    Blocky,
    /// Wayfinding signs: white panels, sections as stops on a route line.
    Station,
    /// Soft and rounded: translucent panels, pill buttons, hairline fields.
    Silk,
    /// Layered and calm: a tinted ground, hairline panels, fields ringed in the accent.
    #[default]
    Pane,
}

impl Theme {
    /// Code shown to the ui, as in `<html data-theme>`.
    pub fn code(self) -> &'static str {
        match self {
            Self::Blocky => "blocky",
            Self::Station => "station",
            Self::Silk => "silk",
            Self::Pane => "pane",
        }
    }

    pub fn parse(code: &str) -> Option<Self> {
        match code {
            "blocky" => Some(Self::Blocky),
            "station" => Some(Self::Station),
            "silk" => Some(Self::Silk),
            "pane" => Some(Self::Pane),
            _ => None,
        }
    }

    pub(super) fn from_db(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::Blocky),
            1 => Some(Self::Station),
            2 => Some(Self::Silk),
            3 => Some(Self::Pane),
            _ => None,
        }
    }

    pub(super) fn to_db(self) -> i64 {
        match self {
            Self::Blocky => 0,
            Self::Station => 1,
            Self::Silk => 2,
            Self::Pane => 3,
        }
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
    pub theme: Theme,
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
    /// Theme code, see `Theme::code`.
    pub theme: String,
}

impl NewSettings {
    pub fn validate(self) -> Result<Settings, SiteError> {
        Ok(Settings {
            site_name: SiteName::parse(&self.site_name)?,
            allow_sign_up: self.allow_sign_up,
            hide_from_search: self.hide_from_search,
            primary_color: Color::parse(&self.primary_color).ok_or(SiteError::InvalidColor)?,
            survey_colors: self.survey_colors,
            theme: Theme::parse(&self.theme).ok_or(SiteError::InvalidTheme)?,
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

/// A copy of the whole database as one SQLite file.
pub struct Backup {
    pub file: Vec<u8>,
    /// When it was made, `YYYY-MM-DD` (UTC).
    pub date: String,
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

    #[test]
    fn theme_codes_round_trip() {
        for theme in [Theme::Blocky, Theme::Station, Theme::Silk, Theme::Pane] {
            assert_eq!(Theme::parse(theme.code()), Some(theme));
            assert_eq!(Theme::from_db(theme.to_db()), Some(theme));
        }
        assert_eq!(Theme::parse("Station"), None);
        assert_eq!(Theme::from_db(7), None);
    }
}
