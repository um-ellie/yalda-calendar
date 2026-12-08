# Quickstart Validation Guide: Release Pipeline

**Feature**: `010-verified-release-pipeline`  
**Date**: 2026-12-08

## Local Verification

1. **Workflow YAML & Security Audit**:
   - Confirm zero `.deb`, `apt-get`, `dpkg`, or `sudo` commands in `.github/workflows/release.yml`.
   - Confirm every `uses:` action is pinned to a 40-character commit SHA.
   - Confirm every job specifies explicit minimal `permissions:`.
2. **Installer & Rust Gates**:
   ```sh
   tests/installer/run_tests.sh
   cargo fmt --check
   cargo clippy --all-targets -- -D warnings
   cargo test
   ```
3. **Tag-Triggered End-to-End Verification (on GitHub)**:
   - Push a matching `vX.Y.Z` tag and verify `validate` → `build` (x86_64 + aarch64 musl) → `release` (archives, `SHA256SUMS`, `install.sh`, attestations) → `smoke-test` (`ycal --version` matches tag).
   - Verify `gh attestation verify <archive> --repo um-ellie/yalda-calendar` succeeds.
