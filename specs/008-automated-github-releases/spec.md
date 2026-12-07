# Feature Specification: Automated GitHub Releases for Yalda Calendar

**Feature Branch**: `008-automated-github-releases`  
**Created**: 2026-12-07  
**Status**: Draft  
**Input**: User description: "Automated GitHub Releases for Yalda Calendar: automated, reliable, and maintainable GitHub Release pipeline for Linux x86_64 and Linux ARM64 producing precompiled `yalda-calendar` and `ycal` binaries, `SHA256SUMS`, version consistency checks, CI quality gates, least-privilege permissions, and strict preservation of `README.md` and application source code."

## Clarifications

### Session 2026-12-07

- Q: When all quality checks, builds, and archive verifications pass, should the GitHub Release be published immediately by the final gated job, or created as a draft first? → A: Publish immediately in a final gated job only after all checks, builds, and checksums succeed (Option A).
- Q: Which exact Linux target triples should the release pipeline build for `x86_64` and `ARM64`? → A: Build `x86_64-unknown-linux-gnu` only and drop Linux ARM64 (Option C).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Downloading Precompiled Linux Binaries (Priority: P1)

As a Linux user, I want to download precompiled Yalda Calendar binaries (`yalda-calendar` and `ycal`) directly from GitHub Releases so that I can run the terminal application immediately without installing Rust, Cargo, or any build dependencies.

**Why this priority**: Providing ready-to-run binaries is the primary purpose of this feature and unlocks adoption for Linux terminal users who do not have a Rust development environment.

**Independent Test**: Can be tested by downloading the release archive for a published version tag, extracting it on a Linux system without Rust/Cargo installed, and running `./yalda-calendar --version` and `./ycal --version`.

**Acceptance Scenarios**:

1. **Given** a published GitHub Release for tag `v1.0.0`, **When** a Linux user downloads the archive matching their architecture and extracts it, **Then** both `yalda-calendar` and `ycal` executables are present and runnable without Rust or Cargo installed.
2. **Given** an extracted release archive, **When** the user inspects its contents, **Then** only the two executables (and applicable project license/notice files if present in the repository) are included—no source code, build directories, or temporary files.

---

### User Story 2 - Predictable Linux x86_64 Release Archive (Priority: P1)

As a Linux `x86_64` user, I want to download a clearly named archive for my architecture (`x86_64-unknown-linux-gnu`) so that I can identify and run the correct executable files on my machine.

**Why this priority**: Predictable, target-qualified archive naming prevents confusion about platform compatibility and enables reliable automated verification.

**Independent Test**: Can be tested by inspecting the GitHub Release assets for a tag and verifying a predictably named `.tar.gz` archive exists for `x86_64-unknown-linux-gnu` containing valid executables for that architecture.

**Acceptance Scenarios**:

1. **Given** a release for tag `v1.0.0`, **When** a user views the release assets, **Then** an archive named `yalda-calendar-v1.0.0-x86_64-unknown-linux-gnu.tar.gz` is directly downloadable.
2. **Given** the `x86_64-unknown-linux-gnu` archive, **When** inspected, **Then** it contains both `yalda-calendar` and `ycal` compiled in release mode for `x86_64-unknown-linux-gnu`.

---

### User Story 3 - Release Integrity Verification (Priority: P2)

As a Linux user, I want SHA-256 checksums published alongside the release archives so that I can verify the integrity and authenticity of my download before executing the binaries.

**Why this priority**: Checksums protect users against corrupted downloads and tampering, which is standard practice for binary distribution.

**Independent Test**: Can be tested by downloading all release `.tar.gz` archives and `SHA256SUMS` from a release and running `sha256sum -c SHA256SUMS` to confirm every archive passes verification.

**Acceptance Scenarios**:

1. **Given** a published release with Linux archives, **When** a user downloads the `SHA256SUMS` file and the archives, **Then** `SHA256SUMS` contains an unambiguous SHA-256 entry for every downloadable archive in the release.
2. **Given** `SHA256SUMS` and the unmodified archives, **When** verified with standard SHA-256 tooling, **Then** all checksums match with zero errors.

---

### User Story 4 - Automated Tag-Driven Maintainer Release Workflow (Priority: P1)

As a project maintainer, I want pushing a semantic version Git tag (e.g., `v1.0.0`) to automatically validate, build, package, checksum, and publish a GitHub Release so that I do not have to perform manual builds or uploads.

**Why this priority**: Automation eliminates human error, ensures consistent builds from tagged source revisions, and reduces release overhead to a single tag push.

**Independent Test**: Can be tested by pushing a matching `vMAJOR.MINOR.PATCH` tag (where `Cargo.toml` version equals `MAJOR.MINOR.PATCH`) and observing that a single GitHub Release is created with all expected assets and auto-generated release notes.

**Acceptance Scenarios**:

1. **Given** `Cargo.toml` has version `1.0.0`, **When** a maintainer pushes Git tag `v1.0.0`, **Then** the release pipeline runs automatically and creates exactly one GitHub Release for `v1.0.0` with auto-generated release notes, all Linux archives, and `SHA256SUMS`.
2. **Given** a maintainer pushes commits to an ordinary branch (e.g., `main`) or opens a pull request, **When** CI runs, **Then** no GitHub Release is created or published.

---

### User Story 5 - Gated Release Publication on Quality Checks (Priority: P1)

As a project maintainer, I want failed formatting, linting, tests, version checks, or target builds to block release publication so that users never receive an incomplete or broken release.

**Why this priority**: Publishing a partial or failing release erodes user trust and can distribute broken or misversioned binaries.

**Independent Test**: Can be tested by triggering the workflow with a version mismatch (e.g., tag `v1.0.1` while `Cargo.toml` is `0.1.0`), or with a failing test/lint check, and verifying the workflow fails before creating or publishing a GitHub Release.

**Acceptance Scenarios**:

1. **Given** a pushed tag `v1.0.0` when `Cargo.toml` specifies `version = "0.1.0"`, **When** the release pipeline runs, **Then** the version consistency check fails and no GitHub Release is published.
2. **Given** any failure in formatting (`cargo fmt --check`), linting (`cargo clippy --all-targets -- -D warnings`), unit/integration tests (`cargo test`), or either Linux target build, **When** the release pipeline runs, **Then** release creation is prevented and no partial release is published.

---

### Edge Cases

- **Version tag mismatch**: Pushing `v1.2.3` when `Cargo.toml` has `version = "1.2.2"` MUST fail the pipeline without modifying `Cargo.toml` and without publishing a release.
- **Non-release tags or branch pushes**: Pushing a branch (`main`, feature branches), opening a pull request, or pushing a tag that does not match `vMAJOR.MINOR.PATCH` MUST NOT trigger release publication.
- **Target build failure**: If the `x86_64-unknown-linux-gnu` build fails, the pipeline MUST NOT publish a release.
- **Missing binary in archive**: If either `yalda-calendar` or `ycal` is missing from a packaged archive during verification, the pipeline MUST fail before release publication.
- **Missing license/notice files**: Currently, the repository root contains no `LICENSE` or `NOTICE` file and `Cargo.toml` has no `license` field; packaging MUST succeed cleanly today and automatically include `LICENSE*` / `NOTICE*` files if added to the repository in the future.
- **Re-running or re-triggering for an existing tag**: Duplicate tag triggers MUST NOT produce duplicate releases for the same tag.
- **Runtime `glibc` compatibility**: Binaries built against `*-unknown-linux-gnu` dynamically link against `glibc`; if built on a newer Linux runner image, older Linux distributions with an older `glibc` version may encounter loader version errors unless built on an appropriately older baseline runner or cross-toolchain.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The release pipeline MUST trigger automatically when a Git tag matching semantic versioning `vMAJOR.MINOR.PATCH` (e.g., `v1.0.0`, `v1.1.0`, `v2.0.0`) is pushed.
- **FR-002**: The release pipeline MUST NOT publish releases on ordinary branch pushes or pull requests.
- **FR-003**: The release pipeline MUST validate the project before building or publishing, running at minimum:
  - `cargo fmt --check`
  - `cargo clippy --all-targets -- -D warnings`
  - `cargo test`
- **FR-004**: The release pipeline MUST verify that the pushed Git tag version (stripping the leading `v`) matches the `package.version` field in `Cargo.toml`, failing immediately on mismatch without modifying `Cargo.toml`.
- **FR-005**: The release pipeline MUST build both existing Cargo binary targets (`yalda-calendar` from `src/main.rs` and `ycal` from `src/bin/ycal.rs`) in release mode from the exact tagged source revision.
- **FR-006**: The release pipeline MUST support Linux `x86_64` (`x86_64-unknown-linux-gnu`) exclusively using native compilation.
- **FR-007**: The release pipeline MUST NOT build or publish Windows, macOS, Linux ARM64, or other non-`x86_64-unknown-linux-gnu` binaries.
- **FR-008**: The release pipeline MUST package the supported Linux target into a `.tar.gz` archive using the predictable naming pattern `yalda-calendar-<TAG>-<TARGET>.tar.gz` (for example, `yalda-calendar-v1.0.0-x86_64-unknown-linux-gnu.tar.gz`).
- **FR-009**: Each archive MUST contain both `yalda-calendar` and `ycal` executables, plus any applicable project license/notice files if present in the repository, and MUST exclude source code, `target/` build directories, temporary files, and unrelated repository content.
- **FR-010**: The release pipeline MUST verify that both expected executables (`yalda-calendar` and `ycal`) exist inside each generated archive before finalizing.
- **FR-011**: After all archives are finalized, the release pipeline MUST generate a single `SHA256SUMS` file containing unambiguous SHA-256 checksums for all release `.tar.gz` archives.
- **FR-012**: The release pipeline MUST create exactly one GitHub Release associated with the triggering Git tag, attach all Linux archives and `SHA256SUMS` as directly downloadable assets, and generate release notes automatically from GitHub history.
- **FR-013**: The release pipeline MUST gate GitHub Release creation behind all validation, build, packaging, and archive-verification jobs so that no release is published if any mandatory step fails. Releases MUST be published immediately in a single final gated job only after all checks, builds, archive verifications, and `SHA256SUMS` succeed, ensuring zero manual intervention while guaranteeing no incomplete release is ever visible.
- **FR-014**: The release pipeline MUST follow GitHub Actions least-privilege security practices: use repository-provided `GITHUB_TOKEN` permissions (`contents: read` for validation/build jobs, `contents: write` scoped strictly to the final release-publishing job), avoid unnecessary secrets or PATs, avoid executing untrusted pull-request code in a privileged release context, and pin third-party GitHub Actions to immutable commit SHAs.
- **FR-015**: The feature MUST be implemented exclusively through CI/CD configuration (such as `.github/workflows/`), leaving `README.md` byte-for-byte unchanged and leaving all application source code, functionality, and Cargo package structure unmodified.

### Non-Functional Requirements

- **NFR-001**: The release process MUST be fully automated end-to-end once a maintainer pushes a valid `vMAJOR.MINOR.PATCH` tag.
- **NFR-002**: Build, packaging, and checksum generation MUST be deterministic and maintainable.
- **NFR-003**: Release asset names MUST be predictable and unambiguous across versions and architectures.
- **NFR-004**: The pipeline MUST minimize unnecessary dependencies, external services, and workflow complexity.
- **NFR-005**: The workflow MUST be clearly structured and easy for future maintainers to understand and extend.
- **NFR-006**: Failed validation or build jobs MUST never leave a publicly visible incomplete release.
- **NFR-007**: End users MUST be able to download and run the distributed binaries on supported Linux terminals without installing Rust or Cargo.
- **NFR-008**: Distribution MUST target Linux exclusively.

### Key Entities

- **Version Tag**: A Git tag matching `vMAJOR.MINOR.PATCH` that triggers the release pipeline and defines the release version (must match `Cargo.toml` `package.version`).
- **Release Archive**: A target-specific `.tar.gz` bundle (`yalda-calendar-<TAG>-<TARGET>.tar.gz`) containing `yalda-calendar`, `ycal`, and applicable license/notice files if present.
- **Checksum Manifest (`SHA256SUMS`)**: A plain-text file listing SHA-256 digests and exact archive filenames for all archives in the release.
- **GitHub Release**: The published release record bound to the exact Version Tag, containing auto-generated release notes, all Release Archives, and `SHA256SUMS`.

### Scope Boundaries & Exclusions

- **Included**: GitHub Actions workflow(s) and supporting CI configuration under `.github/` (e.g., `.github/workflows/`).
- **Strictly Excluded**:
  - Any modification to `README.md` (in English or Persian), including download instructions, release badges, workflow explanations, or release links. *(Note: This explicit feature constraint takes precedence over general `README.md` update rules for this CI/CD-only change, as no application CLI/TUI behavior is altered.)*
  - Any modification to application source code (`src/`), `Cargo.toml`, `Cargo.lock`, `data/`, or `tests/`.
  - Windows, macOS, Linux ARM64 (`aarch64`), or other non-`x86_64-unknown-linux-gnu` build targets.
  - Publishing to `crates.io`, Homebrew, APT, RPM, Chocolatey, Scoop, Docker registries, or creating install/auto-update scripts.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Pushing a valid `vMAJOR.MINOR.PATCH` tag produces a complete GitHub Release with the Linux `x86_64` archive and `SHA256SUMS` automatically with zero manual intervention.
- **SC-002**: 100% of published releases contain both `yalda-calendar` and `ycal` executables in every architecture archive, verified prior to publication.
- **SC-003**: 100% of published release archives pass `sha256sum -c SHA256SUMS` verification.
- **SC-004**: 100% of failed quality checks (`fmt`, `clippy`, `test`), version mismatches, or target build failures result in zero publicly published releases.
- **SC-005**: End users on supported Linux systems can download, extract, and execute both `yalda-calendar` and `ycal` with zero Rust or Cargo dependencies installed.
- **SC-006**: `README.md` and all application source files remain 100% byte-for-byte unchanged.

### Acceptance Criteria

- **AC-001**: Pushing a valid version tag (`vMAJOR.MINOR.PATCH`) starts the release workflow.
- **AC-002**: An ordinary branch push or pull request does not create a GitHub Release.
- **AC-003**: The workflow validates formatting (`cargo fmt --check`), linting (`cargo clippy --all-targets -- -D warnings`), and tests (`cargo test`).
- **AC-004**: Both executables (`yalda-calendar` and `ycal`) are built in release mode for Linux `x86_64` (`x86_64-unknown-linux-gnu`).
- **AC-005**: Each supported architecture receives a correctly named downloadable `.tar.gz` archive.
- **AC-006**: Every archive contains both expected executables (`yalda-calendar` and `ycal`).
- **AC-007**: Every archive has a corresponding valid SHA-256 checksum in `SHA256SUMS`.
- **AC-008**: The GitHub Release contains all required archives and `SHA256SUMS`, with auto-generated release notes.
- **AC-009**: The release tag version matches `Cargo.toml` `package.version`.
- **AC-010**: Any mandatory build, version-check, or validation failure prevents release publication.
- **AC-011**: Release jobs use least-privilege permissions and pin third-party actions to commit SHAs.
- **AC-012**: `README.md` remains byte-for-byte unchanged.
- **AC-013**: No application source code or application functionality is modified.
- **AC-014**: No Windows or macOS artifacts are generated or published.

## Assumptions

- **Repository State Observed**:
  - `Cargo.toml` defines `name = "yalda-calendar"`, `version = "0.1.0"`, `edition = "2021"`, and two binary targets: `yalda-calendar` (`src/main.rs`) and `ycal` (`src/bin/ycal.rs`).
  - Dependencies in `Cargo.toml` (`chrono`, `crossterm`, `ratatui`, `serde`, `toml`, `unicode-width`) are pure Rust crates with no external C/system library dependencies (such as OpenSSL or SQLite).
  - No `.github/` directory currently exists in the repository.
  - No `LICENSE` or `NOTICE` file currently exists in the repository root, and `Cargo.toml` does not declare a `license` field; archives will include license/notice files conditionally if present.
- **Target Scope**: Only Linux `x86_64` (`x86_64-unknown-linux-gnu`) is targeted; Linux ARM64 (`aarch64`) was explicitly excluded during specification clarification.
- **Draft vs. Immediate Publication**: The pipeline publishes the GitHub Release immediately in a single final gated job only after all validation, build, archive-verification, and `SHA256SUMS` steps succeed. This keeps the release workflow 100% automated on tag push while guaranteeing no incomplete or empty release is ever publicly visible.
- **Runtime Compatibility Limitation**: Using `*-unknown-linux-gnu` targets dynamically links against `glibc` on the build runner. Binaries built on newer Ubuntu runners may require an equivalent or newer `glibc` on the user's Linux machine; building on an older supported Ubuntu runner image (or documenting minimum `glibc` compatibility) mitigates this without changing target triples.
