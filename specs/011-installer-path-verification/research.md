# Research: Installer PATH Verification & Consent Flow

**Feature**: `011-installer-path-verification`  
**Date**: 2026-12-08

## 1. Terminal Availability Detection (`/dev/tty` Read/Write)

- **Decision**: Probe terminal availability by opening `/dev/tty` for both reading and writing in a subshell: `(exec </dev/tty >/dev/tty) 2>/dev/null` (or `exec 3<>/dev/tty` in a subshell).
- **Rationale**: Checking `[ -e /dev/tty ]` or `[ -c /dev/tty ]` only verifies the device node exists, which is true even inside detached containers, cron jobs, or CI runners without a controlling terminal. Opening `/dev/tty` for both reading and writing fails immediately with `ENXIO` when no controlling terminal is attached. Using a subshell ensures file descriptors in the parent shell are never mutated on failure.
- **Alternatives considered**:
  - `[ -t 0 ] && [ -t 1 ]`: Fails when `install.sh` is invoked via `curl -fsSL ... | sh` even when a controlling terminal *is* present (because stdin is the pipe).
  - `exec </dev/tty` (read-only): Insufficient when stdout/tty write access is also required for prompting.

## 2. Fresh-Session Shell Check (Interactive + Login, ~10s Timeout, No Input, Suppressed Output)

- **Decision**: Launch a fresh session of the target shell with stdin from `/dev/null`, stdout/stderr suppressed (or captured only for `command -v yalda-calendar` / `which` output on stdout while stderr is `/dev/null`), wrapped in `timeout 10` (if `timeout` is available, with a POSIX-safe background-timer fallback if `timeout` is absent).
  - `bash`: `bash -il -c 'command -v yalda-calendar'` (interactive + login, so both `~/.bash_profile`/`~/.profile` and `~/.bashrc` are sourced).
  - `zsh`: `zsh -il -c 'command -v yalda-calendar'` (respecting `ZDOTDIR`, interactive + login, so `~/.zprofile`, `~/.zshrc`, `/etc/zprofile`, etc. are sourced).
  - `fish`: `fish -il -c 'command -s yalda-calendar'` (interactive + login, sourcing `config.fish` and `conf.d`).
  - `sh` / `dash`: `sh -l -c 'command -v yalda-calendar'` (login shell; avoid `-i` if it causes job-control warnings when no tty is present, or use `sh -il` with stderr suppressed).
  - Compare the resolved path (via `readlink -f` / `yc_resolve_symlink_target` when available) against the installed `${YC_BIN_DIR}/yalda-calendar` (also resolved) so a conflicting binary elsewhere on `PATH` does not cause a false positive.
- **Rationale**: Mimicking a new terminal requires both login and interactive initialization on Linux desktop/SSH setups (e.g., Debian/Ubuntu `/etc/profile` or `~/.profile` adds `~/.local/bin` when it exists, while `~/.bashrc` or `~/.zshrc` may be where users or tools add `PATH`). Suppressing stderr and redirecting stdin from `/dev/null` prevents startup scripts from blocking on prompts or leaking noisy terminal-initialization warnings.
- **Alternatives considered**:
  - Parsing `~/.bashrc` / `~/.profile` statically: Brittle; cannot evaluate conditionals (`if [ -d "$HOME/.local/bin" ]`) or system-wide `/etc/profile.d/*` scripts.
  - Running non-login `bash -c`: Misses `~/.profile` / `/etc/profile` which is the primary reason `~/.local/bin` is already on `PATH` in fresh logins.

## 3. Post-Edit Verification, Syntax Check, and Independent Shell-Edit Rollback

- **Decision**: Perform post-edit verification in three ordered steps immediately after `yc_append_shell_block`:
  1. **Marker uniqueness**: Count occurrences of `# >>> yalda-calendar initialize >>>` and `# <<< yalda-calendar initialize <<<`; require exact count `1` for both.
  2. **No-execute syntax check**: Run `bash -n`, `zsh -n`, `fish --no-execute`, or `sh -n` on the edited file (when the target shell binary is installed). If the shell is not installed, syntax check cannot run (record reason: `"target shell '<name>' is not installed"`). If the syntax check *runs* and *fails*, immediately restore the backup (or remove the newly created file if no backup existed), clear `YC_DID_EDIT_SHELL=0`, do **not** record `EDITED_SHELL` in the manifest, and report `"failed and rolled back"` with the restored backup path.
  3. **Fresh-session re-check**: Only if syntax check passed (and shell is installed), run the fresh-session check.
     - Resolves to installed binary -> outcome `"verified"`.
     - Shell not installed, or fresh-session check times out (exit 124 / killed), or fresh-session check does not resolve to the installed binary -> outcome `"edited but not verified"` with the specific reason.
- **Rationale**: Separating shell-edit rollback from binary-install rollback ensures that a broken shell startup edit never leaves the user with a broken shell file *and* still preserves or cleanly reports the binary installation state as required by the spec. Recording `EDITED_SHELL` in the manifest only after the syntax check passes ensures `--uninstall` and `--setup-path` never reference an unverified/rolled-back edit.

## 4. `--setup-path` Subcommand Behavior

- **Decision**: Add `--setup-path` as a standalone mode in `yc_parse_args` / `main` (mutually exclusive with `--uninstall`, `--status`, `--version`). It reads `BIN_DIR` (and existing `CREATED_FILE`/`EDITED_SHELL` records) from `${YC_MANIFEST_FILE}`, validates that the installed binary exists at `${YC_BIN_DIR}/yalda-calendar`, and executes the exact same pre-edit check, consent flow, backup, edit, syntax check, verification, manifest update, and summary logic without any network calls or binary downloads.
- **Rationale**: Reusing the unified PATH setup function (`yc_run_path_setup`) guarantees identical behavior between `install.sh` and `install.sh --setup-path` and supports `--yes`, `--dry-run`, and `--shell`.

## 5. Testing Strategy (Local + Container Matrix)

- **Decision**: Extend `tests/installer/suite.sh` and the container matrix (`tests/installer/run_tests.sh` + `Containerfile.*`) to cover all 9 required scenarios:
  - Pseudo-terminal tests using `python3` `pty` or `script -qec` (if available) to test real `/dev/tty` read/write with both `y` and `n` responses.
  - Non-TTY tests using `< /dev/null` or `setsid` / detached stdin/stdout without a controlling terminal, both with and without `--yes`.
  - System login setup test (simulating `/etc/profile` or `~/.profile` adding `~/.local/bin` when it exists).
  - Injected broken edit test (e.g., pre-existing or test-hooked syntax error in shell file / injected invalid line) verifying syntax check failure, backup restoration, manifest non-recording, and `"failed and rolled back"` output.
  - Uninstalled shell test (e.g., `--shell zsh` when `zsh` is not in `PATH` or overridden `PATH`) verifying `"edited but not verified"`.
  - `zsh` and `fish` end-to-end verification in containers.
  - `--setup-path` on an existing installation.
  - `--dry-run` output verification showing the full plan including pre-edit and post-edit checks.
- **Rationale**: Running `suite.sh` under both `dash` and `bash` locally plus across Debian, Ubuntu, Fedora, and Arch containers ensures POSIX `sh` portability and real-world shell parity.
