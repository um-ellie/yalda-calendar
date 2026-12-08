# Feature Specification: Security Hardening & Bug Fixes

**Feature Branch**: `014-security-bug-fixes`  
**Created**: 2026-12-09  
**Status**: Draft  
**Input**: User description: "کل پروژه من رو بررسی کن و مشکلات امنیتی و باگ های خطا اون رو پیدا کن"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Safe & Hardened Installation and Path Configuration (Priority: P1)

A user installs or updates Yalda Calendar using the per-user installer script, including on systems with custom environment variables, version flags, or shared temporary directories, without risk of command injection, path traversal, or insecure network downgrades.

**Why this priority**: The installer runs directly on the user's machine and edits shell startup files; any input validation gap or insecure temporary file handling poses the highest security risk in the project.

**Independent Test**: Can be fully tested by passing malformed version tags, shell-metacharacter paths, and simulated non-HTTPS URLs to the installer in dry-run and container test suites, verifying that unsafe inputs are rejected cleanly.

**Acceptance Scenarios**:

1. **Given** a user supplies a malformed or traversal-containing version tag, **When** the installer runs, **Then** it rejects the tag with a clear error before making any network request or file operation.
2. **Given** the user's binary directory path contains special characters or shell metacharacters, **When** the installer prepares or writes shell startup configuration, **Then** the path is safely quoted or rejected without allowing unintended command execution.
3. **Given** a default installation without explicit test overrides, **When** the installer fetches release metadata or archives, **Then** it strictly enforces encrypted transport and refuses downgrade or non-HTTPS redirects.
4. **Given** the installer stages binaries into the destination directory, **When** temporary files are created, **Then** they use unpredictable, collision-resistant names.

---

### User Story 2 - Crash-Free Configuration & Safe Terminal Output (Priority: P1)

A user edits their theme settings or custom event files (including with international/multi-byte characters or untrusted event descriptions) and runs the calendar in interactive or command-line mode without application panics or terminal escape injection.

**Why this priority**: A malformed hex color with multi-byte characters currently causes an immediate application crash (panic), and unescaped control characters in event data can manipulate the user's terminal.

**Independent Test**: Can be fully tested by loading settings containing multi-byte strings in color fields and event files containing terminal control characters, verifying graceful warnings and sanitized output.

**Acceptance Scenarios**:

1. **Given** a settings file contains a 6-byte non-ASCII string as a hex color value, **When** the application loads settings, **Then** it reports a friendly configuration warning and falls back to the default color without crashing.
2. **Given** an event file contains terminal escape or control characters in an event name or description, **When** the application displays events in compact or interactive mode, **Then** control characters are stripped or neutralized so terminal state cannot be altered.

---

### User Story 3 - Accurate Multi-Year Event Queries & Boundary Calendar Behavior (Priority: P2)

A user queries upcoming events over ranges longer than one year, views months that straddle two Gregorian years (such as Jalali Dey), or navigates to boundary dates (years 1900/2100 Gregorian or 1278/1479 Jalali) and sees complete, accurate events and grids without errors.

**Why this priority**: Missing event markers on year-straddling months and failures on boundary Jalali years/months directly violate date and event correctness.

**Independent Test**: Can be fully tested by querying events across 700+ days, viewing Dey 1405 in interactive mode, and running compact/inline commands on boundary years 1278 and 1479.

**Acceptance Scenarios**:

1. **Given** a user requests upcoming events for more than 365 days, **When** the query spans multiple calendar years, **Then** events in all covered years are returned in chronological order.
2. **Given** a user views a month that straddles two Gregorian years (e.g., Dey 1405), **When** the calendar grid renders, **Then** event markers appear for days in both Gregorian years regardless of which day is selected.
3. **Given** a user views the whole-year compact view or switches calendars on boundary Jalali months (such as 1278-10 or 1479), **When** the view renders or toggles, **Then** valid months are displayed and calendar toggling succeeds without error.
4. **Given** a user runs the static month command, **When** user preferences (such as week start or Persian digits) are configured, **Then** those preferences are respected and only relevant years' events are evaluated.

---

### Edge Cases

- What happens when `XDG_CONFIG_HOME` is set to whitespace only? Both settings and event loaders should handle it consistently.
- What happens when the installer runs twice within the same second? Backup filenames for shell startup files should not collide or overwrite the earlier backup.
- What happens when inline interactive mode is started with whole-year or target arguments? It should either honor the initial target or prevent scrollback corruption when output exceeds terminal height.
- What happens when a user's settings specify compact-interactive mode as default? The settings parser should recognize it consistently.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The installer MUST validate release version tags against a strict semantic version format before constructing download URLs or local file paths.
- **FR-002**: The installer MUST safely handle or reject binary directory paths containing shell metacharacters or newlines before writing to shell startup files.
- **FR-003**: The installer MUST create temporary staging files using unpredictable unique names and avoid backup filename collisions when run multiple times in the same second.
- **FR-004**: Color parsing MUST validate that hex color inputs are pure ASCII before slicing, returning a descriptive error instead of panicking on multi-byte UTF-8 input.
- **FR-005**: Event and configuration text rendered to the terminal MUST sanitize or strip terminal control/escape sequences.
- **FR-006**: Upcoming event queries MUST cover every calendar year spanned by the requested day range rather than stopping at the next year.
- **FR-007**: Interactive month grid rendering MUST load events for all Gregorian years visible in the current month grid (including adjacent-month and year-straddling cells).
- **FR-008**: Boundary Jalali months and years (1278-10 and 1479) MUST work cleanly across compact year view, dual layout, month event listing, and inline calendar toggling.
- **FR-009**: Month clamping calculations MUST use overflow-safe arithmetic across extreme input values.
- **FR-010**: Static month command and inline interactive mode MUST respect user configuration settings and surface configuration/event loading warnings consistently.

### Key Entities *(include if feature involves data)*

- **Release Tag**: A semantic version identifier used by the installer to locate and verify release archives.
- **Event Definition**: A user-editable cultural, holiday, or seasonal entry whose text fields must be safe for terminal display.
- **Color Override**: A user-supplied color value in settings that must be validated safely before parsing.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Zero panics occur when fuzzing or testing color parsing, date clamping, and boundary Jalali/Gregorian navigation across all supported years (1900–2100).
- **SC-002**: 100% of malformed version tags and unsafe path inputs are rejected by the installer before any file modification or download occurs.
- **SC-003**: Multi-year upcoming event queries (up to 3,650 days) and year-straddling month views return 100% of expected event occurrences and markers.
- **SC-004**: All existing unit, integration, snapshot, and installer container tests continue to pass with zero compiler or linter warnings.

## Assumptions

- Users edit their own configuration and event files locally, or may import community-shared event files, so defense-in-depth against malformed/untrusted text is warranted.
- The supported date range remains 1900-01-01 through 2100-12-31 Gregorian (1278-10-11 through 1479-10-10 Jalali).
