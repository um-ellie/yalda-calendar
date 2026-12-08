# Feature Specification: Verified Multi-Architecture Release Pipeline

**Feature Branch**: `010-verified-release-pipeline`  
**Created**: 2026-12-08  
**Status**: Draft  
**Input**: User description: "Update the tag-triggered GitHub release automation of Yalda Calendar so that every release ships portable static Linux x86_64 and aarch64 binaries, SHA256SUMS, install.sh, build provenance attestations, full quality gates (Rust + shellcheck + installer container tests), least-privilege pinned workflow security, and a post-publish container smoke test, with zero .deb or system-package steps."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Portable Verified Multi-Arch Release Assets (Priority: P1)

As a user installing Yalda Calendar with the one-line command on any Linux distribution (`x86_64` or `aarch64`), I want every GitHub Release to ship statically linked portable binaries, matching `SHA256SUMS`, and the matching `install.sh` script so my installation works out of the box without distribution-specific glibc issues or `.deb` packages.

**Why this priority**: The per-user installer (`install.sh`) depends on portable `x86_64` and `aarch64` archives, accurate `SHA256SUMS`, and `install.sh` being published together on every release.

**Independent Test**: Can be tested by triggering the release workflow on a test tag and verifying the published GitHub Release contains `yalda-calendar-<TAG>-x86_64-unknown-linux-musl.tar.gz`, `yalda-calendar-<TAG>-aarch64-unknown-linux-musl.tar.gz`, `SHA256SUMS`, and `install.sh`, with each archive containing `yalda-calendar`, `ycal`, applicable license files, and a short README pointer.

**Acceptance Scenarios**:

1. **Given** a matching version tag `vX.Y.Z` is pushed, **When** the release pipeline succeeds, **Then** the GitHub Release contains portable statically linked archives for both `x86_64` and `aarch64`, a `SHA256SUMS` covering every archive, and `install.sh`.
2. **Given** `releases/latest/download/install.sh`, **When** a user runs the one-line install command, **Then** it downloads `install.sh` from the newest release and installs that release's matching architecture archive by default.
3. **Given** any workflow definition or job in the pipeline, **When** audited, **Then** zero `.deb`, system-package, or root-requiring steps exist anywhere in the workflow.

---

### User Story 2 - Full Quality Gate & Version Consistency Before Publish (Priority: P1)

As a project maintainer, I want a version mismatch or any failure in Rust formatting, linting, tests, `shellcheck`, or the installer container test suite to block building or publishing so broken or misversioned releases are never shipped.

**Why this priority**: Catching regressions before release creation protects end users from broken binaries or broken installer scripts.

**Independent Test**: Can be tested by pushing a tag that mismatches `Cargo.toml` (verifying immediate failure before building) and by verifying the validation job executes Rust checks, `shellcheck` on `install.sh`, and the installer container test matrix before the publish job is allowed to run.

**Acceptance Scenarios**:

1. **Given** a pushed tag `v1.2.3` when `Cargo.toml` specifies `1.2.2`, **When** the workflow starts, **Then** the version check fails with a clear message before any build or publish step runs.
2. **Given** any failure in formatting, clippy, Rust tests, `shellcheck` on `install.sh`, or the installer container test suite, **When** the validation gate runs, **Then** nothing is published.

---

### User Story 3 - Provenance Attestation & Trustworthy Release Notes (Priority: P1)

As a security-conscious user, I want every release archive to have GitHub build provenance attestations and clear release notes containing the one-line install command, version, checksums, and attestation verification command so I can independently verify what I downloaded.

**Why this priority**: Build provenance attestations and transparent release notes let users verify that archives were built directly from this repository's tagged workflow without external signing keys.

**Independent Test**: Can be tested on a published release by inspecting the release body for the install command, version, checksum list, and `gh attestation verify` command, and running `gh attestation verify` against the downloaded archive.

**Acceptance Scenarios**:

1. **Given** a published release, **When** a user views the release notes, **Then** the description includes the one-line install command, the release version, the `SHA256SUMS` list, and the exact `gh attestation verify` command.
2. **Given** a downloaded release archive, **When** a user runs `gh attestation verify` against the repository, **Then** GitHub's artifact attestation confirms the archive was built by this repository's workflow.

---

### User Story 4 - Post-Publish Clean Container Smoke Test & Least-Privilege Security (Priority: P1)

As a project maintainer, I want a final smoke-test job to install the just-published release via `install.sh --yes` inside a clean container and verify `ycal --version` matches the tag, while every workflow job runs with minimal permissions and pinned action hashes.

**Why this priority**: Verifying the live published release end-to-end catches asset naming, upload, or checksum bugs immediately after publication, and least-privilege pinned actions protect the release supply chain.

**Independent Test**: Can be tested by inspecting all jobs in the workflow for minimal per-job permissions and 40-character commit-hash-pinned actions, and observing the smoke-test job download the published `install.sh` and archive into a clean container, install with `--yes` in a temporary home directory, and assert `ycal --version` matches the tag.

**Acceptance Scenarios**:

1. **Given** a newly published release, **When** the smoke-test job runs in a clean container, **Then** it downloads `install.sh` from the published release, installs with `--yes` into a temporary home directory, runs `ycal --version`, and verifies the output matches the release tag (failing loudly if it does not).
2. **Given** the workflow configuration, **When** reviewed, **Then** every job declares minimal least-privilege permissions, every third-party action is pinned to a full commit hash, and no secrets are printed in logs.

---

### Edge Cases

- **Static musl linking for `x86_64` and `aarch64`**: Cross-compiling `aarch64-unknown-linux-musl` on an `x86_64` runner (or building natively on an ARM64 runner) must produce self-contained static binaries with zero dynamic `glibc` dependency.
- **Missing `LICENSE` file in repository**: If `LICENSE*` or `NOTICE*` files are absent at release time, packaging should still succeed cleanly while including any present license files and the short README pointer.
- **Installer compatibility with `musl` target names**: `install.sh` must recognize and select the `*-unknown-linux-musl` archives published by this pipeline (while retaining compatibility with `*-unknown-linux-gnu` if needed).
- **Smoke-test failure after publish**: If the post-publish smoke test fails, the workflow must fail loudly so maintainers are alerted immediately that the release assets or `install.sh` are broken.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The release workflow MUST trigger on semantic version tags (`v*.*.*`) and MUST verify that the tag matches `package.version` in `Cargo.toml` before any build step runs, failing clearly on mismatch.
- **FR-002**: The workflow MUST NOT contain any `.deb`, system-package, or root-requiring steps anywhere.
- **FR-003**: Before building or publishing, the workflow MUST pass a full quality gate covering: Rust formatting, Clippy with zero warnings, all Rust tests, `shellcheck` on `install.sh`, and the installer container test suite defined in `specs/009-user-installer`.
- **FR-004**: The workflow MUST build portable, statically linked Linux binaries (`musl` targets preferred) for both `x86_64` and `aarch64`.
- **FR-005**: Each target archive MUST use a predictable name including the tag and target (`yalda-calendar-<TAG>-<TARGET>.tar.gz`) and MUST contain both `yalda-calendar` and `ycal` binaries, applicable license files (if present), and a short README pointer.
- **FR-006**: The workflow MUST generate `SHA256SUMS` covering every archive and verify all checksums before publishing.
- **FR-007**: The workflow MUST create build provenance attestations for all release archives using GitHub's artifact attestation capability.
- **FR-008**: The workflow MUST publish a single GitHub Release containing the target archives, `SHA256SUMS`, and `install.sh`, with release notes including the one-line install command, the version, the checksum list, and the `gh attestation verify` command.
- **FR-009**: Every job in the workflow MUST declare minimal least-privilege permissions, MUST pin all third-party actions to full commit hashes, and MUST NOT print secrets in logs.
- **FR-010**: A final smoke-test job MUST run after publication in a clean container, download the just-published `install.sh` and matching archive, install with `--yes` into a temporary home directory, run `ycal --version`, and assert the output equals the release tag.

### Key Entities

- **Release Archive**: Predictably named `.tar.gz` bundle (`yalda-calendar-<TAG>-<TARGET>.tar.gz`) for static Linux `x86_64` and `aarch64` targets containing `yalda-calendar`, `ycal`, license files, and a short README pointer.
- **Provenance Attestation**: GitHub build provenance attestation bound to each release archive's SHA-256 digest, verifiable via `gh attestation verify`.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Pushing a valid tag produces one GitHub Release containing both `x86_64` and `aarch64` static archives, `SHA256SUMS`, `install.sh`, and verifiable build provenance attestations.
- **SC-002**: Pushing a mismatched tag fails the workflow in the pre-build version check with zero builds or releases created.
- **SC-003**: 100% of third-party actions in the workflow are pinned to full 40-character commit hashes and 100% of jobs declare minimal least-privilege permissions.
- **SC-004**: The post-publish smoke-test job passes in a clean container, confirming `ycal --version` matches the published tag.

## Assumptions

- Out of scope: publishing to external package registries, Windows and macOS builds, and code signing with external keys.
- `install.sh` (from `specs/009-user-installer`) will be updated if needed so its Linux target selection prefers/matches the static `*-unknown-linux-musl` archives published by this pipeline.
