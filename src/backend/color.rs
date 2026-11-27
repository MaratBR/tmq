//! Colors people pick for the interface (shared by contexts).

use std::fmt;

/// An sRGB color, `0xRRGGBB`. Written as `#rrggbb`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Color(u32);

impl Color {
    /// Blocky's blue, the site color until an admin picks another.
    pub const DEFAULT_PRIMARY: Self = Self(0x2f5bea);

    /// `#rrggbb`, any case, as `<input type="color">` sends it.
    pub fn parse(raw: &str) -> Option<Self> {
        let hex = raw.trim().strip_prefix('#')?;
        if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        u32::from_str_radix(hex, 16).ok().map(Self)
    }

    /// `None` if out of range (a corrupt row).
    pub fn from_db(v: i64) -> Option<Self> {
        u32::try_from(v).ok().filter(|v| *v <= 0xff_ffff).map(Self)
    }

    pub fn to_db(self) -> i64 {
        self.0.into()
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:06x}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_show() {
        assert_eq!(Color::parse(" #2F5bEA ").unwrap().to_string(), "#2f5bea");
        assert_eq!(Color::parse("#000000"), Some(Color(0)));
        for bad in ["2f5bea", "#2f5be", "#2f5beaa", "#2f5bez", "#+f5bea", ""] {
            assert_eq!(Color::parse(bad), None, "{bad}");
        }
        assert_eq!(Color::from_db(0xff_ffff), Some(Color(0xff_ffff)));
        assert_eq!(Color::from_db(0x100_0000), None);
        assert_eq!(Color::from_db(-1), None);
    }
}
