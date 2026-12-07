//! Central theme definition, built-in palettes, color degradation, and user settings.

pub mod color;
pub mod palette;
pub mod settings;

use ratatui::style::{Color, Modifier, Style};

use crate::calendar::CalendarMode;
use crate::events::EventCategory;
use color::ThemeColor;

pub use color::ColorCapability;
pub use settings::{AppSettings, CompactLayout, DisplayMode, ThemeLoadReport, ThemeSettings};

/// Built-in theme identifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ThemeId {
    /// Default vivid pastel theme for dark terminals.
    #[default]
    PastelBloom,
    /// Light-terminal-friendly pastel theme.
    PastelDaylight,
    /// High-contrast accessibility theme.
    HighContrast,
}

impl ThemeId {
    /// Parses a built-in theme name from `settings.toml`.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        match key.trim().to_ascii_lowercase().as_str() {
            "pastel-bloom" | "pastel_bloom" => Some(Self::PastelBloom),
            "pastel-daylight" | "pastel_daylight" => Some(Self::PastelDaylight),
            "high-contrast" | "high_contrast" => Some(Self::HighContrast),
            _ => None,
        }
    }

    /// Canonical settings key for this theme.
    #[must_use]
    pub const fn as_key(self) -> &'static str {
        match self {
            Self::PastelBloom => "pastel-bloom",
            Self::PastelDaylight => "pastel-daylight",
            Self::HighContrast => "high-contrast",
        }
    }
}

/// Complete, central visual specification for every UI color role in Yalda Calendar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theme {
    /// Built-in theme identifier.
    pub id: ThemeId,
    /// Human-readable display name.
    pub name: &'static str,
    /// Main application background.
    pub bg_main: ThemeColor,
    /// Side panel / detail pane surface background.
    pub bg_panel: ThemeColor,
    /// Calendar grid border color.
    pub border_grid: ThemeColor,
    /// Side panel / upcoming list border color.
    pub border_panel: ThemeColor,
    /// Header box border color.
    pub border_header: ThemeColor,
    /// Primary month header text color.
    pub header_primary: ThemeColor,
    /// Secondary overlapping month header text color.
    pub header_secondary: ThemeColor,
    /// Decorative header line color.
    pub header_decoration: ThemeColor,
    /// Weekday column label color.
    pub weekday_header: ThemeColor,
    /// Normal in-month day foreground.
    pub day_normal_fg: ThemeColor,
    /// Weekend day foreground tint.
    pub day_weekend_fg: ThemeColor,
    /// Dimmed out-of-month day foreground.
    pub day_dimmed_fg: ThemeColor,
    /// Today's foreground color.
    pub day_today_fg: ThemeColor,
    /// Today's background fill color.
    pub day_today_bg: ThemeColor,
    /// Selected day's foreground color.
    pub day_selected_fg: ThemeColor,
    /// Selected day's background fill color.
    pub day_selected_bg: ThemeColor,
    /// Combined today + selected day foreground color.
    pub day_today_selected_fg: ThemeColor,
    /// Combined today + selected day background fill color.
    pub day_today_selected_bg: ThemeColor,
    /// Gregorian date text pastel family.
    pub gregorian_text: ThemeColor,
    /// Jalali date text pastel family.
    pub jalali_text: ThemeColor,
    /// Ancient Iranian festival event color.
    pub event_iranian: ThemeColor,
    /// Gregorian civic/holiday event color.
    pub event_gregorian: ThemeColor,
    /// Astronomical / seasonal marker color.
    pub event_season: ThemeColor,
    /// Side panel heading color.
    pub panel_heading: ThemeColor,
    /// Side panel body text color.
    pub panel_body: ThemeColor,
    /// Side panel muted/empty-state text color.
    pub panel_muted: ThemeColor,
    /// Footer descriptive text color.
    pub footer_text: ThemeColor,
    /// Footer keybinding hint color.
    pub footer_key: ThemeColor,
    /// Non-fatal warning banner color.
    pub warning: ThemeColor,
    /// Four Jalali seasonal accents: Spring (0), Summer (1), Autumn (2), Winter (3).
    pub jalali_seasons: [ThemeColor; 4],
    /// Twelve gentle per-month accents (index `0..12` for months `1..=12`).
    pub month_accents: [ThemeColor; 12],
}

/// Pre-resolved `ratatui::style::Style` set for a specific [`Theme`] and [`ColorCapability`].
///
/// Consumed directly by the TUI renderer so zero color values are hard-coded in rendering code.
#[derive(Debug, Clone)]
pub struct ResolvedTheme {
    /// Theme identifier.
    pub id: ThemeId,
    /// Detected or configured terminal color capability.
    pub capability: ColorCapability,
    /// Main surface style.
    pub bg_main: Style,
    /// Side panel surface style.
    pub bg_panel: Style,
    /// Grid border style.
    pub border_grid: Style,
    /// Panel border style.
    pub border_panel: Style,
    /// Header border style.
    pub border_header: Style,
    /// Primary header title style.
    pub header_primary: Style,
    /// Secondary overlapping header style.
    pub header_secondary: Style,
    /// Decorative header line style.
    pub header_decoration: Style,
    /// Weekday column header style.
    pub weekday_header: Style,
    /// Normal in-month day style.
    pub day_normal: Style,
    /// Weekend day style.
    pub day_weekend: Style,
    /// Dimmed out-of-month day style.
    pub day_dimmed: Style,
    /// Today highlight style.
    pub day_today: Style,
    /// Selected day cursor style.
    pub day_selected: Style,
    /// Combined today + selected day style.
    pub day_today_selected: Style,
    /// Gregorian text style.
    pub gregorian_text: Style,
    /// Jalali text style.
    pub jalali_text: Style,
    /// Iranian festival event style.
    pub event_iranian: Style,
    /// Gregorian holiday event style.
    pub event_gregorian: Style,
    /// Season marker event style.
    pub event_season: Style,
    /// Side panel heading style.
    pub panel_heading: Style,
    /// Side panel body text style.
    pub panel_body: Style,
    /// Side panel muted text style.
    pub panel_muted: Style,
    /// Footer text style.
    pub footer_text: Style,
    /// Footer keybinding hint style.
    pub footer_key: Style,
    /// Warning banner style.
    pub warning: Style,
    /// Resolved Jalali seasonal accent styles.
    pub jalali_seasons: [Style; 4],
    /// Resolved 12-month gentle accent styles.
    pub month_accents: [Style; 12],
}

impl ResolvedTheme {
    /// Resolves a [`Theme`] into concrete `ratatui` styles for `cap`.
    #[must_use]
    pub fn from_theme(theme: &Theme, cap: ColorCapability) -> Self {
        if cap == ColorCapability::Monochrome {
            return Self::monochrome(theme.id);
        }

        let fg = |c: ThemeColor| match c.to_ratatui_color(cap) {
            Some(color) => Style::default().fg(color),
            None => Style::default(),
        };
        let bg = |c: ThemeColor| match c.to_ratatui_color(cap) {
            Some(color) => Style::default().bg(color),
            None => Style::default(),
        };
        let fg_bg = |f: ThemeColor, b: ThemeColor| {
            let mut s = Style::default();
            if let Some(fc) = f.to_ratatui_color(cap) {
                s = s.fg(fc);
            }
            if let Some(bc) = b.to_ratatui_color(cap) {
                s = s.bg(bc);
            }
            s
        };

        Self {
            id: theme.id,
            capability: cap,
            bg_main: bg(theme.bg_main),
            bg_panel: bg(theme.bg_panel),
            border_grid: fg(theme.border_grid),
            border_panel: fg(theme.border_panel),
            border_header: fg(theme.border_header),
            header_primary: fg(theme.header_primary).add_modifier(Modifier::BOLD),
            header_secondary: fg(theme.header_secondary),
            header_decoration: fg(theme.header_decoration),
            weekday_header: fg(theme.weekday_header).add_modifier(Modifier::BOLD),
            day_normal: fg(theme.day_normal_fg).add_modifier(Modifier::BOLD),
            day_weekend: fg(theme.day_weekend_fg),
            day_dimmed: fg(theme.day_dimmed_fg).add_modifier(Modifier::DIM),
            day_today: fg_bg(theme.day_today_fg, theme.day_today_bg).add_modifier(Modifier::BOLD),
            day_selected: fg_bg(theme.day_selected_fg, theme.day_selected_bg)
                .add_modifier(Modifier::BOLD),
            day_today_selected: fg_bg(theme.day_today_selected_fg, theme.day_today_selected_bg)
                .add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
            gregorian_text: fg(theme.gregorian_text),
            jalali_text: fg(theme.jalali_text),
            event_iranian: fg(theme.event_iranian),
            event_gregorian: fg(theme.event_gregorian),
            event_season: fg(theme.event_season),
            panel_heading: fg(theme.panel_heading).add_modifier(Modifier::BOLD),
            panel_body: fg(theme.panel_body),
            panel_muted: fg(theme.panel_muted),
            footer_text: fg(theme.footer_text),
            footer_key: fg(theme.footer_key).add_modifier(Modifier::BOLD),
            warning: fg(theme.warning).add_modifier(Modifier::BOLD),
            jalali_seasons: theme.jalali_seasons.map(fg),
            month_accents: theme.month_accents.map(fg),
        }
    }

    /// Resolves a strict monochrome theme with clear non-color modifiers.
    #[must_use]
    pub fn monochrome(id: ThemeId) -> Self {
        Self {
            id,
            capability: ColorCapability::Monochrome,
            bg_main: Style::default(),
            bg_panel: Style::default(),
            border_grid: Style::default(),
            border_panel: Style::default(),
            border_header: Style::default(),
            header_primary: Style::default().add_modifier(Modifier::BOLD),
            header_secondary: Style::default().add_modifier(Modifier::DIM),
            header_decoration: Style::default().add_modifier(Modifier::BOLD),
            weekday_header: Style::default().add_modifier(Modifier::BOLD),
            day_normal: Style::default(),
            day_weekend: Style::default().add_modifier(Modifier::ITALIC),
            day_dimmed: Style::default().add_modifier(Modifier::DIM),
            day_today: Style::default().add_modifier(Modifier::REVERSED | Modifier::BOLD),
            day_selected: Style::default().add_modifier(Modifier::UNDERLINED | Modifier::BOLD),
            day_today_selected: Style::default()
                .add_modifier(Modifier::REVERSED | Modifier::BOLD | Modifier::UNDERLINED),
            gregorian_text: Style::default(),
            jalali_text: Style::default().add_modifier(Modifier::ITALIC),
            event_iranian: Style::default().add_modifier(Modifier::BOLD),
            event_gregorian: Style::default().add_modifier(Modifier::BOLD),
            event_season: Style::default().add_modifier(Modifier::ITALIC),
            panel_heading: Style::default().add_modifier(Modifier::BOLD),
            panel_body: Style::default(),
            panel_muted: Style::default().add_modifier(Modifier::DIM),
            footer_text: Style::default().add_modifier(Modifier::DIM),
            footer_key: Style::default().add_modifier(Modifier::BOLD),
            warning: Style::default().add_modifier(Modifier::BOLD),
            jalali_seasons: [Style::default().add_modifier(Modifier::BOLD); 4],
            month_accents: [Style::default().add_modifier(Modifier::BOLD); 12],
        }
    }

    /// Returns the resolved style for an [`EventCategory`].
    #[must_use]
    pub const fn category_style(&self, category: EventCategory) -> Style {
        match category {
            EventCategory::IranianFestival => self.event_iranian,
            EventCategory::GregorianHoliday => self.event_gregorian,
            EventCategory::SeasonMarker => self.event_season,
        }
    }

    /// Returns the gentle per-month accent style for `month` (`1..=12`).
    #[must_use]
    pub fn month_accent(&self, mode: CalendarMode, month: u8) -> Style {
        let idx = usize::from(month.saturating_sub(1).min(11));
        match mode {
            CalendarMode::GregorianPrimary => self.month_accents[idx],
            CalendarMode::JalaliPrimary => {
                // In Jalali-primary mode, combine seasonal identity with monthly progression.
                self.month_accents[idx]
            }
        }
    }

    /// Returns the seasonal accent style for a Jalali month (`1..=12`).
    ///
    /// Spring (`1..=3`), Summer (`4..=6`), Autumn (`7..=9`), Winter (`10..=12`).
    #[must_use]
    pub fn jalali_season_accent(&self, jalali_month: u8) -> Style {
        let season_idx = usize::from(jalali_month.saturating_sub(1).min(11) / 3);
        self.jalali_seasons[season_idx]
    }
}

/// Wraps `text` in ANSI SGR escape sequences corresponding to `style`.
///
/// Returns `text` unchanged if `style` has no colors or modifiers.
#[must_use]
pub fn paint_ansi(style: Style, text: &str) -> String {
    let mut codes: Vec<String> = Vec::new();
    if style.add_modifier.contains(Modifier::BOLD) {
        codes.push("1".to_owned());
    }
    if style.add_modifier.contains(Modifier::DIM) {
        codes.push("2".to_owned());
    }
    if style.add_modifier.contains(Modifier::ITALIC) {
        codes.push("3".to_owned());
    }
    if style.add_modifier.contains(Modifier::UNDERLINED) {
        codes.push("4".to_owned());
    }
    if style.add_modifier.contains(Modifier::REVERSED) {
        codes.push("7".to_owned());
    }
    if let Some(fg) = style.fg {
        push_ansi_color(&mut codes, fg, false);
    }
    if let Some(bg) = style.bg {
        push_ansi_color(&mut codes, bg, true);
    }
    if codes.is_empty() {
        return text.to_owned();
    }
    format!("\x1b[{}m{text}\x1b[0m", codes.join(";"))
}

fn push_ansi_color(codes: &mut Vec<String>, color: Color, is_bg: bool) {
    let base = if is_bg { 40 } else { 30 };
    let bright = if is_bg { 100 } else { 90 };
    match color {
        Color::Reset => {}
        Color::Black => codes.push(format!("{base}")),
        Color::Red => codes.push(format!("{}", base + 1)),
        Color::Green => codes.push(format!("{}", base + 2)),
        Color::Yellow => codes.push(format!("{}", base + 3)),
        Color::Blue => codes.push(format!("{}", base + 4)),
        Color::Magenta => codes.push(format!("{}", base + 5)),
        Color::Cyan => codes.push(format!("{}", base + 6)),
        Color::Gray => codes.push(format!("{}", base + 7)),
        Color::DarkGray => codes.push(format!("{bright}")),
        Color::LightRed => codes.push(format!("{}", bright + 1)),
        Color::LightGreen => codes.push(format!("{}", bright + 2)),
        Color::LightYellow => codes.push(format!("{}", bright + 3)),
        Color::LightBlue => codes.push(format!("{}", bright + 4)),
        Color::LightMagenta => codes.push(format!("{}", bright + 5)),
        Color::LightCyan => codes.push(format!("{}", bright + 6)),
        Color::White => codes.push(format!("{}", bright + 7)),
        Color::Indexed(idx) => {
            codes.push(if is_bg { "48" } else { "38" }.to_owned());
            codes.push("5".to_owned());
            codes.push(idx.to_string());
        }
        Color::Rgb(r, g, b) => {
            codes.push(if is_bg { "48" } else { "38" }.to_owned());
            codes.push("2".to_owned());
            codes.push(r.to_string());
            codes.push(g.to_string());
            codes.push(b.to_string());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use palette::theme_by_id;

    #[test]
    fn monochrome_distinguishes_today_selected_and_both() {
        let resolved = ResolvedTheme::from_theme(
            &theme_by_id(ThemeId::PastelBloom),
            ColorCapability::Monochrome,
        );
        assert_ne!(resolved.day_today, resolved.day_selected);
        assert_ne!(resolved.day_today, resolved.day_today_selected);
        assert_ne!(resolved.day_selected, resolved.day_today_selected);
        assert!(resolved.day_today.add_modifier.contains(Modifier::REVERSED));
        assert!(resolved
            .day_selected
            .add_modifier
            .contains(Modifier::UNDERLINED));
    }

    #[test]
    fn color16_keeps_today_and_selected_distinct() {
        for id in [
            ThemeId::PastelBloom,
            ThemeId::PastelDaylight,
            ThemeId::HighContrast,
        ] {
            let resolved = ResolvedTheme::from_theme(&theme_by_id(id), ColorCapability::Color16);
            assert_ne!(resolved.day_today, resolved.day_selected);
            assert_ne!(resolved.day_today, resolved.day_normal);
            assert_ne!(resolved.day_selected, resolved.day_normal);
        }
    }
}
