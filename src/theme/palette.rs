//! Built-in theme definitions: Pastel Bloom, Pastel Daylight, and High Contrast.

use super::color::{Ansi16Color, ThemeColor};
use super::{Theme, ThemeId};

/// Default vivid pastel theme ("Pastel Bloom") for dark terminals.
pub const PASTEL_BLOOM: Theme = Theme {
    id: ThemeId::PastelBloom,
    name: "Pastel Bloom",
    bg_main: ThemeColor::reset(),
    bg_panel: ThemeColor::reset(),
    border_grid: ThemeColor::rgb(200, 182, 255, Ansi16Color::LightBlue),
    border_panel: ThemeColor::rgb(142, 216, 255, Ansi16Color::LightCyan),
    border_header: ThemeColor::rgb(255, 158, 187, Ansi16Color::LightMagenta),
    header_primary: ThemeColor::rgb(255, 158, 187, Ansi16Color::LightMagenta),
    header_secondary: ThemeColor::rgb(142, 216, 255, Ansi16Color::LightCyan),
    header_decoration: ThemeColor::rgb(255, 229, 143, Ansi16Color::LightYellow),
    weekday_header: ThemeColor::rgb(200, 182, 255, Ansi16Color::LightBlue),
    day_normal_fg: ThemeColor::rgb(248, 244, 249, Ansi16Color::White),
    day_weekend_fg: ThemeColor::rgb(255, 181, 167, Ansi16Color::LightRed),
    day_dimmed_fg: ThemeColor::rgb(122, 114, 142, Ansi16Color::DarkGray),
    day_today_fg: ThemeColor::rgb(30, 27, 46, Ansi16Color::Black),
    day_today_bg: ThemeColor::rgb(255, 229, 143, Ansi16Color::Yellow),
    day_selected_fg: ThemeColor::rgb(30, 27, 46, Ansi16Color::Black),
    day_selected_bg: ThemeColor::rgb(152, 245, 200, Ansi16Color::Cyan),
    day_today_selected_fg: ThemeColor::rgb(30, 27, 46, Ansi16Color::Black),
    day_today_selected_bg: ThemeColor::rgb(255, 158, 187, Ansi16Color::Magenta),
    gregorian_text: ThemeColor::rgb(142, 216, 255, Ansi16Color::LightCyan),
    jalali_text: ThemeColor::rgb(255, 158, 187, Ansi16Color::LightMagenta),
    event_iranian: ThemeColor::rgb(152, 245, 200, Ansi16Color::LightGreen),
    event_gregorian: ThemeColor::rgb(255, 181, 167, Ansi16Color::LightRed),
    event_season: ThemeColor::rgb(200, 182, 255, Ansi16Color::LightBlue),
    panel_heading: ThemeColor::rgb(255, 229, 143, Ansi16Color::LightYellow),
    panel_body: ThemeColor::rgb(248, 244, 249, Ansi16Color::White),
    panel_muted: ThemeColor::rgb(168, 160, 190, Ansi16Color::Gray),
    footer_text: ThemeColor::rgb(168, 160, 190, Ansi16Color::Gray),
    footer_key: ThemeColor::rgb(142, 216, 255, Ansi16Color::LightCyan),
    warning: ThemeColor::rgb(255, 229, 143, Ansi16Color::LightYellow),
    jalali_seasons: [
        ThemeColor::rgb(152, 245, 200, Ansi16Color::LightGreen), // Spring: Mint blossom
        ThemeColor::rgb(255, 229, 143, Ansi16Color::LightYellow), // Summer: Sunlit butter
        ThemeColor::rgb(255, 181, 167, Ansi16Color::LightRed),   // Autumn: Warm peach
        ThemeColor::rgb(142, 216, 255, Ansi16Color::LightCyan),  // Winter: Icy sky
    ],
    month_accents: [
        ThemeColor::rgb(152, 245, 200, Ansi16Color::LightGreen),
        ThemeColor::rgb(176, 242, 182, Ansi16Color::LightGreen),
        ThemeColor::rgb(255, 179, 198, Ansi16Color::LightMagenta),
        ThemeColor::rgb(255, 229, 143, Ansi16Color::LightYellow),
        ThemeColor::rgb(255, 214, 165, Ansi16Color::LightYellow),
        ThemeColor::rgb(255, 198, 170, Ansi16Color::LightRed),
        ThemeColor::rgb(255, 181, 167, Ansi16Color::LightRed),
        ThemeColor::rgb(255, 166, 158, Ansi16Color::LightRed),
        ThemeColor::rgb(255, 158, 187, Ansi16Color::LightMagenta),
        ThemeColor::rgb(142, 216, 255, Ansi16Color::LightCyan),
        ThemeColor::rgb(173, 194, 255, Ansi16Color::LightBlue),
        ThemeColor::rgb(200, 182, 255, Ansi16Color::LightBlue),
    ],
};

/// Light-terminal-friendly pastel theme ("Pastel Daylight").
pub const PASTEL_DAYLIGHT: Theme = Theme {
    id: ThemeId::PastelDaylight,
    name: "Pastel Daylight",
    bg_main: ThemeColor::reset(),
    bg_panel: ThemeColor::reset(),
    border_grid: ThemeColor::rgb(110, 86, 166, Ansi16Color::Magenta),
    border_panel: ThemeColor::rgb(33, 118, 174, Ansi16Color::Blue),
    border_header: ThemeColor::rgb(184, 51, 106, Ansi16Color::Red),
    header_primary: ThemeColor::rgb(184, 51, 106, Ansi16Color::Magenta),
    header_secondary: ThemeColor::rgb(21, 101, 192, Ansi16Color::Blue),
    header_decoration: ThemeColor::rgb(178, 106, 0, Ansi16Color::Yellow),
    weekday_header: ThemeColor::rgb(94, 53, 177, Ansi16Color::Blue),
    day_normal_fg: ThemeColor::rgb(43, 39, 56, Ansi16Color::Black),
    day_weekend_fg: ThemeColor::rgb(198, 81, 40, Ansi16Color::Red),
    day_dimmed_fg: ThemeColor::rgb(140, 134, 156, Ansi16Color::Gray),
    day_today_fg: ThemeColor::rgb(43, 39, 56, Ansi16Color::Black),
    day_today_bg: ThemeColor::rgb(255, 224, 130, Ansi16Color::Yellow),
    day_selected_fg: ThemeColor::rgb(43, 39, 56, Ansi16Color::Black),
    day_selected_bg: ThemeColor::rgb(165, 214, 167, Ansi16Color::Cyan),
    day_today_selected_fg: ThemeColor::rgb(43, 39, 56, Ansi16Color::Black),
    day_today_selected_bg: ThemeColor::rgb(244, 143, 177, Ansi16Color::Magenta),
    gregorian_text: ThemeColor::rgb(21, 101, 192, Ansi16Color::Blue),
    jalali_text: ThemeColor::rgb(184, 51, 106, Ansi16Color::Magenta),
    event_iranian: ThemeColor::rgb(30, 122, 85, Ansi16Color::Green),
    event_gregorian: ThemeColor::rgb(198, 81, 40, Ansi16Color::Red),
    event_season: ThemeColor::rgb(94, 53, 177, Ansi16Color::Blue),
    panel_heading: ThemeColor::rgb(178, 106, 0, Ansi16Color::Yellow),
    panel_body: ThemeColor::rgb(43, 39, 56, Ansi16Color::Black),
    panel_muted: ThemeColor::rgb(112, 106, 128, Ansi16Color::DarkGray),
    footer_text: ThemeColor::rgb(112, 106, 128, Ansi16Color::DarkGray),
    footer_key: ThemeColor::rgb(21, 101, 192, Ansi16Color::Blue),
    warning: ThemeColor::rgb(178, 106, 0, Ansi16Color::Yellow),
    jalali_seasons: [
        ThemeColor::rgb(30, 122, 85, Ansi16Color::Green),
        ThemeColor::rgb(178, 106, 0, Ansi16Color::Yellow),
        ThemeColor::rgb(198, 81, 40, Ansi16Color::Red),
        ThemeColor::rgb(21, 101, 192, Ansi16Color::Blue),
    ],
    month_accents: [
        ThemeColor::rgb(30, 122, 85, Ansi16Color::Green),
        ThemeColor::rgb(46, 125, 50, Ansi16Color::Green),
        ThemeColor::rgb(184, 51, 106, Ansi16Color::Magenta),
        ThemeColor::rgb(178, 106, 0, Ansi16Color::Yellow),
        ThemeColor::rgb(216, 114, 24, Ansi16Color::Yellow),
        ThemeColor::rgb(198, 81, 40, Ansi16Color::Red),
        ThemeColor::rgb(198, 81, 40, Ansi16Color::Red),
        ThemeColor::rgb(183, 28, 28, Ansi16Color::Red),
        ThemeColor::rgb(173, 20, 87, Ansi16Color::Magenta),
        ThemeColor::rgb(21, 101, 192, Ansi16Color::Blue),
        ThemeColor::rgb(40, 53, 147, Ansi16Color::Blue),
        ThemeColor::rgb(94, 53, 177, Ansi16Color::Magenta),
    ],
};

/// High-contrast accessibility theme ("High Contrast").
pub const HIGH_CONTRAST: Theme = Theme {
    id: ThemeId::HighContrast,
    name: "High Contrast",
    bg_main: ThemeColor::reset(),
    bg_panel: ThemeColor::reset(),
    border_grid: ThemeColor::rgb(255, 255, 255, Ansi16Color::White),
    border_panel: ThemeColor::rgb(0, 255, 255, Ansi16Color::LightCyan),
    border_header: ThemeColor::rgb(255, 255, 0, Ansi16Color::LightYellow),
    header_primary: ThemeColor::rgb(255, 255, 0, Ansi16Color::LightYellow),
    header_secondary: ThemeColor::rgb(0, 255, 255, Ansi16Color::LightCyan),
    header_decoration: ThemeColor::rgb(255, 255, 255, Ansi16Color::White),
    weekday_header: ThemeColor::rgb(255, 255, 255, Ansi16Color::White),
    day_normal_fg: ThemeColor::rgb(255, 255, 255, Ansi16Color::White),
    day_weekend_fg: ThemeColor::rgb(255, 119, 255, Ansi16Color::LightMagenta),
    day_dimmed_fg: ThemeColor::rgb(136, 136, 136, Ansi16Color::Gray),
    day_today_fg: ThemeColor::rgb(0, 0, 0, Ansi16Color::Black),
    day_today_bg: ThemeColor::rgb(255, 255, 0, Ansi16Color::Yellow),
    day_selected_fg: ThemeColor::rgb(0, 0, 0, Ansi16Color::Black),
    day_selected_bg: ThemeColor::rgb(0, 255, 255, Ansi16Color::Cyan),
    day_today_selected_fg: ThemeColor::rgb(0, 0, 0, Ansi16Color::Black),
    day_today_selected_bg: ThemeColor::rgb(255, 119, 255, Ansi16Color::Magenta),
    gregorian_text: ThemeColor::rgb(0, 255, 255, Ansi16Color::LightCyan),
    jalali_text: ThemeColor::rgb(255, 119, 255, Ansi16Color::LightMagenta),
    event_iranian: ThemeColor::rgb(85, 255, 85, Ansi16Color::LightGreen),
    event_gregorian: ThemeColor::rgb(255, 85, 85, Ansi16Color::LightRed),
    event_season: ThemeColor::rgb(85, 170, 255, Ansi16Color::LightBlue),
    panel_heading: ThemeColor::rgb(255, 255, 0, Ansi16Color::LightYellow),
    panel_body: ThemeColor::rgb(255, 255, 255, Ansi16Color::White),
    panel_muted: ThemeColor::rgb(200, 200, 200, Ansi16Color::Gray),
    footer_text: ThemeColor::rgb(200, 200, 200, Ansi16Color::Gray),
    footer_key: ThemeColor::rgb(0, 255, 255, Ansi16Color::LightCyan),
    warning: ThemeColor::rgb(255, 255, 0, Ansi16Color::LightYellow),
    jalali_seasons: [
        ThemeColor::rgb(85, 255, 85, Ansi16Color::LightGreen),
        ThemeColor::rgb(255, 255, 0, Ansi16Color::LightYellow),
        ThemeColor::rgb(255, 85, 85, Ansi16Color::LightRed),
        ThemeColor::rgb(0, 255, 255, Ansi16Color::LightCyan),
    ],
    month_accents: [
        ThemeColor::rgb(85, 255, 85, Ansi16Color::LightGreen),
        ThemeColor::rgb(85, 255, 85, Ansi16Color::LightGreen),
        ThemeColor::rgb(255, 119, 255, Ansi16Color::LightMagenta),
        ThemeColor::rgb(255, 255, 0, Ansi16Color::LightYellow),
        ThemeColor::rgb(255, 255, 0, Ansi16Color::LightYellow),
        ThemeColor::rgb(255, 85, 85, Ansi16Color::LightRed),
        ThemeColor::rgb(255, 85, 85, Ansi16Color::LightRed),
        ThemeColor::rgb(255, 85, 85, Ansi16Color::LightRed),
        ThemeColor::rgb(255, 119, 255, Ansi16Color::LightMagenta),
        ThemeColor::rgb(0, 255, 255, Ansi16Color::LightCyan),
        ThemeColor::rgb(85, 170, 255, Ansi16Color::LightBlue),
        ThemeColor::rgb(0, 255, 255, Ansi16Color::LightCyan),
    ],
};

/// Returns the built-in [`Theme`] for `id`.
#[must_use]
pub const fn theme_by_id(id: ThemeId) -> Theme {
    match id {
        ThemeId::PastelBloom => PASTEL_BLOOM,
        ThemeId::PastelDaylight => PASTEL_DAYLIGHT,
        ThemeId::HighContrast => HIGH_CONTRAST,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pastel_bloom_distinguishes_gregorian_and_jalali_families() {
        assert_ne!(
            PASTEL_BLOOM.gregorian_text.rgb,
            PASTEL_BLOOM.jalali_text.rgb
        );
        assert_ne!(
            PASTEL_BLOOM.gregorian_text.ansi16,
            PASTEL_BLOOM.jalali_text.ansi16
        );
    }

    #[test]
    fn jalali_seasons_and_month_accents_are_populated() {
        for id in [
            ThemeId::PastelBloom,
            ThemeId::PastelDaylight,
            ThemeId::HighContrast,
        ] {
            let t = theme_by_id(id);
            assert_eq!(t.jalali_seasons.len(), 4);
            assert_eq!(t.month_accents.len(), 12);
            // Spring and Winter should differ
            assert_ne!(t.jalali_seasons[0].rgb, t.jalali_seasons[3].rgb);
        }
    }
}
