# Research: Verified Multi-Architecture Release Pipeline

**Feature**: `010-verified-release-pipeline`  
**Date**: 2026-12-08

## 1. Static `musl` Builds Without `apt-get` or `root`

- **Decision**: Build `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl` using Rust's self-contained `musl` targets (`rustup target add <target>`). Because `yalda-calendar` uses only pure-Rust crates (`chrono`, `crossterm`, `ratatui`, `serde`, `toml`, `unicode-width`) with zero C `-sys` dependencies, `x86_64-unknown-linux-musl` links natively on `ubuntu-22.04`, and `aarch64-unknown-linux-musl` links natively on `ubuntu-24.04-arm` (or via `rust-lld` without installing any `.deb` or system packages). Using a matrix of `{ target: x86_64-unknown-linux-musl, os: ubuntu-22.04 }` and `{ target: aarch64-unknown-linux-musl, os: ubuntu-24.04-arm }` requires zero `sudo`, zero `apt-get`, and zero cross-compilers.
- **Rationale**: The specification explicitly prohibits `.deb`, system-package installation, and root-requiring steps anywhere in the workflow. Native `ubuntu-24.04-arm` + `ubuntu-22.04` runners with `rustup target add` satisfy this 100%.
- **Alternatives considered**:
  - `cross` or `apt-get install musl-tools gcc-aarch64-linux-gnu`: Rejected because `apt-get` requires `sudo`/root and installs `.deb` system packages.

## 2. Quality Gate Scope (Pre-Build & Pre-Publish)

- **Decision**: The `validate` job runs before `build` and `release`, executing:
  1. Semantic tag vs `Cargo.toml` `package.version` check (`vMAJOR.MINOR.PATCH`).
  2. `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --locked`.
  3. `shellcheck -s sh install.sh`, `dash -n install.sh`, `bash -n install.sh`.
  4. `tests/installer/run_tests.sh` (which runs the 15-scenario suite and, when `docker`/`podman` is available on the runner, builds and runs the Debian, Ubuntu, Fedora, and Arch × `bash`, `zsh`, `fish` container matrix).
- **Rationale**: `ubuntu-22.04` GitHub-hosted runners include `shellcheck`, `dash`, `bash`, and `docker` preinstalled without needing `apt-get` or `sudo`.

## 3. Build Provenance Attestations & Pinned Actions

- **Decision**: Use `actions/attest-build-provenance@e8998f949152b193b063cb0ec769d69d929409be` (`v2.4.0`) in the `release` job (with `permissions: contents: write, id-token: write, attestations: write`) on `dist/yalda-calendar-*.tar.gz`, and include the exact verification command in the generated release notes:
  `gh attestation verify yalda-calendar-<TAG>-<TARGET>.tar.gz --repo um-ellie/yalda-calendar`
- **Rationale**: All other jobs keep `contents: read` only; only the `release` job receives `contents: write`, `id-token: write`, and `attestations: write`, and `smoke-test` has `permissions: {}` (no write or token permissions needed).

## 4. `install.sh` Alignment with `musl` Targets

- **Decision**: Update `install.sh` so that for Linux `x86_64` and `aarch64`, it prefers `*-unknown-linux-musl` if present in `SHA256SUMS` and falls back to `*-unknown-linux-gnu` if present, keeping full backward compatibility with both `gnu` and `musl` releases.
- **Rationale**: Ensures `install.sh` published alongside `musl` archives selects the right archive automatically and passes the post-publish container smoke test.

## 5. Post-Publish Clean Container Smoke Test

- **Decision**: Add a `smoke-test` job (`needs: [release]`, `permissions: {}`) that runs inside a clean `debian:bookworm-slim` container (`container: debian:bookworm-slim` or `docker run --rm`), downloads `https://github.com/${GITHUB_REPOSITORY}/releases/download/${TAG}/install.sh`, installs with `--yes` into a temporary `HOME` directory, runs `ycal --version`, and asserts the output matches `${TAG#v}`.
- **Rationale**: Verifies the live published GitHub Release assets (`install.sh`, archive, and `SHA256SUMS`) end-to-end in a fresh container without any repository checkout.
