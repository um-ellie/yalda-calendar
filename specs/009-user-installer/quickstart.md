# Quickstart Validation Guide: Per-User Installer

**Feature**: `009-user-installer`  
**Date**: 2026-12-08

## Prerequisites

- `shellcheck`
- `dash` and `bash`
- `docker` or `podman` (for the 4-distro × 3-shell container test matrix)

## 1. Static & Shell Compatibility Checks

```sh
shellcheck -s sh install.sh
dash -n install.sh
bash -n install.sh
```

**Expected**: Zero warnings, zero errors.

## 2. Local Dry-Run & Help Smoke Checks

```sh
sh install.sh --help
sh install.sh --dry-run
```

**Expected**: Output fits within 80 columns, shows the complete plan (version, URL, checksum, destination, files, and shell edits if needed), and creates/modifies zero files.

## 3. Container Test Matrix (4 Distros × 3 Shells × 15 Scenarios)

Run the automated container test suite (using a local mock HTTPS/HTTP or file-backed release server fixture so tests run deterministically offline without hitting GitHub rate limits):

- **Distributions**: Debian, Ubuntu, Fedora, Arch
- **Shells**: `bash`, `zsh`, `fish`
- **Scenarios verified**:
  1. First install (plan shown, `/dev/tty` consent, binaries + manifest + backup + PATH block)
  2. Second install (idempotent, no duplicate PATH block)
  3. Update (reports old and new versions; refuses downgrade without `--version`)
  4. `--dry-run` (zero changes)
  5. `--no-modify-path` (binaries installed, shell file untouched)
  6. Non-interactive without `--yes` (binaries installed, manual instructions printed, shell file untouched)
  7. `PATH` already set (no shell prompt or edit)
  8. `ycal` name conflict (leaves existing `ycal` untouched, installs `yalda-calendar`, explains alias)
  9. Unsupported architecture (lists supported platforms, exits non-zero, zero changes)
  10. Checksum mismatch (aborts before installing, zero changes)
  11. Failure injection (full rollback removes partial files and restores backups)
  12. `--status` (displays version, paths, and shell edits from manifest)
  13. `--uninstall` (removes binaries, marked PATH blocks, and manifest; preserves rest of shell file, permissions, symlinks, line endings, and user settings/data)
  14. `--uninstall --purge` (lists user data paths and requires explicit confirmation even with `--yes`)
  15. Running as `root` (refuses and exits non-zero with zero changes)
