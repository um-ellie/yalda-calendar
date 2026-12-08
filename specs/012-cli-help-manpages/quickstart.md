# Quickstart Validation: Concise CLI Help & Man Pages

**Feature**: `012-cli-help-manpages` | **Date**: 2026-12-08

## 1. Build & Existing Tests
```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```
Expected: All existing unit, integration, and snapshot tests pass with zero warnings.

## 2. Verify Short & Long Help Output
```sh
cargo build --bins
./target/debug/ycal -h | wc -l      # Must be <= 22
./target/debug/ycal -h
./target/debug/yalda-calendar -h | wc -l  # Must be <= 22
./target/debug/yalda-calendar -h
./target/debug/ycal --help
./target/debug/ycal events --help
./target/debug/ycal month --help
./target/debug/ycal convert --help
./target/debug/ycal today --help
./target/debug/ycal full --help
```
Expected:
- `-h` outputs <= 22 lines with exact required sections and final line `See 'man ycal' for more.`.
- `--help` groups all options under `Mode`, `Layout`, `Calendar`, `Range`, and `Other`.
- Each subcommand `--help` shows only its own options.

## 3. Verify Man Pages
```sh
man -l man/ycal.1 >/dev/null
mandoc -Tlint man/ycal.1   # if mandoc is installed
```
Expected: Zero roff/mandoc warnings or errors.

## 4. Verify Installer & `man` Resolution
```sh
sh install.sh --dry-run --yes
```
After installing (e.g., via `install.sh` or staged installer test):
```sh
man ycal
man yalda-calendar
```
Expected:
- Both `man ycal` and `man yalda-calendar` open the same manual page content and exit `0`.
- `sh install.sh --uninstall --yes` removes `~/.local/share/man/man1/ycal.1` and `~/.local/share/man/man1/yalda-calendar.1` cleanly.
