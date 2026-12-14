//! Parsing and printing of the structured pick-lists (height, weight, time of birth).
//! The biodata keeps plain strings, so older saved files keep working.

/// `5 ft 7 in (170 cm)`
pub fn format_height(ft: u32, inch: u32) -> String {
    let cm = ((ft * 12 + inch) as f32 * 2.54).round() as u32;
    format!("{ft} ft {inch} in ({cm} cm)")
}

/// First two numbers of a height such as `5 ft 7 in`, `5'7"` or `5.7`.
pub fn parse_height(s: &str) -> Option<(u32, u32)> {
    let nums: Vec<u32> = s
        .split(|c: char| !c.is_ascii_digit())
        .filter(|p| !p.is_empty())
        .filter_map(|p| p.parse().ok())
        .collect();
    let (ft, inch) = (*nums.first()?, nums.get(1).copied().unwrap_or(0));
    ((3..=7).contains(&ft) && inch < 12).then_some((ft, inch))
}

/// `67 kg`
pub fn format_weight(kg: u32) -> String {
    format!("{kg} kg")
}

pub fn parse_weight(s: &str) -> Option<u32> {
    let n: String = s.trim().chars().take_while(|c| c.is_ascii_digit()).collect();
    n.parse().ok().filter(|k| (25..=200).contains(k))
}

/// `07:12 AM` from a 12-hour clock.
pub fn format_time(hour12: u32, minute: u32, pm: bool) -> String {
    format!("{:02}:{:02} {}", hour12, minute, if pm { "PM" } else { "AM" })
}

/// `(hour 1-12, minute, is_pm)` from `07:12 AM`, `7:12 pm` or 24-hour `19:12`.
pub fn parse_time(s: &str) -> Option<(u32, u32, bool)> {
    let t = s.trim().to_ascii_uppercase();
    let (clock, mer) = match t.find(['A', 'P']) {
        Some(i) => (t[..i].trim(), Some(t.as_bytes()[i] == b'P')),
        None => (t.as_str(), None),
    };
    let (h, m) = clock.split_once(':')?;
    let (h, m): (u32, u32) = (h.trim().parse().ok()?, m.trim().parse().ok()?);
    if m > 59 {
        return None;
    }
    match mer {
        Some(pm) if (1..=12).contains(&h) => Some((h, m, pm)),
        None if h < 24 => Some((if h % 12 == 0 { 12 } else { h % 12 }, m, h >= 12)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn height_round_trips() {
        assert_eq!(format_height(5, 7), "5 ft 7 in (170 cm)");
        assert_eq!(parse_height("5 ft 7 in (170 cm)"), Some((5, 7)));
        assert_eq!(parse_height("5'11\""), Some((5, 11)));
        assert_eq!(parse_height("170 cm"), None);
    }

    #[test]
    fn weight_and_time() {
        assert_eq!(parse_weight(&format_weight(67)), Some(67));
        assert_eq!(parse_weight("10"), None);
        assert_eq!(format_time(7, 5, false), "07:05 AM");
        assert_eq!(parse_time("07:05 AM"), Some((7, 5, false)));
        assert_eq!(parse_time("19:12"), Some((7, 12, true)));
        assert_eq!(parse_time("12:30 pm"), Some((12, 30, true)));
        assert_eq!(parse_time("0:10"), Some((12, 10, false)));
        assert_eq!(parse_time("25:00"), None);
    }
}
