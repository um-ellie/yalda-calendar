# Quickstart Validation: Security Hardening & Bug Fixes

**Feature**: `014-security-bug-fixes`

## Prerequisites
- Rust stable toolchain (`cargo`, `rustfmt`, `clippy`)
- POSIX `sh` and `shellcheck` / installer test suite (`tests/installer/run_tests.sh`)

## Validation Scenarios

1. **Rust Unit, Integration, and Snapshot Tests**
   ```sh
   cargo fmt --check
   cargo clippy --all-targets -- -D warnings
   cargo test --locked
   ```
   Expected: All tests pass with zero compiler or Clippy warnings, including new regression tests for:
   - Multi-byte UTF-8 hex color rejection without panic
   - Control-character sanitization in TOML event loading
   - Multi-year `upcoming_events` queries (> 365 days)
   - Year-straddling month grid event markers (e.g., Dey 1405)
   - Boundary Jalali `1278-10` and `1479` compact/inline rendering and toggling
   - Overflow-safe `clamp_gregorian_month` / `clamp_jalali_month`

2. **Installer Hardening Checks**
   ```sh
   sh install.sh --dry-run --version "../../bad"
   XDG_BIN_HOME='/tmp/$(id)' sh install.sh --dry-run
   tests/installer/run_tests.sh
   ```
   Expected: Malformed `--version` and unsafe `XDG_BIN_HOME` are rejected cleanly with non-zero exit status; all installer lint and container tests pass.
