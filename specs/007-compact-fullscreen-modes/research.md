# Research: Compact and Full-Screen Display Modes

**Feature**: `007-compact-fullscreen-modes`  
**Date**: 2026-12-07

## 1. Dual Executable Alias (`yalda-calendar` and `ycal`)

- **Decision**: Define two `[[bin]]` targets in `Cargo.toml`—`yalda-calendar` (existing `src/main.rs`) and `ycal` (thin `src/bin/ycal.rs` or shared `src/main.rs` path)—or detect `argv[0]` basename in a shared `yalda_calendar::run_cli_with_prog_name(...)` entry point.
- **Rationale**: Using two `[[bin]]` targets in `Cargo.toml` pointing to the same shared entry point (e.g. `src/main.rs` and `src/bin/ycal.rs` calling `yalda_calendar::app_main()`) guarantees that `cargo build`, `cargo run --bin ycal`, `cargo install`, and packaged releases all produce both `yalda-calendar` and `ycal` binaries natively without requiring post-build symlink scripts. Inspecting `argv[0]` basename (`ycal` vs `yalda-calendar`) also ensures that even if a user invokes via symlink, the right default mode is selected.
- **Alternatives Considered**:
  - *Symlink-only*: Fails when running `cargo run` or `cargo install` without custom packaging scripts.
  - *Separate crate*: Violates Constitution Principle I (`yalda-calendar` crate name) and Principle VIII (Simplicity).

## 2. Zero-Dependency CLI Parser Extensions

- **Decision**: Extend `src/cli/args.rs` in pure Rust without adding `clap` or other CLI parser crates.
- **Rationale**: Constitution Principle VIII prefers a minimal dependency tree and sub-100ms startup (and compact mode target `< 30 ms`). Existing `src/cli/args.rs` already parses `today`, `convert`, `events`, `month`, `--json`, `--help`, `--version`. Extending it to support:
  - Combined single-letter flags (e.g. `-3e`, `-jy`, `-df`, `-w60` or `-w 60`),
  - Last-flag-wins precedence for `-c`/`-f`/`-i`, `-d`/`-m`/`-s`, and `-g`/`-j`,
  - Short subcommand aliases (`t` → `today`, `e` → `events`, `m` → `month`, `f` → `full`),
  - Shorthand date/period targets (`1`–`12`, `1279`–`1479`, `1900`–`2100`, English/Persian month names full/abbreviated, `<month> <year>`, `next [N]`, `prev [N]`, `+N`),
  - While preserving exact backward compatibility for `today`, `convert`, `events`, `month`, `--json`, `--help`, `--version`,
  is clean, fast, and zero-overhead.
- **Alternatives Considered**:
  - *Adding `clap`*: Increases binary size, compile time, and cold-start overhead; unnecessary for a focused flag set.

## 3. Unified `settings.toml` Loader with Per-Key Fault Tolerance

- **Decision**: Parse `settings.toml` as a `toml::Table` first, validate each known key (`default_mode`, `layout`, `primary_calendar`, `week_start`, `show_events`, `persian_digits`, `theme`, `theme_overrides`) individually, and emit a single short warning to `stderr` for any unknown key or invalid value (naming the key and file path) while ignoring only that entry.
- **Rationale**: Standard `#[serde(deny_unknown_fields)]` rejects the entire file on one bad key, and standard `#[derive(Deserialize)]` aborts the whole struct if a single field has the wrong TOML type (e.g. `persian_digits = "yes"` instead of `true`). Iterating over the top-level `toml::Table` keys guarantees that one bad entry never discards valid settings or crashes the application.
- **Alternatives Considered**:
  - *Serde `#[serde(default)]` with `#[serde(flatten)]`*: Harder to produce clean, uniform per-key warnings with exact key names and file paths for type mismatches.

## 4. Compact Mode Layout Width Budgets & Rendering

- **Decision**: Compute exact column widths for each compact layout so `CompactLayout::Auto` selects the widest layout that fits within the resolved output width (`-w N` > TTY width > `COLUMNS` > `80`):
  - **`single` layout** (20–24 columns): 7 columns × 2-char day + 6 single-space gaps = 20 chars; with optional `2`-space or border padding = 22–24 chars. Readable down to **24 columns** (and even 20–23 columns without wrapping).
  - **`merged` layout** (36–43 columns): 7 columns × 5-char cell (`GG/JJ` or `GG J`) + 6 single-space gaps = 41 chars (or `GG·J` / compact `4`-char cells = 34–35 chars). Threshold: **36–47 columns** → `merged`.
  - **`dual` layout** (46–50+ columns): Two 20-char grids side by side + 4-space separator = 44 chars (with borders/margins = 48 chars). Threshold: **>= 48 columns** → `dual`.
  - **`-3` (3-month view)** and **`-y` (year view)**: Arrange 1, 2, or 3 months per row depending on resolved output width (e.g., 3 across if `>= 68` cols for single / `>= 140` for dual, 2 across if `>= 44` cols, 1 across on narrow terminals) so lines never wrap.
- **Rationale**: Pure string/ANSI rendering via `crate::theme::paint_ansi` and `unicode_width::UnicodeWidthStr` avoids `ratatui` `Terminal` overhead in non-interactive mode, keeps execution well under 30 ms (typically < 5 ms), never touches the alternate screen, and works identically in pipes and TTYs.
- **Alternatives Considered**:
  - *Ratatui inline buffer for non-interactive compact mode*: Unnecessary overhead and risks trailing spaces/control sequences in scrollback.

## 5. Responsive Full-Screen Breakpoints

- **Decision**: Replace the fixed `MIN_WIDTH (52) × MIN_HEIGHT (18)` check in `src/tui/render.rs` with explicit, testable breakpoints:
  - `TooSmall`: `width < 40 || height < 16` → show small-terminal prompt offering compact mode output (`c` / `Enter` to print compact mode and exit, `q` / `Esc` to quit).
  - `Small`: `40×16` up to `< 90×28` → single month grid + compact footer only.
  - `Medium`: `90×28` up to `< 160×40` → month grid + day details panel + footer.
  - `VeryLarge`: `>= 160×40` → multi-month view (e.g. previous/current/next or 2–3 months) + events panel + 60-day upcoming events list + footer.
- **Rationale**: Matches the user-specified breakpoints (`40×16`, `90×28`, `160×40`), gives every terminal size a clean, non-overlapping layout, and eliminates dead-end error screens on tiny panes.

## 6. Compact Interactive Mode (`-i` / `--inline`)

- **Decision**: Implement an inline loop in `src/tui/inline.rs` using `crossterm` raw mode + `MoveUp(lines)` / `Clear(ClearType::FromCursorDown)` (without `EnterAlternateScreen`), rendering the compact calendar (~10–12 lines) directly in normal terminal flow.
- **Rationale**: If stdout is not a TTY (or `enable_raw_mode` / cursor query fails), it immediately falls back to printing the non-interactive compact calendar. On `q` or `Esc`, it disables raw mode, prints the final clean compact calendar (without cursor-highlight clutter if appropriate, or with today highlighted), and exits cleanly leaving the shell prompt below it.
- **Alternatives Considered**:
  - *Ratatui `Viewport::Inline`*: Also viable, though direct line rendering with `crossterm` reuses the exact compact renderer line-for-line, guaranteeing identical output between `-c` and `-i` final scrollback state.
