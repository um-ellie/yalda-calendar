//! Color capability detection, `ThemeColor` representation, and RGB quantization.

use std::ffi::OsStr;

use ratatui::style::Color;

/// Detected terminal color support tier, ordered from richest to plainest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ColorCapability {
    /// 24-bit RGB truecolor (`Color::Rgb`).
    Truecolor,
    /// 256-color xterm palette (`Color::Indexed`).
    Color256,
    /// Standard 16 ANSI colors.
    Color16,
    /// No color escape sequences; styling relies on text modifiers only.
    Monochrome,
}

impl ColorCapability {
    /// Detects the active terminal's color capability from the process environment.
    #[must_use]
    pub fn detect_from_env() -> Self {
        let no_color = std::env::var_os("NO_COLOR");
        let term = std::env::var("TERM").ok();
        let colorterm = std::env::var("COLORTERM").ok();
        Self::detect_with(no_color.as_deref(), term.as_deref(), colorterm.as_deref())
    }

    /// Pure capability detection from explicit environment values (unit-test friendly).
    #[must_use]
    pub fn detect_with(
        no_color: Option<&OsStr>,
        term: Option<&str>,
        colorterm: Option<&str>,
    ) -> Self {
        if no_color.is_some_and(|v| !v.is_empty()) {
            return Self::Monochrome;
        }

        if let Some(t) = term {
            if t.eq_ignore_ascii_case("dumb") {
                return Self::Monochrome;
            }
        }

        if let Some(ct) = colorterm {
            let ct_lower = ct.to_ascii_lowercase();
            if ct_lower.contains("truecolor") || ct_lower.contains("24bit") {
                return Self::Truecolor;
            }
        }

        if let Some(t) = term {
            let t_lower = t.to_ascii_lowercase();
            if t_lower.contains("direct")
                || t_lower.contains("truecolor")
                || t_lower.contains("kitty")
                || t_lower.contains("alacritty")
                || t_lower.contains("wezterm")
                || t_lower.contains("ghostty")
                || t_lower.contains("foot")
            {
                return Self::Truecolor;
            }
            if t_lower.contains("256color") {
                return Self::Color256;
            }
        }

        Self::Color16
    }
}

/// Standard 16 ANSI color slots for curated fallback in 16-color terminals.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Ansi16Color {
    /// ANSI 0: Black.
    Black,
    /// ANSI 1: Red.
    Red,
    /// ANSI 2: Green.
    Green,
    /// ANSI 3: Yellow.
    Yellow,
    /// ANSI 4: Blue.
    Blue,
    /// ANSI 5: Magenta.
    Magenta,
    /// ANSI 6: Cyan.
    Cyan,
    /// ANSI 7: Gray (normal white).
    Gray,
    /// ANSI 8: DarkGray (bright black).
    DarkGray,
    /// ANSI 9: LightRed.
    LightRed,
    /// ANSI 10: LightGreen.
    LightGreen,
    /// ANSI 11: LightYellow.
    LightYellow,
    /// ANSI 12: LightBlue.
    LightBlue,
    /// ANSI 13: LightMagenta.
    LightMagenta,
    /// ANSI 14: LightCyan.
    LightCyan,
    /// ANSI 15: White (bright white).
    White,
}

impl Ansi16Color {
    /// Converts to the corresponding `ratatui::style::Color`.
    #[must_use]
    pub const fn to_ratatui(self) -> Color {
        match self {
            Self::Black => Color::Black,
            Self::Red => Color::Red,
            Self::Green => Color::Green,
            Self::Yellow => Color::Yellow,
            Self::Blue => Color::Blue,
            Self::Magenta => Color::Magenta,
            Self::Cyan => Color::Cyan,
            Self::Gray => Color::Gray,
            Self::DarkGray => Color::DarkGray,
            Self::LightRed => Color::LightRed,
            Self::LightGreen => Color::LightGreen,
            Self::LightYellow => Color::LightYellow,
            Self::LightBlue => Color::LightBlue,
            Self::LightMagenta => Color::LightMagenta,
            Self::LightCyan => Color::LightCyan,
            Self::White => Color::White,
        }
    }
}

/// Semantic color entry with 24-bit RGB, curated 16-color fallback, and optional terminal reset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemeColor {
    /// 24-bit RGB color for truecolor terminals and 256-color quantization.
    pub rgb: (u8, u8, u8),
    /// Curated 16-color ANSI fallback for 16-color terminals.
    pub ansi16: Ansi16Color,
    /// When `true`, resolves to `Color::Reset` (terminal default) in color modes.
    pub reset: bool,
}

impl ThemeColor {
    /// Creates a `ThemeColor` with explicit RGB and curated 16-color fallback.
    #[must_use]
    pub const fn rgb(r: u8, g: u8, b: u8, ansi16: Ansi16Color) -> Self {
        Self {
            rgb: (r, g, b),
            ansi16,
            reset: false,
        }
    }

    /// Creates a `ThemeColor` that resolves to `Color::Reset` (transparent/terminal default).
    #[must_use]
    pub const fn reset() -> Self {
        Self {
            rgb: (0, 0, 0),
            ansi16: Ansi16Color::Black,
            reset: true,
        }
    }

    /// Creates a `ThemeColor` from an RGB triple, automatically choosing the nearest ANSI-16 slot.
    #[must_use]
    pub fn from_rgb(r: u8, g: u8, b: u8) -> Self {
        Self {
            rgb: (r, g, b),
            ansi16: nearest_ansi16(r, g, b),
            reset: false,
        }
    }

    /// Resolves this color for the given terminal [`ColorCapability`].
    /// Returns `None` in [`ColorCapability::Monochrome`].
    #[must_use]
    pub fn to_ratatui_color(self, cap: ColorCapability) -> Option<Color> {
        if cap == ColorCapability::Monochrome {
            return None;
        }
        if self.reset {
            return Some(Color::Reset);
        }
        Some(match cap {
            ColorCapability::Truecolor => Color::Rgb(self.rgb.0, self.rgb.1, self.rgb.2),
            ColorCapability::Color256 => {
                Color::Indexed(rgb_to_xterm256(self.rgb.0, self.rgb.1, self.rgb.2))
            }
            ColorCapability::Color16 => self.ansi16.to_ratatui(),
            ColorCapability::Monochrome => unreachable!(),
        })
    }
}

/// Quantizes an `(r, g, b)` color to the nearest xterm-256 palette index (16..=255).
#[must_use]
pub fn rgb_to_xterm256(r: u8, g: u8, b: u8) -> u8 {
    const CUBE_LEVELS: [u8; 6] = [0, 95, 135, 175, 215, 255];

    let mut best_idx = 16u8;
    let mut best_dist = u32::MAX;

    for (ri, &rv) in CUBE_LEVELS.iter().enumerate() {
        for (gi, &gv) in CUBE_LEVELS.iter().enumerate() {
            for (bi, &bv) in CUBE_LEVELS.iter().enumerate() {
                let dist = color_dist_sq((r, g, b), (rv, gv, bv));
                if dist < best_dist {
                    best_dist = dist;
                    best_idx = 16 + (ri as u8) * 36 + (gi as u8) * 6 + (bi as u8);
                }
            }
        }
    }

    for step in 0..24u8 {
        let gray = 8 + step * 10;
        let dist = color_dist_sq((r, g, b), (gray, gray, gray));
        if dist < best_dist {
            best_dist = dist;
            best_idx = 232 + step;
        }
    }

    best_idx
}

/// Maps an `(r, g, b)` color to the nearest standard 16-color ANSI slot.
#[must_use]
pub fn nearest_ansi16(r: u8, g: u8, b: u8) -> Ansi16Color {
    const ANSI_REF: [(Ansi16Color, (u8, u8, u8)); 16] = [
        (Ansi16Color::Black, (0, 0, 0)),
        (Ansi16Color::Red, (170, 0, 0)),
        (Ansi16Color::Green, (0, 170, 0)),
        (Ansi16Color::Yellow, (170, 85, 0)),
        (Ansi16Color::Blue, (0, 0, 170)),
        (Ansi16Color::Magenta, (170, 0, 170)),
        (Ansi16Color::Cyan, (0, 170, 170)),
        (Ansi16Color::Gray, (170, 170, 170)),
        (Ansi16Color::DarkGray, (85, 85, 85)),
        (Ansi16Color::LightRed, (255, 85, 85)),
        (Ansi16Color::LightGreen, (85, 255, 85)),
        (Ansi16Color::LightYellow, (255, 255, 85)),
        (Ansi16Color::LightBlue, (85, 85, 255)),
        (Ansi16Color::LightMagenta, (255, 85, 255)),
        (Ansi16Color::LightCyan, (85, 255, 255)),
        (Ansi16Color::White, (255, 255, 255)),
    ];

    let mut best = Ansi16Color::White;
    let mut best_dist = u32::MAX;
    for &(slot, ref_rgb) in &ANSI_REF {
        let dist = color_dist_sq((r, g, b), ref_rgb);
        if dist < best_dist {
            best_dist = dist;
            best = slot;
        }
    }
    best
}

/// Parses a user color string (`#RRGGBB`, `"reset"`, or named color) into a [`ThemeColor`].
///
/// # Errors
///
/// Returns a descriptive error message if `input` is not a valid hex or named color.
pub fn parse_color(input: &str) -> Result<ThemeColor, String> {
    let trimmed = input.trim();
    if let Some(hex) = trimmed.strip_prefix('#') {
        if hex.len() != 6 || !hex.is_ascii() {
            return Err(format!("expected #RRGGBB hex color, got '{trimmed}'"));
        }
        let r = u8::from_str_radix(&hex[0..2], 16)
            .map_err(|_| format!("invalid red hex component in '{trimmed}'"))?;
        let g = u8::from_str_radix(&hex[2..4], 16)
            .map_err(|_| format!("invalid green hex component in '{trimmed}'"))?;
        let b = u8::from_str_radix(&hex[4..6], 16)
            .map_err(|_| format!("invalid blue hex component in '{trimmed}'"))?;
        return Ok(ThemeColor::from_rgb(r, g, b));
    }

    match trimmed.to_ascii_lowercase().as_str() {
        "reset" | "default" => Ok(ThemeColor::reset()),
        "black" => Ok(ThemeColor::rgb(0, 0, 0, Ansi16Color::Black)),
        "red" => Ok(ThemeColor::rgb(205, 49, 49, Ansi16Color::Red)),
        "green" => Ok(ThemeColor::rgb(13, 188, 121, Ansi16Color::Green)),
        "yellow" => Ok(ThemeColor::rgb(229, 229, 16, Ansi16Color::Yellow)),
        "blue" => Ok(ThemeColor::rgb(36, 114, 200, Ansi16Color::Blue)),
        "magenta" => Ok(ThemeColor::rgb(188, 63, 188, Ansi16Color::Magenta)),
        "cyan" => Ok(ThemeColor::rgb(17, 168, 205, Ansi16Color::Cyan)),
        "gray" | "grey" => Ok(ThemeColor::rgb(170, 170, 170, Ansi16Color::Gray)),
        "darkgray" | "dark_gray" | "darkgrey" | "dark_grey" => {
            Ok(ThemeColor::rgb(85, 85, 85, Ansi16Color::DarkGray))
        }
        "lightred" | "light_red" => Ok(ThemeColor::rgb(241, 76, 76, Ansi16Color::LightRed)),
        "lightgreen" | "light_green" => Ok(ThemeColor::rgb(35, 209, 139, Ansi16Color::LightGreen)),
        "lightyellow" | "light_yellow" => {
            Ok(ThemeColor::rgb(245, 245, 67, Ansi16Color::LightYellow))
        }
        "lightblue" | "light_blue" => Ok(ThemeColor::rgb(59, 142, 234, Ansi16Color::LightBlue)),
        "lightmagenta" | "light_magenta" => {
            Ok(ThemeColor::rgb(214, 112, 214, Ansi16Color::LightMagenta))
        }
        "lightcyan" | "light_cyan" => Ok(ThemeColor::rgb(41, 184, 219, Ansi16Color::LightCyan)),
        "white" => Ok(ThemeColor::rgb(255, 255, 255, Ansi16Color::White)),
        "pink" => Ok(ThemeColor::rgb(255, 158, 187, Ansi16Color::LightMagenta)),
        "peach" => Ok(ThemeColor::rgb(255, 181, 167, Ansi16Color::LightRed)),
        "mint" => Ok(ThemeColor::rgb(152, 245, 200, Ansi16Color::LightGreen)),
        "sky" => Ok(ThemeColor::rgb(142, 216, 255, Ansi16Color::LightCyan)),
        "lavender" => Ok(ThemeColor::rgb(200, 182, 255, Ansi16Color::LightBlue)),
        "butter" => Ok(ThemeColor::rgb(255, 229, 143, Ansi16Color::LightYellow)),
        _ => Err(format!("unknown color '{trimmed}'")),
    }
}

const fn color_dist_sq(a: (u8, u8, u8), b: (u8, u8, u8)) -> u32 {
    let dr = a.0 as i32 - b.0 as i32;
    let dg = a.1 as i32 - b.1 as i32;
    let db = a.2 as i32 - b.2 as i32;
    (dr * dr + dg * dg + db * db) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capability_respects_no_color_and_dumb_term() {
        assert_eq!(
            ColorCapability::detect_with(
                Some(OsStr::new("1")),
                Some("xterm-256color"),
                Some("truecolor")
            ),
            ColorCapability::Monochrome
        );
        assert_eq!(
            ColorCapability::detect_with(
                Some(OsStr::new("")),
                Some("xterm-256color"),
                Some("truecolor")
            ),
            ColorCapability::Truecolor
        );
        assert_eq!(
            ColorCapability::detect_with(None, Some("dumb"), Some("truecolor")),
            ColorCapability::Monochrome
        );
    }

    #[test]
    fn capability_detects_truecolor_256_and_16() {
        assert_eq!(
            ColorCapability::detect_with(None, Some("xterm-256color"), Some("truecolor")),
            ColorCapability::Truecolor
        );
        assert_eq!(
            ColorCapability::detect_with(None, Some("xterm-kitty"), None),
            ColorCapability::Truecolor
        );
        assert_eq!(
            ColorCapability::detect_with(None, Some("xterm-256color"), None),
            ColorCapability::Color256
        );
        assert_eq!(
            ColorCapability::detect_with(None, Some("xterm"), None),
            ColorCapability::Color16
        );
        assert_eq!(
            ColorCapability::detect_with(None, None, None),
            ColorCapability::Color16
        );
    }

    #[test]
    fn parse_color_handles_hex_names_and_errors() {
        let c = parse_color("#FF9EBB").expect("valid hex");
        assert_eq!(c.rgb, (255, 158, 187));
        assert!(!c.reset);

        let r = parse_color("reset").expect("reset");
        assert!(r.reset);
        assert_eq!(
            r.to_ratatui_color(ColorCapability::Truecolor),
            Some(Color::Reset)
        );
        assert_eq!(r.to_ratatui_color(ColorCapability::Monochrome), None);

        assert!(parse_color("#12345").is_err());
        assert!(parse_color("#aیکb").is_err());
        assert!(parse_color("not-a-color").is_err());
    }

    #[test]
    fn quantization_maps_rgb_to_256_and_16() {
        let pink = ThemeColor::rgb(255, 158, 187, Ansi16Color::LightMagenta);
        assert_eq!(
            pink.to_ratatui_color(ColorCapability::Truecolor),
            Some(Color::Rgb(255, 158, 187))
        );
        assert!(matches!(
            pink.to_ratatui_color(ColorCapability::Color256),
            Some(Color::Indexed(16..=255))
        ));
        assert_eq!(
            pink.to_ratatui_color(ColorCapability::Color16),
            Some(Color::LightMagenta)
        );
        assert_eq!(pink.to_ratatui_color(ColorCapability::Monochrome), None);
    }
}
