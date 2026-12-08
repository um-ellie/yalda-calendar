# Feature Specification: Concise CLI Help & Man Pages

**Feature Branch**: `012-cli-help-manpages`

**Created**: 2026-12-08

**Status**: Draft

**Input**: User description: "Redesign the CLI help for the Yalda Calendar tool to be short and clean, like ripgrep, fd and bat. Make -h fit in about 20 lines, --help show complete grouped options, give each subcommand its own --help, keep existing behavior and flags unchanged, add ycal.1 and yalda-calendar.1 man pages, install them via the install script, and keep all text in English."

## Clarifications

### Session 2026-12-08

- Q: How should help text be structured given the current CLI implementation? → A: The project prints help by hand without a CLI parser crate; keep it hand-written with separate short (`-h`) and long (`--help`) help outputs, and do not introduce any new dependency.
- Q: How should the `-h` layout be produced? → A: Match the requested `-h` layout exactly by printing the hand-written text directly rather than approximating with a template.
- Q: How should the man pages be authored? → A: Write `ycal.1` and `yalda-calendar.1` by hand (do not auto-generate them) so explanations of layouts, aliases, and the "last conflicting flag wins" rule are complete.
- Q: What verification outputs are required before completion? → A: Verify and capture real outputs for `ycal -h | wc -l` (<= 22), `ycal -h`, `ycal --help`, `ycal events --help`, `yalda-calendar -h`, `man -l ycal.1` (and `mandoc -Tlint ycal.1` if available) with zero warnings, and post-install `man ycal` and `man yalda-calendar` opening identical content.
- Q: Are any flag, behavior, or exit-code changes permitted? → A: No; keep all existing behavior, flags, aliases, and exit codes unchanged.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Quick-Reference Short Help (`-h`) (Priority: P1)

A terminal user wants a fast reminder of the most common commands and options without scrolling through pages of documentation. When they run `ycal -h` or `yalda-calendar -h`, they see a concise, ~20-line summary that fits comfortably on a single small terminal screen and points them to the manual page for full details.

**Why this priority**: Most CLI invocations of `-h` are quick memory checks during daily work. A compact, scannable summary delivers immediate value and matches the ergonomics of modern CLI tools like `ripgrep`, `fd`, and `bat`.

**Independent Test**: Run `ycal -h` and `yalda-calendar -h` in a standard 80x24 terminal and verify the output fits within ~20 lines, contains all required elements, and requires no scrolling.

**Acceptance Scenarios**:

1. **Given** a user runs `ycal -h` or `yalda-calendar -h`, **When** the help text is printed, **Then** the total output is approximately 20 lines (at most 22 lines) and written entirely in English.
2. **Given** the short help output, **When** the user reads it, **Then** it includes:
   - A one-line description of Yalda Calendar
   - A two-line Usage section showing both the options form and the command form
   - Commands with their short aliases (e.g., `today, t`, `events, e`, `month, m`, `full, f`, `convert`)
   - Only the most common options: `-j`, `-g`, `-3`, `-y`, `-e`, `-f`, `--json`, `-h`, `-V`
   - Two short usage examples
   - A final line: `See 'man ycal' for more.`

---

### User Story 2 - Complete Grouped Long Help (`--help`) (Priority: P2)

A user exploring more options—such as layout modes (`dual`, `merged`, `single`), inline interactive mode, width overrides, or today-summary lines—runs `ycal --help` or `yalda-calendar --help`. They receive the complete list of options organized into clear functional groups with a one-line explanation for every flag.

**Why this priority**: Users who need less common flags should not have to leave the terminal to discover what `dual`, `merged`, and `single` mean or which flags control range vs. layout.

**Independent Test**: Run `ycal --help` and verify every supported option appears under the five required groups with clear one-line descriptions, while all existing CLI flags and behaviors remain unchanged.

**Acceptance Scenarios**:

1. **Given** a user runs `ycal --help` or `yalda-calendar --help`, **When** the help text is printed, **Then** all options are grouped under **Mode**, **Layout**, **Calendar**, **Range**, and **Other**.
2. **Given** the **Layout** group in `--help`, **When** the user reads the flag descriptions, **Then** `-d`/`--dual`, `-m`/`--merged`, and `-s`/`--single` each have a clear one-line explanation defining what dual, merged, and single layouts mean.
3. **Given** all existing CLI flags, aliases, and date-target behaviors, **When** a user invokes any existing command or flag combination, **Then** behavior is 100% identical to before this change.

---

### User Story 3 - Subcommand-Specific Help (Priority: P2)

A user wants to know the exact options for a specific subcommand (`events`, `month`, `convert`, `today`, `full`, or their short aliases) without wading through top-level calendar display options. Running `<subcommand> --help` shows focused help for that subcommand alone.

**Why this priority**: Subcommands like `events` (`--from`, `--days`, `--json`) and `convert` (`-g`, `-j`, `--json`) have distinct arguments and rules; showing subcommand-specific help prevents confusion and errors.

**Independent Test**: Run `--help` on each subcommand (`events`, `month`, `convert`, `today`, `full`) and verify each displays only its own description, usage, and specific options.

**Acceptance Scenarios**:

1. **Given** a user runs `ycal events --help` (or `ycal e --help`), **When** help is displayed, **Then** it shows only `events` usage and its specific options (`--from`, `--days`, `--json`, `-h`, `--help`).
2. **Given** a user runs `ycal month --help`, `ycal convert --help`, `ycal today --help`, or `ycal full --help` (or their short aliases), **When** help is displayed, **Then** each shows its own focused usage and only the options valid for that subcommand.

---

### User Story 4 - Manual Pages & Installer Integration (Priority: P3)

A user wants thorough reference documentation offline in standard Unix `man` format, covering all options, conflict-resolution rules, binary differences, examples, and exit codes. Running the installer places the manual pages in the user's standard man directory so `man ycal` and `man yalda-calendar` work immediately, and uninstalling removes them cleanly.

**Why this priority**: Keeping `-h` and `--help` crisp requires moving deep reference material (like the "last conflicting flag wins" rule, `ycal` vs. `yalda-calendar` defaults, and exit status codes) into dedicated man pages.

**Independent Test**: Install via the install script (or verify in a staged user man directory) and run `man ycal` and `man yalda-calendar`, confirming both open the complete English manual page, and verify uninstallation removes the installed man pages cleanly.

**Acceptance Scenarios**:

1. **Given** the repository includes `ycal.1` and `yalda-calendar.1`, **When** a user views `yalda-calendar.1`, **Then** it redirects to `ycal.1` (via roff `.so man1/ycal.1` or symlink) so both `man ycal` and `man yalda-calendar` present the same authoritative manual.
2. **Given** a user reads `man ycal`, **When** they inspect its sections, **Then** it documents in English:
   - All top-level and subcommand options
   - The "last conflicting flag wins" rule for mode, layout, and calendar flags
   - All command aliases (`t`, `e`, `m`, `f`)
   - The difference between `ycal` (compact output by default) and `yalda-calendar` (full-screen interactive mode by default)
   - Practical examples
   - Exit status codes
3. **Given** a user runs the per-user install script, **When** installation completes, **Then** `ycal.1` and `yalda-calendar.1` are installed to `~/.local/share/man/man1` (respecting `$XDG_DATA_HOME/man/man1` if set), recorded in the install manifest for clean removal on `--uninstall`, and both `man ycal` and `man yalda-calendar` work.
4. **Given** system-wide or distribution packaging documentation, **When** a user or packager installs system-wide, **Then** `/usr/local/share/man/man1` is documented as the standard system man path (without the per-user install script requiring `root` or `sudo`).

---

### Edge Cases

- What happens when `ycal -h` is invoked in a subcommand context (e.g., `ycal events -h`)? It should display concise subcommand help without executing the subcommand and exit with status `0`.
- What happens when `ycal help` or `ycal help <subcommand>` is run? It should behave consistently with `--help` (exit `0` and display the corresponding help text).
- What happens when `$MANPATH` does not include `~/.local/share/man` on some systems? `man` on modern Linux distributions searches `~/.local/share/man` automatically when `PATH` includes `~/.local/bin` or via `manpath`; the installer summary should note the installed man page path and verify `man ycal` / `man yalda-calendar` if `man` is available.
- What happens if `install.sh` is run with `--dry-run` or `--uninstall`? `--dry-run` must show the planned man page files without writing them, and `--uninstall` must remove only the man page files recorded in the manifest.
- What happens if `--help` or `-h` is combined with other flags (e.g., `ycal -j -h` or `ycal -3 --help`)? Help should still be displayed and exit `0` without rendering a calendar.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Short help (`-h`) for both `ycal` and `yalda-calendar` MUST fit in approximately 20 lines (at most 22 lines) and include only:
  - A one-line description
  - A two-line Usage block (options form and command form)
  - Commands with aliases (e.g., `today, t`)
  - The common options `-j`, `-g`, `-3`, `-y`, `-e`, `-f`, `--json`, `-h`, `-V`
  - Two short examples
  - A final line: `See 'man ycal' for more.`
- **FR-002**: Long help (`--help`) MUST display the complete option list grouped under **Mode**, **Layout**, **Calendar**, **Range**, and **Other**, with a one-line explanation for every flag, including clear definitions of what `dual`, `merged`, and `single` layouts mean.
- **FR-003**: Each subcommand (`events`, `month`, `convert`, `today`, `full`, and their aliases) MUST provide its own `--help` output listing only that subcommand's description, usage, and specific options (such as `--from`, `--days`, `--json`, `-g`, `-j`).
- **FR-004**: Existing CLI behavior, flags, aliases, argument parsing rules, and exit codes MUST remain unchanged; only help text presentation and documentation are modified. No new external dependencies MAY be added for help rendering.
- **FR-005**: The project MUST include hand-written Unix manual pages `ycal.1` and `yalda-calendar.1` (not auto-generated), where `yalda-calendar.1` redirects to `ycal.1` (via `.so man1/ycal.1` or symlink).
- **FR-006**: `ycal.1` MUST document all options, the "last conflicting flag wins" rule, command aliases, the default behavior difference between `ycal` (compact) and `yalda-calendar` (full-screen), usage examples, and exit status codes.
- **FR-007**: The per-user install script MUST install `ycal.1` and `yalda-calendar.1` into `~/.local/share/man/man1` (or `$XDG_DATA_HOME/man/man1` when `$XDG_DATA_HOME` is set), include them in dry-run output and the uninstall manifest, and verify `man ycal` and `man yalda-calendar` when `man` is available. System-wide installation to `/usr/local/share/man/man1` MUST be documented for manual/package installs without requiring `root` or `sudo` in the per-user installer.
- **FR-008**: All CLI help text, manual pages, and source comments MUST be written in English and comply with the project Content Policy (no prohibited terms or `dual-cal` references).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: `ycal -h | wc -l` and `yalda-calendar -h | wc -l` each output 22 or fewer lines of plain, readable English text that fits on a standard 80x24 terminal without scrolling.
- **SC-002**: `ycal --help` outputs 100% of supported CLI flags organized into the 5 specified groups (`Mode`, `Layout`, `Calendar`, `Range`, `Other`) with a one-line explanation per flag.
- **SC-003**: All 5 subcommands (`events`, `month`, `convert`, `today`, `full`) and their aliases return distinct, accurate `--help` output containing only options valid for that subcommand (verified directly with `ycal events --help` and counterparts).
- **SC-004**: 100% of existing CLI argument-parsing, exit-code, and command-execution tests continue to pass without behavioral regressions.
- **SC-005**: `man -l ycal.1` renders without warnings (and `mandoc -Tlint ycal.1` passes cleanly if `mandoc` is installed), and after running the installer, `man ycal` and `man yalda-calendar` both exit `0` and display the same full manual page, while `--uninstall` leaves zero leftover man page files.

## Assumptions

- The per-user install script continues to run strictly without `root` or `sudo` privileges, installing man pages to `~/.local/share/man/man1` (respecting `$XDG_DATA_HOME`); `/usr/local/share/man/man1` is supported and documented for system-wide/package installations rather than elevated by the user installer.
- Existing configuration precedence (CLI flags > user settings > built-in defaults) and all existing subcommand/flag semantics remain unchanged.
- `README.md` will be updated in sync with the new help output and man page installation details during implementation.
