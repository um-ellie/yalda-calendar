# Research: Automated GitHub Releases for Yalda Calendar

**Feature**: `008-automated-github-releases`  
**Date**: 2026-12-07

## 1. Workflow Trigger & Semantic Version Validation

- **Decision**: Trigger the release workflow only on `push.tags` matching `v[0-9]+.[0-9]+.[0-9]+`, and enforce an exact regex check (`^v[0-9]+\.[0-9]+\.[0-9]+$`) plus a strict equality check against `Cargo.toml`'s `package.version` (stripped of the leading `v`).
- **Rationale**: GitHub Actions `tags` glob patterns (`v[0-9]+.[0-9]+.[0-9]+`) filter out branch pushes, pull requests, and non-version tags at trigger time, while an explicit regex + `Cargo.toml` comparison step catches edge cases (such as `v1.0.0-rc1` or tag/manifest drift) before any release is created.
- **Alternatives considered**:
  - `workflow_dispatch` only: Rejected because it requires manual UI triggering rather than automated tag-push releases (FR-001).
  - Auto-bumping `Cargo.toml` during release: Rejected because FR-004 explicitly forbids modifying `Cargo.toml` during release execution.

## 2. Target Platform, Runner Selection & Linking

- **Decision**: Build `x86_64-unknown-linux-gnu` natively on an `ubuntu-22.04` GitHub-hosted `x86_64` runner using `cargo build --release --locked --target x86_64-unknown-linux-gnu`.
- **Rationale**:
  - Per clarification Q2, only `x86_64-unknown-linux-gnu` is targeted (Linux ARM64, Windows, and macOS are excluded).
  - Native compilation on an `x86_64` Linux runner avoids cross-compilation complexity.
  - Using `ubuntu-22.04` (glibc 2.35) rather than `ubuntu-24.04` (glibc 2.39) provides broader runtime compatibility across older supported Linux distributions without changing the `-gnu` target triple.
  - All `Cargo.toml` dependencies (`chrono`, `crossterm`, `ratatui`, `serde`, `toml`, `unicode-width`) are pure Rust crates with no external C/system library dependencies.
- **Alternatives considered**:
  - `ubuntu-latest` (`ubuntu-24.04`): Higher minimum `glibc` requirement for end users.
  - `x86_64-unknown-linux-musl`: Explicitly not selected per clarification Q2.

## 3. Quality Gates & Release Build Verification

- **Decision**: Run a dedicated `validate` job before building/packaging that checks version consistency, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test --locked`. In the `build` job, compile both `yalda-calendar` and `ycal` in release mode (`--bins --release --locked --target x86_64-unknown-linux-gnu`), package them, and verify archive contents via `tar -tzf`.
- **Rationale**: Separating `validate` -> `build` -> `release` ensures fast feedback on lint/test/version failures and prevents any release job from running if validation or packaging fails.
- **Alternatives considered**:
  - Single monolithic job: Harder to isolate `contents: write` permissions to only the final publication step (FR-014).

## 4. Packaging & Checksum Manifest

- **Decision**: Stage `yalda-calendar`, `ycal`, and any existing `LICENSE*` / `NOTICE*` files in a clean staging directory, archive with `tar -czf yalda-calendar-${TAG}-x86_64-unknown-linux-gnu.tar.gz -C <staging> .`, verify both executables exist inside the tarball, and generate `SHA256SUMS` using `sha256sum yalda-calendar-*.tar.gz > SHA256SUMS` (verified with `sha256sum -c SHA256SUMS`).
- **Rationale**: Staging in a clean directory guarantees no source code, `target/` artifacts, or temporary files leak into the archive (FR-009). Conditional copying of `LICENSE*`/`NOTICE*` handles the current absence of license files in the repo while remaining forward-compatible.
- **Alternatives considered**:
  - Archiving directly from `target/x86_64-unknown-linux-gnu/release/`: Risks accidentally including build metadata or `.d` files.

## 5. GitHub Release Creation & Security Posture

- **Decision**: Use a 3-job workflow (`validate` -> `build` -> `release`) where:
  - Top-level workflow permissions are `contents: read`.
  - Only the final `release` job requests `permissions: contents: write`.
  - The `release` job uses the GitHub CLI (`gh release create "$TAG" ... --generate-notes`) preinstalled on GitHub-hosted runners, passing `GH_TOKEN: ${{ secrets.GITHUB_TOKEN }}`.
  - All third-party GitHub Actions (`actions/checkout`, `actions/upload-artifact`, `actions/download-artifact`, toolchain/cache actions) are pinned to immutable 40-character commit SHAs.
- **Rationale**:
  - Using preinstalled `gh release create` minimizes third-party action surface area (NFR-004, FR-014).
  - Running `gh release create` only in the final job after `needs: [validate, build]` guarantees immediate publication with zero incomplete/draft-leaked releases (clarification Q1, FR-013).
  - Guarding against duplicate releases: `gh release view "$TAG"` or failing cleanly if a release already exists prevents accidental overwrites.
- **Alternatives considered**:
  - Third-party release actions (e.g., `softprops/action-gh-release`): Adds an unnecessary external action dependency when `gh` CLI is already built into GitHub runners.
