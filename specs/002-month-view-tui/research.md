# Research: Terminal Month View

**Feature**: `002-month-view-tui` | **Date**: 2026-12-07

## 1. TUI Framework & Headless Snapshot Testing

- **Decision**: Use `ratatui` + `crossterm` + `unicode-width`.
- **Rationale**:
  - `ratatui` provides `TestBackend`, enabling deterministic, headless snapshot-style tests of the exact rendered terminal cells, borders, alignment, and styles without a real TTY (Constitution Principle VI).
  - `crossterm` handles raw mode, alternate screen, `Ctrl+C` (`KeyCode::Char('c')` with `CONTROL`), arrow/`h`/`j`/`k`/`l`/`q`/`Esc`/`Tab`/`m`/`t` keys, and terminal resize events across Linux and macOS.
  - `unicode-width` measures terminal column widths of Persian strings accurately so RTL text in headers never breaks box borders (Constitution Principle V).
- **Alternatives Considered**:
  - *Raw ANSI escape sequences with `std::io::stdout`*: Rejected due to higher bug risk on resize, diffing, and headless buffer testing.

## 2. Guaranteed Terminal Restoration

- **Decision**: Implement an RAII `TerminalGuard` struct that enters raw mode and alternate screen on creation, and restores cooked mode, leaves alternate screen, and shows the cursor in `Drop`. Additionally install a `std::panic::set_hook` wrapper that runs restoration before printing the panic payload.
- **Rationale**: Ensures the terminal is never left in raw mode after `q`, `Esc`, `Ctrl+C`, I/O errors, or unexpected panics.

## 3. Minimum Terminal Size & Small-Terminal Fallback

- **Decision**: Enforce a minimum rendering area of `52` columns × `18` rows. Below this threshold, clear the frame and render a centered, friendly `"Terminal too small (min 52x18)"` message.
- **Rationale**: A 7-column grid with rounded borders requires `7 * 6 + 8 = 50` columns minimum (52 gives comfortable padding), and header + weekday bar + 6 week rows + footer requires `18` rows. Falling back cleanly prevents border wrapping or panics on small panes.

## 4. Plain Functional Palette & `NO_COLOR`

- **Decision**: Define a small functional style struct in `src/tui/render.rs` using standard ANSI terminal colors (today highlighted via reversed/accent style, weekends via distinct muted/accent color, out-of-month days via `Modifier::DIM`), and disable all color escapes when `std::env::var_os("NO_COLOR").is_some()` (falling back to `Modifier::BOLD`, `Modifier::REVERSED`, and `Modifier::DIM` so states remain distinguishable).
- **Rationale**: Satisfies both the spec's plain functional palette constraint (full pastel theme is a future feature) and Constitution Principle IV (`NO_COLOR` + dark/light terminal legibility).
