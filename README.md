# Yalda Calendar

A fast, offline, terminal-only dual **Gregorian** and **Jalali (Solar Hijri)** calendar written in Rust.

## Features

- **Dual Gregorian & Jalali Calendar**: Exact bidirectional date conversion (`1900–2100` Gregorian / `1279–1479` Jalali) with accurate Jalali leap years and straddling month titles.
- **Compact Mode (`ycal`)**: Prints a scrollback-friendly calendar to your terminal in milliseconds and exits—with `dual`, `merged`, and `single` layouts that adapt to your terminal width.
- **Full-Screen Mode (`yalda-calendar`)**: Responsive interactive terminal UI with Month, Year, and 60-day Upcoming Events views, quick date jump (`g`), and event search (`/`).
- **Inline Interactive Mode (`-i` / `--inline`)**: Browse months and years in ~10–12 lines of normal terminal scrollback without switching to an alternate screen.
- **Cultural & Civic Events**: Ancient Iranian festivals (Nowruz, Yalda, Mehregan, Tirgan, Sadeh, Chaharshanbe Suri, Sizdah Bedar, Sepandarmazgan) alongside standard secular and civic Gregorian holidays, stored in editable TOML files.
- **Pastel Themes**: Built-in `pastel-bloom`, `pastel-daylight`, and `high-contrast` themes with automatic color degradation (`truecolor` → `256` → `16` → monochrome) and `NO_COLOR` support.

Example output from `ycal`:

```text
December 2026  |  Azar - Dey 1405 (آذر - دی)
Su Mo Tu We Th Fr Sa │ Sa Su Mo Tu We Th Fr
       1  2  3  4  5 │     1  2  3  4  5  6
 6  7  8  9 10 11 12 │  7  8  9 10 11 12 13
13 14 15 16 17 18 19 │ 14 15 16 17 18 19 20
20 21 22 23 24 25 26 │ 21 22 23 24 25 26 27
27 28 29 30 31       │ 28 29 30
```

---

## Install

Install both `yalda-calendar` and `ycal` into your user binary directory (`~/.local/bin`, or `$XDG_BIN_HOME` if set) with one command:

```sh
curl -fsSL https://github.com/um-ellie/yalda-calendar/releases/latest/download/install.sh | sh
```

To pass options through the pipe, use `sh -s -- <options>`, for example:

```sh
curl -fsSL https://github.com/um-ellie/yalda-calendar/releases/latest/download/install.sh | sh -s -- --yes
```

### Prefer to Read It First?

Download first, read it, then run it with `sh install.sh <options>` (interactive prompts use your terminal):

```sh
# 1. Download the installer without running it
curl -fsSL https://github.com/um-ellie/yalda-calendar/releases/latest/download/install.sh -o install.sh

# 2. Read it at your own pace
less install.sh

# 3. Run it (or preview first with: sh install.sh --dry-run)
sh install.sh
```

### What the Installer Does and Never Does

**What the installer does:**
- Checks your OS and CPU architecture and verifies the release archive's SHA-256 checksum before installing anything.
- Shows you a clear, complete plan before making any change to your system.
- Places `yalda-calendar` and `ycal` atomically into `${XDG_BIN_HOME:-$HOME/.local/bin}`.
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

### What You Will See When You Run It

1. **The Plan**: Before touching any file, the installer prints the target version, download URL, expected SHA-256 checksum, destination folder, exact files it will create, and the `PATH` checks and exact shell startup lines it would use if needed.
2. **Pre-Edit Check & Shell Permission Question**: If your install folder is not on `PATH`, the installer tests a fresh interactive/login session of your shell (~10s timeout). If that session already finds `yalda-calendar`, it leaves your shell files untouched. Otherwise, if a terminal is available via `/dev/tty` and `--yes` was not passed, it asks `[y/N]`. If there is no terminal and `--yes` was not given (or if you decline), it still installs the binaries, explains why the prompt was skipped, and prints manual steps plus `--setup-path`.
3. **Verification & Summary**: Any shell file edit is checked for marker uniqueness, shell syntax, and fresh-session resolution (`verified`, `edited but not verified`, or `failed and rolled back`). The summary always prints the exact `export` command to use the tools in your already-open terminal right now.

### Installer Options

| Option | Description |
| --- | --- |
| `--dry-run` | Print the full plan (including pre-edit and post-edit checks) and exit without changing any file |
| `--yes` | Accept the shell startup file `PATH` edit without prompting (does not skip `--purge` confirmation) |
| `--no-modify-path` | Install the binaries without editing any shell startup file |
| `--setup-path` | Run only the `PATH` setup step for an existing installation read from the manifest (works with `--yes`, `--dry-run`, `--shell`) |
| `--version <tag>` | Install a specific release tag (e.g., `v1.0.0`); also allows an explicit downgrade |
| `--shell <name>` | Override login shell detection (`bash`, `zsh`, `fish`, or `sh`) |
| `--status` | Show the installed version, binary paths, and edited shell files with backup paths |
| `--uninstall` | Remove installed binaries, marked `PATH` blocks, and the install manifest |
| `--purge` | Use with `--uninstall` to also delete your settings and data after explicit confirmation |
| `--help` | Show installer usage help and exit |

### Supported Platforms and Shells

- **Platforms**: Linux `x86_64` and Linux `aarch64` (statically linked `musl` binaries).
- **Shells**:
  - `bash`: `~/.bashrc` (or `~/.bash_profile` if `~/.bashrc` does not exist)
  - `zsh`: `${ZDOTDIR:-$HOME}/.zshrc`
  - `fish`: `${XDG_CONFIG_HOME:-$HOME/.config}/fish/conf.d/yalda-calendar.fish`
  - Other shells: `~/.profile`

### Installing Without the Script (Manual Verification & Install)

If you prefer to download and verify everything yourself:

```sh
# 1. Download the archive for your architecture, SHA256SUMS, and (optionally) gh attestation
TAG="v1.0.0"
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

---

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

---

## Quick Start & Usage Reference

### Quick Start

```sh
ycal                 # Compact calendar for this month
ycal -3              # 3-month compact view
ycal -y              # Whole-year compact view
ycal -e              # Compact calendar with this month's events
ycal -f              # Full-screen interactive TUI
ycal -i              # Compact inline interactive mode (~10-12 lines)
yalda-calendar       # Full-screen interactive TUI
```

You can also jump directly to dates or switch calendars:

```sh
ycal -j              # Jalali-primary compact calendar
ycal azar 1405       # Jump to Azar 1405
ycal 3 2027          # March 2027
ycal next 2          # Two months ahead (also: prev, prev 2, +1)
```

### Full Usage Reference

Matches `ycal --help` and `yalda-calendar --help`:

```text
Yalda Calendar (ycal / yalda-calendar) - Dual Gregorian & Jalali calendar

QUICK START:
  ycal                 Compact calendar for this month (yalda-calendar: full-screen)
  ycal -3e             3-month view with events        ycal -j     Jalali-primary
  ycal azar 1405       Jump to Azar 1405               ycal next   Next month
  ycal t | e | m | f   Short aliases for today / events / month / full

MODES & FLAGS (last conflicting flag wins for mode, layout, and calendar):
  -c, --compact        Non-interactive scrollback calendar
  -f, --full           Full-screen interactive TUI
  -i, --inline         Compact inline interactive mode (~10-12 lines)
  -d / -m / -s         Force dual, merged, or single layout
  -g / -j              Gregorian or Jalali primary calendar
  -3 / -y / -e / -t    3-month / whole-year / events / today summary
  -w <N>               Force output width in columns

COMMANDS:
  today (t) [--json]   events (e) [--from D] [--days N] [--json]
  month (m) [-g|-j] [<TARGET>] [--json]    full (f)
  -h, --help           Show this help        -V, --version   Show version
  convert (-g|-j) <YYYY-MM-DD> [--json]    Convert a date between calendars
```

**Precedence & non-TTY behavior**: Command-line flags always override `settings.toml`, and `settings.toml` always overrides built-in defaults. When `stdout` is not a terminal (for example, when piped), `-f`, `-i`, and `default_mode = "full"` fall back to non-interactive compact output with zero ANSI color codes.

### Interactive Keybindings

#### Full-Screen Mode (`yalda-calendar` / `-f`)

| Key | Action |
| --- | --- |
| `h` / `Left`, `l` / `Right` | Move one day (Month view) or one month (Year view) |
| `k` / `Up`, `j` / `Down` | Move one week (Month view) or one row (Year view) |
| `[` / `PageUp`, `]` / `PageDown` | Previous / next month (Month view) or year (Year view) |
| `{`, `}` | Previous / next year |
| `Tab` or `m` | Toggle primary calendar (Gregorian / Jalali) |
| `t` | Jump to today |
| `1` | Switch to Month view |
| `2` or `y` | Toggle Year overview (`Enter` opens selected month) |
| `3` or `u` | Toggle 60-day Upcoming Events view |
| `g` | Open quick date jump prompt |
| `/` | Open event search prompt |
| `c` or `Enter` (when `< 40×16`) | Print compact mode output and exit |
| `q`, `Esc`, `Ctrl+c` | Quit (or return to Month view from sub-views) |

#### Inline Interactive Mode (`-i` / `--inline`)

| Key | Action |
| --- | --- |
| `Left` / `h` / `p`, `Right` / `l` / `n` | Previous / next month |
| `Up` / `k`, `Down` / `j` | Previous / next year |
| `t` | Jump to today's month |
| `Tab` or `m` | Toggle primary calendar |
| `q`, `Esc`, `Ctrl+c` | Quit and leave a clean final calendar in scrollback |

### Settings Reference (`settings.toml`)

Stored at `${XDG_CONFIG_HOME:-$HOME/.config}/yalda-calendar/settings.toml`. Unknown keys or invalid values print a short warning to `stderr`, skip only that entry, and continue with defaults:

| Key | Allowed Values | Default |
| --- | --- | --- |
| `default_mode` | `"compact"`, `"full"` | By binary (`ycal` → `"compact"`, `yalda-calendar` → `"full"`) |
| `layout` | `"auto"`, `"dual"`, `"merged"`, `"single"` | `"auto"` |
| `primary_calendar` | `"gregorian"`, `"jalali"` | `"gregorian"` |
| `week_start` | `"sunday"`, `"monday"`, `"saturday"` | `"sunday"` (Jalali always starts Saturday) |
| `show_events` | `true`, `false` | `false` |
| `persian_digits` | `true`, `false` | `false` |
| `theme` | `"pastel-bloom"`, `"pastel-daylight"`, `"high-contrast"` | `"pastel-bloom"` |
| `[theme_overrides]` | `<role> = "#RRGGBB" \| "<ansi>" \| "reset"` | None |

---

## Events and Themes

- **Events**: On first run, Yalda Calendar copies its built-in `data/events/jalali.toml` and `data/events/gregorian.toml` into `${XDG_CONFIG_HOME:-$HOME/.config}/yalda-calendar/events/` if that directory does not exist. You can add, edit, or delete `.toml` entries there at any time without recompiling.
- **Themes**: Choose between `pastel-bloom` (default), `pastel-daylight`, and `high-contrast` in `settings.toml`, or customize individual color roles under `[theme_overrides]`. Yalda Calendar automatically respects `NO_COLOR` and adapts colors to your terminal's capability.

---

## Troubleshooting

- **`command not found` after installing**: An already-open terminal does not pick up shell startup changes until you run `source` (or `.`) or open a new terminal. You can also run `export PATH="$PATH:${XDG_BIN_HOME:-$HOME/.local/bin}"` right away, or finish `PATH` setup later with `curl -fsSL https://github.com/um-ellie/yalda-calendar/releases/latest/download/install.sh | sh -s -- --setup-path` (or `sh install.sh --setup-path`).
- **Checking which shell was detected**: The installer reads your login shell from your system account database (`getent passwd "$USER"`), falling back to `$SHELL`. Run `sh install.sh --status` to inspect your install state, or pass `--shell bash|zsh|fish|sh` to configure a specific shell.
- **Name conflict with `ycal`**: If another program or script named `ycal` already exists on your system, the installer leaves it untouched and installs only `yalda-calendar`. You can add `alias ycal='yalda-calendar'` to your shell startup file if you want a short alias.
- **Shell file managed by a dotfiles tool (chezmoi, stow, Nix, etc.)**: Pass `--no-modify-path` so the installer never touches your managed shell files, and add `export PATH="$PATH:$HOME/.local/bin"` in your dotfiles source instead.
- **Finding backups**: Before editing any shell startup file, the installer saves a timestamped copy right next to the target file (for example, `~/.bashrc.bak.20261208163000`). Run `sh install.sh --status` to list recorded shell files and their backup paths.

---

## Privacy and Security

- **Offline application**: `yalda-calendar` and `ycal` run 100% offline with zero network access, zero telemetry, zero analytics, and zero user accounts.
- **Minimal installer network access**: `install.sh` sends zero telemetry and makes HTTPS (TLS 1.2+) requests only to download the requested release files and `SHA256SUMS` from `https://github.com/um-ellie/yalda-calendar/releases/...`, verifying checksums before installing anything.
- **Reporting a problem**: Please open an issue at <https://github.com/um-ellie/yalda-calendar/issues>.

---

## Development

### Building and Testing

```sh
# Build release binaries (yalda-calendar and ycal)
cargo build --release

# Run Rust formatting, linting, and test gates
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test

# Run installer lint and test suite
tests/installer/run_tests.sh
```

### Project Layout

```text
yalda-calendar/
├── Cargo.toml                        # Package & dual binary targets (yalda-calendar, ycal)
├── install.sh                        # Per-user POSIX sh installer (published with releases)
├── .github/workflows/release.yml     # Tag-triggered multi-arch release & attestation pipeline
├── data/events/
│   ├── gregorian.toml                # Default secular/civic Gregorian events
│   └── jalali.toml                   # Default cultural Iranian/Jalali festivals
├── src/
│   ├── bin/ycal.rs                   # Short-alias binary entry point
│   ├── calendar/                     # Pure date conversion, formatting, shorthand parser, grids
│   ├── cli/                          # Argument parser, compact renderer, JSON/text commands
│   ├── events/                       # TOML event loading and recurrence rules
│   ├── theme/                        # Pastel palettes, color degradation, and settings.toml
│   ├── tui/                          # Full-screen & inline interactive TUI
│   ├── lib.rs                        # Shared application dispatch & mode precedence
│   └── main.rs                       # yalda-calendar binary entry point
└── tests/
    ├── installer/                    # Shellcheck, dash/bash, and container test matrix
    └── *.rs                          # CLI, events, round-trip, and TUI snapshot tests
```

### Making a Release

Releases are built and published automatically by [.github/workflows/release.yml](file:///home/ellie/Documents/Projects/yalda-calendar/.github/workflows/release.yml) when a semantic version tag matching `Cargo.toml` (for example `v1.0.0`) is pushed:

1. Update `version` in `Cargo.toml` and commit.
2. Create and push the matching tag (`git tag v1.0.0 && git push origin v1.0.0`).
3. The workflow validates the tag, runs Rust and installer gates, builds static `x86_64` and `aarch64` `musl` archives, generates `SHA256SUMS` and build provenance attestations, publishes the GitHub Release with `install.sh`, and runs a post-publish clean-container smoke test.
