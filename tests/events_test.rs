//! Integration tests for event loading, rule evaluation across 1900-2100,
//! file editing/removal without recompiling, and strict content-policy compliance.

use std::fs;
use std::path::PathBuf;

use yalda_calendar::calendar::{DualDate, GregorianDate, MAX_GREGORIAN_YEAR, MIN_GREGORIAN_YEAR};
use yalda_calendar::events::{loader, EventLoadReport, EventStore};

fn load_shipped_store() -> EventStore {
    let mut report = EventLoadReport::default();
    loader::parse_toml_into_report("jalali.toml", loader::DEFAULT_JALALI_TOML, &mut report);
    loader::parse_toml_into_report(
        "gregorian.toml",
        loader::DEFAULT_GREGORIAN_TOML,
        &mut report,
    );
    assert!(
        report.warnings.is_empty(),
        "shipped TOML files should load cleanly: {:?}",
        report.warnings
    );
    EventStore::new(report.events)
}

#[test]
fn initial_events_resolve_accurately_for_2026_and_all_years() {
    let store = load_shipped_store();

    // Key 2026 / 1405 anchors from specification:
    let nowruz_2026 = GregorianDate::new(2026, 3, 21).unwrap();
    assert!(store
        .events_on(nowruz_2026)
        .iter()
        .any(|e| e.name_en == "Nowruz (Day 1)"));

    let thanksgiving_2026 = GregorianDate::new(2026, 11, 26).unwrap();
    assert!(store
        .events_on(thanksgiving_2026)
        .iter()
        .any(|e| e.name_en == "Thanksgiving"));

    let easter_2026 = GregorianDate::new(2026, 4, 5).unwrap();
    assert!(store
        .events_on(easter_2026)
        .iter()
        .any(|e| e.name_en == "Easter Sunday"));

    let chaharshanbe_suri_2026 = GregorianDate::new(2026, 3, 17).unwrap();
    assert!(store
        .events_on(chaharshanbe_suri_2026)
        .iter()
        .any(|e| e.name_en == "Chaharshanbe Suri"));

    let yalda_2026 = GregorianDate::new(2026, 12, 21).unwrap();
    assert!(store
        .events_on(yalda_2026)
        .iter()
        .any(|e| e.name_en == "Yalda Night"));

    // Verify every single shipped event resolves at least once in every year 1900..=2100.
    for year in MIN_GREGORIAN_YEAR..=MAX_GREGORIAN_YEAR {
        let map = store.events_in_gregorian_year(year);
        let total: usize = map.values().map(Vec::len).sum();
        assert_eq!(
            total,
            store.definitions().len(),
            "expected all {} events to resolve in year {year}, got {total}",
            store.definitions().len()
        );
    }
}

#[test]
fn removing_event_from_data_file_removes_it_without_recompiling() {
    let dir = unique_temp_dir("yalda_remove_event_test");
    loader::seed_default_events_dir(&dir).unwrap();

    // Remove Halloween from gregorian.toml on disk.
    let greg_path = dir.join("gregorian.toml");
    let content = fs::read_to_string(&greg_path).unwrap();
    let updated = content.replace("Halloween", "RemovedCustomPlaceholder");
    assert_ne!(content, updated);
    // Filter out the Halloween block entirely.
    let without_halloween: String = content
        .split("[[events]]")
        .filter(|block| !block.contains("Halloween"))
        .collect::<Vec<_>>()
        .join("[[events]]");
    fs::write(&greg_path, without_halloween).unwrap();

    let (store, warnings) = EventStore::load_from_dir(&dir);
    assert!(warnings.is_empty());
    let oct31 = GregorianDate::new(2026, 10, 31).unwrap();
    assert!(!store
        .events_on(oct31)
        .iter()
        .any(|e| e.name_en == "Halloween"));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn malformed_toml_reports_friendly_warning_without_crashing() {
    let dir = unique_temp_dir("yalda_malformed_toml_test");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("broken.toml"),
        "[[events]]\nname_en = \"Bad\"\ncategory = \"not_a_category\"\n",
    )
    .unwrap();
    fs::write(dir.join("good.toml"), loader::DEFAULT_JALALI_TOML).unwrap();

    let (store, warnings) = EventStore::load_from_dir(&dir);
    assert!(!warnings.is_empty());
    assert!(!store.definitions().is_empty());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn upcoming_events_60_days_mixes_both_calendars_in_order() {
    let store = load_shipped_store();
    let dec7 = GregorianDate::new(2026, 12, 7).unwrap();
    let from = DualDate {
        gregorian: dec7,
        jalali: dec7.to_jalali(),
        weekday: dec7.weekday(),
    };

    let upcoming = store.upcoming_events(from, 60);
    assert!(!upcoming.is_empty());

    // Chronological order check
    for pair in upcoming.windows(2) {
        assert!(pair[0].date.gregorian <= pair[1].date.gregorian);
    }

    // Contains both Jalali (Yalda Night, Sadeh) and Gregorian (Christmas Day, MLK Day) events.
    assert!(upcoming.iter().any(|o| o.event.name_en == "Yalda Night"));
    assert!(upcoming.iter().any(|o| o.event.name_en == "Christmas Day"));
    assert!(upcoming.iter().any(|o| o.event.name_en == "Sadeh"));
}

#[test]
fn content_policy_audit_rejects_islamic_religious_terms_in_data_and_docs() {
    let prohibited = [
        "ramadan",
        "eid al-fitr",
        "eid al-adha",
        "ashura",
        "tasua",
        "arbaeen",
        "muharram",
        "safar",
        "rajab",
        "shaban",
        "shawwal",
        "dhu al-hijjah",
        "mawlid",
        "ghadir",
        "mab'ath",
        "laylat al-qadr",
        "hijri lunar",
        "lunar hijri",
    ];

    let files_to_scan = [
        PathBuf::from("data/events/jalali.toml"),
        PathBuf::from("data/events/gregorian.toml"),
    ];

    for path in files_to_scan {
        let content = fs::read_to_string(&path).unwrap().to_lowercase();
        for term in prohibited {
            assert!(
                !content.contains(term),
                "prohibited term '{term}' found in {}",
                path.display()
            );
        }
    }
}

fn unique_temp_dir(prefix: &str) -> PathBuf {
    let pid = std::process::id();
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("{prefix}_{pid}_{nanos}"))
}

#[test]
fn loader_sanitizes_terminal_control_characters_in_events() {
    let toml = r#"
[[events]]
name_en = "Safe\u001b[31m Event\nName"
name_fa = "جشن\u001b[0m\tتست"
description = "Line1\r\nLine2\u0007!"
category = "iranian_festival"
[events.rule]
type = "fixed_jalali"
month = 1
day = 1
"#;
    let mut report = EventLoadReport::default();
    loader::parse_toml_into_report("esc.toml", toml, &mut report);
    assert_eq!(report.events.len(), 1);
    let ev = &report.events[0];
    assert!(!ev.name_en.contains('\x1b'));
    assert!(!ev.name_en.contains('\n'));
    assert_eq!(ev.name_en, "Safe[31m Event Name");
    assert!(!ev.name_fa.as_deref().unwrap().contains('\x1b'));
    assert!(!ev.description.contains('\x07'));
    assert!(!ev.description.contains('\r'));
}

#[test]
fn loader_warnings_strip_escape_sequences_and_bidi_overrides() {
    let mut report = EventLoadReport::default();
    loader::parse_toml_into_report(
        "bad\x1b[31mfile\x1b]0;title\x07\u{202E}.toml",
        "not = valid = toml [",
        &mut report,
    );
    assert_eq!(report.warnings.len(), 1);
    let w = &report.warnings[0];
    assert!(!w.contains('\x1b'));
    assert!(!w.contains('\x07'));
    assert!(!w.contains('\u{202E}'));
}

#[test]
fn oversized_event_file_and_dangling_symlink_are_handled_safely() {
    let dir = std::env::temp_dir().join(format!("yc-events-sec-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    // Oversized file (> 1 MiB)
    let big_path = dir.join("big.toml");
    let big = "# ".repeat(600_000);
    std::fs::write(&big_path, big).unwrap();
    let report = loader::load_events_from_dir(&dir);
    assert!(report.warnings.iter().any(|w| w.contains("1 MiB")));

    // Dangling symlink at jalali.toml must not be followed or overwritten
    #[cfg(unix)]
    {
        let target = dir.join("never_create.txt");
        let link = dir.join("jalali.toml");
        std::os::unix::fs::symlink(&target, &link).unwrap();
        loader::seed_default_events_dir(&dir).unwrap();
        assert!(!target.exists(), "dangling symlink target should not exist");
        assert!(std::fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink());
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn property_parse_toml_into_report_never_panics_or_emits_esc() {
    let mut seed: u64 = 0xCAFE_BABE_9876_5432;
    let alphabet = b"[[events]]\nname_en=\"a\"\ndescription=\"b\"\ncategory=\"x\"\x1b\r\t";
    for _ in 0..1000 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let len = (seed as usize) % 96;
        let mut s = String::with_capacity(len);
        let mut x = seed;
        for _ in 0..len {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
            s.push(alphabet[(x >> 32) as usize % alphabet.len()] as char);
        }
        let mut report = EventLoadReport::default();
        loader::parse_toml_into_report("fuzz\x1b.toml", &s, &mut report);
        for w in &report.warnings {
            assert!(!w.contains('\x1b'));
        }
    }
}
