//! User theme configuration loading from `settings.toml` and per-role color overrides.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::color::parse_color;
use super::palette::theme_by_id;
use super::{ColorCapability, ResolvedTheme, Theme, ThemeId};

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
        let content = match fs::read_to_string(path) {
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
                    warnings: vec![format!("Could not read {}: {err}", path.display())],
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
                warnings.push(format!("Invalid settings.toml: {err}"));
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
}
