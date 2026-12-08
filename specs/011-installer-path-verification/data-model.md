# Data Model: Installer PATH Verification & Consent Flow

**Feature**: `011-installer-path-verification`  
**Date**: 2026-12-08

## 1. Install Manifest (`install-manifest.tsv`)

**Location**: `${XDG_STATE_HOME:-$HOME/.local/state}/yalda-calendar/install-manifest.tsv`  
**Format**: Tab-separated key-value records (`RECORD_TYPE<TAB>FIELD1[<TAB>FIELD2]`).

| Record Type | Fields | Description | Lifecycle Rule |
|-------------|--------|-------------|----------------|
| `VERSION` | `version` | Installed release tag (e.g., `v0.1.0`) | Written on install; preserved on `--setup-path` |
| `INSTALLED_AT` | `utc_iso8601` | Timestamp of installation | Written on install; preserved on `--setup-path` |
| `BIN_DIR` | `dir_path` | Absolute directory containing `yalda-calendar` | Read by `--setup-path` and `--status` |
| `CREATED_FILE` | `file_path` | Files created by installer (binaries, or newly created `config.fish`) | Recorded for `--uninstall`; newly created shell file recorded only after syntax check passes |
| `EDITED_SHELL` | `shell_file`, `backup_path` | Existing shell file modified + its backup path | Recorded **only after** marker uniqueness and syntax check pass; never recorded on rollback |

## 2. Marked PATH Block

**Delimiters**:
- Start marker: `# >>> yalda-calendar initialize >>>`
- End marker: `# <<< yalda-calendar initialize <<<`

**Shell Variants** (zero extra leading spaces when printed for manual copy-paste):

- **POSIX / bash / zsh**:
  ```sh
  # >>> yalda-calendar initialize >>>
  case ":$PATH:" in
    *":<BIN_DIR>:"*) ;;
    *) export PATH="$PATH:<BIN_DIR>" ;;
  esac
  # <<< yalda-calendar initialize <<<
  ```
- **fish**:
  ```fish
  # >>> yalda-calendar initialize >>>
  if not contains "<BIN_DIR>" $PATH
      set -gx PATH $PATH "<BIN_DIR>"
  end
  # <<< yalda-calendar initialize <<<
  ```

**Invariant**: After any edit, both start and end markers MUST appear **exact count = 1** in the target shell file.

## 3. PATH Verification State Machine

```text
[Start PATH Step]
   │
   ├─ --no-modify-path? ──► SKIPPED (manual/existing)
   │
   ├─ On current PATH? ───► ALREADY_ON_PATH (no edit)
   │
   ├─ Fresh-session check finds installed binary?
   │     └─ YES ──────────► FRESH_SESSION_FOUND (no edit; tell user new terminal/login picks it up)
   │
   ├─ Consent Check (/dev/tty rw open vs --yes)
   │     ├─ No TTY & no --yes ──► SKIPPED_NO_TTY (explain why; print manual steps + --setup-path)
   │     ├─ TTY & declined ─────► DECLINED (print manual steps + --setup-path)
   │     └─ Consented or --yes ─► [Backup & Append Marker Block]
   │                                    │
   │                                    ├─ Marker count != 1 OR Syntax check fails
   │                                    │     └─► Restore backup / remove created file
   │                                    │     └─► Outcome: "failed and rolled back"
   │                                    │
   │                                    └─ Syntax check passes (or shell missing -> skip syntax)
   │                                          └─► Record in manifest
   │                                          └─► Re-run fresh-session check
   │                                                ├─ Found ──► Outcome: "verified"
   │                                                └─ Not found / timeout / shell missing
   │                                                      └─► Outcome: "edited but not verified" (+ reason)
```

## 4. Terminal & Consent State

| `/dev/tty` rw open | `--yes` | Prompt Shown? | Explanation Printed | Shell Edit Allowed? |
|--------------------|---------|---------------|---------------------|---------------------|
| Succeeds | `0` | Yes | None | Only if user answers `y`/`yes` |
| Succeeds | `1` | No | `"Skipping confirmation because --yes was given."` | Yes |
| Fails | `1` | No | `"Skipping confirmation because --yes was given (no terminal available)."` | Yes |
| Fails | `0` | No | `"Skipping confirmation because no terminal is available to ask you, and --yes was not given."` | No (print manual steps + `--setup-path`) |
