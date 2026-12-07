# Quickstart Validation Guide: Non-Interactive CLI One-Shot Mode

**Feature**: `006-cli-oneshot-mode`  
**Date**: 2026-12-07

## Validation Scenarios

### 1. Build, Lint, & Automated Tests
```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

### 2. CLI Smoke Checks (No TTY / Piped)
```bash
cargo run -- --help
cargo run -- --version
cargo run -- today | cat
cargo run -- today --json
cargo run -- convert --jalali 1405-09-16
cargo run -- convert --gregorian 2026-12-07 --json
cargo run -- events --from 2026-12-07 --days 30 | cat
cargo run -- month 2026-12 | cat
cargo run -- month --jalali 1405-09 | cat
```
Verify piped outputs contain zero `\x1b[` ANSI escape codes, `--json` outputs are valid JSON, and invalid inputs (e.g., `convert 2026-12-07` without calendar, `convert --jalali 1405-12-30`) exit non-zero with a short English error message.
