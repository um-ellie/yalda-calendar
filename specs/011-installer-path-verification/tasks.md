# Tasks: Installer PATH Verification & Consent Flow

**Input**: Design documents from `/specs/011-installer-path-verification/`  
**Prerequisites**: [plan.md](file:///home/ellie/Documents/Projects/yalda-calendar/specs/011-installer-path-verification/plan.md), [spec.md](file:///home/ellie/Documents/Projects/yalda-calendar/specs/011-installer-path-verification/spec.md), [research.md](file:///home/ellie/Documents/Projects/yalda-calendar/specs/011-installer-path-verification/research.md), [data-model.md](file:///home/ellie/Documents/Projects/yalda-calendar/specs/011-installer-path-verification/data-model.md), [installer-cli.md](file:///home/ellie/Documents/Projects/yalda-calendar/specs/011-installer-path-verification/contracts/installer-cli.md), [quickstart.md](file:///home/ellie/Documents/Projects/yalda-calendar/specs/011-installer-path-verification/quickstart.md)

**Tests**: Included because the feature specification explicitly mandates container and pseudo-terminal acceptance tests covering 9 specific scenarios.

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., `US1`, `US2`, `US3`, `US4`, `US5`)
- Include exact file paths in descriptions

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Ensure container test environments have the tools needed for pseudo-terminal and multi-shell verification

- [X] T001 [P] Verify/add `python3` (for `pty` pseudo-terminal tests) and `zsh`/`fish` availability in `tests/installer/containers/Containerfile.debian`, `tests/installer/containers/Containerfile.ubuntu`, `tests/installer/containers/Containerfile.fedora`, and `tests/installer/containers/Containerfile.arch`
- [X] T002 [P] Review `tests/installer/run_tests.sh` to ensure local (`dash`/`bash`) and container matrix runs pass `TEST_SHELLS` and report failures clearly

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Shared state variables and unified PATH-step orchestration in `install.sh` that all user stories build on

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

- [X] T003 Initialize PATH outcome and verification state variables (`YC_PATH_OUTCOME`, `YC_PATH_REASON`, `YC_TTY_AVAILABLE`, `YC_SKIP_CONSENT_REASON`, `YC_FRESH_FOUND`, `YC_SETUP_PATH_ONLY`) in `install.sh`
- [X] T004 Extract the PATH configuration sequence from `yc_cmd_install` into a reusable `yc_run_path_step` helper in `install.sh` so both full install and `--setup-path` share one code path

**Checkpoint**: Foundation ready — user story implementation can now begin

---

## Phase 3: User Story 1 - Honest Terminal Detection & Consent Flow (Priority: P1) 🎯 MVP

**Goal**: Detect controlling terminal availability by opening `/dev/tty` for both reading and writing, prompt only when available and `--yes` is unset, and explain in one plain sentence whenever the prompt is skipped.

**Independent Test**: Run `install.sh` inside a pseudo-terminal (`y` and `n`) and without a controlling terminal (with and without `--yes`), verifying `/dev/tty` detection and plain-language skip explanations.

### Implementation for User Story 1

- [X] T005 [US1] Implement `yc_has_rw_tty` in `install.sh` using `(exec </dev/tty >/dev/tty) 2>/dev/null` per `data-model.md` (`Terminal & Consent State`)
- [X] T006 [US1] Update `yc_ask_tty_yn` in `install.sh` to use `yc_has_rw_tty` so both read and write access to `/dev/tty` are verified before prompting
- [X] T007 [US1] Implement deterministic consent branching in `yc_run_path_step` in `install.sh` per `data-model.md` (`Terminal & Consent State`): prompt when `YC_TTY_AVAILABLE=1` and `YC_YES=0`, edit without prompting when `YC_YES=1`, and skip shell edit when `YC_TTY_AVAILABLE=0` and `YC_YES=0`
- [X] T008 [US1] Print a one-sentence plain-language explanation whenever the permission prompt is skipped in `install.sh` (covering `--yes` with terminal, `--yes` without terminal, and no terminal without `--yes`)

### Tests for User Story 1

- [X] T009 [P] [US1] Add pseudo-terminal tests (consent granted `y` and declined `n`) and no-controlling-terminal tests (with and without `--yes`) in `tests/installer/suite.sh`

**Checkpoint**: User Story 1 is independently functional and testable

---

## Phase 4: User Story 2 - Pre-Edit Fresh-Session PATH Check (Priority: P1)

**Goal**: Check current `PATH` and, if absent, run a fresh interactive/login shell session (~10s timeout, no stdin, suppressed output) before proposing any shell file edit.

**Independent Test**: Run `install.sh` in environments where the install directory is on current `PATH`, added by `/etc/profile` or `~/.profile` when `~/.local/bin` exists, or absent from fresh sessions.

### Implementation for User Story 2

- [X] T010 [US2] Implement `yc_run_with_timeout` (~10s ceiling using `timeout 10` with POSIX background-timer fallback) in `install.sh`
- [X] T011 [US2] Implement `yc_fresh_shell_resolves_bin` in `install.sh` to launch a fresh session (`bash -il`, `zsh -il` honoring `ZDOTDIR`, `fish -il`, `sh -l`) with `</dev/null`, suppressed output, and symlink-resolved comparison against `${YC_BIN_DIR}/yalda-calendar`
- [X] T012 [US2] Update `yc_check_path_needed` and `yc_run_path_step` in `install.sh` so if current `PATH` or `yc_fresh_shell_resolves_bin` already resolves `yalda-calendar`, no shell file is edited and the user is informed that a new terminal or login will pick it up

### Tests for User Story 2

- [X] T013 [P] [US2] Add test for a system whose login setup already adds `~/.local/bin` (verifying no shell file edit and clear user notice) in `tests/installer/suite.sh`

**Checkpoint**: User Stories 1 and 2 work together cleanly

---

## Phase 5: User Story 3 - Post-Edit Verification, Syntax Check, and Rollback (Priority: P1)

**Goal**: Verify marker uniqueness, run shell syntax checks (`bash -n`, `zsh -n`, `fish --no-execute`, `sh -n`), automatically restore backups on syntax failure, record manifest edits only after syntax check passes, and report exactly `verified`, `edited but not verified`, or `failed and rolled back`.

**Independent Test**: Inject a broken shell edit (verify backup restoration and `failed and rolled back`), test with an uninstalled target shell (verify `edited but not verified`), and verify `bash`, `zsh`, and `fish` edits succeed with `verified`.

### Implementation for User Story 3

- [X] T014 [US3] Implement `yc_verify_marker_uniqueness` in `install.sh` per `data-model.md` (`Marked PATH Block.Invariant`) confirming start and end markers each appear exact count `1`
- [X] T015 [US3] Implement `yc_check_shell_syntax` in `install.sh` running `bash -n`, `zsh -n`, `fish --no-execute`, or `sh -n` (returning distinct status when target shell binary is not installed)
- [X] T016 [US3] Implement `yc_rollback_shell_edit` in `install.sh` to restore `YC_EDITED_SHELL_BACKUP` (or remove newly created file) immediately on marker or syntax failure without aborting binary installation, setting `YC_PATH_OUTCOME="failed and rolled back"`
- [X] T017 [US3] Update `yc_write_manifest` in `install.sh` per `data-model.md` (`Install Manifest.EDITED_SHELL`, `Install Manifest.CREATED_FILE`) so shell edits/creations are recorded only after marker uniqueness and syntax check pass
- [X] T018 [US3] Re-run `yc_fresh_shell_resolves_bin` after passing syntax check in `install.sh` to set `YC_PATH_OUTCOME` to `"verified"` or `"edited but not verified"` (with reason such as uninstalled shell or timeout), and ensure zero PATH success claims are printed for any non-verified outcome

### Tests for User Story 3

- [X] T019 [P] [US3] Add tests for injected broken edit (syntax failure + backup restored + manifest clean), uninstalled target shell (`edited but not verified`), and `zsh`/`fish` verification in `tests/installer/suite.sh`

**Checkpoint**: All P1 stories (consent, pre-check, post-edit verification & rollback) are complete

---

## Phase 6: User Story 4 - Standalone `--setup-path` Option (Priority: P2)

**Goal**: Support `--setup-path` to configure PATH for an existing installation read from the manifest, with zero downloads/reinstalls, supporting `--yes`, `--dry-run`, and `--shell`.

**Independent Test**: Run `install.sh --setup-path` on an existing manifest-recorded installation with `--dry-run`, `--yes`, and `--shell`, confirming no downloads or binary writes occur.

### Implementation for User Story 4

- [X] T020 [US4] Add `--setup-path` flag parsing and mutual-exclusion validation in `yc_parse_args` in `install.sh`
- [X] T021 [US4] Implement `yc_cmd_setup_path` in `install.sh` to read `Install Manifest.BIN_DIR` from `YC_MANIFEST_FILE` (per `data-model.md`), verify `${YC_BIN_DIR}/yalda-calendar` exists, and invoke `yc_run_path_step` + `yc_write_manifest` + `yc_print_summary` (honoring `--yes`, `--dry-run`, `--shell`)
- [X] T022 [US4] Update `yc_print_summary` in `install.sh` to tell users how to finish later with `--setup-path` whenever the installer did not edit a shell file and PATH is not yet active/verified

### Tests for User Story 4

- [X] T023 [P] [US4] Add `--setup-path` tests (existing install, missing manifest error, `--yes`, `--dry-run`, `--shell`) in `tests/installer/suite.sh`

**Checkpoint**: User Story 4 is independently functional

---

## Phase 7: User Story 5 - Honest, Copy-Paste-Ready Final Guidance & Documentation (Priority: P2)

**Goal**: Ensure `--dry-run` shows full check plans, final guidance always includes the exact `export` line and one-sentence explanation, manual blocks have zero extra leading spaces, and `--help`/final message/`README.md` standardize on `curl -fsSL <url> | sh -s -- <options>` plus download-first instructions.

**Independent Test**: Inspect `--dry-run`, `--help`, final summary across all outcomes, and `README.md` against all output contracts.

### Implementation for User Story 5

- [X] T024 [US5] Update `yc_print_plan` in `install.sh` so `--dry-run` (for both install and `--setup-path`) displays the full plan including the pre-edit fresh-session check and post-edit syntax/verification checks it would run
- [X] T025 [US5] Update `yc_print_summary` in `install.sh` to always print the exact `export PATH="$PATH:<YC_BIN_DIR>"` line, explain in one sentence that an already-open terminal needs `source`/new terminal, and when manual steps are needed print both a ready-to-run safe append command and the unindented plain marker block (zero extra leading spaces)
- [X] T026 [US5] Update `yc_usage` (`--help`) and final message command examples in `install.sh` to use `curl -fsSL <url> | sh -s -- <options>` and document `"download first, read it, then run it with sh install.sh <options>"`
- [X] T027 [P] [US5] Update `README.md` installation, options, `--setup-path`, piped (`curl -fsSL <url> | sh -s -- <options>`), and download-first (`sh install.sh <options>`) documentation to match `install.sh` `--help` and Constitution Section X/XI

### Tests for User Story 5

- [X] T028 [P] [US5] Add `--dry-run` plan verification, unindented manual block check, `export` line check, and `curl ... | sh -s --` format assertions in `tests/installer/suite.sh`

**Checkpoint**: All 5 user stories are complete and independently testable

---

## Phase 8: Polish & Cross-Cutting Concerns

**Purpose**: Full validation across local shells, container matrix, static analysis, and Constitution gates

- [X] T029 Run `shellcheck -s sh install.sh`, `dash -n install.sh`, `bash -n install.sh`, and `dash tests/installer/suite.sh` / `bash tests/installer/suite.sh`
- [X] T030 Run `sh tests/installer/run_tests.sh` (full container matrix across `debian`, `ubuntu`, `fedora`, `arch` with `bash`, `zsh`, `fish` if docker/podman is available — container matrix skipped locally because neither docker nor podman is installed)
- [X] T031 Verify Constitution Section X & XI compliance (`README.md`, `.gitignore`, zero `dual-cal` or religious content, no `root`, backups, manifest, uninstall) and run `cargo test` if needed to confirm repository health

---

## Dependencies & Execution Order

### Phase Dependencies

- **Phase 1 (Setup)**: No dependencies — can start immediately
- **Phase 2 (Foundational)**: Depends on Phase 1 — BLOCKS all user stories
- **Phase 3 (US1)** → **Phase 4 (US2)** → **Phase 5 (US3)**: Sequential P1 increments on `install.sh`, each adding tests in `tests/installer/suite.sh`
- **Phase 6 (US4)** & **Phase 7 (US5)**: Depend on P1 core (`yc_run_path_step` and verification states); `README.md` update (T027) can run in parallel with `install.sh` guidance updates
- **Phase 8 (Polish)**: Depends on all desired stories being complete

### Parallel Opportunities

- T001 and T002 (container definitions and runner) can run in parallel
- Within each user story, test additions in `tests/installer/suite.sh` marked `[P]` can be authored alongside or immediately after `install.sh` changes
- T027 (`README.md`) can be edited in parallel with T024–T026 (`install.sh`)

---

## Implementation Strategy

### MVP First (User Stories 1–3, P1)

1. Complete Phase 1 & Phase 2 (`yc_run_path_step` extraction)
2. Complete US1 (`/dev/tty` rw detection & consent flow)
3. Complete US2 (pre-edit fresh-session check)
4. Complete US3 (post-edit marker/syntax check, rollback, 3-outcome reporting)
5. Validate all P1 scenarios in `tests/installer/suite.sh`

### Incremental Delivery (P2 + Polish)

6. Add US4 (`--setup-path`)
7. Add US5 (final guidance, unindented manual blocks, `--dry-run` plan, `--help` & `README.md` sync)
8. Run full `tests/installer/run_tests.sh` and Constitution Section X/XI audit
