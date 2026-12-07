# Quickstart: Validating Automated GitHub Releases

**Feature**: `008-automated-github-releases`  
**Date**: 2026-12-07

## 1. Local Pre-Release Quality Verification

Run the exact quality checks enforced by the release pipeline before tagging:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --locked
```

Verify `Cargo.toml` version matches the intended tag (e.g., `0.1.0` for `v0.1.0`):

```bash
grep -E '^version\s*=' Cargo.toml
```

## 2. Local Release Build, Archive & Checksum Dry Run

Build both binaries in release mode for `x86_64-unknown-linux-gnu`:

```bash
cargo build --release --locked --bins --target x86_64-unknown-linux-gnu
```

Stage, archive, and verify contents and checksums in a temporary directory:

```bash
TAG="v$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n1)"
TARGET="x86_64-unknown-linux-gnu"
ARCHIVE="yalda-calendar-${TAG}-${TARGET}.tar.gz"
STAGE_DIR="$(mktemp -d)"

cp "target/${TARGET}/release/yalda-calendar" "target/${TARGET}/release/ycal" "${STAGE_DIR}/"
tar -czf "${STAGE_DIR}/${ARCHIVE}" -C "${STAGE_DIR}" yalda-calendar ycal
tar -tzf "${STAGE_DIR}/${ARCHIVE}"
(cd "${STAGE_DIR}" && sha256sum "${ARCHIVE}" > SHA256SUMS && sha256sum -c SHA256SUMS)
rm -rf "${STAGE_DIR}"
```

## 3. End-to-End GitHub Release Verification

1. Ensure `Cargo.toml` `version` matches the target tag (e.g., `0.1.0` -> `v0.1.0`).
2. Push the tag: `git tag v0.1.0 && git push origin v0.1.0`.
3. Observe GitHub Actions workflow completes `validate`, `build`, and `release` jobs without errors.
4. Verify the published GitHub Release `v0.1.0` contains:
   - `yalda-calendar-v0.1.0-x86_64-unknown-linux-gnu.tar.gz`
   - `SHA256SUMS`
   - Auto-generated release notes
5. Download both files on a Linux `x86_64` machine, run `sha256sum -c SHA256SUMS`, extract the archive, and run `./yalda-calendar --version` and `./ycal --version`.
