# Quickstart Validation Guide: Audit Security & Correctness Fixes

## Prerequisites
- Rust stable toolchain (`cargo`, `rustc`)
- `shellcheck` and POSIX shells (`sh`, `dash`, `bash`)

## Validation Commands

1. **Rust Formatting, Linting & Test Suite** (`APP-01`..`APP-09`):
   ```sh
   cargo fmt --check
   cargo clippy --all-targets -- -D warnings
   cargo test
   ```

2. **Installer Linting & Regression Suite** (`INS-01`..`INS-04`):
   ```sh
   shellcheck install.sh
   bash tests/installer/suite.sh
   ```

3. **Targeted Security Verification**:
   - **INS-02**: `YC_BASE_URL=http://example.com sh install.sh --dry-run` exits non-zero with `Refusing non-HTTPS URL`.
   - **APP-01**: Invalid `settings.toml` with `\x1b[31mRED\x1b[0m` emits sanitized warning to `stderr` with zero `\x1b` bytes.
   - **APP-04**: `cargo run --bin ycal -- -j 1278-10` exits `0` and displays `Dey 1278`.
   - **REPO-01 / REPO-02**: `grep -rn "file:///home/ellie" specs/` returns 0 matches; `SECURITY.md` exists at repository root.
