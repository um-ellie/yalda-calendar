# Data Model: Per-User Installer for Yalda Calendar

**Feature**: `009-user-installer`  
**Date**: 2026-12-08

## Entities

### 1. Install Manifest (`install-manifest.tsv`)

Stored at `${XDG_DATA_HOME:-$HOME/.local/share}/yalda-calendar/install-manifest.tsv`.

| Record Kind | Fields | Description |
|-------------|--------|-------------|
| `VERSION` | `tag` (e.g., `v1.0.0`) | Currently installed release tag. |
| `INSTALLED_AT` | `iso_utc` (e.g., `2026-12-08T12:50:00Z`) | UTC timestamp of installation or last update. |
| `BIN_DIR` | `path` | Resolved binary installation directory (`${XDG_BIN_HOME:-$HOME/.local/bin}`). |
| `CREATED_FILE` | `path` | Each file created by the installer (e.g., `yalda-calendar`, `ycal`, `yalda-calendar.fish`). |
| `EDITED_SHELL` | `target_path`, `backup_path` | Each existing shell startup file edited, paired with its timestamped backup path. |

**Validation & Lifecycle Rules**:
- Written atomically (temporary file then `mv`) only after binary installation and any consented shell configuration succeed.
- Updated on re-run/upgrade: preserves `EDITED_SHELL` entries from prior runs if the shell file still contains the marked block, and records any new `EDITED_SHELL` or `CREATED_FILE` entries.
- Deleted by `--uninstall` after all recorded binaries, marked shell blocks, and dedicated `fish/conf.d` files have been removed.

### 2. Shell PATH Block

A delimited, idempotent configuration block appended to the user's shell startup file (or created as `${XDG_CONFIG_HOME:-$HOME/.config}/fish/conf.d/yalda-calendar.fish` for `fish`).

- **POSIX shells (`bash`, `zsh`, `profile`)**:
  ```sh
  # >>> yalda-calendar initialize >>>
  case ":$PATH:" in
    *":${BIN_DIR}:"*) ;;
    *) export PATH="${PATH}:${BIN_DIR}" ;;
  esac
  # <<< yalda-calendar initialize <<<
  ```
- **Fish (`fish`)**:
  ```fish
  # >>> yalda-calendar initialize >>>
  fish_add_path -a "${BIN_DIR}"
  # <<< yalda-calendar initialize <<<
  ```
  (Note: `${BIN_DIR}` is expanded to the concrete path when written, or uses `$HOME/.local/bin` / `${XDG_BIN_HOME}` consistently with the plan.)

**State Transitions**:
- `Absent` -> `Present` (on install with consent when `BIN_DIR` is not on `PATH`; preceded by timestamped backup).
- `Present` -> `Present` (on re-run/update; idempotent check detects `# >>> yalda-calendar initialize >>>` and skips duplication).
- `Present` -> `Absent` (on `--uninstall` or rollback; removes only lines between `# >>> yalda-calendar initialize >>>` and `# <<< yalda-calendar initialize <<<` inclusive, preserving surrounding file content, permissions, symlinks, and line endings).

### 3. Rollback Journal (Transient)

In-session temporary record tracking mutations made during the current run:
- Created directories/files (e.g., staged binaries or `yalda-calendar.fish`)
- Replaced binaries (previous binary backup path if updating)
- Edited shell files (`target_real_path`, `backup_path`)

If any step fails, rollback replays the journal in reverse order: restores backups, removes newly created files, removes temporary working directory, and prints each reverted item.
