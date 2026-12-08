# Feature Specification: Installer PATH Verification & Consent Flow

**Feature Branch**: `011-installer-path-verification`  
**Created**: 2026-12-08  
**Status**: Draft  
**Input**: User description: "Improve the PATH setup, consent flow, verification, and final guidance of the Yalda Calendar installer (install.sh), based on a real test where the installer ran without a controlling terminal."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Honest Terminal Detection & Consent Flow (Priority: P1)

As a user running the Yalda Calendar installer—whether interactively in a terminal or non-interactively via a pipe without a controlling terminal—I want the installer to detect whether it can actually prompt me, ask for permission before editing my shell startup file when a terminal is available, and never edit my shell files without consent or `--yes`.

**Why this priority**: In real-world usage, installers are frequently piped from a download command or run in environments without a controlling terminal. Checking only whether `/dev/tty` exists fails when there is no controlling terminal, causing prompts to fail or behave unpredictably. Getting terminal detection and consent right is the foundation of user trust and Constitution Section XI compliance.

**Independent Test**: Can be fully tested by running the installer inside a pseudo-terminal (accepting and declining the prompt) and without a controlling terminal (both with and without `--yes`), verifying that shell startup files are only modified when consented or `--yes` is passed, and that clear plain-language explanations are printed whenever a prompt is skipped.

**Acceptance Scenarios**:

1. **Given** a controlling terminal is available (opening `/dev/tty` for both reading and writing succeeds) and `--yes` is not passed, **When** a PATH edit is needed, **Then** the installer prompts the user for permission before editing any shell startup file. If the user grants consent, it proceeds to edit; if the user declines, it leaves all shell files untouched, completes the binary installation, and prints manual steps.
2. **Given** no controlling terminal is available (opening `/dev/tty` for reading and writing fails) and `--yes` is not passed, **When** a PATH edit is needed, **Then** the installer installs the binaries, does not edit any shell startup file, states in one plain sentence why the permission question was skipped (for example, that no terminal is available to ask and `--yes` was not given), and prints exact manual steps.
3. **Given** no controlling terminal is available and `--yes` is passed, **When** a PATH edit is needed, **Then** the installer states in one plain sentence why the permission question was skipped (`--yes` was given), proceeds to edit the shell startup file without prompting, and runs verification.
4. **Given** a controlling terminal is available and `--yes` is passed, **When** a PATH edit is needed, **Then** the installer states in one plain sentence why the permission question was skipped (`--yes` was given) and proceeds to edit without prompting.

---

### User Story 2 - Pre-Edit Fresh-Session PATH Check (Priority: P1)

As a user, I want the installer to check whether a new session of my shell will already find the installed command before proposing or making any changes to my shell startup files, so my configuration is never cluttered with unnecessary edits.

**Why this priority**: Many Linux distributions automatically add `~/.local/bin` to `PATH` during login or shell initialization when the directory exists. Editing a user's shell file when a fresh session already resolves the command creates redundant configuration and violates minimal-footprint principles.

**Independent Test**: Can be fully tested in a container where the install directory is either already on the current `PATH`, added by the system's login profile when the directory exists, or absent from a fresh shell session's `PATH`.

**Acceptance Scenarios**:

1. **Given** the install directory is already present on the current `PATH`, **When** the installer reaches the PATH step, **Then** it makes no changes to any shell startup file and skips proposing a PATH edit.
2. **Given** the install directory is not on the current `PATH`, **When** the installer launches a fresh session of the user's detected shell (using interactive startup and login startup where applicable, with no input, suppressed output, and an ~10-second timeout) and that session resolves the installed command to the installed binary, **Then** the installer does not edit any shell startup file, informs the user that a fresh session already finds the command, and explains that opening a new terminal or logging in again will pick it up.
3. **Given** neither the current `PATH` nor a fresh shell session resolves the installed command to the installed binary, **When** the installer reaches the PATH step, **Then** it proposes the marked PATH block and follows the consent flow.

---

### User Story 3 - Post-Edit Verification, Syntax Check, and Rollback (Priority: P1)

As a user, I want the installer to verify any edit it makes to my shell startup file—checking marker uniqueness, shell syntax, and whether a fresh shell session actually finds the command—and automatically restore my backup if anything goes wrong, never claiming PATH success unless verification genuinely passed.

**Why this priority**: A broken shell startup file can prevent a user from opening a usable shell, and a false claim that "PATH is configured" leaves users confused when the command still cannot be found.

**Independent Test**: Can be fully tested by injecting a syntax-breaking edit (verifying automatic backup restoration and "failed and rolled back" reporting), testing with an uninstalled target shell (verifying "edited but not verified" reporting), and testing normal `bash`, `zsh`, and `fish` edits (verifying "verified" reporting and manifest recording).

**Acceptance Scenarios**:

1. **Given** the installer edits a shell startup file, **When** post-edit checks run, **Then** it confirms the marker block appears exactly once and validates the file using the shell's no-execute syntax check (`bash -n`, `zsh -n`, `fish --no-execute`, or `sh -n`).
2. **Given** the syntax check fails after editing, **When** the installer detects the failure, **Then** it automatically restores the pre-edit backup, does not record the shell-file edit in the install manifest, and reports the `"failed and rolled back"` outcome along with which backup was restored.
3. **Given** the edit passes marker-uniqueness and syntax checks, **When** the installer records the edit in the install manifest and runs the fresh-session check again, **Then**:
   - If the fresh session resolves the installed command to the installed binary, it reports `"verified"`.
   - If the fresh session cannot verify the command (for example, the target shell is not installed or the check times out), it reports `"edited but not verified"` along with the specific reason, and never prints a success claim for PATH.
4. **Given** any failure or unverified outcome, **When** the final summary is printed, **Then** no success claim about PATH configuration is ever displayed.

---

### User Story 4 - Standalone `--setup-path` Option (Priority: P2)

As a user who previously installed Yalda Calendar without editing my shell startup file (for example, after declining the prompt or running in a non-interactive pipe without `--yes`), I want a `--setup-path` option that completes only the PATH setup for my existing installation without downloading or reinstalling anything.

**Why this priority**: Users who run the installer via a pipe without `--yes` need an effortless, safe way to finish PATH configuration later using the exact same safety guarantees.

**Independent Test**: Can be tested on an existing installation recorded in the install manifest by running `--setup-path` with `--dry-run`, `--yes`, `--shell`, and interactive consent, verifying zero network downloads or binary reinstalls occur.

**Acceptance Scenarios**:

1. **Given** an existing Yalda Calendar installation with a valid install manifest, **When** the user runs the installer with `--setup-path`, **Then** it reads the install location from the manifest and runs only the PATH check, consent, backup, edit, syntax check, verification, and rollback flow without downloading or reinstalling any binaries.
2. **Given** `--setup-path` is combined with `--yes`, `--dry-run`, or `--shell`, **When** executed, **Then** it honors all three flags consistently with a full installation.
3. **Given** an installation run where the installer did not edit any shell startup file (excluding cases where PATH already works), **When** the final message is printed, **Then** it includes the exact command to finish PATH setup later using `--setup-path`.

---

### User Story 5 - Honest, Copy-Paste-Ready Final Guidance and Documentation (Priority: P2)

As a user, I want clear, copy-paste-ready next steps at the end of installation—including how to run the tool immediately in my current terminal, safe manual commands when needed, and consistent piped and download-first invocation examples in `--help` and `README.md`—so I never hit syntax errors or confusion.

**Why this priority**: Indented heredocs or inconsistent `curl | sh` examples in final output and documentation cause copy-paste failures for users.

**Independent Test**: Can be tested by inspecting `--help`, `README.md`, and the final output across all PATH outcomes (already on PATH, fresh session finds it, verified, edited but not verified, failed and rolled back, and manual steps needed).

**Acceptance Scenarios**:

1. **Given** any completed installation (or `--setup-path` run), **When** the final message is printed, **Then** it always prints the exact command to use the installed tools in the current terminal right now (the `export` line with the actual install directory) and explains in one plain sentence that an already-open terminal will not pick up startup-file changes until the user runs `source` or opens a new terminal.
2. **Given** manual PATH steps are needed, **When** the final message is printed, **Then** it provides both a ready-to-run command that safely appends the marker block and the plain marker block for manual editing, with zero extra leading spaces on lines inside the printed block so copying them produces a valid file.
3. **Given** any command shown to the user that passes options to the installer through a pipe (in `--help`, the final message, or `README.md`), **When** inspected, **Then** it uses the form `curl -fsSL <url> | sh -s -- <options>`.
4. **Given** `--help` and `README.md`, **When** inspected, **Then** both also document the alternative `"download first, read it, then run it with sh install.sh <options>"` workflow where interactive prompts use the terminal.
5. **Given** `--dry-run` is passed (either during install or with `--setup-path`), **When** executed, **Then** it changes nothing and displays the full plan including the pre-edit and post-edit checks it would run.

---

### Edge Cases

- What happens when the user's detected shell is not installed on the system (e.g., `--shell zsh` or `--shell fish` when that shell binary is missing)? The installer must still follow consent/backup/edit if applicable, skip or fail the shell-specific check gracefully, and report `"edited but not verified"` with the reason that the shell is not installed (never claiming PATH success).
- What happens when the fresh-session shell check hangs (e.g., due to a user's slow or interactive startup script)? The ~10-second timeout terminates the check with no input and suppressed output; if this occurs post-edit, the installer reports `"edited but not verified"` with timeout as the reason.
- What happens when `--setup-path` is run when no existing installation manifest is found? The installer exits with a clear, plain-language message explaining that no existing installation was found and how to install first.
- What happens when the install directory is a symlink or contains spaces, or when `ZDOTDIR` is set for `zsh`? The fresh-session command resolution check and `export` / marker-block commands must handle the real resolved path and respect `ZDOTDIR` and XDG directories.
- What happens when `/dev/tty` exists as a device node in a container or CI runner without a controlling terminal? Attempting to open `/dev/tty` for reading and writing fails, so the installer accurately treats it as having no controlling terminal rather than hanging or failing mid-prompt.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The installer MUST determine terminal availability by attempting to open `/dev/tty` for both reading and writing, rather than checking only for file existence.
- **FR-002**: When a terminal is available and `--yes` is not set, the installer MUST ask the user for permission before editing any shell startup file. When no terminal is available and `--yes` is set, it MUST edit without asking. When no terminal is available and `--yes` is not set, it MUST install the binaries without editing any shell startup file and print manual steps.
- **FR-003**: Whenever the permission prompt is skipped (whether due to `--yes`, lack of a terminal, or both), the installer MUST print a one-sentence plain-language explanation stating why (for example, `"no terminal is available to ask you, and --yes was not given"`).
- **FR-004**: Before proposing or making any shell startup file edit, the installer MUST check if the install directory is already on the current `PATH`; if so, it MUST make no shell-file changes.
- **FR-005**: If the install directory is not on the current `PATH`, the installer MUST launch a fresh session of the user's detected shell (mimicking a new terminal: interactive startup, plus login startup where relevant for the shell) with a timeout of about 10 seconds, no standard input, and suppressed output, to check whether the installed command resolves to the installed file.
- **FR-006**: If the fresh-session check already resolves the installed command to the installed file (for example, because system login setup adds `~/.local/bin` when it exists), the installer MUST NOT edit any shell startup file and MUST inform the user that a new terminal or new login will pick it up.
- **FR-007**: Only if the fresh-session check fails to find the command may the installer propose the marked PATH block and enter the consent flow.
- **FR-008**: After editing a shell startup file, the installer MUST verify that: (a) the marker block is present exactly once, and (b) the file passes the target shell's no-execute syntax check (`bash -n`, `zsh -n`, `fish --no-execute`, or `sh -n`).
- **FR-009**: If the post-edit syntax check fails, the installer MUST automatically restore the pre-edit backup, MUST NOT record the shell-file edit in the install manifest, and MUST report `"failed and rolled back"` along with what was restored.
- **FR-010**: Only after the edit passes the syntax check MUST the installer record the shell-file edit in the install manifest.
- **FR-011**: After a passing syntax check, the installer MUST re-run the fresh-session check and report exactly one of three outcomes: `"verified"` (a new session finds the command), `"edited but not verified"` with the specific reason (e.g., shell not installed or check timed out), or `"failed and rolled back"` with what was restored.
- **FR-012**: The installer MUST NEVER print any success claim for PATH configuration without a `"verified"` result.
- **FR-013**: The installer MUST support a `--setup-path` option that performs only the PATH step for an existing installation read from the install manifest, using the same consent, backup, verification, and rollback rules, without downloading or reinstalling anything, and honoring `--yes`, `--dry-run`, and `--shell`.
- **FR-014**: When the installer finishes without editing a shell startup file (and PATH is not already active/verified), the final message MUST tell the user how to finish later using `--setup-path`.
- **FR-015**: The final message MUST always print the exact command to use the installed tools in the current terminal right now (the `export` line with the actual install directory) and explain in one sentence that an already-open terminal does not pick up changes until the user runs `source` or opens a new terminal.
- **FR-016**: When manual steps are needed, the final message MUST print both a ready-to-run command that appends the marker block safely and the plain marker block for manual editing, with zero extra leading spaces inside the printed block.
- **FR-017**: Every piped installer command shown in `--help`, the final message, and `README.md` that passes options MUST use the form `curl -fsSL <url> | sh -s -- <options>`. Both `--help` and `README.md` MUST also document the `"download first, read it, then run it with sh install.sh <options>"` alternative where prompts use the terminal.
- **FR-018**: `--dry-run` MUST show the full execution plan, including the pre-edit and post-edit checks it would run, without modifying any files.
- **FR-019**: All existing installer safety rules (refusing `root`, backups preserving permissions/symlinks/line endings, manifest-based single-command uninstall, rollback on failure, zero telemetry, `NO_COLOR`/XDG/`ZDOTDIR` respect) MUST remain intact, and `README.md` MUST be updated to match all user-visible changes.

### Key Entities

- **Install Manifest**: The persisted record of an installation created by the installer, storing the installed binary location and (only after a passing syntax check) any shell startup file edit made, used by `--setup-path` and `--uninstall`.
- **Marked PATH Block**: A delimited configuration snippet appended to a user's shell startup file containing the exact PATH update for the install directory, identifiable for uniqueness verification and clean removal.
- **PATH Verification Outcome**: The deterministic state reported after attempting a shell-file edit: `verified`, `edited but not verified` (with reason), or `failed and rolled back` (with restored backup details).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Automated container tests pass for 100% of the 9 required scenarios: (1) real pseudo-terminal with consent granted and declined, (2) no controlling terminal without `--yes`, (3) no controlling terminal with `--yes`, (4) system login setup already adding `~/.local/bin`, (5) injected broken edit triggering syntax-check rollback, (6) uninstalled target shell yielding `edited but not verified`, (7) `zsh` and `fish` shell support, (8) `--setup-path` on an existing installation, and (9) `--dry-run` showing the full plan including checks.
- **SC-002**: 0% of non-verified PATH outcomes (including `edited but not verified`, `failed and rolled back`, declined consent, and missing terminal without `--yes`) display a PATH success claim.
- **SC-003**: Pre-edit and post-edit fresh-session shell checks complete within the ~10-second timeout ceiling without hanging on stdin or polluting user output.
- **SC-004**: 100% of piped option examples across `--help`, installer output, and `README.md` conform to `curl -fsSL <url> | sh -s -- <options>`, and 100% of printed manual marker blocks copy-paste without leading indentation artifacts.

## Assumptions

- Target platforms for this specification are Linux environments (`bash`, `zsh`, `fish`, and POSIX `sh`); Windows, macOS, package managers, and in-app self-updates are explicitly out of scope.
- Containerized test environments may use standard Unix pseudo-terminal utilities (such as `script` or Python `pty`) and container images or local shell binaries to simulate `bash`, `zsh`, `fish`, missing shells, and system `/etc/profile` behaviors.
- When `fish` is the target shell, the marked block and manual steps use valid `fish` syntax while the "use in current terminal right now" `export` guidance still provides the exact runnable command for the user's current session.
