# Research: Per-User Installer for Yalda Calendar

**Feature**: `009-user-installer`  
**Date**: 2026-12-08

## 1. POSIX `sh` Compatibility & Partial-Download Safety

- **Decision**: Author `install.sh` strictly in POSIX `sh` (`#!/bin/sh`), validate with `shellcheck -s sh`, and execute tests under both `dash` and `bash`. Place all executable logic inside functions, with `main "$@"` as the sole top-level invocation on the final line.
- **Rationale**: Piped execution (`curl -fsSL ... | sh`) streams the script to the shell. If the connection drops mid-stream, `sh` will not invoke `main "$@"` until the final line is read, preventing partial execution. Avoiding bashisms (`[[`, arrays, `local` where non-POSIX—note `dash` supports `local`, though `shellcheck -s sh` warns on `local` SC3043; using function-scoped prefixes or carefully avoiding `local` ensures zero `shellcheck -s sh` warnings!).
- **Alternatives considered**:
  - `bash`-only script: Rejected because minimal Linux containers and Debian/Ubuntu `/bin/sh` (`dash`) may not use `bash` when piped to `sh`.
  - Using `local` variables in `sh`: Rejected because `shellcheck -s sh` flags `local` as non-POSIX (SC3043); prefixing helper variables (e.g., `_yc_...`) achieves clean scoping with zero `shellcheck` warnings.

## 2. HTTPS Downloads, Version Resolution, and Checksum Verification

- **Decision**:
  - Support `curl` (primary) with `wget` fallback, enforcing HTTPS and TLS 1.2+ (`curl --proto '=https' --tlsv1.2 -fsSL` and `wget --https-only --secure-protocol=TLSv1_2 -qO-` / `-qO`).
  - Resolve `--version` (default `latest`) by requesting `https://github.com/um-ellie/yalda-calendar/releases/latest` (capturing the redirect URL's tag segment) or using `https://github.com/um-ellie/yalda-calendar/releases/download/<tag>/...` directly when `--version <tag>` is given.
  - Download `SHA256SUMS` from the same release tag URL, extract the exact SHA-256 hex digest for the selected archive filename `yalda-calendar-<TAG>-<TARGET>.tar.gz`, compute the downloaded archive's SHA-256 via `sha256sum` (or `shasum -a 256` fallback), and abort with non-zero exit if `SHA256SUMS` is missing, the archive entry is missing, or the digest mismatches.
- **Rationale**: Redirect-based `latest` resolution avoids GitHub API rate limits and requires no JSON parser (`jq`/`python3`), while keeping network access strictly limited to `github.com/um-ellie/yalda-calendar/releases/...` with zero telemetry.
- **Alternatives considered**:
  - GitHub REST API (`/repos/.../releases/latest`): Rejected because unauthenticated API calls are rate-limited (60 req/hr per IP) and require JSON parsing in POSIX `sh`.

## 3. Platform & Architecture Detection

- **Decision**: Use `uname -s` and `uname -m` to detect OS (`Linux`) and CPU architecture (`x86_64` / `amd64` -> `x86_64-unknown-linux-gnu`; `aarch64` / `arm64` -> `aarch64-unknown-linux-gnu`). Check if the target archive exists in `SHA256SUMS` (or release assets); if the OS/arch is unsupported or no archive exists in the release for that target, list the supported platforms (`Linux x86_64`, and `Linux aarch64` if published) and exit non-zero without making any changes.
- **Rationale**: Matches `specs/008-automated-github-releases` naming (`yalda-calendar-<TAG>-<TARGET>.tar.gz`) while cleanly handling `aarch64` detection and clear error reporting when an architecture is unsupported or absent from a release.

## 4. `ycal` Name Conflict Detection (Safe & Side-Effect Free)

- **Decision**: Never execute an unknown `ycal` binary on the user's system. Detect conflicts by checking:
  1. Whether `${XDG_BIN_HOME:-$HOME/.local/bin}/ycal` already exists and is NOT recorded in our install manifest (and is not byte-identical to our existing `${XDG_BIN_HOME:-$HOME/.local/bin}/yalda-calendar` if updating).
  2. Whether `command -v ycal` resolves to an executable outside `${XDG_BIN_HOME:-$HOME/.local/bin}` (e.g., `/usr/bin/ycal`).
  If either is true, skip installing `ycal`, install only `yalda-calendar`, warn the user, and print instructions for creating a personal shell alias.
- **Rationale**: Executing an unknown third-party `ycal` with `--version` could have unexpected side effects. Manifest + path + `command -v` checks are completely passive and safe.

## 5. Login Shell Detection & Safe Shell File Editing

- **Decision**:
  - Detect the current user's login shell from the system account database (`getent passwd "$USER"` or `awk -F: -v u="$USER" '$1 == u { print $7 }' /etc/passwd`, falling back to `$SHELL` only if unavailable). Allow `--shell <name>` to override (`bash`, `zsh`, `fish`, `sh`/`dash`/other).
  - Target files:
    - `bash`: `$HOME/.bashrc` if it exists, otherwise `$HOME/.bash_profile`.
    - `zsh`: `${ZDOTDIR:-$HOME}/.zshrc`.
    - `fish`: `${XDG_CONFIG_HOME:-$HOME/.config}/fish/conf.d/yalda-calendar.fish` (dedicated file using `fish_add_path -a <dir>` or `set -gx PATH $PATH <dir>`).
    - Other shells: `$HOME/.profile`.
  - Symlink & metadata preservation:
    - Resolve symlink targets with `readlink -f "$target"` (when the file exists and is a symlink) and inform the user that the symlink target is being edited in place.
    - Create a timestamped backup `<target_real>.bak.<YYYYMMDDTHHMMSS>` with `cp -p`.
    - Detect CRLF vs LF line endings on existing files and append using the matching line ending.
    - Append the marked block (`# >>> yalda-calendar initialize >>>` ... `# <<< yalda-calendar initialize <<<`) using `>>` so inode and permissions are preserved.
    - On `--uninstall`, filter out the marked block into a temp file and write back via `cat "$tmp" > "$target_real"` (preserving inode, permissions, and symlinks), or remove the dedicated `yalda-calendar.fish` file if empty/ours.
- **Rationale**: In-place append and `cat > "$target_real"` preserve file permissions, ownership, symlinks, and line endings without requiring `python3` or `perl`.

## 6. Install Manifest Format & Rollback

- **Decision**: Store the install manifest at `${XDG_DATA_HOME:-$HOME/.local/share}/yalda-calendar/install-manifest.tsv` using a simple tab-separated record format:
  - `VERSION\t<tag>`
  - `INSTALLED_AT\t<ISO-8601 UTC timestamp>`
  - `BIN_DIR\t<path>`
  - `CREATED_FILE\t<path>` (one per binary / dedicated fish file)
  - `EDITED_SHELL\t<target_path>\t<backup_path>` (one per modified shell file)
  Track every mutation in an in-memory/temp rollback journal during execution; if any step fails (via an explicit `fail` handler / `trap`), remove newly created files/temp files, restore any backups (`cat "$backup" > "$target_real"` or `mv`), and print every reverted action.
- **Rationale**: Tab-separated records are trivial to parse in POSIX `sh` (`IFS='	' read -r kind arg1 arg2`), handle spaces in `$HOME` paths cleanly, and require zero external tools.
