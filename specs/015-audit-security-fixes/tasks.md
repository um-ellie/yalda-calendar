---

description: "Task list for resolving 2026-12-09 Security & Correctness Audit Report findings"
---

# Tasks: Audit Security & Correctness Fixes

**Input**: Design documents from `specs/015-audit-security-fixes/`  
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `contracts/audit-fixes-contracts.md`, `quickstart.md`

**Tests**: Regression tests are included for each audit finding per `spec.md` and `quickstart.md`.

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (US1, US2, US3, US4)
- Include exact file paths in descriptions

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Dependency and build-profile setup shared across Rust fixes

- [X] T001 Add `signal-hook = "0.3"` to `[dependencies]` and `[profile.release]` (`overflow-checks = true`, `strip = "symbols"`, `lto = "thin"`) in `Cargo.toml`
- [X] T002 [P] Pin Rust toolchain channel in `rust-toolchain.toml`

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Shared terminal sanitization and stdout broken-pipe helpers needed by multiple stories

- [X] T003 Extract shared `sanitize_terminal_text` helper (per `data-model.md` `sanitize_terminal_text` rules, including C0/C1/ANSI/OSC and Unicode bidi overrides `U+202A..=U+202E`, `U+2066..=U+2069`) in `src/events/loader.rs` and re-export or expose it for `src/theme/settings.rs` and `src/tui/render.rs`
- [X] T004 [P] Add shared `write_stdout_line` / `write_stdout` helper handling `io::ErrorKind::BrokenPipe` cleanly in `src/lib.rs`

**Checkpoint**: Shared sanitization and broken-pipe helpers ready; User Stories 1–4 can proceed.

---

## Phase 3: User Story 1 - Safe Installer Execution, Download Transport, and Uninstallation (Priority: P1) 🎯 MVP

**Goal**: Eliminate globbing/arbitrary-deletion risks (`INS-01`), HTTP downgrade (`INS-02`), shell metacharacter gaps (`INS-03`), and manifest/CWD/trap gaps (`INS-04`) in `install.sh`.

**Independent Test**: Run `shellcheck install.sh` and `bash tests/installer/suite.sh` including new regression scenarios for wildcard/out-of-scope manifest paths, `YC_BASE_URL=http://...`, single-quote `XDG_BIN_HOME`, and `--setup-path` traps.

### Implementation for User Story 1

- [X] T005 [US1] Enable `set -f` (noglob) during manifest/rollback line iteration and validate `CREATED_FILE`/`EDITED_SHELL` paths against allowed prefixes (per `data-model.md` `Installer Manifest Path Validation`) in `install.sh`
- [X] T006 [US1] Remove `YC_BASE_URL` HTTP downgrade branches so `yc_require_https_url`, `curl --proto '=https' --tlsv1.2`, and `wget --https-only --secure-protocol=TLSv1_2` are always enforced in `install.sh`
- [X] T007 [US1] Extend `yc_validate_safe_path_for_shell` to reject `'`, `*`, `?`, `[`, `]`, and `:` (per `data-model.md` `yc_validate_safe_path_for_shell`) in `install.sh`
- [X] T008 [US1] Stage `install-manifest.tsv` inside `YC_MANIFEST_DIR` for atomic move, arm `INT`/`TERM` traps in `yc_cmd_setup_path`, and remove the `./man` CWD fallback in `install.sh`
- [X] T009 [US1] Add installer regression tests for `INS-01` (wildcard & out-of-scope manifest paths), `INS-02` (`YC_BASE_URL=http://...`), `INS-03` (`XDG_BIN_HOME` with `'`), and `INS-04` in `tests/installer/suite.sh`

**Checkpoint**: `shellcheck install.sh` and `bash tests/installer/suite.sh` pass with all new security scenarios green.

---

## Phase 4: User Story 2 - Terminal Escape Sequence Sanitization (Priority: P1)

**Goal**: Ensure every warning emitted from settings loading, event loading, and TUI warning banner rendering is sanitized (`APP-01`, `APP-09`).

**Independent Test**: Run unit and event tests with ANSI/OSC escape sequences and Unicode bidi overrides in invalid `settings.toml` keys/values, directory paths, and malformed event filenames; assert zero `\x1b` or bidi override characters in warnings or rendered banners.

### Implementation for User Story 2

- [X] T010 [P] [US2] Sanitize all warning strings (`path_label`, unknown keys, invalid values, TOML parse errors) using `sanitize_terminal_text` in `src/theme/settings.rs`
- [X] T011 [P] [US2] Sanitize all event-loader warning strings (directory paths, filenames, TOML parse errors) using `sanitize_terminal_text` in `src/events/loader.rs`
- [X] T012 [P] [US2] Sanitize warning text before rendering in `render_warning_banner` in `src/tui/render.rs`
- [X] T013 [P] [US2] Add unit tests verifying `\x1b[31m`, `\x1b]0;title\x07`, and bidi overrides are stripped from settings warnings in `src/theme/settings.rs`
- [X] T014 [P] [US2] Add regression tests verifying escape sequences and bidi overrides are stripped from event-loader warnings and filenames in `tests/events_test.rs`

**Checkpoint**: All settings/event/banner warning paths are sanitized and verified by tests.

---

## Phase 5: User Story 3 - Terminal State Safety, Pipe Handling, and Boundary Robustness (Priority: P2)

**Goal**: Handle `SIGTERM`/`SIGHUP` (`APP-02`), `BrokenPipe` (`APP-03`), Jalali `1278-10..=1278-12` (`APP-04`), bounded reads & dangling-symlink seeding (`APP-05`), single settings load & pre-raw warnings (`APP-06`), `stdin.is_terminal()` check (`APP-07`), and midnight `today` refresh (`APP-08`).

**Independent Test**: Run `cargo test` covering broken-pipe integration test, `1278-10` boundary tests, oversized/dangling-symlink tests, TTY checks, and signal-flag termination tests.

### Implementation for User Story 3

- [X] T015 [P] [US3] Register `SIGTERM` and `SIGHUP` `AtomicBool` flags via `signal_hook::flag::register` in full-screen TUI event loop in `src/tui/mod.rs`
- [X] T016 [P] [US3] Register `SIGTERM` and `SIGHUP` `AtomicBool` flags via `signal_hook::flag::register` in inline interactive event loop in `src/tui/inline.rs`
- [X] T017 [P] [US3] Replace `println!` with `write_stdout_line` (handling `BrokenPipe` cleanly) across `src/lib.rs`, `src/tui/mod.rs`, and `src/tui/inline.rs`
- [X] T018 [P] [US3] Allow Jalali `1278-10..=1278-12` in `classify_year` / `parse_date_target_tokens` (per `data-model.md` `Jalali Boundary Month`) in `src/calendar/format.rs` and pass structured `(year, month)` in `src/tui/inline.rs`
- [X] T019 [P] [US3] Enforce `MAX_TOML_FILE_BYTES` (1 MiB per `data-model.md` `Bounded File Reader`) when reading `settings.toml` and event `.toml` files in `src/theme/settings.rs` and `src/events/loader.rs`, and check `symlink_metadata` + `create_new(true)` in `seed_default_events_dir` in `src/events/loader.rs`
- [X] T020 [US3] Deduplicate `AppSettings::load` so warnings print once before raw mode in `src/lib.rs`, `src/cli/mod.rs`, and `src/tui/inline.rs`, and require `stdin().is_terminal() && stdout().is_terminal()` before entering raw/alternate-screen mode in `src/lib.rs`, `src/tui/mod.rs`, and `src/tui/inline.rs`
- [X] T021 [P] [US3] Refresh `today()` periodically in `src/tui/mod.rs` and `src/tui/inline.rs` so midnight rollover updates the highlighted date
- [X] T022 [P] [US3] Add broken-pipe (`EPIPE`) and `1278-10` CLI integration tests in `tests/cli_oneshot.rs`, plus unit tests for `1278-10` in `src/calendar/format.rs` and `src/tui/inline.rs`
- [X] T023 [P] [US3] Add oversized TOML and dangling-symlink seeding tests in `src/theme/settings.rs` and `tests/events_test.rs`

**Checkpoint**: All terminal safety, pipe, boundary, and file-safety behaviors pass `cargo test`.

---

## Phase 6: User Story 4 - Release Pipeline Integrity and Repository Hygiene (Priority: P3)

**Goal**: Draft-then-publish CI workflow with pinned container digest (`CI-01`), deterministic tarballs & `install.sh` in `SHA256SUMS`/provenance (`CI-02`), `SECURITY.md` (`REPO-02`), relative links in `specs/` (`REPO-01`), and deterministic property tests (`APP-09`).

**Independent Test**: Inspect `.github/workflows/release.yml`, verify `SECURITY.md`, run `grep -rn "file:///home/ellie" specs/` (0 matches), and run `cargo test` for property tests.

### Implementation for User Story 4

- [X] T024 [P] [US4] Update `.github/workflows/release.yml` to create releases with `--draft`, run `smoke-test` against staged artifacts before publishing, undraft in a `publish` job, pass deterministic `tar` flags, and include `install.sh` in `SHA256SUMS` and `attest-build-provenance`
- [X] T025 [P] [US4] Create `SECURITY.md` at repository root documenting supported versions and private vulnerability reporting (`REPO-02`)
- [X] T026 [P] [US4] Replace all `...` links in `specs/` with repository-relative links (`REPO-01`)
- [X] T027 [P] [US4] Add deterministic property-style unit tests (1,000+ generated cases) for `parse_date_target_tokens`, `parse_jump_date`, `AppSettings::from_toml_str_with_path`, and `parse_toml_into_report` (`APP-09`)

**Checkpoint**: CI workflow, `SECURITY.md`, `specs/` links, and property tests are complete.

---

## Phase 7: Polish & Cross-Cutting Verification

**Purpose**: Final Constitution gates, documentation sync, and full validation

- [X] T028 Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `shellcheck install.sh`, and `bash tests/installer/suite.sh`
- [X] T029 Verify `README.md`, `.gitignore`, `CHANGELOG.md` (if present), and `--help` / `--version` consistency per Constitution Section X

---

## Dependencies & Execution Order

- **Phase 1 (Setup)** → **Phase 2 (Foundational)** → **Phases 3–6 (US1–US4)** can proceed in parallel or priority order (`US1` → `US2` → `US3` → `US4`) → **Phase 7 (Polish)**.
- **MVP Scope**: Phase 1 + Phase 2 + Phase 3 (`US1`) + Phase 4 (`US2`) resolves all 3 High-severity findings (`INS-01`, `INS-02`, `APP-01`) plus `INS-03` and `INS-04`.
