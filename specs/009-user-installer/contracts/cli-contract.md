# CLI & Behavior Contract: `install.sh`

**Feature**: `009-user-installer`  
**Date**: 2026-12-08

## Command-Line Interface

```text
install.sh [OPTIONS]
```

| Flag | Argument | Behavior |
|------|----------|----------|
| `--dry-run` | — | Print the full installation/update plan and exit `0` without downloading binaries or modifying any local file. |
| `--yes` | — | Accept shell startup file modification without prompting `/dev/tty`. Does **not** bypass `--uninstall --purge` confirmation. |
| `--no-modify-path` | — | Never edit any shell startup file; install binaries only and print manual `PATH` instructions if needed. |
| `--version <tag>` | `<tag>` | Install a specific release tag (e.g., `v1.0.0`). Permits explicit downgrade when `<tag>` is older than the currently installed version. |
| `--shell <name>` | `<name>` | Override login shell detection (`bash`, `zsh`, `fish`, `sh`/`profile`). |
| `--status` | — | Read the install manifest and print installed version, binary paths, and edited shell files with backup paths. Exit `0` (or non-zero if manifest is missing/uninstalled? Exit `0` with clear "not installed" status message, or non-zero—see exit code rules: clean status report exits `0`). |
| `--uninstall` | — | Remove binaries, marked `PATH` blocks, and manifest recorded in the manifest (or provably ours if manifest is missing). Never deletes user config/data unless `--purge` is also passed and confirmed. |
| `--purge` | — | Must be combined with `--uninstall`. Lists user config/data paths (`${XDG_CONFIG_HOME:-$HOME/.config}/yalda-calendar`, `${XDG_DATA_HOME:-$HOME/.local/share}/yalda-calendar`) and requires explicit interactive confirmation from `/dev/tty` before deleting them. |
| `--help` | — | Print plain-language usage and exit `0`. |

## Exit Codes

- `0`: Successful install, update, dry-run, status check, uninstall, or help output.
- Non-zero (`1`): Root execution refused, unset/unwritable `HOME`, invalid arguments, unsupported OS/architecture, missing/failed download, missing or mismatched SHA-256 checksum, unexpected downgrade without `--version`, or filesystem/rollback error.

## Output & Formatting Contract

- Plain English, calm tone, "what and why" for each step.
- Fits within 80 columns.
- ANSI colors used **only** when stdout is a TTY (`[ -t 1 ]`) and `NO_COLOR` is unset/empty.
- Pre-execution plan printed before any mutation:
  - Target version, download URL, expected SHA-256 checksum
  - Destination directory (`${XDG_BIN_HOME:-$HOME/.local/bin}`)
  - Exact files to be created (`yalda-calendar`, and `ycal` unless conflicted)
  - Exact shell startup file and exact lines to be added (if `PATH` setup is needed and allowed)
- Post-execution summary printed on success:
  - What was installed and where (including old -> new version on update)
  - Which shell files were changed and where their backups live
  - How to activate immediately (new terminal or exact `source` / `export` command)
  - How to check the version (`yalda-calendar --version`)
  - How to uninstall (`--uninstall`) and where to find help (`--help` / README)
