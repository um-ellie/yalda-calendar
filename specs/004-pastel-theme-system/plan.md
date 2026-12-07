# Implementation Plan: Pastel Theme System & Signature Visual Design

**Branch**: `004-pastel-theme-system` | **Date**: 2026-12-07 | **Spec**: [spec.md](file:///home/ellie/Documents/Projects/yalda-calendar/specs/004-pastel-theme-system/spec.md)

**Input**: Feature specification from `/specs/004-pastel-theme-system/spec.md`

## Summary

Replace the temporary `FunctionalPalette` in `src/tui/render.rs` with a centralized, extensible theme system (`src/theme/`) that drives every color and text style in Yalda Calendar. Ship three built-in themes—`"pastel-bloom"` (default vivid pastel), `"pastel-daylight"` (light-terminal pastel), and `"high-contrast"` (accessibility)—plus per-month and Jalali-seasonal accents, plain-text `settings.toml` theme selection and per-role color overrides, four-tier color degradation (`Truecolor` -> `Color256` -> `Color16` -> `Monochrome` / `NO_COLOR`), and layout-invariant rounded Unicode borders with a bilingual decorative header.

## Technical Context

**Language/Version**: Rust (2021 edition, stable toolchain)  
**Primary Dependencies**: `ratatui` 0.29, `crossterm` 0.28, `serde` 1, `toml` 0.8, `unicode-width` 0.2, `chrono` 0.4 (all already in `Cargo.toml`; zero new crates required)  
**Storage**: Plain TOML configuration file at `$XDG_CONFIG_HOME/yalda-calendar/settings.toml` (fallback `~/.config/yalda-calendar/settings.toml`)  
**Testing**: `cargo test` (unit tests for capability detection, RGB→256/16 quantization, TOML loading/overrides/fallbacks, and Ratatui `TestBackend` snapshot tests verifying layout invariance and zero hard-coded colors)  
**Target Platform**: Linux (primary) and macOS / Unix-like terminals  
**Project Type**: Native terminal application (`yalda-calendar`)  
**Performance Goals**: Cold startup under 100 ms; instantaneous month-to-month navigation  
**Constraints**: 100% offline, zero network/telemetry, zero `unsafe` code, zero compiler/`clippy` warnings, zero hard-coded `Color::*` values outside `src/theme/`  
**Scale/Scope**: Single central theme module + config loader + TUI renderer integration across month grid, bilingual header, side panel, 60-day upcoming view, and footer

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **I. Language and Platform**: Rust 2021 edition, `yalda-calendar` binary and config path (`~/.config/yalda-calendar/settings.toml`), 100% offline terminal app. **PASS**
- **II. Date Correctness**: Pure `src/calendar/` module remains untouched and decoupled from TUI/theme logic. **PASS**
- **III. Content Policy**: No religious content; theme names and accents celebrate Yalda/Iranian seasons cleanly. **PASS**
- **IV. Visual Quality**: Directly fulfills vivid pastel palette, rounded Unicode borders, truecolor -> 256 -> 16 -> monochrome/`NO_COLOR` degradation, central theme definition, and dark/light legibility. **PASS**
- **V. Persian Text Handling**: Decorative bilingual header and side panel use `unicode-width` bounded cells; layout remains invariant across themes. **PASS**
- **VI. Code Quality**: Safe Rust only (`unsafe` prohibited), doc comments on all public items, `cargo fmt` + `cargo clippy --all-targets -- -D warnings`, unit + snapshot tests. **PASS**
- **VII. Project Language**: All code, identifiers, comments, and docs in English; Persian month names paired with English names in structured data. **PASS**
- **VIII. Simplicity and Growth**: Zero new dependencies added; cold startup < 100 ms; clean module boundaries. **PASS**

*Post-Phase 1 Re-check*: All design artifacts (`research.md`, `data-model.md`, `contracts/theme-settings.md`, `quickstart.md`) uphold every constitutional principle with zero exceptions.

## Project Structure

### Documentation (this feature)

```text
specs/004-pastel-theme-system/
├── plan.md              # This file (/speckit-plan command output)
├── research.md          # Phase 0 output (/speckit-plan command)
├── data-model.md        # Phase 1 output (/speckit-plan command)
├── quickstart.md        # Phase 1 output (/speckit-plan command)
├── contracts/           # Phase 1 output (/speckit-plan command)
│   └── theme-settings.md
└── tasks.md             # Phase 2 output (/speckit-tasks command - NOT created by /speckit-plan)
```

### Source Code (repository root)

```text
src/
├── calendar/            # Pure date conversion & month grid (unchanged)
├── events/              # Event store & TOML loader (unchanged)
├── theme/               # NEW: Central theme definition, capability detection, & settings
│   ├── mod.rs           # Public exports, ThemeId, Theme, ResolvedTheme
│   ├── palette.rs       # Built-in themes: pastel-bloom, pastel-daylight, high-contrast
│   ├── color.rs         # ColorCapability, ThemeColor, RGB->256/16 quantization, hex/name parser
│   └── settings.rs      # settings.toml loader, [theme_overrides] application, fallback warnings
├── tui/
│   ├── mod.rs           # Load ThemeSettings + ColorCapability, pass ResolvedTheme to render
│   ├── render.rs        # Remove FunctionalPalette; consume ResolvedTheme, bilingual decorative header, seasonal accents
│   └── state.rs         # Surface non-fatal theme settings warnings alongside event load warnings
├── lib.rs               # Expose `pub mod theme;`
└── main.rs              # Binary entry point (unchanged)
```

**Structure Decision**: Single-crate structure with a dedicated `src/theme/` module cleanly separated from `src/calendar/` and consumed by `src/tui/`. This enforces the "no color value hard-coded outside the theme definition" rule at the module boundary.

## Complexity Tracking

No constitutional violations or complexity exceptions.
