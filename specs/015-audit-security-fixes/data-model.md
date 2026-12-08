# Data Model: Audit Security & Correctness Fixes

## 1. Sanitized Terminal Text (`APP-01`, `APP-09`)
- **Entity**: `sanitize_terminal_text(input: &str) -> String`
- **Rules**:
  - Strips C0 control characters (`\x00..\x1f`, `\x7f`), C1 control characters (`\u{0080}..\u{009f}`), and ANSI/OSC escape sequences (`\x1b...`).
  - Strips Unicode bidirectional override/isolate characters (`U+202A..=U+202E`, `U+2066..=U+2069`).
  - Preserves valid printable UTF-8 (Latin, Persian, punctuation, spaces).
- **Applied to**:
  - `CalendarEvent` fields (existing)
  - All `AppSettings` warnings (including `path_label`, unknown keys, invalid `theme`/`role`/`digits`/`calendar` values, TOML parse errors)
  - All `EventLoadReport` warnings (including directory/file paths, filenames, TOML parse errors)
  - `render_warning_banner` input in `src/tui/render.rs`

## 2. Bounded File Reader & Safe Seeding (`APP-05`)
- **Limit**: `MAX_TOML_FILE_BYTES: u64 = 1_048_576` (1 MiB) for `settings.toml` and each event `.toml` file.
- **Validation**:
  - Read at most `MAX_TOML_FILE_BYTES + 1` bytes using `File::open` + `Read::take`; if length exceeds 1 MiB, skip parsing and record a sanitized warning.
  - Before seeding default event files (`jalali.toml`, `gregorian.toml`), inspect `fs::symlink_metadata`; if a symlink (even dangling) exists, do not overwrite it, and use `OpenOptions::new().write(true).create_new(true)` when creating new default files.

## 3. Jalali Boundary Month (`APP-04`)
- **Rule**: Gregorian `1900-01-01` corresponds to Jalali `1278-10-11`.
- **Valid `DateTarget::Month` range**:
  - Jalali: `1278-10..=1278-12`, `1279-01..=1479-12`.
  - Gregorian: `1900-01..=2100-12`.
- **Inline Navigation State**: Passes structured `(year, month)` directly to rendering without re-parsing string tokens.

## 4. Installer Manifest Path Validation (`INS-01`, `INS-03`, `INS-04`)
- **Allowed `CREATED_FILE` prefixes**:
  - `${YC_BIN_DIR}/`
  - `${YC_MAN_DIR}/`
  - `${YC_CONFIG_HOME}/fish/conf.d/`
- **Rejected characters/patterns**:
  - Newlines (`\n`, `\r`), `..` path traversal segments, glob metacharacters (`*`, `?`, `[`, `]`).
- **Allowed `yc_validate_safe_path_for_shell`**:
  - Rejects `"`, `'`, `$`, `` ` ``, `\`, `*`, `?`, `[`, `]`, `:`, and newlines.
