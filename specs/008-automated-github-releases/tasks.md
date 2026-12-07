---

description: "Task list for Automated GitHub Releases for Yalda Calendar"
---

# Tasks: Automated GitHub Releases for Yalda Calendar

**Input**: Design documents from `/specs/008-automated-github-releases/`  
**Prerequisites**: [plan.md](file:///home/ellie/Documents/Projects/yalda-calendar/specs/008-automated-github-releases/plan.md), [spec.md](file:///home/ellie/Documents/Projects/yalda-calendar/specs/008-automated-github-releases/spec.md), [research.md](file:///home/ellie/Documents/Projects/yalda-calendar/specs/008-automated-github-releases/research.md), [data-model.md](file:///home/ellie/Documents/Projects/yalda-calendar/specs/008-automated-github-releases/data-model.md), [release-workflow-contract.md](file:///home/ellie/Documents/Projects/yalda-calendar/specs/008-automated-github-releases/contracts/release-workflow-contract.md), [quickstart.md](file:///home/ellie/Documents/Projects/yalda-calendar/specs/008-automated-github-releases/quickstart.md)

**Tests**: No separate test suite is requested for the CI workflow; validation is performed via Cargo quality gates (`fmt`, `clippy`, `test`), archive content checks, checksum verification, and `quickstart.md` dry-run checks.

**Organization**: Tasks are grouped by user story and priority to enable incremental, verifiable delivery. All CI implementation lives in `.github/workflows/release.yml`; `README.md` and application source files MUST NOT be modified.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., `US1`, `US2`, `US3`, `US4`, `US5`)
- Include exact file paths in descriptions

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Create the GitHub Actions workflow directory and initialize the workflow skeleton with least-privilege permissions and pinned action SHAs.

- [X] T001 Create `.github/workflows/` directory structure per `plan.md` at `.github/workflows/`
- [X] T002 Create base workflow trigger (`push.tags` for `Version Tag.tag_name` in `data-model.md`) and workflow-level `permissions: contents: read` in `.github/workflows/release.yml`
- [X] T003 [P] Resolve immutable 40-character commit SHAs for `actions/checkout`, `dtolnay/rust-toolchain`, `Swatinem/rust-cache`, `actions/upload-artifact`, and `actions/download-artifact` for use in `.github/workflows/release.yml`

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Establish the `validate` job and version-consistency gate that block all downstream build and release jobs.

**⚠️ CRITICAL**: No build or release publication can proceed if this phase's gates fail.

- [X] T004 Configure `validate` job on `ubuntu-22.04` with SHA-pinned `actions/checkout`, stable Rust toolchain (`rustfmt`, `clippy`), and Cargo cache in `.github/workflows/release.yml`
- [X] T005 Implement strict `Version Tag.tag_name` regex check (`^v[0-9]+\.[0-9]+\.[0-9]+$`) and `Version Tag.semantic_version` vs `Cargo.toml` `[package].version` equality check (failing without modifying `Cargo.toml`, per `data-model.md`) in `.github/workflows/release.yml`

**Checkpoint**: Tag trigger, permissions baseline, and version consistency gate are in place.

---

## Phase 3: User Story 1 & 2 - Precompiled Linux `x86_64` Binaries & Predictable Archive (Priority: P1) 🎯 MVP

**Goal**: Compile both `yalda-calendar` and `ycal` in release mode for `x86_64-unknown-linux-gnu` and package them into a verified, predictably named `.tar.gz` archive.

**Independent Test**: Run the release build and packaging steps locally per `quickstart.md` and verify `yalda-calendar-<TAG>-x86_64-unknown-linux-gnu.tar.gz` contains both executable binaries and no source/build artifacts.

- [X] T006 [US1] Implement `build` job (`needs: validate`) on `ubuntu-22.04` running `cargo build --release --locked --bins --target x86_64-unknown-linux-gnu` (`Release Archive.target_triple` in `data-model.md`) in `.github/workflows/release.yml`
- [X] T007 [US2] Stage `Release Archive.contents` (`yalda-calendar`, `ycal`, and conditional `LICENSE*`/`NOTICE*` files in `data-model.md`) in a clean temp directory and create `Release Archive.filename` (`yalda-calendar-<tag_name>-x86_64-unknown-linux-gnu.tar.gz` in `data-model.md`) in `.github/workflows/release.yml`
- [X] T008 [US1] Verify both `yalda-calendar` and `ycal` executables are present inside the tarball via `tar -tzf` and upload the archive as a workflow artifact in `.github/workflows/release.yml`

**Checkpoint**: Validated release binaries are compiled, packaged, and verified for `x86_64-unknown-linux-gnu`.

---

## Phase 4: User Story 5 - Gated Quality Checks (Priority: P1)

**Goal**: Enforce formatting, linting, and automated tests before any release build or publication can proceed.

**Independent Test**: Verify `validate` job runs `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test --locked`, and that `build` and `release` jobs depend on `validate` succeeding.

- [X] T009 [US5] Add `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test --locked` steps to the `validate` job in `.github/workflows/release.yml`

**Checkpoint**: Quality gates block `build` and `release` on any formatting, lint, test, or version failure.

---

## Phase 5: User Story 3 - Release Integrity Verification (`SHA256SUMS`) (Priority: P2)

**Goal**: Generate and verify SHA-256 checksums for the finalized release archive.

**Independent Test**: Download the generated `SHA256SUMS` and `.tar.gz` archive and verify `sha256sum -c SHA256SUMS` passes with zero errors.

- [X] T010 [US3] Download the finalized archive artifact in the `release` job, generate `Checksum Manifest.filename` (`SHA256SUMS`) with `Checksum Manifest.entries` (`sha256sum` format in `data-model.md`), and self-verify with `sha256sum -c SHA256SUMS` in `.github/workflows/release.yml`

**Checkpoint**: Finalized archive has a verified `SHA256SUMS` manifest ready for publication.

---

## Phase 6: User Story 4 - Automated Tag-Driven GitHub Release Publication (Priority: P1)

**Goal**: Publish the GitHub Release immediately in a final least-privilege gated job with auto-generated release notes, the Linux `x86_64` archive, and `SHA256SUMS`.

**Independent Test**: Inspect the `release` job configuration to confirm `needs: [validate, build]`, `permissions: contents: write`, duplicate-release guard, and `gh release create` attaching both assets with `--generate-notes`.

- [X] T011 [US4] Configure `release` job (`needs: [validate, build]`, `permissions: contents: write`) with duplicate-release check (`gh release view`) and immediate `gh release create` (`GitHub Release.tag_name`, `GitHub Release.draft: false`, `GitHub Release.release_notes` via `--generate-notes`, `GitHub Release.assets` in `data-model.md`) in `.github/workflows/release.yml`

**Checkpoint**: Complete tag-driven release pipeline is ready for end-to-end execution.

---

## Phase 7: Polish & Cross-Cutting Verification

**Purpose**: Verify workflow correctness, security hygiene, local dry-run parity, and strict repository boundaries.

- [X] T012 Audit `.github/workflows/release.yml` against `contracts/release-workflow-contract.md` (SHA-pinned actions, least-privilege permissions, no Windows/macOS/ARM64 targets)
- [X] T013 Run `quickstart.md` local quality gates (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --locked`) and local archive/checksum dry-run
- [X] T014 Verify via `git status` and `git diff` that `README.md`, `Cargo.toml`, `Cargo.lock`, `src/`, `data/`, and `tests/` remain completely untouched

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: Starts immediately (`T001` → `T002`, with `T003` parallelizable).
- **Foundational (Phase 2)**: Depends on Setup (`T004` → `T005`).
- **User Stories (Phases 3–6)**: All target `.github/workflows/release.yml` sequentially after Foundational:
  - Phase 3 (`US1` & `US2`): `T006` → `T007` → `T008`
  - Phase 4 (`US5`): `T009` (enhances `validate` job; can be written alongside `T004`/`T005` or right after Phase 3)
  - Phase 5 (`US3`): `T010` (depends on `T008` artifact upload)
  - Phase 6 (`US4`): `T011` (depends on `T009` and `T010`)
- **Polish (Phase 7)**: Depends on all prior phases (`T012` → `T013` → `T014`).

### Implementation Strategy

- **MVP First**: Phases 1–4 + 6 deliver the core automated tag-to-release flow (`validate` → `build` → `release`); Phase 5 adds `SHA256SUMS` integrity verification before final publication.
- **Single-File Discipline**: Because all workflow logic resides in `.github/workflows/release.yml`, edits to that file are ordered sequentially (`T002` → `T004` → `T005` → `T006` → `T007` → `T008` → `T009` → `T010` → `T011`), while `T003` (SHA resolution) can run in parallel with `T001`/`T002`.
