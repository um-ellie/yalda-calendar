# Quickstart Validation Guide: Compact and Full-Screen Display Modes

**Feature**: `007-compact-fullscreen-modes`  
**Date**: 2026-12-07

## Prerequisites

Build both binaries in the workspace:

```bash
cargo build
```

Both `target/debug/yalda-calendar` and `target/debug/ycal` are produced.

## Validation Scenarios

1. **Quick Compact Output (`ycal`)**
   - Run `./target/debug/ycal` in an interactive terminal.
   - Expected: Prints today's month directly to stdout without clearing the screen or entering the alternate screen, highlights today in both calendars, and exits immediately (`< 30 ms`).

2. **Responsive Width & Forced Layouts**
   - Run `./target/debug/ycal -w 80` (expect `dual`), `./target/debug/ycal -w 40` (expect `merged`), `./target/debug/ycal -w 24` (expect `single`, no line > 24 display columns).
   - Run `./target/debug/ycal -d`, `-m`, `-s`, `-g`, `-j` to verify forced layout and primary calendar overrides.

3. **Piped & `NO_COLOR` Output**
   - Run `./target/debug/ycal | cat` and `NO_COLOR=1 ./target/debug/ycal`.
   - Expected: Zero ANSI escape sequences in stdout.

4. **Combined Flags, Extras, & Shorthand Dates**
   - Run `./target/debug/ycal -3e`, `./target/debug/ycal -jy`, `./target/debug/ycal -t`, `./target/debug/ycal 3 2027`, `./target/debug/ycal azar 1405`, `./target/debug/ycal next 2`, `./target/debug/ycal prev`.
   - Run `./target/debug/ycal -c -f` in a pipe (`| cat`) to verify last-flag-wins (`-f`) plus non-TTY automatic fallback to compact output.

5. **Help & Backward Compatibility**
   - Run `./target/debug/ycal --help | wc -l` → expect `<= 24` lines, Quick Start at top, `convert` listed last.
   - Run `yalda-calendar today`, `yalda-calendar convert -j 1405-09-16`, `yalda-calendar events`, `yalda-calendar month --json` → all succeed as before.

6. **Settings Precedence & Fault Tolerance**
   - Add an unknown key or invalid value to `settings.toml`, run `ycal`, and verify one short warning on `stderr` naming the key and file while valid settings and defaults still work.

7. **Full-Screen Breakpoints & Inline Interactive (`-i`)**
   - Resize terminal across `160×40`, `90×28`, `40×16`, and `< 40×16` while running `yalda-calendar` to verify breakpoints and the compact-mode fallback prompt.
   - Run `ycal -i`, navigate with `h/j/k/l` or `n/p`, and press `q` to verify a clean final compact calendar remains in scrollback.

8. **Automated Test Suite**
   - Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test`.
