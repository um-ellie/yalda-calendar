# Research: Pastel Theme System & Signature Visual Design

**Feature**: `004-pastel-theme-system`  
**Date**: 2026-12-07

## 1. Terminal Color Capability Detection & Degradation

- **Decision**: Implement a lightweight, dependency-free `ColorCapability` detector (`Truecolor`, `Color256`, `Color16`, `Monochrome`) driven by environment inspection (`NO_COLOR`, `TERM`, `COLORTERM`).
- **Rationale**: Keeps the dependency tree minimal (Constitution VIII) and cold startup well under 100 ms. Standard terminal environment variables reliably indicate capability:
  1. `NO_COLOR` present and non-empty (or `TERM=dumb`) → `Monochrome`.
  2. `COLORTERM` equals `truecolor` or `24bit` (case-insensitive) → `Truecolor`.
  3. `TERM` contains `256color` or matches known truecolor/256-color terminals (`kitty`, `alacritty`, `wezterm`, `ghostty`, `foot`, `xterm-direct`) → `Truecolor` (for `-direct`/modern GPU terminals) or `Color256`.
  4. Otherwise (standard `xterm`, `screen`, `tmux`, `linux`, `vt100`) → `Color16`.
- **Alternatives Considered**:
  - Adding `supports-color` or `termcolor` crates: Rejected to avoid extra dependencies when a 30-line pure function is deterministic, testable without side effects, and covers all four tiers.

## 2. Central Theme Color Representation & Quantization

- **Decision**: Represent each semantic color slot in the central theme as a `ThemeColor` containing curated `(r, g, b)` truecolor values alongside explicit `Color16` fallback hints, with automatic xterm-256 quantization for RGB values (including user hex overrides).
- **Rationale**: Pure algorithmic RGB-to-16-color conversion can map two distinct pastel hues (e.g., soft pink and peach) to the same ANSI 16 color, reducing contrast or collapsing visual hierarchy. Pairing curated ANSI-16 fallbacks for built-in themes with deterministic RGB→256 and RGB→16 quantization for user `#RRGGBB` overrides guarantees both built-in polish and full customizability.
- **Alternatives Considered**:
  - Storing only `ratatui::style::Color::Rgb`: Rejected because 256-color and 16-color terminals would either dither poorly or fall back inconsistently depending on terminal emulator behavior.

## 3. Built-In Themes & Contrast Strategy

- **Decision**: Ship three built-in themes in one central registry:
  1. `pastel-bloom` (default): Vivid dark-terminal pastel palette (soft pink, peach, mint, sky blue, lavender, butter yellow) with `Reset` main background (respecting dark terminal backgrounds/transparency) and high-contrast badge fills for `today` and `selected`.
  2. `pastel-daylight`: Light-terminal-friendly pastel palette using deeper, saturated pastel tones (berry rose, terracotta peach, forest mint, cerulean blue, deep lavender, warm amber) legible on white/cream terminal backgrounds.
  3. `high-contrast`: Accessibility-focused palette with stark foreground/background contrast and strong modifiers (`BOLD`, `REVERSED`, `UNDERLINED`).
- **Rationale**: Covers dark terminals, light terminals, and accessibility needs without requiring users to hand-edit config files out of the box.
- **Alternatives Considered**:
  - Auto-detecting terminal background luminance via OSC 11 escape sequences: Rejected because OSC 11 queries add startup latency, can hang or leak escape sequences in multiplexers/non-interactive tests, and violate the <100 ms cold startup budget. Explicit theme selection (`pastel-daylight`) is fast, predictable, and 100% reliable.

## 4. Plain Settings File & Override Resolution

- **Decision**: Load user theme preferences from `~/.config/yalda-calendar/settings.toml` (respecting `$XDG_CONFIG_HOME`, matching `src/events/loader.rs`) using `serde` and `toml` (already in `Cargo.toml`).
- **Rationale**: Zero new dependencies, human-editable format consistent with event TOML files, and supports partial `[theme_overrides]` tables where un-overridden keys inherit from the chosen base theme. Invalid theme names or malformed color strings produce non-fatal warnings in the existing TUI warning banner and fall back cleanly.
- **Alternatives Considered**:
  - JSON or YAML config: Rejected because `toml` is already the project's configuration format.

## 5. Monthly & Jalali Seasonal Accents

- **Decision**: Embed 12-month accent tables and 4 Jalali seasonal accent palettes (Spring: Farvardin–Khordad, Summer: Tir–Shahrivar, Autumn: Mehr–Azar, Winter: Dey–Esfand) directly inside each `Theme` definition.
- **Rationale**: Keeps 100% of color values inside the central theme definition (zero hard-coded colors in rendering code) while ensuring Jalali-primary mode reflects the four Iranian seasons and Gregorian-primary mode gently shifts across all 12 months.
- **Alternatives Considered**:
  - Computing hue rotations dynamically in `render.rs`: Rejected because color values would live outside the theme definition and could produce muddy or low-contrast intermediate hues.

## 6. Layout Invariance & Monochrome Clarity

- **Decision**: Keep all layout constraints, cell widths, rounded Unicode borders (`BorderType::Rounded`), and spacing constant across all themes and color tiers. In monochrome mode, differentiate `today` (`REVERSED | BOLD`), `selected` (`UNDERLINED | BOLD`), and `today + selected` (`REVERSED | BOLD | UNDERLINED`) using modifiers and existing fixed-width cell markers so geometry never shifts.
- **Rationale**: Directly satisfies the acceptance criterion that switching themes never changes layout, while ensuring `NO_COLOR` and monochrome terminals remain completely unambiguous.
