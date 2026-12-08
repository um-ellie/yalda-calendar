---

description: "Task list for Verified Multi-Architecture Release Pipeline"
---

# Tasks: Verified Multi-Architecture Release Pipeline

**Input**: Design documents from `/specs/010-verified-release-pipeline/`  
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `contracts/workflow-contract.md`, `quickstart.md`

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (`[US1]`, `[US2]`, `[US3]`, `[US4]`)
- Every task includes exact file paths

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Prepare installer target alignment and release workflow baseline

- [X] T001 Review existing workflow structure in `.github/workflows/release.yml` and ensure zero `.deb`, system-package, or `sudo`/root steps exist
- [X] T002 [P] Update `install.sh` target selection to prefer static `*-unknown-linux-musl` archives with `*-unknown-linux-gnu` fallback for Linux `x86_64` and `aarch64`
- [X] T003 [P] Add `musl` target selection test coverage in `tests/installer/suite.sh`

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Establish least-privilege top-level workflow configuration and pinned action references

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

- [X] T004 Configure top-level `on.push.tags` (`v*.*.*`), `concurrency`, and minimal default `permissions: contents: read` in `.github/workflows/release.yml`

**Checkpoint**: Foundation ready — user story implementation can now begin

---

## Phase 3: User Story 1 - Portable Verified Multi-Arch Release Assets (Priority: P1) 🎯 MVP

**Goal**: Build static `musl` archives for `x86_64` and `aarch64` containing `yalda-calendar`, `ycal`, license files, and a short README pointer, and publish them with `SHA256SUMS` and `install.sh`.

**Independent Test**: Verify `.github/workflows/release.yml` defines a matrix build for `x86_64-unknown-linux-musl` (`ubuntu-22.04`) and `aarch64-unknown-linux-musl` (`ubuntu-24.04-arm`), packages `yalda-calendar`, `ycal`, `LICENSE*`/`NOTICE*`, and `README.txt`, generates/verifies `SHA256SUMS`, and uploads archives, `SHA256SUMS`, and `install.sh`.

- [X] T005 [US1] Implement `build` matrix job for `x86_64-unknown-linux-musl` (`ubuntu-22.04`) and `aarch64-unknown-linux-musl` (`ubuntu-24.04-arm`) using `rustup target add` without `apt-get` or `sudo` in `.github/workflows/release.yml`
- [X] T006 [US1] Package `yalda-calendar-<TAG>-<TARGET>.tar.gz` containing `yalda-calendar`, `ycal`, `LICENSE*`/`NOTICE*`, and a short `README.txt` pointer, and verify archive contents in `.github/workflows/release.yml` per `data-model.md` (`Release Archive`)
- [X] T007 [US1] Generate and verify `SHA256SUMS` covering all target archives and upload archives, `SHA256SUMS`, and `install.sh` in the `release` job in `.github/workflows/release.yml` per `data-model.md` (`Checksum Manifest`)

**Checkpoint**: Multi-arch static `musl` release packaging and asset publishing are configured

---

## Phase 4: User Story 2 - Full Quality Gate & Version Consistency Before Publish (Priority: P1)

**Goal**: Ensure tag/Cargo.toml version check, Rust quality gates, `shellcheck`, and installer container tests block building and publishing on any failure.

**Independent Test**: Verify `validate` job runs before `build` and `release`, checks tag vs `Cargo.toml` version, runs `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --locked`, `shellcheck -s sh install.sh`, `dash -n install.sh`, `bash -n install.sh`, and `tests/installer/run_tests.sh`.

- [X] T008 [US2] Implement tag-to-`Cargo.toml` version check and Rust quality gate (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --locked`) in `validate` job in `.github/workflows/release.yml`
- [X] T009 [US2] Add `shellcheck -s sh install.sh`, `dash -n install.sh`, `bash -n install.sh`, and `tests/installer/run_tests.sh` execution to `validate` job in `.github/workflows/release.yml`

**Checkpoint**: Full pre-build and pre-publish quality gate is enforced

---

## Phase 5: User Story 3 - Provenance Attestation & Trustworthy Release Notes (Priority: P1)

**Goal**: Generate GitHub build provenance attestations for release archives and include install command, version, checksums, and verification command in release notes.

**Independent Test**: Verify `release` job uses `actions/attest-build-provenance@e8998f949152b193b063cb0ec769d69d929409be` with `id-token: write` and `attestations: write`, and `gh release create` formats release notes with the one-line install command, version, `SHA256SUMS`, and `gh attestation verify` command.

- [X] T010 [US3] Add `actions/attest-build-provenance@e8998f949152b193b063cb0ec769d69d929409be` step for `dist/yalda-calendar-*.tar.gz` in `release` job in `.github/workflows/release.yml` per `data-model.md` (`Provenance Attestation`)
- [X] T011 [US3] Update `gh release create` release notes generation in `.github/workflows/release.yml` to include the one-line install command, version, `SHA256SUMS` block, `gh attestation verify` command, and `--generate-notes` per `contracts/workflow-contract.md`

**Checkpoint**: Provenance attestations and structured release notes are configured

---

## Phase 6: User Story 4 - Post-Publish Clean Container Smoke Test & Least-Privilege Security (Priority: P1)

**Goal**: Run a post-publish smoke test in a clean container and enforce minimal permissions and full SHA pinning across all workflow jobs.

**Independent Test**: Verify `smoke-test` job (`needs: [release]`, `permissions: {}`) runs in a clean container, downloads published `install.sh`, installs with `--yes` in a temporary `HOME`, and asserts `ycal --version` matches the tag; verify all actions use 40-char SHAs and all jobs have minimal permissions.

- [X] T012 [US4] Implement `smoke-test` job (`needs: [release]`, `permissions: {}`) in `.github/workflows/release.yml` using a clean container to download published `install.sh`, install with `--yes` into a temporary `HOME`, and assert `ycal --version` matches `${GITHUB_REF_NAME#v}`
- [X] T013 [US4] Audit `.github/workflows/release.yml` to confirm 100% of `uses:` actions are pinned to full 40-character commit SHAs, all jobs declare minimal `permissions:`, no secrets are printed, and zero `.deb`/system-package/root steps exist

**Checkpoint**: All 4 user stories are implemented and security-audited

---

## Phase 7: Polish & Cross-Cutting Concerns

**Purpose**: Update documentation with attestation verification and run all local validation gates

- [X] T014 [P] Update `README.md` with release verification instructions (`SHA256SUMS` and `gh attestation verify`)
- [X] T015 [P] Check `.gitignore` for any new generated or temporary artifacts
- [X] T016 Run `tests/installer/run_tests.sh`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test`

---

## Dependencies & Execution Order

- **Setup (Phase 1)**: T001–T003 can run in parallel
- **Foundational (Phase 2)**: T004 depends on T001
- **User Stories (Phases 3–6)**: Sequential edits to `.github/workflows/release.yml` (US1 → US2 → US3 → US4)
- **Polish (Phase 7)**: T014–T015 in parallel, followed by T016 validation
