# Quickstart Validation Guide: Pastel Theme System

**Feature**: `004-pastel-theme-system`  
**Date**: 2026-12-07

## Prerequisites

- Rust toolchain (`cargo`, `rustc`, `rustfmt`, `clippy`)
- Terminal emulator (for interactive visual verification)

## Validation Scenarios

### 1. Build & Automated Verification
Run formatting, linting, and the full test suite (including theme unit tests, color degradation tests, and layout-invariance snapshot tests):

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

**Expected outcome**: Zero compiler/clippy warnings and all tests pass, including:
- `ColorCapability` detection for `Truecolor`, `Color256`, `Color16`, and `Monochrome` (`NO_COLOR`).
- `settings.toml` parsing, partial `[theme_overrides]`, and graceful fallback on invalid theme names or malformed color values.
- Snapshot comparison verifying identical layout geometry across `"pastel-bloom"`, `"pastel-daylight"`, and `"high-contrast"`.
- Zero hard-coded `Color::` literals outside the central theme module.

### 2. Visual Verification: Built-in Themes & Degradation Tiers
1. **Default ("Pastel Bloom")**:
   ```bash
   cargo run
   ```
   Verify rounded Unicode borders, bilingual decorative header, distinct Gregorian vs. Jalali pastel families, prominent today highlight, distinct selected day, weekend tint, and seasonal accent shifts when navigating months (`n`/`p`) or toggling calendar mode (`m`).
2. **Light Terminal ("Pastel Daylight") & High Contrast**:
   Set `theme = "pastel-daylight"` or `theme = "high-contrast"` in `~/.config/yalda-calendar/settings.toml` and relaunch `cargo run`. Verify crisp readability and unchanged layout.
3. **Color Override**:
   Add `[theme_overrides]` (e.g., `day_today_bg = "#FF9EBB"`) to `settings.toml` and verify only that role changes.
4. **Monochrome / `NO_COLOR` Fallback**:
   ```bash
   NO_COLOR=1 cargo run
   ```
   Verify zero color output and clear differentiation of today (`REVERSED | BOLD`), selected day (`UNDERLINED | BOLD`), and today+selected.
