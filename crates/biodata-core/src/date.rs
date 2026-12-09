//! Minimal calendar date used for date of birth and age calculation.
//!
//! The core crate deliberately never reads the system clock (it must also run
//! on wasm), so callers pass "today" in explicitly.

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

fn is_leap(y: i32) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

fn days_in_month(y: i32, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap(y) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

impl Date {
    pub fn new(year: i32, month: u32, day: u32) -> Option<Self> {
        if !(1..=9999).contains(&year) || !(1..=12).contains(&month) {
            return None;
        }
        if day == 0 || day > days_in_month(year, month) {
            return None;
        }
        Some(Self { year, month, day })
    }

    /// Accepts `DD/MM/YYYY`, `DD-MM-YYYY`, `DD.MM.YYYY` (the Indian convention)
    /// and `YYYY-MM-DD`. Day and month may be one or two digits.
    pub fn parse(s: &str) -> Option<Self> {
        let parts: Vec<&str> = s.trim().split(['/', '-', '.']).map(str::trim).collect();
        if parts.len() != 3 {
            return None;
        }
        if parts
            .iter()
            .any(|p| p.is_empty() || !p.chars().all(|c| c.is_ascii_digit()))
        {
            return None;
        }
        let n: Vec<u32> = parts
            .iter()
            .map(|p| p.parse().ok())
            .collect::<Option<_>>()?;
        let (y, m, d) = if parts[0].len() == 4 {
            (n[0], n[1], n[2])
        } else if parts[2].len() == 4 {
            (n[2], n[1], n[0])
        } else {
            return None;
        };
        Self::new(y as i32, m, d)
    }

    /// Completed years on `today`; `None` if the birth date is in the future.
    pub fn age_on(&self, today: &Date) -> Option<u32> {
        if today < self {
            return None;
        }
        let mut age = today.year - self.year;
        if (today.month, today.day) < (self.month, self.day) {
            age -= 1;
        }
        Some(age as u32)
    }

    pub fn to_display(&self) -> String {
        format!("{:02}/{:02}/{:04}", self.day, self.month, self.year)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_indian_and_iso_formats() {
        let want = Date::new(1996, 3, 7).unwrap();
        assert_eq!(Date::parse("07/03/1996"), Some(want));
        assert_eq!(Date::parse("7-3-1996"), Some(want));
        assert_eq!(Date::parse("07.03.1996"), Some(want));
        assert_eq!(Date::parse("1996-03-07"), Some(want));
    }

    #[test]
    fn rejects_invalid_dates() {
        assert_eq!(Date::parse("31/02/1996"), None);
        assert_eq!(Date::parse("29/02/1997"), None);
        assert!(Date::parse("29/02/2000").is_some());
        assert_eq!(Date::parse("1/1/96"), None);
        assert_eq!(Date::parse("abc"), None);
        assert_eq!(Date::parse(""), None);
        assert_eq!(Date::parse("+1/01/1996"), None);
    }

    #[test]
    fn age_counts_completed_years() {
        let dob = Date::new(1996, 12, 10).unwrap();
        assert_eq!(dob.age_on(&Date::new(2026, 12, 9).unwrap()), Some(29));
        assert_eq!(dob.age_on(&Date::new(2026, 12, 10).unwrap()), Some(30));
        assert_eq!(dob.age_on(&Date::new(1990, 1, 1).unwrap()), None);
    }
}
