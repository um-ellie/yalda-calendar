---

description: "Task list for Concise CLI Help & Man Pages"
---

# Tasks: Concise CLI Help & Man Pages

**Input**: Design documents from `specs/012-cli-help-manpages/`
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `contracts/cli-help-contract.md`, `quickstart.md`

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., US1, US2, US3, US4)
- Include exact file paths in descriptions

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Verify baseline tests and prepare directory structure for man pages

- [x] T001 Verify baseline `cargo test`, `cargo clippy --all-targets -- -D warnings`, and `cargo fmt --check` pass before edits
- [x] T002 Create `man/` directory at repository root for hand-written Unix manual pages

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Introduce `HelpTopic` and `SubcommandHelp` routing in the hand-written CLI parser without changing any existing flag, alias, or exit-code behavior

**⚠️ CRITICAL**: No user story help-text work can begin until this phase is complete

- [x] T003 Define `HelpTopic` and `SubcommandHelp` enums (per `data-model.md` `HelpTopic` and `SubcommandHelp`) and update `CliCommand::Help(HelpTopic)` in `src/cli/args.rs`
- [x] T004 Update `parse_args` and `parse_compact_or_mode_flags` in `src/cli/args.rs` to route `-h` to `HelpTopic::Short`, `--help` and `help` to `HelpTopic::Long`, and `help <subcommand>` / `<subcommand> -h` / `<subcommand> --help` to `HelpTopic::Subcommand(...)` without altering any other parsing or exit-code behavior
- [x] T005 Update `execute_command_with_tty` in `src/cli/mod.rs` (and re-exports if needed) to dispatch `CliCommand::Help(topic)` to the corresponding hand-written help text function

**Checkpoint**: Foundation ready — all help variants route cleanly with zero new dependencies

---

## Phase 3: User Story 1 - Quick-Reference Short Help (`-h`) (Priority: P1) 🎯 MVP

**Goal**: Provide a concise, ~20-line (<= 22 lines) English short help (`-h`) for both `ycal` and `yalda-calendar`

**Independent Test**: Run `ycal -h | wc -l` and `yalda-calendar -h | wc -l` and verify both output <= 22 lines containing all required sections and final line `See 'man ycal' for more.`

### Implementation for User Story 1

- [x] T006 [US1] Implement `short_help_text()` in `src/cli/args.rs` matching `contracts/cli-help-contract.md` (<= 22 lines: one-line description, two-line Usage, Commands with aliases, common options `-j`, `-g`, `-3`, `-y`, `-e`, `-f`, `--json`, `-h`, `-V`, two short examples, final line `See 'man ycal' for more.`)
- [x] T007 [US1] Update unit tests in `src/cli/args.rs` and integration tests in `tests/cli_oneshot.rs` to assert `-h` line count <= 22 and presence of required sections for both `ycal` and `yalda-calendar`

**Checkpoint**: User Story 1 (`-h`) is complete and independently testable

---

## Phase 4: User Story 2 - Complete Grouped Long Help (`--help`) (Priority: P2)

**Goal**: Provide complete grouped `--help` output organized under `Mode`, `Layout`, `Calendar`, `Range`, and `Other`, with one-line explanations including `dual`, `merged`, and `single` layouts

**Independent Test**: Run `ycal --help` and verify all 5 option groups and every supported flag appear with clear one-line descriptions

### Implementation for User Story 2

- [x] T008 [US2] Implement `long_help_text()` in `src/cli/args.rs` with `Mode`, `Layout`, `Calendar`, `Range`, and `Other` option groups, Commands with aliases, Examples, and `See 'man ycal' for more.`
- [x] T009 [US2] Add unit/integration assertions in `src/cli/args.rs` and `tests/cli_oneshot.rs` verifying `--help` and `help` contain all 5 groups and `dual`/`merged`/`single` layout explanations

**Checkpoint**: User Story 2 (`--help`) is complete and independently testable

---

## Phase 5: User Story 3 - Subcommand-Specific Help (Priority: P2)

**Goal**: Provide dedicated `--help` (and `-h`) output for `events`, `month`, `convert`, `today`, `full`, and their short aliases (`e`, `m`, `t`, `f`)

**Independent Test**: Run `ycal events --help`, `ycal month --help`, `ycal convert --help`, `ycal today --help`, and `ycal full --help` and verify each shows only its own usage and valid options

### Implementation for User Story 3

- [x] T010 [US3] Implement `subcommand_help_text(sub: SubcommandHelp)` in `src/cli/args.rs` for `Events`, `Month`, `Convert`, `Today`, and `Full` per `contracts/cli-help-contract.md`
- [x] T011 [US3] Add unit/integration tests in `src/cli/args.rs` and `tests/cli_oneshot.rs` verifying `--help` and `-h` on all 5 subcommands and their aliases (`e`, `m`, `t`, `f`)

**Checkpoint**: User Story 3 (subcommand `--help`) is complete and independently testable

---

## Phase 6: User Story 4 - Manual Pages & Installer Integration (Priority: P3)

**Goal**: Author hand-written `man/ycal.1` and `man/yalda-calendar.1`, bundle them in releases, and install/uninstall them cleanly in `install.sh`

**Independent Test**: Validate `man -l man/ycal.1` (and `mandoc -Tlint man/ycal.1` if available), run `install.sh --dry-run`, install and verify `man ycal` and `man yalda-calendar` both open the same content, and verify `--uninstall` removes them

### Implementation for User Story 4

- [x] T012 [P] [US4] Write complete hand-written English manual page in `man/ycal.1` covering all options, `dual`/`merged`/`single` layouts, "last conflicting flag wins" rule, command aliases, `ycal` vs. `yalda-calendar` default difference, date targets, examples, files, and exit status codes
- [x] T013 [P] [US4] Write redirect manual page `.so man1/ycal.1` in `man/yalda-calendar.1`
- [x] T014 [P] [US4] Update `.github/workflows/release.yml` to copy `man/ycal.1` and `man/yalda-calendar.1` into the release archive staging directory
- [x] T015 [US4] Update `install.sh` to install `ycal.1` and `yalda-calendar.1` to `${XDG_DATA_HOME:-${HOME}/.local/share}/man/man1` (from local `man/` or extracted release archive), show them in plan/`--dry-run`, record them in `install-manifest.tsv` for `--uninstall`, and verify `man ycal` and `man yalda-calendar` when `man` is available
- [x] T016 [US4] Add installer test coverage in `tests/installer/run_tests.sh` verifying man page installation, `--dry-run` output, `man ycal` / `man yalda-calendar` resolution, and `--uninstall` cleanup

**Checkpoint**: User Story 4 (man pages & installer) is complete and independently testable

---

## Phase 7: Polish & Cross-Cutting Concerns

**Purpose**: Documentation hygiene (Constitution Section X), content audit (Section III), and final verification outputs

- [x] T017 Update `README.md` to document the new `-h` / `--help` / subcommand `--help` behavior and man page installation (`~/.local/share/man/man1` for user installs, `/usr/local/share/man/man1` for system/package installs)
- [x] T018 Run full verification suite (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `tests/installer/run_tests.sh`, `man -l man/ycal.1`, `mandoc -Tlint man/ycal.1` if available, and capture all required outputs from `quickstart.md`)

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: Starts immediately.
- **Foundational (Phase 2)**: Depends on Phase 1 — blocks US1, US2, US3.
- **User Stories 1–3 (Phases 3–5)**: All depend on Phase 2 (`HelpTopic` routing in `src/cli/args.rs`); best executed sequentially since they edit `src/cli/args.rs` and `tests/cli_oneshot.rs`.
- **User Story 4 (Phase 6)**: `T012`, `T013`, `T014` can run in parallel with Phases 2–5; `T015` depends on `T012`/`T013`; `T016` depends on `T015`.
- **Polish (Phase 7)**: Depends on Phases 3–6.

### Parallel Opportunities

- `T012` (`man/ycal.1`), `T013` (`man/yalda-calendar.1`), and `T014` (`.github/workflows/release.yml`) can all be authored in parallel.

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1 + Phase 2 (Foundational `HelpTopic` routing).
2. Complete Phase 3 (US1: `-h` short help <= 22 lines).
3. Validate `ycal -h | wc -l` and `yalda-calendar -h | wc -l`.

### Incremental Delivery

1. Phase 4 (US2: grouped `--help`).
2. Phase 5 (US3: subcommand `--help`).
3. Phase 6 (US4: `man/ycal.1`, `man/yalda-calendar.1`, `install.sh`, `release.yml`, installer tests).
4. Phase 7 (Polish: `README.md` sync, full `cargo` + `man` + `install.sh` verification).
