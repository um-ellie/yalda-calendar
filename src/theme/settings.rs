//! User theme configuration loading from `settings.toml` and per-role color overrides.

use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::color::parse_color;
use super::palette::theme_by_id;
use super::{ColorCapability, ResolvedTheme, Theme, ThemeId};
use crate::calendar::{CalendarMode, WeekStart};
use crate::events::loader::sanitize_terminal_text;

/// Maximum permitted byte size for `settings.toml` (1 MiB).
pub const MAX_SETTINGS_FILE_BYTES: u64 = 1_048_576;

fn read_bounded_toml(path: &Path) -> Result<String, std::io::Error> {
    let file = fs::File::open(path)?;
    let mut buf = Vec::new();
    file.take(MAX_SETTINGS_FILE_BYTES + 1)
        .read_to_end(&mut buf)?;
    if buf.len() as u64 > MAX_SETTINGS_FILE_BYTES {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "file exceeds 1 MiB size limit",
        ));
    }
    String::from_utf8(buf)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e.to_string()))
}

/// Active execution mode for the application.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DisplayMode {
    /// Fast, non-interactive, scrollback-friendly compact output.
    Compact,
    /// Rich full-screen interactive TUI using the alternate screen.
    #[default]
    FullScreen,
    /// Compact inline interactive mode (~10-12 lines in normal terminal flow).
    CompactInteractive,
}

/// Compact calendar layout arrangement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CompactLayout {
    /// Automatically choose `Dual`, `Merged`, or `Single` based on output width.
    #[default]
    Auto,
    /// Two side-by-side month grids (Gregorian and Jalali) with independent week starts.
    Dual,
    /// Single grid showing both Gregorian and Jalali day numbers in each cell.
    Merged,
    /// Single primary calendar grid in the smallest possible footprint.
    Single,
}

/// Unified user preferences loaded from `settings.toml` with per-key fault tolerance.
#[derive(Debug, Clone)]
pub struct AppSettings {
    /// Optional default display mode (`compact` or `full`).
    pub default_mode: Option<DisplayMode>,
    /// Optional default compact layout (`auto`, `dual`, `merged`, `single`).
    pub layout: Option<CompactLayout>,
    /// Optional primary calendar (`gregorian` or `jalali`).
    pub primary_calendar: Option<CalendarMode>,
    /// Optional Gregorian week start (`saturday`, `sunday`, `monday`).
    pub week_start: Option<WeekStart>,
    /// Whether compact mode includes month events by default.
    pub show_events: bool,
    /// Whether digits render in Persian (`۰`–`۹`) by default.
    pub persian_digits: bool,
    /// Resolved theme ready for rendering.
    pub resolved_theme: ResolvedTheme,
    /// Non-fatal warnings from unknown keys or invalid values.
    pub warnings: Vec<String>,
}

impl AppSettings {
    /// Returns built-in defaults with the default theme for `cap`.
    #[must_use]
    pub fn defaults(cap: ColorCapability) -> Self {
        Self {
            default_mode: None,
            layout: None,
            primary_calendar: None,
            week_start: None,
            show_events: false,
            persian_digits: false,
            resolved_theme: ResolvedTheme::from_theme(&theme_by_id(ThemeId::PastelBloom), cap),
            warnings: Vec::new(),
        }
    }

    /// Loads `settings.toml` from the default config path and resolves it for `cap`.
    #[must_use]
    pub fn load_default(cap: ColorCapability) -> Self {
        match ThemeSettings::default_path() {
            Some(path) => Self::load_from_path(&path, cap),
            None => Self::defaults(cap),
        }
    }

    /// Loads `settings.toml` from an explicit `path` with per-key fault tolerance.
    #[must_use]
    pub fn load_from_path(path: &Path, cap: ColorCapability) -> Self {
        let path_label = path.display().to_string();
        let content = match read_bounded_toml(path) {
            Ok(c) => c,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                return Self::defaults(cap);
            }
            Err(err) => {
                let mut out = Self::defaults(cap);
                out.warnings.push(sanitize_terminal_text(&format!(
                    "Could not read {path_label}: {err}"
                )));
                return out;
            }
        };
        Self::from_toml_str_with_path(&content, &path_label, cap)
    }

    /// Parses TOML text using `path_label` in warnings, ignoring invalid/unknown keys individually.
    #[must_use]
    pub fn from_toml_str_with_path(toml_str: &str, path_label: &str, cap: ColorCapability) -> Self {
        let mut settings = Self::defaults(cap);
        let table: toml::Table = match toml::from_str(toml_str) {
            Ok(t) => t,
            Err(err) => {
                settings.warnings.push(sanitize_terminal_text(&format!(
                    "{path_label}: invalid TOML ({err}); using defaults"
                )));
                return settings;
            }
        };

        let mut theme_id = ThemeId::PastelBloom;
        let mut overrides: Vec<(String, String)> = Vec::new();

        for (key, val) in &table {
            match key.as_str() {
                "default_mode" => match val.as_str().map(str::trim).map(str::to_ascii_lowercase) {
                    Some(ref s) if s == "compact" => settings.default_mode = Some(DisplayMode::Compact),
                    Some(ref s) if s == "full" || s == "fullscreen" => {
                        settings.default_mode = Some(DisplayMode::FullScreen);
                    }
                    Some(ref s)
                        if s == "inline"
                            || s == "compact_interactive"
                            || s == "compact-interactive" =>
                    {
                        settings.default_mode = Some(DisplayMode::CompactInteractive);
                    }
                    _ => settings.warnings.push(format!(
                        "{path_label}: invalid value for '{key}'; expected 'compact', 'full', or 'inline'"
                    )),
                },
                "layout" => match val.as_str().map(str::trim).map(str::to_ascii_lowercase) {
                    Some(ref s) if s == "auto" => settings.layout = Some(CompactLayout::Auto),
                    Some(ref s) if s == "dual" => settings.layout = Some(CompactLayout::Dual),
                    Some(ref s) if s == "merged" => settings.layout = Some(CompactLayout::Merged),
                    Some(ref s) if s == "single" => settings.layout = Some(CompactLayout::Single),
                    _ => settings.warnings.push(format!(
                        "{path_label}: invalid value for '{key}'; expected 'auto', 'dual', 'merged', or 'single'"
                    )),
                },
                "primary_calendar" => {
                    match val.as_str().map(str::trim).map(str::to_ascii_lowercase) {
                        Some(ref s) if s == "gregorian" => {
                            settings.primary_calendar = Some(CalendarMode::GregorianPrimary);
                        }
                        Some(ref s) if s == "jalali" => {
                            settings.primary_calendar = Some(CalendarMode::JalaliPrimary);
                        }
                        _ => settings.warnings.push(format!(
                            "{path_label}: invalid value for '{key}'; expected 'gregorian' or 'jalali'"
                        )),
                    }
                }
                "week_start" => match val.as_str().map(str::trim).map(str::to_ascii_lowercase) {
                    Some(ref s) if s == "saturday" => settings.week_start = Some(WeekStart::Saturday),
                    Some(ref s) if s == "sunday" => settings.week_start = Some(WeekStart::Sunday),
                    Some(ref s) if s == "monday" => settings.week_start = Some(WeekStart::Monday),
                    _ => settings.warnings.push(format!(
                        "{path_label}: invalid value for '{key}'; expected 'saturday', 'sunday', or 'monday'"
                    )),
                },
                "show_events" => match val.as_bool() {
                    Some(b) => settings.show_events = b,
                    None => settings.warnings.push(format!(
                        "{path_label}: invalid value for '{key}'; expected boolean"
                    )),
                },
                "persian_digits" => match val.as_bool() {
                    Some(b) => settings.persian_digits = b,
                    None => settings.warnings.push(format!(
                        "{path_label}: invalid value for '{key}'; expected boolean"
                    )),
                },
                "theme" => match val.as_str() {
                    Some(name) => match ThemeId::from_key(name) {
                        Some(id) => theme_id = id,
                        None => settings.warnings.push(format!(
                            "{path_label}: unknown theme '{name}' for 'theme'; falling back to 'pastel-bloom'"
                        )),
                    },
                    None => settings.warnings.push(format!(
                        "{path_label}: invalid value for 'theme'; expected string"
                    )),
                },
                "theme_overrides" => match val.as_table() {
                    Some(tbl) => {
                        for (role, color_val) in tbl {
                            if let Some(s) = color_val.as_str() {
                                overrides.push((role.clone(), s.to_owned()));
                            } else {
                                settings.warnings.push(format!(
                                    "{path_label}: invalid value for 'theme_overrides.{role}'; expected color string"
                                ));
                            }
                        }
                    }
                    None => settings.warnings.push(format!(
                        "{path_label}: invalid value for 'theme_overrides'; expected table"
                    )),
                },
                unknown => {
                    settings.warnings.push(format!(
                        "{path_label}: unknown setting '{unknown}' ignored"
                    ));
                }
            }
        }

        let mut theme = theme_by_id(theme_id);
        for (role, value) in overrides {
            match parse_color(&value) {
                Ok(color) => {
                    if !apply_role_override(&mut theme, &role, color) {
                        settings.warnings.push(format!(
                            "{path_label}: unknown theme_overrides key '{role}' ignored"
                        ));
                    }
                }
                Err(err) => settings.warnings.push(format!(
                    "{path_label}: invalid color for 'theme_overrides.{role}': {err}"
                )),
            }
        }
        settings.resolved_theme = ResolvedTheme::from_theme(&theme, cap);
        for w in &mut settings.warnings {
            *w = sanitize_terminal_text(w);
        }
        settings
    }
}

/// Deserialized user theme preferences from `settings.toml`.
#[derive(Debug, Clone, Default, Deserialize, PartialEq, Eq)]
pub struct ThemeSettings {
    /// Selected built-in theme name (defaults to `"pastel-bloom"`).
    #[serde(default)]
    pub theme: Option<String>,
    /// Optional per-role color overrides (`role_name -> "#RRGGBB" | "named" | "reset"`).
    #[serde(default)]
    pub theme_overrides: BTreeMap<String, String>,
}

/// Result of loading and resolving [`ThemeSettings`], including non-fatal warnings.
#[derive(Debug, Clone)]
pub struct ThemeLoadReport {
    /// Resolved theme ready for rendering.
    pub resolved: ResolvedTheme,
    /// Non-fatal warnings from missing/invalid theme names or color overrides.
    pub warnings: Vec<String>,
}

impl ThemeSettings {
    /// Resolves the default `settings.toml` path (`$XDG_CONFIG_HOME/yalda-calendar/settings.toml`
    /// or `$HOME/.config/yalda-calendar/settings.toml`).
    #[must_use]
    pub fn default_path() -> Option<PathBuf> {
        if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
            if !xdg.trim().is_empty() {
                return Some(
                    PathBuf::from(xdg)
                        .join("yalda-calendar")
                        .join("settings.toml"),
                );
            }
        }
        std::env::var_os("HOME").map(|home| {
            PathBuf::from(home)
                .join(".config")
                .join("yalda-calendar")
                .join("settings.toml")
        })
    }

    /// Loads `settings.toml` from the default config path and resolves it for `cap`.
    /// Missing files silently use the default `"pastel-bloom"` theme.
    #[must_use]
    pub fn load_default(cap: ColorCapability) -> ThemeLoadReport {
        match Self::default_path() {
            Some(path) => Self::load_from_path(&path, cap),
            None => ThemeLoadReport {
                resolved: ResolvedTheme::from_theme(&theme_by_id(ThemeId::PastelBloom), cap),
                warnings: Vec::new(),
            },
        }
    }

    /// Loads `settings.toml` from an explicit `path` and resolves it for `cap`.
    #[must_use]
    pub fn load_from_path(path: &Path, cap: ColorCapability) -> ThemeLoadReport {
        let content = match read_bounded_toml(path) {
            Ok(c) => c,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                return ThemeLoadReport {
                    resolved: ResolvedTheme::from_theme(&theme_by_id(ThemeId::PastelBloom), cap),
                    warnings: Vec::new(),
                };
            }
            Err(err) => {
                return ThemeLoadReport {
                    resolved: ResolvedTheme::from_theme(&theme_by_id(ThemeId::PastelBloom), cap),
                    warnings: vec![sanitize_terminal_text(&format!(
                        "Could not read {}: {err}",
                        path.display()
                    ))],
                };
            }
        };

        Self::from_toml_str(&content, cap)
    }

    /// Parses TOML text and resolves the resulting [`Theme`] for `cap`.
    #[must_use]
    pub fn from_toml_str(toml_str: &str, cap: ColorCapability) -> ThemeLoadReport {
        let mut warnings = Vec::new();
        let parsed: Self = match toml::from_str(toml_str) {
            Ok(s) => s,
            Err(err) => {
                warnings.push(sanitize_terminal_text(&format!(
                    "Invalid settings.toml: {err}"
                )));
                return ThemeLoadReport {
                    resolved: ResolvedTheme::from_theme(&theme_by_id(ThemeId::PastelBloom), cap),
                    warnings,
                };
            }
        };

        let theme_id = match parsed.theme.as_deref() {
            None => ThemeId::PastelBloom,
            Some(name) => match ThemeId::from_key(name) {
                Some(id) => id,
                None => {
                    warnings.push(format!(
                        "Unknown theme '{name}'; falling back to 'pastel-bloom'"
                    ));
                    ThemeId::PastelBloom
                }
            },
        };

        let mut theme = theme_by_id(theme_id);
        for (role, value) in &parsed.theme_overrides {
            match parse_color(value) {
                Ok(color) => {
                    if !apply_role_override(&mut theme, role, color) {
                        warnings.push(format!("Unknown theme override key '{role}' ignored"));
                    }
                }
                Err(err) => {
                    warnings.push(format!(
                        "Invalid color for override '{role}': {err}; keeping theme default"
                    ));
                }
            }
        }

        ThemeLoadReport {
            resolved: ResolvedTheme::from_theme(&theme, cap),
            warnings,
        }
    }
}

fn apply_role_override(theme: &mut Theme, role: &str, color: super::color::ThemeColor) -> bool {
    match role.trim().to_ascii_lowercase().as_str() {
        "bg_main" => theme.bg_main = color,
        "bg_panel" => theme.bg_panel = color,
        "border_grid" => theme.border_grid = color,
        "border_panel" => theme.border_panel = color,
        "border_header" => theme.border_header = color,
        "header_primary" => theme.header_primary = color,
        "header_secondary" => theme.header_secondary = color,
        "header_decoration" => theme.header_decoration = color,
        "weekday_header" => theme.weekday_header = color,
        "day_normal_fg" => theme.day_normal_fg = color,
        "day_weekend_fg" => theme.day_weekend_fg = color,
        "day_dimmed_fg" => theme.day_dimmed_fg = color,
        "day_today_fg" => theme.day_today_fg = color,
        "day_today_bg" => theme.day_today_bg = color,
        "day_selected_fg" => theme.day_selected_fg = color,
        "day_selected_bg" => theme.day_selected_bg = color,
        "day_today_selected_fg" => theme.day_today_selected_fg = color,
        "day_today_selected_bg" => theme.day_today_selected_bg = color,
        "gregorian_text" => theme.gregorian_text = color,
        "jalali_text" => theme.jalali_text = color,
        "event_iranian" => theme.event_iranian = color,
        "event_gregorian" => theme.event_gregorian = color,
        "event_season" => theme.event_season = color,
        "panel_heading" => theme.panel_heading = color,
        "panel_body" => theme.panel_body = color,
        "panel_muted" => theme.panel_muted = color,
        "footer_text" => theme.footer_text = color,
        "footer_key" => theme.footer_key = color,
        "warning" => theme.warning = color,
        _ => return false,
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::style::Color;

    #[test]
    fn missing_settings_file_defaults_to_pastel_bloom_without_warnings() {
        let path = Path::new("/tmp/yalda-calendar-nonexistent-settings-test.toml");
        let report = ThemeSettings::load_from_path(path, ColorCapability::Truecolor);
        assert_eq!(report.resolved.id, ThemeId::PastelBloom);
        assert!(report.warnings.is_empty());
    }

    #[test]
    fn valid_theme_selection_and_partial_overrides_work() {
        let toml = r##"
            theme = "pastel-daylight"

            [theme_overrides]
            day_today_bg = "#FF9EBB"
            gregorian_text = "cyan"
        "##;
        let report = ThemeSettings::from_toml_str(toml, ColorCapability::Truecolor);
        assert_eq!(report.resolved.id, ThemeId::PastelDaylight);
        assert!(report.warnings.is_empty());
        assert_eq!(
            report.resolved.day_today.bg,
            Some(Color::Rgb(255, 158, 187))
        );
        assert_eq!(
            report.resolved.gregorian_text.fg,
            Some(Color::Rgb(17, 168, 205))
        );
    }

    #[test]
    fn invalid_theme_and_bad_override_fall_back_gracefully() {
        let toml = r##"
            theme = "nonexistent-theme"

            [theme_overrides]
            day_today_bg = "not-a-hex"
            unknown_slot = "#FFFFFF"
        "##;
        let report = ThemeSettings::from_toml_str(toml, ColorCapability::Truecolor);
        assert_eq!(report.resolved.id, ThemeId::PastelBloom);
        assert_eq!(report.warnings.len(), 3);
    }

    #[test]
    fn app_settings_valid_fields_and_fault_tolerant_unknowns() {
        let toml = r##"
            default_mode = "compact"
            layout = "merged"
            primary_calendar = "jalali"
            week_start = "monday"
            show_events = true
            persian_digits = "not-a-bool"
            unknown_key = 42
        "##;
        let s = AppSettings::from_toml_str_with_path(
            toml,
            "/tmp/settings.toml",
            ColorCapability::Truecolor,
        );
        assert_eq!(s.default_mode, Some(DisplayMode::Compact));
        assert_eq!(s.layout, Some(CompactLayout::Merged));
        assert_eq!(s.primary_calendar, Some(CalendarMode::JalaliPrimary));
        assert_eq!(s.week_start, Some(WeekStart::Monday));
        assert!(s.show_events);
        assert!(!s.persian_digits);
        assert_eq!(s.warnings.len(), 2);
        assert!(s.warnings[0].contains("/tmp/settings.toml"));
        assert!(s.warnings[1].contains("/tmp/settings.toml"));
    }

    #[test]
    fn settings_warnings_strip_escape_sequences_and_bidi_overrides() {
        let toml = "theme = \"bad\x1b[31mRED\x1b[0m\u{202E}rtl\"\n\
                    \"bad\x1b]0;title\x07key\" = 1\n";
        let s = AppSettings::from_toml_str_with_path(
            toml,
            "/tmp/\x1b[31mevil\x1b[0m/settings.toml",
            ColorCapability::Truecolor,
        );
        assert!(!s.warnings.is_empty());
        for w in &s.warnings {
            assert!(!w.contains('\x1b'), "warning contained ESC: {w:?}");
            assert!(!w.contains('\x07'), "warning contained BEL: {w:?}");
            assert!(!w.contains('\u{202E}'), "warning contained RLO: {w:?}");
        }
    }

    #[test]
    fn oversized_settings_file_returns_friendly_warning() {
        let dir = std::env::temp_dir().join(format!("yc-big-settings-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("settings.toml");
        let big = "# ".repeat(600_000);
        std::fs::write(&path, big).unwrap();

        let s = AppSettings::load_from_path(&path, ColorCapability::Monochrome);
        assert!(s.warnings.iter().any(|w| w.contains("1 MiB")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn property_from_toml_str_never_panics_or_emits_control_chars() {
        let mut seed: u64 = 0x5EED_C0DE_1234_5678;
        let alphabet = b"abcdefghijklmnopqrstuvwxyz_= \"#\n\r\t\x1b[0m{}[]0123456789";
        for _ in 0..1000 {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let len = (seed as usize) % 96;
            let mut s = String::with_capacity(len);
            let mut x = seed;
            for _ in 0..len {
                x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
                let ch = alphabet[(x >> 32) as usize % alphabet.len()] as char;
                s.push(ch);
            }
            let report =
                AppSettings::from_toml_str_with_path(&s, "prop.toml", ColorCapability::Monochrome);
            for w in &report.warnings {
                assert!(!w.contains('\x1b'));
            }
        }
    }
}
