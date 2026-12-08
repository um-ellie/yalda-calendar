//! Digit rendering preferences and shorthand date/period target parsing.

use super::{CalendarMode, MAX_GREGORIAN_YEAR, MIN_GREGORIAN_YEAR};

/// Inclusive minimum supported Jalali year for shorthand year parsing.
pub const MIN_JALALI_YEAR: i32 = 1279;

/// Inclusive maximum supported Jalali year for shorthand year parsing.
pub const MAX_JALALI_YEAR: i32 = 1479;

/// Parsed shorthand or explicit period target for compact and month views.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DateTarget {
    /// Today's month (or today's year when `-y` is set).
    #[default]
    Current,
    /// Specific month in the given calendar (with optional explicit year).
    Month {
        calendar: CalendarMode,
        year: Option<i32>,
        month: u8,
    },
    /// Specific whole year in the given calendar.
    Year { calendar: CalendarMode, year: i32 },
    /// Relative month offset from today (`+N`, `next [N]`, `prev [N]`).
    RelativeMonths(i32),
}

/// Parses shorthand target tokens (`12`, `2027`, `3 2027`, `azar 1405`, `next [N]`, `prev [N]`, `+N`).
///
/// Month names select their own calendar regardless of `primary`.
/// Bare numbers `1..=12` follow `primary` unless paired with an unambiguous 4-digit year.
///
/// # Errors
///
/// Returns a short, friendly English error message for negative offsets, out-of-range years,
/// mismatched month/year calendars, or unrecognized tokens.
pub fn parse_date_target_tokens(
    tokens: &[String],
    primary: CalendarMode,
) -> Result<DateTarget, String> {
    if tokens.is_empty() {
        return Ok(DateTarget::Current);
    }

    let first = tokens[0].trim();
    if first.starts_with('-') {
        return Err(format!(
            "Unsupported negative shorthand '{first}'. Use 'prev [N]' or '+N' instead (and '-3' for 3-month view)."
        ));
    }

    let lower = first.to_ascii_lowercase();
    if lower == "next" || lower == "prev" {
        let sign = if lower == "next" { 1 } else { -1 };
        let count: i32 = match tokens.len() {
            1 => 1,
            2 => tokens[1]
                .trim()
                .parse::<u16>()
                .ok()
                .filter(|&n| n >= 1)
                .map(i32::from)
                .ok_or_else(|| {
                    format!(
                        "Invalid offset '{}' after '{lower}'. Expected positive integer.",
                        tokens[1]
                    )
                })?,
            _ => return Err(format!("Too many arguments after '{lower}'.")),
        };
        return Ok(DateTarget::RelativeMonths(sign * count));
    }

    if let Some(rest) = first.strip_prefix('+') {
        if tokens.len() > 1 {
            return Err(format!("Unexpected extra argument '{}'.", tokens[1]));
        }
        let n = rest
            .parse::<u16>()
            .ok()
            .filter(|&n| n >= 1)
            .ok_or_else(|| format!("Invalid relative offset '{first}'. Expected +N (N >= 1)."))?;
        return Ok(DateTarget::RelativeMonths(i32::from(n)));
    }

    if tokens.len() == 1 {
        if let Some((y, m)) = parse_yyyy_mm_dash(first) {
            if !(1..=12).contains(&m) {
                return Err(format!("Month '{m}' out of range 1..=12."));
            }
            let cal = classify_year_month(y, m)?;
            return Ok(DateTarget::Month {
                calendar: cal,
                year: Some(y),
                month: m,
            });
        }
        if let Some((cal, m)) = parse_month_name(first) {
            return Ok(DateTarget::Month {
                calendar: cal,
                year: None,
                month: m,
            });
        }
        if let Ok(num) = first.parse::<i32>() {
            if (1..=12).contains(&num) {
                return Ok(DateTarget::Month {
                    calendar: primary,
                    year: None,
                    month: num as u8,
                });
            }
            if first.len() == 4 {
                let cal = classify_year(num)?;
                return Ok(DateTarget::Year {
                    calendar: cal,
                    year: num,
                });
            }
            return Err(format!(
                "Number '{first}' is not a valid month (1..=12) or supported year (1279..=1479 Jalali, 1900..=2100 Gregorian)."
            ));
        }
        return Err(format!("Unrecognized date target '{first}'."));
    }

    if tokens.len() == 2 {
        let second = tokens[1].trim();
        let year = second
            .parse::<i32>()
            .ok()
            .filter(|_| second.len() == 4)
            .ok_or_else(|| format!("Invalid year '{second}'. Expected 4-digit year."))?;

        if let Some((name_cal, m)) = parse_month_name(first) {
            let year_cal = classify_year_month(year, m)?;
            if name_cal != year_cal {
                return Err(format!(
                    "Month '{first}' and year '{second}' belong to different calendars."
                ));
            }
            return Ok(DateTarget::Month {
                calendar: name_cal,
                year: Some(year),
                month: m,
            });
        }

        if let Ok(m) = first.parse::<u8>() {
            if (1..=12).contains(&m) {
                let year_cal = classify_year_month(year, m)?;
                return Ok(DateTarget::Month {
                    calendar: year_cal,
                    year: Some(year),
                    month: m,
                });
            }
        }
        return Err(format!("Invalid month '{first}' before year '{second}'."));
    }

    Err("Too many date target arguments.".to_owned())
}

fn classify_year_month(year: i32, month: u8) -> Result<CalendarMode, String> {
    if year == 1278 && (10..=12).contains(&month) {
        return Ok(CalendarMode::JalaliPrimary);
    }
    classify_year(year)
}

fn classify_year(year: i32) -> Result<CalendarMode, String> {
    if (MIN_JALALI_YEAR..=MAX_JALALI_YEAR).contains(&year) {
        Ok(CalendarMode::JalaliPrimary)
    } else if (MIN_GREGORIAN_YEAR..=MAX_GREGORIAN_YEAR).contains(&year) {
        Ok(CalendarMode::GregorianPrimary)
    } else {
        Err(format!(
            "Year {year} is outside supported ranges (1279..=1479 Jalali, 1900..=2100 Gregorian)."
        ))
    }
}

fn parse_yyyy_mm_dash(s: &str) -> Option<(i32, u8)> {
    let (y_str, m_str) = s.split_once('-')?;
    if y_str.len() != 4 || m_str.contains('-') {
        return None;
    }
    let y = y_str.parse::<i32>().ok()?;
    let m = m_str.parse::<u8>().ok()?;
    Some((y, m))
}

fn parse_month_name(token: &str) -> Option<(CalendarMode, u8)> {
    let trimmed = token.trim();
    let lower = trimmed.to_ascii_lowercase();
    match lower.as_str() {
        "january" | "jan" => return Some((CalendarMode::GregorianPrimary, 1)),
        "february" | "feb" => return Some((CalendarMode::GregorianPrimary, 2)),
        "march" | "mar" => return Some((CalendarMode::GregorianPrimary, 3)),
        "april" | "apr" => return Some((CalendarMode::GregorianPrimary, 4)),
        "may" => return Some((CalendarMode::GregorianPrimary, 5)),
        "june" | "jun" => return Some((CalendarMode::GregorianPrimary, 6)),
        "july" | "jul" => return Some((CalendarMode::GregorianPrimary, 7)),
        "august" | "aug" => return Some((CalendarMode::GregorianPrimary, 8)),
        "september" | "sep" | "sept" => return Some((CalendarMode::GregorianPrimary, 9)),
        "october" | "oct" => return Some((CalendarMode::GregorianPrimary, 10)),
        "november" | "nov" => return Some((CalendarMode::GregorianPrimary, 11)),
        "december" | "dec" => return Some((CalendarMode::GregorianPrimary, 12)),
        "farvardin" | "far" => return Some((CalendarMode::JalaliPrimary, 1)),
        "ordibehesht" | "ord" => return Some((CalendarMode::JalaliPrimary, 2)),
        "khordad" | "kho" => return Some((CalendarMode::JalaliPrimary, 3)),
        "tir" => return Some((CalendarMode::JalaliPrimary, 4)),
        "mordad" | "mor" | "amordad" => return Some((CalendarMode::JalaliPrimary, 5)),
        "shahrivar" | "sha" => return Some((CalendarMode::JalaliPrimary, 6)),
        "mehr" | "meh" => return Some((CalendarMode::JalaliPrimary, 7)),
        "aban" | "aba" => return Some((CalendarMode::JalaliPrimary, 8)),
        "azar" | "aza" => return Some((CalendarMode::JalaliPrimary, 9)),
        "dey" => return Some((CalendarMode::JalaliPrimary, 10)),
        "bahman" | "bah" => return Some((CalendarMode::JalaliPrimary, 11)),
        "esfand" | "esf" => return Some((CalendarMode::JalaliPrimary, 12)),
        _ => {}
    }

    match trimmed {
        "فروردین" | "فرو" => Some((CalendarMode::JalaliPrimary, 1)),
        "اردیبهشت" | "ارد" => Some((CalendarMode::JalaliPrimary, 2)),
        "خرداد" | "خرد" => Some((CalendarMode::JalaliPrimary, 3)),
        "تیر" => Some((CalendarMode::JalaliPrimary, 4)),
        "مرداد" | "مرد" => Some((CalendarMode::JalaliPrimary, 5)),
        "شهریور" | "شهر" => Some((CalendarMode::JalaliPrimary, 6)),
        "مهر" => Some((CalendarMode::JalaliPrimary, 7)),
        "آبان" | "آبا" => Some((CalendarMode::JalaliPrimary, 8)),
        "آذر" => Some((CalendarMode::JalaliPrimary, 9)),
        "دی" => Some((CalendarMode::JalaliPrimary, 10)),
        "بهمن" | "بهم" => Some((CalendarMode::JalaliPrimary, 11)),
        "اسفند" | "اسف" => Some((CalendarMode::JalaliPrimary, 12)),
        _ => None,
    }
}

/// Controls whether numeric values are rendered with Latin or Persian digits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DigitStyle {
    /// Standard ASCII digits `0`–`9` (default).
    #[default]
    Latin,
    /// Eastern Arabic / Persian digits `۰`–`۹` (`U+06F0`–`U+06F9`).
    Persian,
}

/// Converts ASCII digits (`'0'..='9'`) in `input` according to `style`.
///
/// Non-digit characters are preserved unchanged.
#[must_use]
pub fn format_digits(input: &str, style: DigitStyle) -> String {
    match style {
        DigitStyle::Latin => input.to_owned(),
        DigitStyle::Persian => input
            .chars()
            .map(|ch| match ch {
                '0'..='9' => {
                    let offset = (ch as u32) - ('0' as u32);
                    // U+06F0 is the Persian digit zero ('۰').
                    char::from_u32(0x06F0 + offset).unwrap_or(ch)
                }
                _ => ch,
            })
            .collect(),
    }
}

/// Formats an integer `value` using the requested [`DigitStyle`].
#[must_use]
pub fn format_number(value: i32, style: DigitStyle) -> String {
    format_digits(&value.to_string(), style)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_style_is_latin() {
        assert_eq!(DigitStyle::default(), DigitStyle::Latin);
    }

    #[test]
    fn format_number_latin_and_persian() {
        assert_eq!(format_number(1405, DigitStyle::Latin), "1405");
        assert_eq!(format_number(1405, DigitStyle::Persian), "۱۴۰۵");
    }

    #[test]
    fn format_digits_preserves_separators() {
        assert_eq!(
            format_digits("1405-09-16", DigitStyle::Persian),
            "۱۴۰۵-۰۹-۱۶"
        );
        assert_eq!(format_digits("1405-09-16", DigitStyle::Latin), "1405-09-16");
    }

    #[test]
    fn format_all_ten_digits() {
        assert_eq!(
            format_digits("0123456789", DigitStyle::Persian),
            "۰۱۲۳۴۵۶۷۸۹"
        );
    }

    #[test]
    fn shorthand_date_targets_parse_correctly() {
        let g = CalendarMode::GregorianPrimary;
        let j = CalendarMode::JalaliPrimary;
        assert_eq!(
            parse_date_target_tokens(&[], g).unwrap(),
            DateTarget::Current
        );
        assert_eq!(
            parse_date_target_tokens(&["12".into()], j).unwrap(),
            DateTarget::Month {
                calendar: j,
                year: None,
                month: 12
            }
        );
        assert_eq!(
            parse_date_target_tokens(&["azar".into()], g).unwrap(),
            DateTarget::Month {
                calendar: j,
                year: None,
                month: 9
            }
        );
        assert_eq!(
            parse_date_target_tokens(&["آذر".into(), "1405".into()], g).unwrap(),
            DateTarget::Month {
                calendar: j,
                year: Some(1405),
                month: 9
            }
        );
        assert_eq!(
            parse_date_target_tokens(&["3".into(), "2027".into()], j).unwrap(),
            DateTarget::Month {
                calendar: g,
                year: Some(2027),
                month: 3
            }
        );
        assert_eq!(
            parse_date_target_tokens(&["next".into(), "2".into()], g).unwrap(),
            DateTarget::RelativeMonths(2)
        );
        assert_eq!(
            parse_date_target_tokens(&["prev".into()], g).unwrap(),
            DateTarget::RelativeMonths(-1)
        );
        assert_eq!(
            parse_date_target_tokens(&["+3".into()], g).unwrap(),
            DateTarget::RelativeMonths(3)
        );
        assert!(parse_date_target_tokens(&["-2".into()], g).is_err());
        assert!(parse_date_target_tokens(&["azar".into(), "2026".into()], g).is_err());

        // APP-04: 1278-10..=1278-12 are valid lower-boundary Jalali months
        assert_eq!(
            parse_date_target_tokens(&["1278-10".into()], j).unwrap(),
            DateTarget::Month {
                calendar: j,
                year: Some(1278),
                month: 10
            }
        );
        assert_eq!(
            parse_date_target_tokens(&["dey".into(), "1278".into()], j).unwrap(),
            DateTarget::Month {
                calendar: j,
                year: Some(1278),
                month: 10
            }
        );
        assert!(parse_date_target_tokens(&["1278-09".into()], j).is_err());
        assert!(parse_date_target_tokens(&["1278".into()], j).is_err());
    }

    #[test]
    fn property_parse_date_target_tokens_never_panics() {
        let mut seed: u64 = 0x1234_5678_9ABC_DEF0;
        let alphabet = b"abcdefghijklmnopqrstuvwxyz0123456789-+: ";
        for _ in 0..1000 {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let tok_count = (seed as usize) % 4;
            let mut tokens = Vec::with_capacity(tok_count);
            let mut x = seed;
            for _ in 0..tok_count {
                let len = (x as usize) % 16;
                let mut t = String::with_capacity(len);
                for _ in 0..len {
                    x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
                    t.push(alphabet[(x >> 32) as usize % alphabet.len()] as char);
                }
                tokens.push(t);
            }
            let _ = parse_date_target_tokens(&tokens, CalendarMode::GregorianPrimary);
            let _ = parse_date_target_tokens(&tokens, CalendarMode::JalaliPrimary);
        }
    }
}
