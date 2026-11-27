use std::cmp::Ordering;
use std::fmt;

/// Exact decimal number: `units / 10^scale`. Read and shown as plain
/// decimal text ("-12.5"). Compares by value, so 1.5 == 1.50.
#[derive(Debug, Clone, Copy)]
pub struct Decimal {
    units: i64,
    scale: u8,
}

impl Decimal {
    /// Most fraction digits a value may carry; keeps math in i128.
    const MAX_SCALE: u8 = 18;

    pub fn new(units: i64, scale: u8) -> Self {
        assert!(scale <= Self::MAX_SCALE, "decimal scale {scale} too large");
        Self { units, scale }
    }

    pub fn units(self) -> i64 {
        self.units
    }

    pub fn scale(self) -> u8 {
        self.scale
    }

    /// Parse `-?digits[.digits]`. Trailing fraction zeros are dropped,
    /// so "2.50" has scale 1. `None` on anything else or overflow.
    pub fn parse(s: &str) -> Option<Self> {
        let (negative, rest) = match s.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, s),
        };
        let (int, frac) = match rest.split_once('.') {
            Some((_, "")) => return None,
            Some((int, frac)) => (int, frac),
            None => (rest, ""),
        };
        let digits = |p: &str| p.bytes().all(|b| b.is_ascii_digit());
        if int.is_empty() || !digits(int) || !digits(frac) {
            return None;
        }
        let frac = frac.trim_end_matches('0');
        if frac.len() > Self::MAX_SCALE as usize {
            return None;
        }
        let mut units: i64 = 0;
        for b in int.bytes().chain(frac.bytes()) {
            units = units.checked_mul(10)?.checked_add(i64::from(b - b'0'))?;
        }
        Some(Self {
            units: if negative { -units } else { units },
            scale: frac.len() as u8,
        })
    }

    /// Same value written with `scale` fraction digits. `None` if that
    /// would drop nonzero digits or overflow.
    pub fn rescale(self, scale: u8) -> Option<Self> {
        if scale > Self::MAX_SCALE {
            return None;
        }
        let units = if scale >= self.scale {
            self.units
                .checked_mul(10i64.checked_pow(u32::from(scale - self.scale))?)?
        } else {
            let div = 10i64.pow(u32::from(self.scale - scale));
            if self.units % div != 0 {
                return None;
            }
            self.units / div
        };
        Some(Self { units, scale })
    }

    fn at_scale(self, scale: u8) -> i128 {
        i128::from(self.units) * 10i128.pow(u32::from(scale - self.scale))
    }
}

impl PartialEq for Decimal {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Decimal {}

impl PartialOrd for Decimal {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Decimal {
    fn cmp(&self, other: &Self) -> Ordering {
        let scale = self.scale.max(other.scale);
        self.at_scale(scale).cmp(&other.at_scale(scale))
    }
}

impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.units < 0 { "-" } else { "" };
        let abs = self.units.unsigned_abs();
        let pow = 10u64.pow(u32::from(self.scale));
        write!(f, "{sign}{}", abs / pow)?;
        if self.scale > 0 {
            write!(f, ".{:0width$}", abs % pow, width = self.scale as usize)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> Decimal {
        Decimal::parse(s).unwrap()
    }

    #[test]
    fn parses_and_shows() {
        for (input, shown) in [
            ("0", "0"),
            ("-0", "0"),
            ("007", "7"),
            ("12.50", "12.5"),
            ("-0.05", "-0.05"),
            ("3.000", "3"),
        ] {
            assert_eq!(d(input).to_string(), shown, "{input}");
        }
        assert_eq!(d("12.50").scale(), 1);
        for junk in [
            "",
            "-",
            ".5",
            "1.",
            "1.2.3",
            "+1",
            " 1",
            "1e3",
            "1,5",
            "--1",
            "99999999999999999999",
            "0.0000000000000000001",
        ] {
            assert_eq!(Decimal::parse(junk), None, "{junk:?}");
        }
    }

    #[test]
    fn compares_by_value() {
        assert_eq!(d("1.5"), Decimal::new(150, 2));
        assert!(d("-1") < d("0.5"));
        assert!(d("2") > d("1.99"));
        assert!(Decimal::new(i64::MAX, 0) > Decimal::new(i64::MAX, 18));
    }

    #[test]
    fn rescales() {
        assert_eq!(d("1.5").rescale(3).map(Decimal::units), Some(1500));
        assert_eq!(
            Decimal::new(150, 2).rescale(1).map(Decimal::units),
            Some(15)
        );
        assert_eq!(d("1.25").rescale(1), None);
        assert_eq!(Decimal::new(i64::MAX, 0).rescale(1), None);
    }
}
