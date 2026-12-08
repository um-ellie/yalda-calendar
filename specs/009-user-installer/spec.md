# Feature Specification: Per-User Installer for Yalda Calendar

**Feature Branch**: `009-user-installer`  
**Created**: 2026-12-08  
**Status**: Draft  
**Input**: User description: "Per-user POSIX shell installer `install.sh` published with every GitHub Release for `um-ellie/yalda-calendar`, providing transparent, consent-based, reversible, rootless installation, updates, status reporting, and uninstallation."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - First-Time Transparent Per-User Installation (Priority: P1)

As a Linux user, I want to install Yalda Calendar using a single command without root privileges, review a clear plan of what will happen before any changes are made, and explicitly approve any shell configuration edit so that my system remains under my control.

**Why this priority**: This is the primary entry point for end users who want to install Yalda Calendar quickly and safely without building from source.

**Independent Test**: Can be tested in a clean Linux container (with `bash`, `zsh`, or `fish`) where the install directory is not yet on `PATH` by running the installer with an interactive terminal, confirming the plan is shown before any file is created, approving the `PATH` change, and verifying `yalda-calendar --version` and `ycal --version` work in a new shell session.

**Acceptance Scenarios**:

1. **Given** a supported Linux system where Yalda Calendar is not installed and `${XDG_BIN_HOME:-$HOME/.local/bin}` is not on `PATH`, **When** the user runs the installer interactively and approves the shell file change, **Then** the installer displays the full plan (version, download URL, checksum, destination, files to create, and exact shell file and lines to add) before making changes, verifies the SHA-256 checksum, installs `yalda-calendar` and `ycal` atomically, backs up the shell startup file, appends the install directory to the end of `PATH`, writes an install manifest, and prints a complete plain-language summary.
2. **Given** an interactive run where the user declines the shell file edit (or a run with `--no-modify-path`), **When** installation completes, **Then** both `yalda-calendar` and `ycal` are installed and runnable by path, no shell startup file is modified, and the summary explains how to add the directory to `PATH` manually.
3. **Given** a non-interactive run (no terminal available on `/dev/tty`) without `--yes`, **When** `PATH` setup would otherwise be needed, **Then** the installer installs the binaries without editing any shell startup file and prints the exact line and target file for manual setup.
4. **Given** an environment where `${XDG_BIN_HOME:-$HOME/.local/bin}` is already on `PATH`, **When** the user runs the installer, **Then** no shell startup file prompt or edit occurs and the binaries are installed directly.

---

### User Story 2 - Safe Re-Run, Updates, and Name Conflict Protection (Priority: P1)

As a returning Linux user, I want re-running the installer to update my installation cleanly without duplicating `PATH` entries, protect against accidental downgrades, and never overwrite an unrelated `ycal` command on my system.

**Why this priority**: Users routinely re-run one-line installers to update software; idempotency, downgrade protection, and command-name safety prevent broken shells and data loss.

**Independent Test**: Can be tested by running the installer twice against the same version (verifying no duplicate `PATH` block), running it against a newer version (verifying old and new versions are reported), attempting a downgrade without `--version` (verifying refusal), and pre-creating an unrelated `ycal` executable (verifying `ycal` is untouched while `yalda-calendar` is installed).

**Acceptance Scenarios**:

1. **Given** Yalda Calendar is already installed with a marked `PATH` block, **When** the user runs the installer again, **Then** the marked `PATH` block is not duplicated.
2. **Given** an older version of Yalda Calendar is installed, **When** the user runs the installer for a newer release, **Then** the installer updates the binaries and reports both the previous version and the new version.
3. **Given** a newer version is installed, **When** the user runs the installer for an older release without explicitly passing `--version <tag>`, **Then** the installer refuses to downgrade and exits non-zero without changing the installed binaries.
4. **Given** a command or file named `ycal` already exists on the user's system and does not belong to Yalda Calendar, **When** the user runs the installer, **Then** `ycal` is left untouched, `yalda-calendar` is installed, and the user is informed and shown how to create their own alias.

---

### User Story 3 - Dry-Run, Status Inspection, and Clean Uninstallation (Priority: P1)

As a Linux user, I want to preview what the installer would do without touching my disk, inspect what was previously installed and changed, and completely uninstall Yalda Calendar (with optional, explicitly confirmed data purging).

**Why this priority**: Full inspectability and one-command reversibility are core promises of Principle XI (Respect for the User in Everything We Ship).

**Independent Test**: Can be tested by running `--dry-run` (verifying zero filesystem changes), `--status` (verifying version, file paths, and shell edits from the manifest), `--uninstall` (verifying binaries, marked `PATH` blocks, and manifest are removed while shell files and user settings/data remain intact), and `--uninstall --purge` (verifying user settings/data are listed and only deleted after explicit confirmation, even if `--yes` is passed).

**Acceptance Scenarios**:

1. **Given** `--dry-run` is passed, **When** the installer runs, **Then** it prints the full plan and exits `0` without downloading binaries or creating, modifying, or deleting any local files.
2. **Given** Yalda Calendar was installed by the installer, **When** the user runs `--status`, **Then** it reads the install manifest and displays the installed version, installed file paths, and edited shell files with their backup paths.
3. **Given** Yalda Calendar is installed, **When** the user runs `--uninstall`, **Then** it removes only the binaries, marked `PATH` blocks (restoring the rest of each shell file untouched), and the manifest, while leaving user settings and data untouched.
4. **Given** `--uninstall --purge` (even when combined with `--yes`), **When** user settings or data exist under XDG config/data directories, **Then** the installer lists the exact paths to be removed and requires explicit interactive confirmation before deleting them.
5. **Given** the install manifest is missing during `--uninstall`, **When** the user runs `--uninstall`, **Then** the installer informs the user that the manifest is missing and removes only files it can prove belong to Yalda Calendar.

---

### User Story 4 - Failure Recovery, Checksum Verification, and Guardrails (Priority: P1)

As a Linux user, I want the installer to refuse root execution, reject unsupported platforms, abort if checksums fail or are missing, and automatically roll back any partial changes on failure so my system is never left in a half-installed or broken state.

**Why this priority**: Safety guardrails and automatic rollback protect users from corrupted downloads, privilege mistakes, and partial installations.

**Independent Test**: Can be tested by running as `root` (refusal), on an unsupported architecture (clear error, exit non-zero, no changes), with a tampered checksum file (abort before installing), and with an injected failure mid-install (verifying partial files are removed and backups are restored).

**Acceptance Scenarios**:

1. **Given** the installer is invoked as `root` (UID 0 or via `sudo`), **When** it starts, **Then** it explains why root is not allowed and exits non-zero without making any changes.
2. **Given** `HOME` is unset or not writable, **When** the installer starts, **Then** it prints a clear explanation and exits non-zero without making any changes.
3. **Given** an unsupported OS or CPU architecture, **When** the installer runs, **Then** it lists the supported platforms and exits non-zero without making any changes.
4. **Given** the release checksum file is missing or the downloaded archive's SHA-256 digest does not match, **When** verification runs, **Then** the installer aborts before installing any file and states the failure clearly.
5. **Given** a failure occurs after creating files or editing a shell startup file, **When** rollback triggers, **Then** partial files are removed, backups are restored, and the installer reports exactly what was reverted.

---

### Edge Cases

- **Unsupported or unavailable architecture**: When the host is Linux `aarch64` (or another architecture) and no release asset exists for that architecture in the target release, the installer MUST explain which platforms/architectures are supported and exit non-zero without modifying any file.
- **Symlinked shell startup files**: If the target shell startup file (e.g., `~/.bashrc` or `${ZDOTDIR:-$HOME}/.zshrc`) is a symlink, the installer MUST back up and edit the symlink target in place (preserving the symlink, permissions, and line endings) and inform the user.
- **Preserving file metadata and line endings**: Editing a shell startup file MUST preserve existing file permissions, CRLF vs LF line endings, and surrounding content verbatim.
- **Zsh `ZDOTDIR` and fish `conf.d`**: For `zsh`, the target file MUST be `${ZDOTDIR:-$HOME}/.zshrc`. For `fish`, the installer MUST create a dedicated file under `${XDG_CONFIG_HOME:-$HOME/.config}/fish/conf.d/` using fish syntax (`fish_add_path -a` or equivalent append-to-end fish syntax) rather than POSIX `export PATH=...`.
- **Login shell detection**: Detecting the user's login shell MUST consult the system account database (e.g., `getent passwd` / `/etc/passwd`) rather than relying solely on `$SHELL`, while allowing `--shell <name>` to override. Only the selected shell is configured, and the summary MUST note that other shells can be configured with `--shell`.
- **Partially downloaded piped script**: Because all logic lives in functions with `main "$@"` on the final line, a truncated download during `curl ... | sh` MUST NOT partially execute.
- **`NO_COLOR` and terminal width**: Colors MUST only be emitted when stdout is a terminal and `NO_COLOR` is unset; all output MUST remain readable without color and fit within an 80-column terminal.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The project MUST provide a single POSIX `sh` installer script `install.sh` published as a release asset on every GitHub Release of `um-ellie/yalda-calendar`, runnable via `curl -fsSL https://github.com/um-ellie/yalda-calendar/releases/latest/download/install.sh | sh`.
- **FR-002**: The installer MUST wrap all execution logic in functions and invoke `main "$@"` on the very last line of the script so a truncated download cannot execute partially.
- **FR-003**: The installer MUST refuse to run as `root` (UID 0) and MUST exit non-zero with a clear explanation if `HOME` is unset or not writable.
- **FR-004**: The installer MUST detect the operating system and CPU architecture (handling Linux `x86_64` and `aarch64` at minimum); for unsupported platforms or missing platform assets, it MUST list supported platforms and exit non-zero without changing anything.
- **FR-005**: The installer MUST perform all network downloads strictly over HTTPS (TLS 1.2 or newer) from the official `um-ellie/yalda-calendar` GitHub Release URLs using `curl` or, if `curl` is unavailable, `wget`, with zero telemetry or other network requests.
- **FR-006**: The installer MUST download the release `SHA256SUMS` file and verify the SHA-256 digest of the downloaded release archive before extracting or installing any binary; if the checksum file or entry is missing or verification fails, it MUST abort before installing anything.
- **FR-007**: Before making any filesystem changes, the installer MUST print a plain-language plan showing: target version, download URL, expected checksum, destination directory (`${XDG_BIN_HOME:-$HOME/.local/bin}`), exact files to be created, and (when `PATH` setup is needed) the exact shell startup file and exact lines to be added.
- **FR-008**: The installer MUST install both `yalda-calendar` and `ycal` into `${XDG_BIN_HOME:-$HOME/.local/bin}` (creating the directory if needed) using atomic placement (temporary file followed by move) with executable permissions.
- **FR-009**: Before creating `ycal`, the installer MUST check if a command or file named `ycal` already exists and is not owned by Yalda Calendar; if so, it MUST NOT overwrite it, MUST install only `yalda-calendar`, MUST inform the user, and MUST explain how to create their own alias.
- **FR-010**: Re-running the installer MUST update an existing installation and report both old and new versions, and MUST refuse to downgrade unless `--version <tag>` is explicitly provided.
- **FR-011**: When `${XDG_BIN_HOME:-$HOME/.local/bin}` is not on `PATH` and `--no-modify-path` is not set, the installer MUST ask for explicit consent by reading from `/dev/tty` (unless `--yes` is set); if no terminal is available and `--yes` is not set, it MUST NOT edit any shell file, MUST complete binary installation, and MUST print the exact file and lines for manual setup.
- **FR-012**: `PATH` configuration MUST detect the user's login shell from the account database (overridable via `--shell <name>`), target `~/.bashrc` (or `~/.bash_profile` if `~/.bashrc` does not exist) for `bash`, `${ZDOTDIR:-$HOME}/.zshrc` for `zsh`, a dedicated file in `${XDG_CONFIG_HOME:-$HOME/.config}/fish/conf.d/` using fish syntax for `fish`, and `~/.profile` for other shells.
- **FR-013**: Shell file edits MUST append the install directory to the END of `PATH` (never prepend), use a clearly marked begin/end block, be idempotent on repeated runs, append rather than rewrite the file, preserve permissions, line endings, and symlinks (editing symlink targets in place and notifying the user), and create a timestamped backup whose path is reported.
- **FR-014**: The installer MUST write an install manifest under `${XDG_DATA_HOME:-$HOME/.local/share}/yalda-calendar/` recording the installed version, install date, every file created, and every shell file edited along with its backup path.
- **FR-015**: If any installation step fails after changes begin, the installer MUST roll back by removing partial files, restoring backups, and reporting exactly what was reverted.
- **FR-016**: The installer MUST support `--dry-run`, `--yes`, `--no-modify-path`, `--version <tag>`, `--shell <name>`, `--status`, `--uninstall`, `--purge`, and `--help`.
- **FR-017**: `--uninstall` MUST remove only the files, marked `PATH` blocks (restoring the rest of each file untouched), and manifest listed in the manifest; if the manifest is missing, it MUST say so and remove only files it can prove belong to Yalda Calendar. User settings and data MUST NOT be deleted unless `--purge` is passed and explicitly confirmed interactively after listing the exact paths (not bypassed by `--yes`).
- **FR-018**: All output MUST be calm, plain English with a "what and why" for each step, fit within 80 columns, use colors only when stdout is a terminal and `NO_COLOR` is unset, and end with a summary covering installed items and locations, changed files, backup locations, immediate activation instructions, version-check command, uninstall command, and help location.
- **FR-019**: Everything the installer does MUST be documented in `README.md` in plain language, including how to inspect the script before running it and a table of what it does and does not do.
- **FR-020**: Running the installer MUST NEVER modify any file not listed in its printed plan, and MUST exit `0` on success or clean no-op and non-zero on any failure.

### Key Entities

- **Install Manifest**: A record stored under `${XDG_DATA_HOME:-$HOME/.local/share}/yalda-calendar/` containing the installed version, installation timestamp, created file paths, and edited shell file paths paired with their timestamped backup paths.
- **Shell PATH Block**: A delimited, idempotent configuration snippet appended to a user's shell startup file (or dedicated `fish/conf.d` file) that appends `${XDG_BIN_HOME:-$HOME/.local/bin}` to the end of `PATH`.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: The `install.sh` script passes `shellcheck` with zero warnings or errors and executes cleanly under both `dash` and `bash`.
- **SC-002**: Automated container tests pass across all 12 combinations of 4 distributions (Debian, Ubuntu, Fedora, Arch) × 3 shells (`bash`, `zsh`, `fish`), covering all 15 required scenarios: first install, second install with no duplicate block, update reporting old and new versions, `--dry-run` making zero changes, `--no-modify-path`, non-interactive no-`--yes` printing manual instructions without editing shell files, `PATH` already set, `ycal` name conflict, unsupported architecture, checksum mismatch aborting with nothing installed, failure injection triggering full rollback, `--status`, `--uninstall` restoring shell files verbatim, `--uninstall --purge` requiring explicit confirmation, and refusing root execution.
- **SC-003**: 100% of files created or modified during any installer run match the exact paths presented in the pre-execution plan.
- **SC-004**: Every installer failure or aborted run leaves zero partial binaries and restores all modified shell files to their exact pre-run content, permissions, and line endings.
- **SC-005**: All terminal output fits within an 80-column width and remains completely legible with `NO_COLOR=1` or non-TTY output.

## Assumptions

- The release automation workflow (`specs/008-automated-github-releases`) publishes `install.sh` alongside the release archives and `SHA256SUMS` as assets of each GitHub Release on `um-ellie/yalda-calendar`.
- Currently `008-automated-github-releases` builds `x86_64-unknown-linux-gnu` archives; `install.sh` will detect `x86_64` and `aarch64` and select the matching archive if published, or clearly report unsupported/unavailable platform assets if an architecture archive is not present in the release.
- Windows, macOS, package managers (`.deb`, Homebrew), in-app self-update, and cryptographic release signing beyond `SHA256SUMS` are out of scope for this specification.
