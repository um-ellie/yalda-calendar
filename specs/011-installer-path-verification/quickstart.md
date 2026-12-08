# Quickstart Validation Guide: Installer PATH Verification & Consent Flow

**Feature**: `011-installer-path-verification`  
**Date**: 2026-12-08

## Prerequisites

- POSIX `sh` (`dash`) and `bash`
- `shellcheck`
- `docker` or `podman` (for full distro + shell container matrix)
- `python3` (for pseudo-terminal `pty` tests)

## Validation Commands

1. **Static analysis & syntax**:
   ```sh
   shellcheck -s sh install.sh
   dash -n install.sh
   bash -n install.sh
   ```

2. **Local isolated test suite (`dash` and `bash`)**:
   ```sh
   dash tests/installer/suite.sh
   bash tests/installer/suite.sh
   ```

3. **Full container matrix (Debian, Ubuntu, Fedora, Arch × bash, zsh, fish)**:
   ```sh
   sh tests/installer/run_tests.sh
   ```

## Key Scenarios Verified

- Pseudo-terminal (`/dev/tty` rw available): consent granted (`y`) -> edits, syntax checks, verifies; consent declined (`n`) -> no edit, prints manual steps + `--setup-path`.
- No controlling terminal (`/dev/tty` rw fails) without `--yes`: explains why prompt was skipped, no edit, prints manual steps + `--setup-path`.
- No controlling terminal with `--yes`: explains why prompt was skipped, edits, syntax checks, verifies.
- System login setup already adding `~/.local/bin`: fresh-session check finds binary, no edit, informs user.
- Injected broken edit: syntax check fails, backup restored automatically, manifest does not record `EDITED_SHELL`, reports `failed and rolled back`.
- Target shell not installed: reports `edited but not verified` with reason, no PATH success claim.
- `--setup-path` on existing install (including `--yes`, `--dry-run`, `--shell`).
- `--dry-run` showing full plan including pre-edit and post-edit checks.
