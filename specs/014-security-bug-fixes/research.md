# Research: Security Hardening & Bug Fixes

**Feature**: `014-security-bug-fixes`  
**Date**: 2026-12-09

## Decisions & Rationales

### 1. Installer Version Tag & Path Validation (`install.sh`)
- **Decision**: Validate `--version` and resolved `YC_TAG` against `^v[0-9]+\.[0-9]+\.[0-9]+$` (after normalizing optional leading `v`). Reject any `YC_BIN_DIR` containing control characters, newlines, `"`, `$`, `` ` ``, or `\` before writing shell startup blocks.
- **Rationale**: Prevents URL/path traversal via `--version` and prevents arbitrary command execution when `export PATH="$PATH:..."` is evaluated by `bash`, `zsh`, `sh`, or `fish`.
- **Alternatives considered**: Escaping `$` and `"` inside shell blocks—rejected as fragile across POSIX `sh` and `fish` compared to rejecting unsafe `XDG_BIN_HOME`/`HOME` characters outright with a clear error message.

### 2. Installer Transport & Temp File Safety (`install.sh`)
- **Decision**: Keep `YC_BASE_URL` restricted to `http://` or `https://` (never `file://` or arbitrary schemes) by checking `case "$1" in https://*|http://*)` when `YC_BASE_URL` is set, and keep `https://` strict otherwise. Replace `YC_TMP_DST="${YC_DST}.tmp.$$"` with `mktemp` in `YC_BIN_DIR`, and add PID/counter suffix to shell backup timestamps (`%Y%m%d%H%M%S.$$`) if the target backup already exists.
- **Rationale**: Prevents local file URI reads, symlink race attacks in shared `XDG_BIN_HOME` directories, and same-second backup overwrites.
- **Alternatives considered**: Using `/tmp` for staging—rejected because `mv` across filesystems is not atomic.

### 3. UTF-8 Safe Hex Color Parsing (`src/theme/color.rs`)
- **Decision**: Require `hex.len() == 6 && hex.is_ascii()` before slicing `&hex[0..2]`, `&hex[2..4]`, and `&hex[4..6]`.
- **Rationale**: `str::len()` returns byte length; multi-byte UTF-8 characters summing to 6 bytes currently cause a byte-boundary slice panic. Checking `is_ascii()` guarantees 1 byte = 1 char.
- **Alternatives considered**: Iterating `.chars().collect::<Vec<char>>()`—unnecessary allocation when hex digits must be ASCII anyway.

### 4. Terminal Control Character Sanitization (`src/events/loader.rs`)
- **Decision**: Strip ASCII control characters (`ch.is_control()`), replacing newlines/tabs with single spaces and dropping `\x1b` and other control bytes in `name_en`, `name_fa`, and `description` during event validation/normalization.
- **Rationale**: Prevents ANSI/OSC escape injection from untrusted or community-shared `.toml` event files in both CLI and TUI output while preserving all printable Unicode and Persian text.
- **Alternatives considered**: Escaping at every print site—error-prone and easy to miss in new views; sanitizing at load time protects all consumers uniformly.

### 5. Multi-Year Event Queries & Year-Straddling Grid Markers (`src/events/mod.rs`, `src/tui/render.rs`)
- **Decision**:
  - In `EventStore::upcoming_events`, compute `max_year` from the actual end date (`end_jdn.min(MAX_JDN)`) rather than `from.gregorian.year() + 1`.
  - In `tui::render::render_app`, compute `(min_g_year, max_g_year)` across all `Some(dual)` cells in `ctx.grid` and call `events_in_gregorian_year_range(min_g_year, max_g_year)`.
- **Rationale**: Fixes silent omission of events beyond +1 year in `upcoming_events` and missing `•` markers in year-straddling months (e.g., Jalali Dey).
- **Alternatives considered**: Always querying `1900..=2100`—too slow for per-frame TUI rendering.

### 6. Boundary Jalali Months & Years (`src/cli/compact.rs`, `src/tui/inline.rs`, `src/cli/mod.rs`, `src/calendar/grid.rs`)
- **Decision**:
  - In `render_year_compact`, use `YearGrid::build_jalali` / `YearGrid::build_gregorian` (or skip `OutOfRange` months gracefully) so boundary Jalali years `1278` and `1479` render their valid months without failing.
  - In `append_month_events`, `matching_secondary_month`, and `InlineState::toggle_primary`, fall back to the first valid day of a boundary Jalali month (e.g., `1278-10-11`) instead of hardcoding day `1`.
  - In `clamp_gregorian_month` and `clamp_jalali_month`, use `i64` arithmetic before clamping to avoid `i32` overflow on extreme inputs.
  - In `CliCommand::Month`, load `AppSettings` so `week_start` and `persian_digits` are respected, and restrict `events_in_gregorian_year_range` to the 1–2 years present in `grid`.
  - In `InlineState` / `run_inline`, honor initial `opts.target_tokens` (for non-year targets), warn or clamp when `whole_year` exceeds terminal height, and install the panic hook for raw-mode safety.
- **Rationale**: Eliminates boundary errors, respects Constitution IX (settings precedence) and II (date correctness), and keeps startup/rendering fast.
- **Alternatives considered**: Restricting CLI to `1279..=1478`—rejected because `1278-10-11..=1479-10-10` is explicitly supported by `MonthGrid`.
