<!--
Sync Impact Report:
- Version change: 1.1.0 -> 1.2.0
- Modified principles: None
- Added sections:
  - X. Documentation and Repository Hygiene (under Core Principles)
  - Required Documentation & Repository Hygiene Gate (under Development Workflow and Quality Gates)
- Removed sections: None
- Follow-up TODOs: None
-->
# Yalda Calendar Constitution

## Core Principles

### I. Language and Platform

The application MUST be written in Rust using the stable toolchain (2021 edition or newer).
The project name MUST be "Yalda Calendar", and both the Rust crate name and the executable
binary name MUST be `yalda-calendar`. This name MUST be used consistently across the package
manifest, binary, documentation, help text, and configuration or data directory paths (for
example `~/.config/yalda-calendar/`). The name `dual-cal` MUST NOT appear anywhere in the
repository.

The application MUST run entirely in the terminal, targeting Linux first, while supporting
macOS and other Unix-like systems without platform-specific workarounds. It MUST NOT include
a GUI, web server, or browser interface. It MUST operate 100% offline with zero network access,
zero telemetry, and zero user accounts, and it MUST ship as a single static or self-contained
binary with no external runtime dependencies.

### II. Date Correctness

Date correctness is the highest priority of the project. Gregorian-to-Jalali and
Jalali-to-Gregorian conversions MUST be exact for at least the Gregorian years 1900 through
2100 (approximately 1279 through 1479 Jalali), including accurate Jalali leap-year calculation
where Esfand has 30 days in leap years and 29 days otherwise.

The 12 Jalali months MUST be modeled in exact order: Farvardin, Ordibehesht, Khordad, Tir,
Mordad, Shahrivar, Mehr, Aban, Azar, Dey, Bahman, and Esfand. The first six months MUST have
31 days, the next five months MUST have 30 days, and Esfand MUST have 29 days in common years
or 30 days in leap years.

Every conversion rule MUST be covered by automated tests, including at minimum these exact
anchor dates:
- `1 Farvardin 1404` = `2025-03-21`
- `1 Farvardin 1405` = `2026-03-21`
- `30 Esfand 1403` = `2025-03-20` (1403 is a leap year)
- `16 Azar 1405` = `2026-12-07`

Approximations MUST NEVER be used silently; if any calendar rule has known range limits or
edge-case boundaries, those limits MUST be explicitly documented in both source code and
user-facing documentation.

### III. Content Policy

The application MUST NOT contain any Islamic religious occasions, ceremonies, mourning days,
or religious public holidays, nor any lunar Hijri calendar support. This prohibition applies
strictly across both calendar systems and across every source file, data file, test fixture,
sample, and documentation page.

The Jalali calendar MUST include ancient and cultural Iranian festivals and celebrations only
(for example: Nowruz, Chaharshanbe Suri, Sizdah Bedar, Tirgan, Mehregan, Sadeh, Yalda, and
Sepandarmazgan). The Gregorian calendar MUST include standard, widely recognized secular and
civic holidays and observances, with the United States as the default region.

Calendar events MUST be stored in plain, human-editable data files rather than hard-coded in
application logic, enabling users to add, modify, or remove events without recompiling.

### IV. Visual Quality

The terminal interface MUST deliver a polished, readable visual design featuring a vivid
pastel color palette, Unicode box-drawing characters with rounded corners, consistent spacing,
and a clear visual hierarchy.

Color rendering MUST use 24-bit truecolor when supported by the terminal and degrade
gracefully through 256-color, 16-color, and plain monochrome modes. The application MUST
respect the `NO_COLOR` environment variable. All colors MUST be defined in a single central
theme definition so the palette can be modified in one place, and all text MUST remain
legible on both dark and light terminal backgrounds.

### V. Persian Text Handling

Persian month names and weekday names MUST render accurately in terminal environments.
Latin digits MUST be the default display format, with Persian digits available as an optional
user setting.

Right-to-left (RTL) text MUST NEVER break table or box alignment. All layout calculations
MUST measure terminal display width rather than byte length or character count, and RTL
strings MUST be confined to explicitly bounded cells.

### VI. Code Quality

All code MUST be idiomatic Rust. `unsafe` code is prohibited unless explicitly justified in
writing with safety invariants documented at the call site. Builds MUST produce zero compiler
warnings and zero `clippy` warnings, and all code MUST be formatted with `rustfmt`.

Date and calendar logic MUST reside in a pure library module completely decoupled from the
terminal user interface so it can be tested headlessly without a terminal. Public items MUST
have doc comments, modules MUST remain small and focused, date logic and event rules MUST
have thorough unit tests, and UI rendering SHOULD be covered by snapshot-style tests where
practical.

### VII. Project Language

All source code, comments, identifiers, commit messages, tests, and documentation MUST be
written in English. User-facing Persian strings (such as month names, weekday names, and
festival names) MUST be stored as structured data pairing an English name and a Persian name
side by side.

### VIII. Simplicity and Growth

Development MUST start small and implement only what the active specification requires, while
keeping module boundaries clean and extensible for future capabilities (such as additional
regions, user-defined events, and extra calendar views).

The dependency tree SHOULD remain minimal, preferring a few well-chosen, well-maintained
crates over many small dependencies. Startup time MUST stay under 100 ms, and navigation
between months MUST feel instantaneous.

### IX. Quick Access First

Every feature MUST be reachable with very few keystrokes, both through concise command-line
flags or subcommands and through direct, minimal keybindings in interactive mode.

The application MUST provide both a fast, non-interactive, scrollback-friendly output mode and
a rich full-screen interactive mode. Both modes MUST share the same date logic, event data,
and central theme definition so calculations, content, and styling remain consistent.

Configuration precedence MUST be strictly deterministic: command-line flags MUST always
override user settings, and user settings MUST always override built-in defaults.

### X. Documentation and Repository Hygiene

Documentation and repository hygiene are mandatory parts of every change (new feature,
changed behavior, bug fix, renamed or removed file, new dependency, or new setting). Before
any task is considered done, the following checklist MUST be executed:

1. **`README.md` Accuracy**: Whenever a change adds, removes, or alters user-visible behavior
   (commands, flags, short aliases, keyboard shortcuts, modes, settings keys and defaults,
   supported terminals, output formats, install/build/test steps, or requirements),
   `README.md` MUST be updated in the same change. It MUST stay accurate, concise, and in
   English (description, features, installation, quick start, usage reference, settings
   reference, themes, events data files, development/testing instructions, and license/credits
   if present), with stale statements removed and examples kept runnable and consistent with
   real `--help` output. If unsure what to write, ask instead of leaving `README.md` outdated.
2. **`.gitignore` Hygiene**: Whenever a change introduces new generated, local, or private
   files (build artifacts, caches, logs, generated test snapshots, editor/OS files, local
   settings or personal data files, temporary files), matching patterns MUST be added to
   `.gitignore` in the same change. Build artifacts (`target/`), secrets, and personal local
   configuration MUST NEVER be committed; versioned project files (source code, `Cargo.lock`
   for this binary project, shipped event data files, tests, docs, and spec files) MUST NOT
   be ignored.
3. **Synchronized Metadata & References**: `--help` text, `--version` output, `Cargo.toml`
   metadata (name, version, description, license, binary names), `CHANGELOG.md` (if present,
   adding a short entry for every user-visible change), and shipped sample settings/data files
   MUST stay in sync with the codebase.
4. **Completion Reporting**: At the end of each task, the final message MUST explicitly state
   which of these files were updated and why, or state `"README/.gitignore checked: no changes
   needed"` with a one-line reason. Silently skipping this check is prohibited.

## Technical Constraints

- **Target Runtime**: Native Rust binary (`yalda-calendar`) for Linux (primary) and Unix-like
  systems (macOS), operating strictly offline in a terminal emulator.
- **Configuration & Data**: User configuration and human-editable event data files MUST live
  under standard user config paths (e.g., `~/.config/yalda-calendar/`), with no network or
  database server dependencies.
- **Performance Budget**: Cold startup under 100 ms; zero-latency month-to-month navigation.
- **Architecture Separation**: Pure `calendar`/date library crate or module with zero TUI
  dependencies; TUI layer consumes the pure library and centralized theme definitions.

## Development Workflow and Quality Gates

- **Formatting & Linting**: `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings`
  MUST pass with zero warnings before any change is considered complete.
- **Test Verification**: `cargo test` MUST pass all date-conversion anchor tests, leap-year
  boundary tests, event-loading tests, and UI snapshot tests.
- **Content Audit**: Every new data file, fixture, and documentation update MUST be verified
  against Section III (Content Policy) and Section I (no `dual-cal` references).
- **Documentation & Hygiene Gate (Definition of Done)**: Every implementation plan, task
  list, and implementation MUST include and complete the Section X checklist (`README.md`,
  `.gitignore`, `--help`/`--version`/`Cargo.toml`/`CHANGELOG.md`/sample files sync, and
  explicit completion reporting) before a task is marked done.

## Governance

This constitution supersedes all other project practices and conventions. Any proposed
amendment MUST be documented with a rationale, reviewed against existing principles, and
accompanied by a semantic version bump (`MAJOR.MINOR.PATCH`):
- **MAJOR**: Backward-incompatible governance changes, principle removals, or redefinitions.
- **MINOR**: New principles, new sections, or materially expanded requirements.
- **PATCH**: Clarifications, wording improvements, or non-semantic refinements.

All specifications, implementation plans, tasks, and code reviews MUST verify compliance with
this constitution, and any intentional exception or complexity MUST be explicitly justified.

**Version**: 1.2.0 | **Ratified**: 2026-12-07 | **Last Amended**: 2026-12-07
