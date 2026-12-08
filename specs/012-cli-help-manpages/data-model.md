# Data Model: Concise CLI Help & Man Pages

**Feature**: `012-cli-help-manpages` | **Date**: 2026-12-08

## Entities

### 1. `HelpTopic` (CLI Help Routing)
Represents which help text to render and print to stdout before exiting with status `0`.
- `Short`: Triggered by top-level `-h` (or `-h` combined with top-level flags). Renders the concise ~20-line summary.
- `Long`: Triggered by top-level `--help` or `help` (or `--help` combined with top-level flags). Renders the full grouped reference (`Mode`, `Layout`, `Calendar`, `Range`, `Other`).
- `Subcommand(SubcommandHelp)`: Triggered by `<subcommand> -h`, `<subcommand> --help`, or `help <subcommand>`.

### 2. `SubcommandHelp`
Enumerates the five subcommands with dedicated help pages (supporting both full names and short aliases):
- `Events` (`events`, `e`)
- `Month` (`month`, `m`)
- `Convert` (`convert`)
- `Today` (`today`, `t`)
- `Full` (`full`, `f`)

### 3. Man Page Assets
- `man/ycal.1`: Hand-written `man(7)` roff manual page covering `NAME`, `SYNOPSIS`, `DESCRIPTION` (`ycal` compact default vs. `yalda-calendar` full-screen default), `COMMANDS` (with aliases), `OPTIONS` (grouped, with `dual`/`merged`/`single` layout definitions and "last conflicting flag wins" rule), `DATE TARGETS`, `EXAMPLES`, `ENVIRONMENT`, `FILES`, `EXIT STATUS`, and `SEE ALSO`.
- `man/yalda-calendar.1`: Hand-written roff redirect `.so man1/ycal.1`.

### 4. Installer Manifest Entries
- Existing manifest (`install-manifest.tsv`) records installed files for `--uninstall`.
- New man page entries recorded in the manifest:
  - `${XDG_DATA_HOME:-$HOME/.local/share}/man/man1/ycal.1`
  - `${XDG_DATA_HOME:-$HOME/.local/share}/man/man1/yalda-calendar.1`
