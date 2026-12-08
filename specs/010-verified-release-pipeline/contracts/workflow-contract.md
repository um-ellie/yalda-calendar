# Workflow Contract: `.github/workflows/release.yml`

**Feature**: `010-verified-release-pipeline`  
**Date**: 2026-12-08

## Job Graph & Permissions

| Job | Needs | Permissions | Purpose |
|-----|-------|-------------|---------|
| `validate` | — | `contents: read` | Tag/Cargo.toml version check, Rust fmt/clippy/test, `shellcheck`, `tests/installer/run_tests.sh` |
| `build` | `validate` | `contents: read` | Matrix build for `x86_64-unknown-linux-musl` (`ubuntu-22.04`) and `aarch64-unknown-linux-musl` (`ubuntu-24.04-arm`), package `.tar.gz` with binaries, license, and `README.txt` |
| `release` | `validate`, `build` | `contents: write`, `id-token: write`, `attestations: write` | Generate/verify `SHA256SUMS`, attest archives, publish GitHub Release with archives + `SHA256SUMS` + `install.sh` and structured release notes |
| `smoke-test` | `release` | `{}` (none) | Clean container downloads published `install.sh`, installs with `--yes` into temp `HOME`, asserts `ycal --version` matches tag |

## Release Notes Contract

Generated release body MUST include:
- Release version (`<TAG>`)
- One-line install command (`curl -fsSL https://github.com/um-ellie/yalda-calendar/releases/latest/download/install.sh | sh`)
- Full `SHA256SUMS` checksum block
- Provenance verification command (`gh attestation verify <archive> --repo um-ellie/yalda-calendar`)
- Auto-generated changelog notes (`--generate-notes`)
