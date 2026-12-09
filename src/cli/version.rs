//! Styled `--version` banner with embedded tribute portrait for TTY terminals.

use std::fmt::Write as _;

const PORTRAIT_ANSI: &str = include_str!("../../assets/yalda_portrait_50.ansi");

const RESET: &str = "\x1b[0m";
const BOLD: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";
const ITALIC: &str = "\x1b[3m";
const CYAN: &str = "\x1b[38;2;120;210;235m";
const GOLD: &str = "\x1b[38;2;235;195;120m";
const ROSE: &str = "\x1b[38;2;230;130;145m";
const MUTED: &str = "\x1b[38;2;130;135;145m";
const TEXT: &str = "\x1b[38;2;230;232;236m";

/// Renders the colorized `--version` banner with Yalda Aghafazli's portrait
/// alongside the dynamic package version from `Cargo.toml`.
#[must_use]
pub fn render_version_banner() -> String {
    let name = env!("CARGO_PKG_NAME");
    let version = env!("CARGO_PKG_VERSION");
    let platform = format!("{}/{}", std::env::consts::OS, std::env::consts::ARCH);

    let portrait_lines: Vec<&str> = PORTRAIT_ANSI.lines().collect();

    let info_lines: Vec<String> = vec![
        format!("{BOLD}{CYAN}{name}{RESET} {GOLD}v{version}{RESET}"),
        format!("{MUTED}──────────────────────────────────────{RESET}"),
        format!("{DIM}{TEXT}Dual Gregorian & Jalali calendar{RESET}"),
        String::new(),
        format!("{BOLD}{TEXT}Version{RESET}   {MUTED}:{RESET} {TEXT}{version}{RESET}"),
        format!("{BOLD}{TEXT}Platform{RESET}  {MUTED}:{RESET} {TEXT}{platform}{RESET}"),
        String::new(),
        format!("{ROSE}♥{RESET} {ITALIC}{GOLD}In loving memory of Yalda Aghafazli{RESET}"),
        format!("{DIM}{MUTED}  An Iranian freedom advocate{RESET}"),
        format!("{DIM}{MUTED}  Forever remembered.{RESET}"),
    ];

    let top_offset = portrait_lines.len().saturating_sub(info_lines.len()) / 2;

    let mut out = String::with_capacity(PORTRAIT_ANSI.len() + 1024);
    out.push('\n');
    for (idx, p_line) in portrait_lines.iter().enumerate() {
        let info = if idx >= top_offset && idx - top_offset < info_lines.len() {
            Some(&info_lines[idx - top_offset])
        } else {
            None
        };

        match info {
            Some(line) if !line.is_empty() => {
                let _ = writeln!(out, "  {p_line}   {line}");
            }
            _ => {
                let _ = writeln!(out, "  {p_line}");
            }
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn banner_includes_dynamic_version_and_tribute() {
        let banner = render_version_banner();
        assert!(banner.contains(env!("CARGO_PKG_VERSION")));
        assert!(banner.contains("Yalda Aghafazli"));
        assert!(banner.contains("Iranian freedom advocate"));
    }
}
