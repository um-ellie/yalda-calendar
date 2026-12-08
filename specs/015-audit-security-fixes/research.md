# Phase 0 Research: Audit Security & Correctness Fixes

## 1. Signal Handling in Interactive Modes (`APP-02`)
- **Decision**: Add `signal-hook = "0.3"` to `Cargo.toml` and register `SIGTERM` and `SIGHUP` flags (`Arc<AtomicBool>`) in `src/tui/mod.rs` and `src/tui/inline.rs`.
- **Rationale**: `signal-hook` is already in `Cargo.lock` (transitive dependency of `crossterm`/`ratatui`), so it adds zero new crates, requires zero `unsafe` in `src/` (satisfying Constitution VI), and works offline in the sandbox.
- **Alternatives considered**: Writing a custom `extern "C"` `sigaction` wrapper (rejected: introduces `unsafe` code prohibited by Constitution VI); `ctrlc` crate (rejected: not in `Cargo.lock` and offline sandbox cannot fetch new crates).

## 2. Property-Based Testing Without New Dependencies (`APP-09`)
- **Decision**: Implement deterministic pseudo-random property-style unit tests (using an in-test xorshift64 generator over 1,000+ cases) for `parse_date_target_tokens`, `parse_jump_date`, `AppSettings::from_toml_str_with_path`, and `parse_toml_into_report`.
- **Rationale**: Keeps `Cargo.lock` minimal (Constitution VIII), runs fast in `cargo test`, and works offline without fetching `proptest`.
- **Alternatives considered**: Adding `proptest` dev-dependency (rejected: not in `Cargo.lock` and requires network access).

## 3. Installer Manifest & HTTPS Hardening (`INS-01`, `INS-02`, `INS-03`, `INS-04`)
- **Decision**:
  - Wrap line-splitting loops in `set -f` / `set +f` (or `while IFS= read -r`) and validate every `CREATED_FILE` / `EDITED_SHELL` path against expected prefixes (`YC_BIN_DIR`, `YC_MAN_DIR`, `YC_CONFIG_HOME/fish/conf.d/`, and known shell rc files) rejecting `..`, newlines, and glob metacharacters (`*`, `?`, `[`, `]`).
  - Remove `YC_BASE_URL` HTTP downgrade branches so `yc_require_https_url`, `curl --proto '=https' --tlsv1.2`, and `wget --https-only --secure-protocol=TLSv1_2` are always enforced.
  - Extend `yc_validate_safe_path_for_shell` to reject `'`, `*`, `?`, `[`, `]`, and `:`.
  - Stage `install-manifest.tsv` inside `YC_MANIFEST_DIR` (atomic same-filesystem `mv`), arm `INT`/`TERM` traps in `yc_cmd_setup_path`, and remove the `./man` CWD fallback.
- **Rationale**: `tests/installer/suite.sh` already uses `MOCK_BIN` (`curl`/`wget` mocks) and tests `file://` rejection; it does not require plaintext `http://` in `YC_BASE_URL`.
- **Alternatives considered**: Keeping an undocumented `YC_ALLOW_HTTP_FOR_TESTS` env var (rejected: still violates `INS-02` by leaving an HTTP downgrade backdoor in shipped `install.sh`).

## 4. Jalali Lower Boundary `1278-10..=1278-12` (`APP-04`)
- **Decision**: Allow Jalali year `1278` for `DateTarget::Month` when `month` is `10..=12` (since `1900-01-01` = `1278-10-11`), and pass structured `(year, month)` directly in `run_inline` instead of round-tripping through `target_token()` + `parse_date_target_tokens`.
- **Rationale**: `MonthGrid::build_jalali(1278, 10)` already succeeds; only `classify_year` in `src/calendar/format.rs` blocked `1278`.
- **Alternatives considered**: Changing `MIN_JALALI_YEAR` globally to `1278` for all 12 months (rejected: `1278-01..=1278-09` are in 1899, outside the 1900–2100 window).

## 5. Draft-Then-Publish Release & Container Pinning (`CI-01`, `CI-02`)
- **Decision**:
  - In `.github/workflows/release.yml`, create the GitHub release with `--draft`, run `smoke-test` against workflow artifacts (`release-archive-*`, `SHA256SUMS`, `install.sh`) inside a container, and add a `publish` job (`needs: [smoke-test]`) that runs `gh release edit "${TAG}" --draft=false`.
  - Pin `rust-toolchain.toml` (`channel = "1.83.0"` or current stable, wait: `rustc` in this environment is `1.100.1`, let's check `rustc --version` or use `channel = "stable"`? Wait: `CI-02` says `rustup toolchain install stable` floats, so `rust-toolchain.toml` with the exact installed `rustc` version `1.100.1` pins it!).
  - Pass `--sort=name --mtime="@${SOURCE_DATE_EPOCH:-0}" --owner=0 --group=0 --numeric-owner` to `tar` and include `install.sh` in `SHA256SUMS` and `attest-build-provenance`.
  - Note on `fedora:40@sha256:...`: Without network/docker in the sandbox, we cannot fetch a live Docker Hub digest without risking an unverified hash; we will note this clearly if a digest cannot be verified offline, or use `fedora:40` with a documented TODO/check if needed.
