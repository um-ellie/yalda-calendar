# Contract: Security Hardening & Bug Remediation

**Feature**: `014-security-bug-fixes`

## 1. Installer CLI & Environment Contract (`install.sh`)
- `--version <tag>`: Accepts only `MAJOR.MINOR.PATCH` or `vMAJOR.MINOR.PATCH` (`^[v]?[0-9]+\.[0-9]+\.[0-9]+$`). Any other value exits non-zero before network I/O.
- `YC_BASE_URL` (test override): Must start with `https://` or `http://`; `file://` and other schemes are rejected. Without `YC_BASE_URL`, only `https://` with TLS >= 1.2 is permitted.
- `YC_BIN_DIR` (`XDG_BIN_HOME`): Rejected if it contains `"`, `$`, `` ` ``, `\`, or newline characters when modifying shell startup files.
- Temporary staging files: Created via `mktemp` in `YC_BIN_DIR`; shell backups never overwrite an existing backup created in the same second.

## 2. Library & CLI Behavioral Contract
- `parse_color("#aیکb")` (or any non-ASCII 6-byte string): Returns `Err(...)`, never panics.
- `EventStore::upcoming_events(from, days)`: Evaluates all Gregorian years from `from.gregorian.year()` through `min(end_date.year(), MAX_GREGORIAN_YEAR)`.
- `EventStore::load_from_dir` / `parse_toml_into_report`: Sanitizes control characters (`\x1b`, etc.) from `name_en`, `name_fa`, and `description`.
- `clamp_gregorian_month(year, month)` and `clamp_jalali_month(year, month)`: Never overflow `i32` for any `year`/`month` inputs.
- `ycal month`: Respects `AppSettings` (`week_start`, `persian_digits`, `resolved_theme`) and queries only the Gregorian year(s) present in the displayed grid.
- `ycal -y 1479` and `ycal -j -d 1278-10` and `ycal -j -e 10 1278`: Succeed cleanly for valid boundary months/years without failing on out-of-range days/months.
- `tui::render::render_app`: Renders event markers (`•`) for all Gregorian years visible in `ctx.grid` (including year-straddling Jalali months like Dey).
