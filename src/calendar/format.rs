//! Digit rendering preferences (Latin default, Persian optional).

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
}
