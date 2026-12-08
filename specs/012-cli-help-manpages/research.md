# Research: Concise CLI Help & Man Pages

**Feature**: `012-cli-help-manpages` | **Date**: 2026-12-08

## Decisions & Rationale

### 1. Hand-Written Help vs. Adding a CLI Dependency (`clap`)
- **Decision**: Keep the existing zero-dependency hand-written parser in `src/cli/args.rs` and implement separate hand-written functions for short help (`-h`), long help (`--help` / `help`), and per-subcommand help (`events`, `month`, `convert`, `today`, `full`, and their aliases).
- **Rationale**: `Cargo.toml` currently has zero CLI parser dependencies (`chrono`, `crossterm`, `ratatui`, `serde`, `toml`, `unicode-width` only). User clarification A explicitly instructs: *"If help is printed by hand, keep it hand-written and add separate functions for -h (short) and --help (long). Do not introduce a new dependency just for this."* Clarification B reinforces printing the exact `-h` layout directly rather than approximating with a template. This also preserves cold startup (<100 ms) and zero binary size bloat.
- **Alternatives considered**: Adding `clap` with `short_help`/`long_help`/`help_template` — rejected because `clap` is not in `Cargo.toml` and adding a new dependency is explicitly prohibited.

### 2. Distinguishing `-h` vs. `--help` and Subcommand Help Routing
- **Decision**: Replace `CliCommand::Help` with `CliCommand::Help(HelpTopic)` (or `HelpKind` + `HelpTarget`), where:
  - Top-level `-h` → `HelpTopic::Short`
  - Top-level `--help` or `help` → `HelpTopic::Long`
  - Subcommand `-h` or `--help` (and `help <subcommand>`) → `HelpTopic::Subcommand(SubcommandKind)` (`Events`, `Month`, `Convert`, `Today`, `Full`), where `-h` on a subcommand prints the concise subcommand help (all subcommand helps are already short, ~10–15 lines).
- **Rationale**: Preserves all existing flag parsing, "last conflicting flag wins" behavior, and exit code `0` for help invocations while routing `-h`, `--help`, and `<subcommand> --help` cleanly.
- **Alternatives considered**: Keeping a single `CliCommand::Help` variant — insufficient because `-h` and `--help` must produce different outputs, and each subcommand needs its own `--help`.

### 3. Binary Name Awareness in Help (`ycal` vs. `yalda-calendar`)
- **Decision**: Keep `ycal` as the primary short command in examples/usage and mention `yalda-calendar` in the description/man-page reference, or parameterize if needed so both `ycal -h` and `yalda-calendar -h` show accurate, consistent help within <= 22 lines.
- **Rationale**: Both binaries share `yalda_calendar::run_app()`. Ensuring `ycal -h | wc -l` and `yalda-calendar -h | wc -l` are both <= 22 lines satisfies SC-001 and verification item D.

### 4. Hand-Written Man Pages & Redirect Mechanism
- **Decision**: Author `man/ycal.1` by hand in standard `mdoc`/`man` (`troff -man`) macro format, and author `man/yalda-calendar.1` containing `.so man1/ycal.1` (with `install.sh` installing `ycal.1` and `yalda-calendar.1` to `${XDG_DATA_HOME:-$HOME/.local/share}/man/man1/`).
- **Rationale**: Standard Unix man page convention (`ripgrep`, `fd`, `bat` style). Using `.so man1/ycal.1` in `yalda-calendar.1` is portable across `man-db` (Linux) and BSD/macOS `man` and avoids symlink issues in tarballs or filesystems where symlinks might be restricted.
- **Alternatives considered**: Symlink `yalda-calendar.1 -> ycal.1` — `.so man1/ycal.1` works reliably in both git checkouts (`.specify/init-options.json` has `"allow_symlinks": false`) and release archives.

### 5. Installer & Release Archive Integration
- **Decision**:
  - Place `ycal.1` and `yalda-calendar.1` under `man/` in the repository.
  - Update `.github/workflows/release.yml` to copy `man/ycal.1` and `man/yalda-calendar.1` into the release staging directory so release tarballs include them.
  - Update `install.sh` to install `ycal.1` and `yalda-calendar.1` into `${XDG_DATA_HOME:-${HOME}/.local/share}/man/man1` (supporting `--dry-run`, manifest recording `RM_FILE`/`RM_DIR` for `--uninstall`, and post-install `man ycal` / `man yalda-calendar` verification when `man` is available).
  - Document `/usr/local/share/man/man1` in `README.md` and `ycal.1` for system-wide/package installs without requiring `root` or `sudo` in `install.sh` (Constitution Section XI).
- **Rationale**: Keeps `install.sh` 100% rootless, reversible, and transparent while ensuring `man ycal` and `man yalda-calendar` work out of the box after installation.
