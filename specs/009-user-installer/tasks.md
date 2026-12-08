---

description: "Task list for Per-User Installer for Yalda Calendar"
---

# Tasks: Per-User Installer for Yalda Calendar

**Input**: Design documents from `/specs/009-user-installer/`  
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `contracts/cli-contract.md`, `quickstart.md`

**Tests**: Included as requested in `spec.md` Acceptance Criteria (`shellcheck`, `dash`/`bash`, and 4-distro × 3-shell container test matrix covering all 15 scenarios).

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (`[US1]`, `[US2]`, `[US3]`, `[US4]`)
- Every task includes exact file paths

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Initialize installer script skeleton and container test harness files

- [X] T001 Create POSIX `sh` script skeleton in `install.sh` with all logic inside functions and `main "$@"` on the final line
- [X] T002 [P] Create container test runner script in `tests/installer/run_tests.sh` supporting `shellcheck`, `dash`, `bash`, and `docker`/`podman` matrix execution
- [X] T003 [P] Create Debian container definition with `bash`, `zsh`, `fish`, `curl`, `wget`, and `dash` in `tests/installer/containers/Containerfile.debian`
- [X] T004 [P] Create Ubuntu container definition with `bash`, `zsh`, `fish`, `curl`, `wget`, and `dash` in `tests/installer/containers/Containerfile.ubuntu`
- [X] T005 [P] Create Fedora container definition with `bash`, `zsh`, `fish`, `curl`, `wget`, and `dash` in `tests/installer/containers/Containerfile.fedora`
- [X] T006 [P] Create Arch container definition with `bash`, `zsh`, `fish`, `curl`, `wget`, and `dash` in `tests/installer/containers/Containerfile.arch`

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core POSIX `sh` infrastructure required by all user stories

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

- [X] T007 Implement 80-column calm plain-English output helpers and `NO_COLOR`/TTY-aware ANSI color detection in `install.sh` per `contracts/cli-contract.md`
- [X] T008 Implement CLI argument parser (`--dry-run`, `--yes`, `--no-modify-path`, `--version`, `--shell`, `--status`, `--uninstall`, `--purge`, `--help`) and `--help` output in `install.sh` per `contracts/cli-contract.md`
- [X] T009 Implement environment guards (refuse UID 0 / root, require writable `HOME`, resolve `XDG_BIN_HOME`, `XDG_DATA_HOME`, `XDG_CONFIG_HOME`, `ZDOTDIR`) in `install.sh`
- [X] T010 Implement OS and CPU architecture detection (`Linux` `x86_64` and `aarch64`) and unsupported-platform error reporting in `install.sh`
- [X] T011 Implement HTTPS (TLS 1.2+) downloader (`curl` primary, `wget` fallback), `latest` tag redirect resolver, and `SHA256SUMS` verification (`sha256sum` / `shasum -a 256`) for `um-ellie/yalda-calendar` in `install.sh`
- [X] T012 Implement transient `Rollback Journal` tracking and failure `trap` handler in `install.sh` per `data-model.md` (`Rollback Journal`)

**Checkpoint**: Foundation ready — user story implementation can now begin

---

## Phase 3: User Story 1 - First-Time Transparent Per-User Installation (Priority: P1) 🎯 MVP

**Goal**: Deliver end-to-end rootless installation with pre-execution plan, `/dev/tty` consent for `PATH` setup, atomic binary placement, shell backup/editing, manifest creation, and plain-language summary.

**Independent Test**: Run `install.sh` in a clean container where `${XDG_BIN_HOME:-$HOME/.local/bin}` is not on `PATH`; confirm plan prints before changes, `/dev/tty` consent edits the shell file with backup, `yalda-calendar` and `ycal` are installed atomically, manifest is written, and declined/non-TTY runs still produce a working installation with manual instructions.

### Tests for User Story 1

- [X] T013 [P] [US1] Add container test scenarios for first install, declined/no-TTY manual instructions, `--no-modify-path`, and `PATH` already set in `tests/installer/suite.sh`

### Implementation for User Story 1

- [X] T014 [US1] Implement login shell detection via account database (`getent passwd` / `/etc/passwd` with `$SHELL` fallback and `--shell` override) and target file resolution (`~/.bashrc` or `~/.bash_profile`, `${ZDOTDIR:-$HOME}/.zshrc`, `${XDG_CONFIG_HOME:-$HOME/.config}/fish/conf.d/yalda-calendar.fish`, `~/.profile`) in `install.sh`
- [X] T015 [US1] Implement pre-execution installation plan printer (version, download URL, checksum, destination dir, exact files, and exact shell file/lines if `PATH` setup needed) in `install.sh`
- [X] T016 [US1] Implement `/dev/tty` consent prompt and non-interactive / `--no-modify-path` / `--yes` handling in `install.sh`
- [X] T017 [US1] Implement atomic binary extraction and placement (`mktemp` + `chmod +x` + `mv`) into `${XDG_BIN_HOME:-$HOME/.local/bin}` in `install.sh`
- [X] T018 [US1] Implement `Shell PATH Block` append-only editor in `install.sh` preserving symlinks (`readlink -f`), permissions, and CRLF/LF line endings with timestamped backup (`cp -p`) per `data-model.md` (`Shell PATH Block`)
- [X] T019 [US1] Implement atomic `Install Manifest` writer in `install.sh` recording `Install Manifest.VERSION`, `Install Manifest.INSTALLED_AT`, `Install Manifest.BIN_DIR`, `Install Manifest.CREATED_FILE`, and `Install Manifest.EDITED_SHELL` at `${XDG_DATA_HOME:-$HOME/.local/share}/yalda-calendar/install-manifest.tsv` per `data-model.md`
- [X] T020 [US1] Implement post-installation plain-language summary (installed files, changed files, backup paths, activation command, version check, uninstall command, help link, and `--shell` note) in `install.sh`

**Checkpoint**: User Story 1 is independently functional and testable (MVP)

---

## Phase 4: User Story 2 - Safe Re-Run, Updates, and Name Conflict Protection (Priority: P1)

**Goal**: Make re-runs idempotent, report old and new versions on update, prevent unintended downgrades, and protect existing unrelated `ycal` commands.

**Independent Test**: Run `install.sh` twice on the same version (no duplicate `PATH` block), run on a newer version (old -> new reported), attempt downgrade without `--version` (refused non-zero), and pre-create an unrelated `ycal` (left untouched while `yalda-calendar` installs).

### Tests for User Story 2

- [X] T021 [P] [US2] Add container test scenarios for second install idempotency, update reporting old/new versions, downgrade refusal, and `ycal` name conflict in `tests/installer/suite.sh`

### Implementation for User Story 2

- [X] T022 [US2] Implement idempotent `Shell PATH Block` detection (`# >>> yalda-calendar initialize >>>`) in `install.sh` so re-runs never duplicate `PATH` entries
- [X] T023 [US2] Implement existing installation version detection, semantic version comparison, old-to-new update reporting, and downgrade refusal without `--version <tag>` in `install.sh`
- [X] T024 [US2] Implement passive `ycal` conflict detection (manifest/binary/PATH check without executing unknown `ycal`) in `install.sh`, installing only `yalda-calendar` and printing alias guidance on conflict

**Checkpoint**: User Stories 1 and 2 both work independently

---

## Phase 5: User Story 3 - Dry-Run, Status Inspection, and Clean Uninstallation (Priority: P1)

**Goal**: Provide `--dry-run`, `--status`, `--uninstall`, and confirmed `--uninstall --purge` with exact manifest-driven cleanup and missing-manifest fallback.

**Independent Test**: Run `--dry-run` (zero disk mutations), `--status` (reads manifest accurately), `--uninstall` (removes binaries, marked `PATH` blocks preserving surrounding content/metadata, and manifest while keeping user config/data), and `--uninstall --purge` (requires explicit `/dev/tty` confirmation even with `--yes`).

### Tests for User Story 3

- [X] T025 [P] [US3] Add container test scenarios for `--dry-run`, `--status`, `--uninstall` (including symlink/CRLF preservation and missing-manifest fallback), and `--uninstall --purge` confirmation in `tests/installer/suite.sh`

### Implementation for User Story 3

- [X] T026 [US3] Implement `--dry-run` execution path in `install.sh` printing the full plan and exiting `0` without downloading archives or modifying local files
- [X] T027 [US3] Implement `--status` command in `install.sh` reading `Install Manifest.VERSION`, `Install Manifest.BIN_DIR`, `Install Manifest.CREATED_FILE`, and `Install Manifest.EDITED_SHELL` per `data-model.md`
- [X] T028 [US3] Implement `--uninstall` command in `install.sh` removing recorded `Install Manifest.CREATED_FILE` entries, stripping `Shell PATH Block` markers in place (preserving permissions, symlinks, line endings, and surrounding lines), removing `install-manifest.tsv`, and handling missing manifests safely
- [X] T029 [US3] Implement `--purge` handling with `--uninstall` in `install.sh`, listing `${XDG_CONFIG_HOME:-$HOME/.config}/yalda-calendar` and `${XDG_DATA_HOME:-$HOME/.local/share}/yalda-calendar` and requiring explicit `/dev/tty` confirmation not bypassed by `--yes`

**Checkpoint**: User Stories 1, 2, and 3 all work independently

---

## Phase 6: User Story 4 - Failure Recovery, Checksum Verification, and Guardrails (Priority: P1)

**Goal**: Ensure root execution, unwritable `HOME`, unsupported architectures, checksum mismatches, and mid-install failures never leave partial state on disk.

**Independent Test**: Verify root execution refusal, unsupported architecture rejection, checksum mismatch abort, and mid-install failure injection triggering full rollback.

### Tests for User Story 4

- [X] T030 [P] [US4] Add container test scenarios for root refusal, unsupported architecture, checksum mismatch abort, and failure-injection rollback in `tests/installer/suite.sh`

### Implementation for User Story 4

- [X] T031 [US4] Harden failure-injection hook/testability and verify complete `Rollback Journal` replay across binary replacement, shell edits, and manifest writes in `install.sh`
- [X] T032 [US4] Verify zero-mutation guarantee on all pre-flight aborts (root, unset/unwritable `HOME`, unsupported OS/arch, missing/mismatched `SHA256SUMS`) in `install.sh`

**Checkpoint**: All 4 user stories are independently functional and verified

---

## Phase 7: Polish & Cross-Cutting Concerns

**Purpose**: Release workflow integration, plain-language documentation, and full cross-distro validation

- [X] T033 Update `.github/workflows/release.yml` to upload `install.sh` as a GitHub Release asset alongside `yalda-calendar-*.tar.gz` and `SHA256SUMS`
- [X] T034 [P] Update `README.md` with plain-language installation instructions (`curl -fsSL https://github.com/um-ellie/yalda-calendar/releases/latest/download/install.sh | sh`), a guide on how to inspect `install.sh` before running it, options reference, and a clear table of what `install.sh` does and does not do
- [X] T035 [P] Check `.gitignore` to ensure any temporary container/test artifacts are ignored while `install.sh` and `tests/installer/` are tracked
- [X] T036 Run `shellcheck -s sh install.sh`, `dash -n install.sh`, `bash -n install.sh`, and execute `tests/installer/run_tests.sh` across Debian, Ubuntu, Fedora, and Arch with `bash`, `zsh`, and `fish`
- [X] T037 Verify Rust quality gates (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`) remain passing with zero warnings

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies — can start immediately
- **Foundational (Phase 2)**: Depends on T001 — BLOCKS all user stories
- **User Stories (Phases 3–6)**: All depend on Foundational (Phase 2) completion
  - Recommended sequential order on `install.sh` to avoid merge conflicts: US1 (Phase 3) → US2 (Phase 4) → US3 (Phase 5) → US4 (Phase 6)
  - Container test tasks (`tests/installer/suite.sh`) can be authored in parallel with or ahead of each story's `install.sh` implementation
- **Polish (Phase 7)**: Depends on Phases 3–6 completion

### Parallel Opportunities

- T002–T006 (container definitions and runner) can all run in parallel
- T013, T021, T025, T030 (test scenario additions) can run in parallel with non-overlapping implementation tasks
- T033, T034, T035 (`.github/workflows/release.yml`, `README.md`, `.gitignore`) can run in parallel

---

## Parallel Example: Setup & Polish

```bash
# Phase 1 parallel container setup:
Task: "Create container test runner script in tests/installer/run_tests.sh"
Task: "Create Debian container definition in tests/installer/containers/Containerfile.debian"
Task: "Create Ubuntu container definition in tests/installer/containers/Containerfile.ubuntu"
Task: "Create Fedora container definition in tests/installer/containers/Containerfile.fedora"
Task: "Create Arch container definition in tests/installer/containers/Containerfile.arch"

# Phase 7 parallel documentation & workflow updates:
Task: "Update .github/workflows/release.yml to upload install.sh"
Task: "Update README.md with plain-language installer docs and does/does-not table"
Task: "Check .gitignore for temporary test artifacts"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1: Setup (`install.sh` skeleton + container harness)
2. Complete Phase 2: Foundational (CLI, output/colors, guards, platform detection, HTTPS/SHA-256, rollback)
3. Complete Phase 3: User Story 1 (plan, `/dev/tty` consent, atomic install, `PATH` append, manifest, summary)
4. **STOP and VALIDATE**: Run `shellcheck`, `dash`/`bash`, and US1 container tests

### Incremental Delivery

1. Add User Story 2 (idempotent re-run, versioned updates, downgrade guard, `ycal` conflict safety) → validate
2. Add User Story 3 (`--dry-run`, `--status`, `--uninstall`, `--purge`) → validate
3. Add User Story 4 (failure-injection rollback and pre-flight abort hardening) → validate
4. Complete Phase 7 (release workflow, `README.md`, `.gitignore`, full 12-combo matrix + Rust checks)

---

## Notes

- `[P]` tasks = different files, no dependencies
- `[US#]` label maps task to its user story for traceability
- Commit after each phase or logical checkpoint
