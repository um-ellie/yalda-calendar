# Contract: `yalda-calendar` CLI Interface

**Feature**: `006-cli-oneshot-mode`

## Invocation & Subcommands

```text
yalda-calendar                         Launch interactive TUI
yalda-calendar today [--json]          Print today's Gregorian & Jalali date
yalda-calendar convert (--gregorian|-g | --jalali|-j) <YYYY-MM-DD> [--json]
yalda-calendar convert (g:|j:)<YYYY-MM-DD> [--json]
yalda-calendar events [--from <DATE>] [--days <N>] [--json]
yalda-calendar month [(--gregorian|-g | --jalali|-j)] [<YYYY-MM>] [--json]
yalda-calendar --help | -h             Show help
yalda-calendar --version | -V          Show version
```

## Exit Codes
- `0`: Command succeeded (including `events` with zero matches, `--help`, `--version`).
- `1` / non-zero: Invalid arguments, ambiguous `convert` calendar, invalid/out-of-range date, or negative/invalid `--days`.

## JSON Schemas (`--json`)
- `today` / `convert`:
  `{"gregorian":{"year":2026,"month":12,"day":7,"month_name":"December","formatted":"2026-12-07"},"jalali":{"year":1405,"month":9,"day":16,"month_name_en":"Azar","month_name_fa":"آذر","formatted":"1405-09-16"},"weekday":{"en":"Monday","fa":"دوشنبه"}}`
- `events`:
  `{"from":"2026-12-07","days":30,"events":[{"gregorian":"2026-12-21","jalali":"1405-09-30","category":"iranian_festival","name_en":"Yalda Night","name_fa":"شب یلدا","description":"..."}]}`
- `month`:
  `{"mode":"gregorian","primary_title":"December 2026","secondary_overlap":"Azar - Dey 1405 (آذر - دی)","weekdays":["Sun","Mon","Tue","Wed","Thu","Fri","Sat"],"weeks":[...]}`
