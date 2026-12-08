# Installation Guide

**English** | [فارسی](installation.fa.md) · [Back to README](../README.md)

Install both `yalda-calendar` and `ycal` into your user binary directory (`~/.local/bin`, or `$XDG_BIN_HOME` if set) with one command:

```sh
curl -fsSL https://github.com/um-ellie/yalda-calendar/releases/latest/download/install.sh | sh
```

## Prefer to Read It First?

Download first, read it, then run it with `sh install.sh <options>` (interactive prompts use your terminal):

```sh
# 1. Download the installer without running it
curl -fsSL https://github.com/um-ellie/yalda-calendar/releases/latest/download/install.sh -o install.sh

# 2. Read it at your own pace
less install.sh

# 3. Run it (or preview first with: sh install.sh --dry-run)
sh install.sh
```

## What the Installer Does and Never Does

**What the installer does:**
- Checks your OS and CPU architecture and verifies the release archive's SHA-256 checksum before installing anything.
- Shows you a clear, complete plan before making any change to your system.
- Places `yalda-calendar` and `ycal` atomically into `${XDG_BIN_HOME:-$HOME/.local/bin}`, and installs manual pages (`ycal.1` and `yalda-calendar.1`) into `${XDG_DATA_HOME:-$HOME/.local/share}/man/man1` (for system-wide or package installs, use `/usr/local/share/man/man1`).
- Checks whether your current `PATH` or a fresh session of your detected shell already finds `yalda-calendar` before proposing any shell file edit.
- Verifies terminal availability by opening `/dev/tty` for reading and writing, and asks for your permission before adding `${XDG_BIN_HOME:-$HOME/.local/bin}` to the **end** of your `PATH` (after creating a timestamped backup). If no terminal is available and `--yes` was not given, it installs the binaries without editing shell files and prints exact manual steps.
- After editing a shell startup file, checks marker uniqueness and shell syntax (`bash -n`, `zsh -n`, `fish --no-execute`, `sh -n`), automatically restoring the backup if syntax fails, and re-runs the fresh-session check so it reports `verified`, `edited but not verified`, or `failed and rolled back`.
- Records what it installed (and shell edits only after syntax verification passes) in `${XDG_DATA_HOME:-$HOME/.local/share}/yalda-calendar/install-manifest.tsv` so `--setup-path`, `--status`, and `--uninstall` know exactly what belongs to Yalda Calendar.

**What the installer never does:**
- Never requires or uses `root` or `sudo` (and refuses to run as `root`).
- Never sends telemetry, analytics, or any data off your machine.
- Never touches any file outside the plan it showed you.
- Never overwrites an existing `ycal` command that does not belong to Yalda Calendar.
- Never deletes your settings or event data unless you pass `--uninstall --purge` and confirm interactively.

## What You Will See When You Run It

1. **The Plan**: Before touching any file, the installer prints the target version, download URL, expected SHA-256 checksum, destination folder, exact files it will create, and the `PATH` checks and exact shell startup lines it would use if needed.
2. **Pre-Edit Check & Shell Permission Question**: If your install folder is not on `PATH`, the installer tests a fresh interactive/login session of your shell (~10s timeout). If that session already finds `yalda-calendar`, it leaves your shell files untouched. Otherwise, if a terminal is available via `/dev/tty` and `--yes` was not passed, it asks `[y/N]`. If there is no terminal and `--yes` was not given (or if you decline), it still installs the binaries, explains why the prompt was skipped, and prints manual steps plus `--setup-path`.
3. **Verification & Summary**: Any shell file edit is checked for marker uniqueness, shell syntax, and fresh-session resolution (`verified`, `edited but not verified`, or `failed and rolled back`). The summary always prints the exact `export` command to use the tools in your already-open terminal right now.

## Installer Options

| Option | Description |
| --- | --- |
| `--dry-run` | Print the full plan (including pre-edit and post-edit checks) and exit without changing any file |
| `--yes` | Accept the shell startup file `PATH` edit without prompting (does not skip `--purge` confirmation) |
| `--no-modify-path` | Install the binaries without editing any shell startup file |
| `--setup-path` | Run only the `PATH` setup step for an existing installation read from the manifest (works with `--yes`, `--dry-run`, `--shell`) |
| `--version <tag>` | Install a specific release tag (e.g., `v1.1.0`); also allows an explicit downgrade |
| `--shell <name>` | Override login shell detection (`bash`, `zsh`, `fish`, or `sh`) |
| `--status` | Show the installed version, binary paths, and edited shell files with backup paths |
| `--uninstall` | Remove installed binaries, marked `PATH` blocks, and the install manifest |
| `--purge` | Use with `--uninstall` to also delete your settings and data after explicit confirmation |
| `--help` | Show installer usage help and exit |

## Supported Platforms and Shells

- **Platforms**: Linux `x86_64` and Linux `aarch64` (statically linked `musl` binaries).
- **Shells**:
  - `bash`: `~/.bashrc` (or `~/.bash_profile` if `~/.bashrc` does not exist)
  - `zsh`: `${ZDOTDIR:-$HOME}/.zshrc`
  - `fish`: `${XDG_CONFIG_HOME:-$HOME/.config}/fish/conf.d/yalda-calendar.fish`
  - Other shells: `~/.profile`

## Installing Without the Script (Manual Verification & Install)

If you prefer to download and verify everything yourself:

```sh
# 1. Download the archive for your architecture and SHA256SUMS
TAG="v1.1.0"
TARGET="x86_64-unknown-linux-musl"   # or aarch64-unknown-linux-musl
ARCHIVE="yalda-calendar-${TAG}-${TARGET}.tar.gz"
BASE="https://github.com/um-ellie/yalda-calendar/releases/download/${TAG}"

curl -fsSLO "${BASE}/${ARCHIVE}"
curl -fsSLO "${BASE}/SHA256SUMS"

# 2. Verify the SHA-256 checksum
sha256sum -c SHA256SUMS --ignore-missing

# 3. Verify GitHub build provenance with the GitHub CLI (optional but recommended)
gh attestation verify "${ARCHIVE}" --repo um-ellie/yalda-calendar

# 4. Extract and place the binaries into ~/.local/bin
mkdir -p ~/.local/bin
tar -xzf "${ARCHIVE}" yalda-calendar ycal
mv yalda-calendar ycal ~/.local/bin/
chmod +x ~/.local/bin/yalda-calendar ~/.local/bin/ycal
```

## Update and Uninstall

**Update** by re-running the installer. It reports both your previous version and the new version, avoids duplicating `PATH` entries, and refuses accidental downgrades unless you pass `--version <tag>`:

```sh
curl -fsSL https://github.com/um-ellie/yalda-calendar/releases/latest/download/install.sh | sh
```

**Uninstall** removes only the files, marked `PATH` blocks, and manifest created by the installer, leaving your personal settings and events intact:

```sh
curl -fsSL https://github.com/um-ellie/yalda-calendar/releases/latest/download/install.sh | sh -s -- --uninstall
```

To also remove your user settings (`${XDG_CONFIG_HOME:-$HOME/.config}/yalda-calendar`) and data (`${XDG_DATA_HOME:-$HOME/.local/share}/yalda-calendar`), pass `--purge`. The installer lists the exact paths and asks you to confirm interactively (even if `--yes` is passed):

```sh
curl -fsSL https://github.com/um-ellie/yalda-calendar/releases/latest/download/install.sh | sh -s -- --uninstall --purge
```

## Troubleshooting

- **`command not found` after installing**: An already-open terminal does not pick up shell startup changes until you run `source` (or `.`) or open a new terminal. You can also run `export PATH="$PATH:${XDG_BIN_HOME:-$HOME/.local/bin}"` right away, or finish `PATH` setup later with `curl -fsSL https://github.com/um-ellie/yalda-calendar/releases/latest/download/install.sh | sh -s -- --setup-path` (or `sh install.sh --setup-path`).
- **Checking which shell was detected**: The installer reads your login shell from your system account database (`getent passwd "$USER"`), falling back to `$SHELL`. Run `sh install.sh --status` to inspect your install state, or pass `--shell bash|zsh|fish|sh` to configure a specific shell.
- **Name conflict with `ycal`**: If another program or script named `ycal` already exists on your system, the installer leaves it untouched and installs only `yalda-calendar`. You can add `alias ycal='yalda-calendar'` to your shell startup file if you want a short alias.
- **Shell file managed by a dotfiles tool (chezmoi, stow, Nix, etc.)**: Pass `--no-modify-path` so the installer never touches your managed shell files, and add `export PATH="$PATH:$HOME/.local/bin"` in your dotfiles source instead.
- **Finding backups**: Before editing any shell startup file, the installer saves a timestamped copy right next to the target file (for example, `~/.bashrc.bak.20261208163000`). Run `sh install.sh --status` to list recorded shell files and their backup paths.

## Privacy and Security

- **Offline application**: `yalda-calendar` and `ycal` run 100% offline with zero network access, zero telemetry, zero analytics, and zero user accounts.
- **Minimal installer network access**: `install.sh` sends zero telemetry and makes HTTPS (TLS 1.2+) requests only to download the requested release files and `SHA256SUMS` from `https://github.com/um-ellie/yalda-calendar/releases/...`, verifying checksums before installing anything.
- **Reporting a problem**: Open an issue at <https://github.com/um-ellie/yalda-calendar/issues>.
