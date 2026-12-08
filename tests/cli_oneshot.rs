//! End-to-end non-interactive CLI tests invoking the `yalda-calendar` binary without a TTY.

use std::process::Command;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_yalda-calendar"))
}

fn ycal_bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_ycal"))
}

#[test]
fn help_and_version_succeed_without_tty() {
    for mut cmd in [bin(), ycal_bin()] {
        let short = cmd.arg("-h").output().unwrap();
        assert!(short.status.success());
        let short_out = String::from_utf8_lossy(&short.stdout);
        let line_count = short_out.lines().count();
        assert!(
            line_count <= 22,
            "short help has {line_count} lines:\n{short_out}"
        );
        assert!(short_out.contains("Usage:"));
        assert!(short_out.contains("today, t"));
        assert!(short_out.contains("See 'man ycal' for more."));
    }

    let help = bin().arg("--help").output().unwrap();
    assert!(help.status.success());
    let help_out = String::from_utf8_lossy(&help.stdout);
    assert!(help_out.contains("Yalda Calendar"));
    for group in ["Mode:", "Layout:", "Calendar:", "Range:", "Other:"] {
        assert!(help_out.contains(group), "missing group {group}");
    }
    assert!(help_out.contains("Dual layout:"));
    assert!(help_out.contains("Merged layout:"));
    assert!(help_out.contains("Single layout:"));

    for (sub, expected) in [
        ("events", "--from"),
        ("e", "--days"),
        ("month", "[TARGET]"),
        ("m", "--jalali"),
        ("convert", "<DATE>"),
        ("today", "--json"),
        ("t", "--json"),
        ("full", "Aliases: f"),
        ("f", "Aliases: f"),
    ] {
        let out = ycal_bin().args([sub, "--help"]).output().unwrap();
        assert!(out.status.success(), "{sub} --help failed");
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(
            text.contains(expected),
            "{sub} --help missing '{expected}':\n{text}"
        );
    }

    let ver = bin().arg("--version").output().unwrap();
    assert!(ver.status.success());
    let ver_out = String::from_utf8_lossy(&ver.stdout);
    assert!(ver_out.starts_with("yalda-calendar "));
}

#[test]
fn today_piped_has_no_ansi_escapes_and_supports_json() {
    let out = bin().arg("today").output().unwrap();
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(!text.contains('\x1b'));
    assert!(text.contains('|'));

    let json_out = bin().args(["today", "--json"]).output().unwrap();
    assert!(json_out.status.success());
    let json_text = String::from_utf8_lossy(&json_out.stdout);
    assert!(!json_text.contains('\x1b'));
    assert!(json_text.contains("\"gregorian\""));
    assert!(json_text.contains("\"jalali\""));
}

#[test]
fn convert_matches_core_and_rejects_ambiguous_or_invalid_inputs() {
    let j2g = bin()
        .args(["convert", "--jalali", "1405-09-16"])
        .output()
        .unwrap();
    assert!(j2g.status.success());
    let text = String::from_utf8_lossy(&j2g.stdout);
    assert!(text.contains("2026-12-07"));
    assert!(text.contains("1405-09-16"));
    assert!(!text.contains('\x1b'));

    let g2j = bin()
        .args(["convert", "g:2025-03-20", "--json"])
        .output()
        .unwrap();
    assert!(g2j.status.success());
    let json = String::from_utf8_lossy(&g2j.stdout);
    assert!(json.contains("\"formatted\":\"1403-12-30\""));

    // Ambiguous (no calendar specified)
    let ambig = bin().args(["convert", "2026-12-07"]).output().unwrap();
    assert!(!ambig.status.success());
    assert!(!String::from_utf8_lossy(&ambig.stderr).trim().is_empty());

    // Invalid non-leap Jalali date
    let bad = bin()
        .args(["convert", "-j", "1405-12-30"])
        .output()
        .unwrap();
    assert!(!bad.status.success());
}

#[test]
fn events_lists_mixed_calendar_range_and_validates_args() {
    let out = bin()
        .args(["events", "--from", "2026-12-07", "--days", "30"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(!text.contains('\x1b'));
    assert!(text.contains("Yalda Night"));
    assert!(text.contains("Christmas Day"));

    let json_out = bin()
        .args(["events", "--from", "2026-12-07", "--days", "30", "--json"])
        .output()
        .unwrap();
    assert!(json_out.status.success());
    let json = String::from_utf8_lossy(&json_out.stdout);
    assert!(json.contains("\"events\":["));
    assert!(json.contains("Yalda Night"));

    let bad_days = bin().args(["events", "--days", "-1"]).output().unwrap();
    assert!(!bad_days.status.success());
}

#[test]
fn month_prints_static_grid_and_json_without_tty() {
    let g_out = bin().args(["month", "2026-12"]).output().unwrap();
    assert!(g_out.status.success());
    let g_text = String::from_utf8_lossy(&g_out.stdout);
    assert!(!g_text.contains('\x1b'));
    assert!(g_text.contains("December 2026"));
    assert!(g_text.contains("╭"));
    assert!(g_text.contains("╯"));

    let j_out = bin()
        .args(["month", "--jalali", "1405-09", "--json"])
        .output()
        .unwrap();
    assert!(j_out.status.success());
    let j_json = String::from_utf8_lossy(&j_out.stdout);
    assert!(j_json.contains("\"mode\":\"jalali\""));
    assert!(j_json.contains("Azar 1405"));
}
