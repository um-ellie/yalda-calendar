# Release Workflow & Artifact Contract

**Feature**: `008-automated-github-releases`  
**Date**: 2026-12-07

## 1. Trigger & Gating Contract

- **Trigger Event**: `push` of a Git tag matching `v[0-9]+.[0-9]+.[0-9]+`.
- **Non-Triggering Events**: Branch pushes (`main`, feature branches), pull requests, and non-matching tags MUST NOT create or publish a GitHub Release.
- **Version Consistency Gate**:
  - Extract `Cargo.toml` `[package].version`.
  - Compare against `${GITHUB_REF_NAME#v}`.
  - On mismatch: fail immediately with non-zero exit code; do NOT modify `Cargo.toml`.

## 2. Quality Gate Contract

Before any release is published, the `validate` job MUST pass:
1. `cargo fmt --check`
2. `cargo clippy --all-targets -- -D warnings`
3. `cargo test --locked`

## 3. Build & Packaging Contract

- **Target**: `x86_64-unknown-linux-gnu` only (no ARM64, Windows, or macOS).
- **Build Command**: `cargo build --release --locked --bins --target x86_64-unknown-linux-gnu`
- **Archive Name**: `yalda-calendar-${TAG}-x86_64-unknown-linux-gnu.tar.gz`
- **Archive Contents**:
  - `./yalda-calendar` (executable)
  - `./ycal` (executable)
  - `./LICENSE*`, `./NOTICE*` (only if present in repository root)
- **Archive Verification**: Inspect archive listing (`tar -tzf`) and fail if either `yalda-calendar` or `ycal` is missing.

## 4. Checksum & Publication Contract

- **Checksum File**: `SHA256SUMS` generated via `sha256sum yalda-calendar-${TAG}-x86_64-unknown-linux-gnu.tar.gz > SHA256SUMS` and verified via `sha256sum -c SHA256SUMS`.
- **Release Creation**:
  - Executed only in the final `release` job (`needs: [validate, build]`).
  - Fails if a release for `${TAG}` already exists.
  - Publishes immediately (`draft: false`) with auto-generated release notes (`--generate-notes`) and attaches both `yalda-calendar-${TAG}-x86_64-unknown-linux-gnu.tar.gz` and `SHA256SUMS`.

## 5. Security & Repository Boundary Contract

- Workflow-level permissions: `contents: read`.
- `release` job permissions: `contents: write`.
- Third-party GitHub Actions pinned to immutable 40-character commit SHAs.
- `README.md`, `Cargo.toml`, `Cargo.lock`, `src/`, `data/`, and `tests/` remain untouched.
