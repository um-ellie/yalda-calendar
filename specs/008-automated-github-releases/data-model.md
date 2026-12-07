# Data Model: Automated GitHub Releases

**Feature**: `008-automated-github-releases`  
**Date**: 2026-12-07

## Entities

### 1. Version Tag
- **Description**: A Git tag pushed to the repository that initiates the release pipeline.
- **Attributes**:
  - `tag_name`: String matching `^v[0-9]+\.[0-9]+\.[0-9]+$` (e.g., `v0.1.0`, `v1.0.0`).
  - `semantic_version`: `tag_name` with the leading `v` stripped (e.g., `0.1.0`).
- **Validation Rules**:
  - MUST match `vMAJOR.MINOR.PATCH` strictly (no pre-release suffixes or arbitrary tag names).
  - `semantic_version` MUST equal `package.version` in `Cargo.toml`.

### 2. Release Archive
- **Description**: Compressed tarball containing the compiled Linux `x86_64` executables and any applicable license/notice files.
- **Attributes**:
  - `filename`: `yalda-calendar-<tag_name>-x86_64-unknown-linux-gnu.tar.gz`.
  - `target_triple`: `x86_64-unknown-linux-gnu`.
  - `contents`:
    - `yalda-calendar` (executable binary, `src/main.rs`)
    - `ycal` (executable binary, `src/bin/ycal.rs`)
    - `LICENSE*` / `NOTICE*` (included conditionally if present in repository root)
- **Validation Rules**:
  - Both `yalda-calendar` and `ycal` MUST be present at the root of the archive and built in `--release` mode from the exact tagged commit.
  - MUST NOT contain source code, `target/` build artifacts, temporary files, or `.git` metadata.

### 3. Checksum Manifest (`SHA256SUMS`)
- **Description**: Plain-text SHA-256 integrity manifest covering all finalized release archives.
- **Attributes**:
  - `filename`: `SHA256SUMS`.
  - `entries`: Lines in standard `sha256sum` format: `<64-hex-sha256>  <archive-filename>`.
- **Validation Rules**:
  - Generated only after the archive is finalized.
  - MUST verify cleanly with `sha256sum -c SHA256SUMS`.

### 4. GitHub Release
- **Description**: The published GitHub Release record associated with the triggering `Version Tag`.
- **Attributes**:
  - `tag_name`: Exact `Version Tag` that triggered the workflow.
  - `draft`: `false` (published immediately in the final gated job).
  - `release_notes`: Auto-generated from GitHub commit/PR history (`--generate-notes`).
  - `assets`: `[Release Archive, SHA256SUMS]`.
- **Validation Rules**:
  - Exactly one release per `tag_name` (duplicate triggers must not create duplicate releases).
  - Created only after `validate` and `build` jobs succeed.

## Pipeline State Transitions

```text
[Tag Pushed: vX.Y.Z]
   │
   ▼ (validate job: contents: read)
[Validated: semver == Cargo.toml && fmt && clippy && test]
   │ (if any check fails -> ABORT, no release created)
   ▼ (build job: contents: read)
[Built & Packaged: x86_64-unknown-linux-gnu binaries + .tar.gz + tar-verified]
   │ (if build or archive check fails -> ABORT, no release created)
   ▼ (release job: contents: write)
[Checksummed & Published: SHA256SUMS generated -> GitHub Release published]
```
