# Data Model: Security Hardening & Bug Fixes

**Feature**: `014-security-bug-fixes`  
**Date**: 2026-12-09

## Entities & Validation Rules

### 1. `CalendarEvent` (`src/events/model.rs`, `src/events/loader.rs`)
- **Fields**: `name_en: String`, `name_fa: Option<String>`, `description: String`, `category: EventCategory`, `rule: DateRule`.
- **New Validation / Normalization Rules**:
  - Strip all terminal control characters (`c.is_control()`) from `name_en`, `name_fa`, and `description` upon loading (`\n`, `\r`, `\t` collapsed to `' '`; `\x1b` and C0/C1 control characters removed).
  - Reject if `name_en` or `description` is empty after sanitization and trimming.

### 2. `ThemeColor` Hex Input (`src/theme/color.rs`)
- **Input**: `#RRGGBB` string from `settings.toml`.
- **Validation Rule**:
  - Must satisfy `hex.len() == 6 && hex.is_ascii()` before slicing `&hex[0..2]`, `&hex[2..4]`, `&hex[4..6]`.

### 3. `AppSettings` & `ThemeSettings` (`src/theme/settings.rs`)
- **Fields**: `default_mode: Option<DisplayMode>`
- **Updated Mapping**:
  - `"compact"` -> `DisplayMode::Compact`
  - `"full"` | `"fullscreen"` -> `DisplayMode::FullScreen`
  - `"inline"` | `"compact_interactive"` | `"compact-interactive"` -> `DisplayMode::CompactInteractive`
- **Path Consistency**:
  - Both `ThemeSettings::default_path()` and `loader::default_events_dir()` treat whitespace-only `XDG_CONFIG_HOME` as unset and fall back to `HOME/.config`.

### 4. Installer Release Tag & Path (`install.sh`)
- **Release Tag (`YC_VERSION` / `YC_TAG`)**:
  - Must match `^v[0-9]+\.[0-9]+\.[0-9]+$` after optional leading `v` normalization.
- **Target Binary Directory (`YC_BIN_DIR`)**:
  - Must not contain newlines, `"`, `$`, `` ` ``, `\`, or control characters before being embedded in shell startup files.
