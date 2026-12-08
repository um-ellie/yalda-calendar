# Feature Specification: Audit Security & Correctness Fixes

**Feature Branch**: `015-audit-security-fixes`  
**Created**: 2026-12-09  
**Status**: Draft  
**Input**: User description: "Resolve all findings from the 2026-12-09 Security & Correctness Audit Report (INS-01..04, APP-01..09, CI-01..02, REPO-01..02)"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Safe Installer Execution, Download Transport, and Uninstallation (Priority: P1)

A user installs, updates, or uninstalls Yalda Calendar using the installer script in an environment that may contain untrusted environment variables, unusual directory names, or a corrupted/tampered installation manifest. The installer strictly enforces encrypted HTTPS downloads, never expands wildcards or deletes files outside its own installation directories during uninstall or rollback, and safely handles special characters in paths.

**Why this priority**: Unsanitized path expansion during uninstall/rollback (`INS-01`) and silent HTTP downgrade (`INS-02`) are high-severity security vulnerabilities that can lead to arbitrary file deletion or tampered binary downloads.

**Independent Test**: Can be fully tested by running the installer test suite against mocked manifests containing wildcard/outside paths, testing non-HTTPS URL overrides in dry-run mode, and testing unusual installation paths containing single quotes or glob characters.

**Acceptance Scenarios**:

1. **Given** an installation manifest containing a wildcard path or a path outside the expected binary, manual-page, or shell-configuration directories, **When** the user runs the uninstaller or triggers a rollback, **Then** those outside or wildcard-matching files are NOT deleted and the installer rejects or skips the invalid entries safely.
2. **Given** an environment override specifying a plain HTTP URL or non-HTTPS scheme for downloads, **When** the user runs the installer (including in dry-run mode), **Then** the installer refuses the connection with a clear error message and never attempts an unencrypted download.
3. **Given** an installation binary directory path containing single quotes, colons, or wildcard characters, **When** the installer prints manual path-setup instructions or checks whether the directory is already on the user's command search path, **Then** the output contains valid, safe instructions and accurate path-check behavior without syntax or pattern corruption.
4. **Given** a user running `--setup-path` or an interrupted installation, **When** an interrupt or termination signal occurs or a manifest is written, **Then** the manifest is staged atomically in its target directory, `--setup-path` cleans up/rolls back safely on interruption, and manual pages are never read from an arbitrary current working directory fallback.

---

### User Story 2 - Terminal Escape Sequence Sanitization (Priority: P1)

A user opens Yalda Calendar or runs a CLI command in a directory or environment with a malformed settings file, malformed event file, or untrusted directory path containing terminal escape sequences or bidirectional text overrides. All warning messages printed to standard error or displayed in the interactive warning banner are stripped of control characters and escape sequences so the user's terminal cannot be manipulated.

**Why this priority**: Unsanitized terminal escape sequences (`APP-01`) and bidirectional overrides (`APP-09`) can spoof terminal output, alter window titles, or inject malicious sequences into the user's terminal emulator.

**Independent Test**: Can be fully tested by loading settings or event files containing ANSI escape sequences, OSC sequences, and Unicode bidirectional overrides in keys, values, filenames, and directory paths, and verifying that all emitted warnings and rendered banners contain zero control or escape characters.

**Acceptance Scenarios**:

1. **Given** a settings file or event file whose keys, values, filename, or parent path contain ANSI/OSC escape sequences, **When** the application loads configuration or events and emits warnings to standard error or the TUI warning banner, **Then** all escape sequences and control characters are stripped from every warning before output or rendering.
2. **Given** event text or warning text containing Unicode bidirectional override characters, **When** the text is sanitized for terminal display, **Then** those bidirectional override characters are removed so terminal text direction cannot be spoofed.

---

### User Story 3 - Terminal State Safety, Pipe Handling, and Boundary Robustness (Priority: P2)

A user runs Yalda Calendar in interactive full-screen mode, interactive inline mode, or non-interactive CLI mode. If the session receives a termination signal, if standard output is piped to a reader that closes early, if the user navigates to the earliest supported Jalali month (`1278-10` / January 1900), if a session stays open past midnight, or if configuration/event files are oversized or symlinked, the application behaves predictably without corrupting the terminal, panicking, or exhausting memory.

**Why this priority**: Medium-severity operational bugs (`APP-02`, `APP-03`, `APP-04`, `APP-05`, `APP-06`, `APP-07`, `APP-08`) directly impact everyday reliability, terminal usability, and resource safety.

**Independent Test**: Can be tested independently via PTY signal tests, broken-pipe CLI integration tests, boundary date unit/CLI tests, oversized/dangling-symlink file tests, and TTY-detection tests.

**Acceptance Scenarios**:

1. **Given** an active full-screen or inline interactive session, **When** the process receives `SIGTERM` or `SIGHUP`, **Then** the application exits cleanly and restores the terminal (leaving raw mode, leaving alternate screen if active, and showing the cursor).
2. **Given** a CLI command producing large output (such as many upcoming events), **When** stdout is piped to a downstream tool that exits early (e.g., `head -n 1`), **Then** the application exits cleanly with status 0 and produces no panic message.
3. **Given** the lower boundary date `1278-10` (corresponding to January 1900), **When** the user passes `1278-10` to CLI date-target commands or navigates back to `1278-10` in inline interactive mode, **Then** the month renders accurately without errors or crashes.
4. **Given** an oversized configuration or event file (exceeding a safe size limit) or a dangling symlink at the default seeded event file path, **When** the application starts up, **Then** oversized files are rejected with a friendly warning without exhausting memory, and dangling symlinks are never overwritten.
5. **Given** standard input is not an interactive terminal (e.g., redirected from `/dev/null`), **When** the user invokes interactive mode without a one-shot subcommand, **Then** the application does not enter raw mode or alternate screen and instead handles non-interactive execution cleanly.
6. **Given** a settings file with warnings in compact or inline mode, **When** the application starts, **Then** warnings are loaded and printed at most once, and never printed directly to standard error while raw mode is active.
7. **Given** an interactive session left open across midnight, **When** the local calendar date changes, **Then** the highlighted "today" marker updates automatically to the new date.

---

### User Story 4 - Release Pipeline Integrity and Repository Hygiene (Priority: P3)

A maintainer publishes a new release and users inspect the repository's security posture and documentation. Releases are staged as drafts until automated smoke tests pass, release archives are reproducible with complete checksum coverage including the installer script, security reporting channels are documented, and specification links are portable across machines.

**Why this priority**: Supply-chain verification before public release (`CI-01`, `CI-02`) and repository hygiene (`REPO-01`, `REPO-02`, `APP-09`) protect users and maintainers without blocking core runtime functionality.

**Independent Test**: Can be verified by inspecting the release workflow definition, checking archive build flags and checksum targets, verifying `SECURITY.md` presence and content, and scanning `specs/` for machine-specific absolute paths.

**Acceptance Scenarios**:

1. **Given** a tagged release workflow run, **When** binaries and archives are built, **Then** the GitHub release is created as a draft, smoke tests run using digest-pinned container images against the built artifacts, and the release is published only after smoke tests succeed.
2. **Given** release archive packaging, **When** release tarballs and checksums are generated, **Then** tarballs use deterministic ordering/metadata, the toolchain is pinned, and the installer script is included in `SHA256SUMS` and provenance attestation.
3. **Given** the repository documentation and build configuration, **When** a user or contributor inspects the repository, **Then** a `SECURITY.md` file documents supported versions and private vulnerability reporting, `specs/` contains no machine-specific local filesystem paths, release builds enable overflow checks and symbol stripping, and parser/loader logic has property or fuzz test coverage.

---

### Edge Cases

- What happens when `install-manifest.tsv` contains newlines, `..` path traversal, or glob metacharacters (`*`, `?`, `[`) in any recorded path? Those entries must be rejected without touching the filesystem.
- What happens when `HOME` or `XDG_DATA_HOME` itself contains spaces or glob characters during uninstallation? Line splitting with globbing disabled ensures paths are treated literally without wildcard expansion.
- What happens when `1278-09` (before January 1900) vs `1278-10` (January 1900) is requested? `1278-10` through `1278-12` are valid boundary months intersecting `1900`, while `1278-09` and earlier remain out of range.
- What happens when `1278` is passed as a full-year target vs a month target? Valid boundary handling ensures `1278-10..=1278-12` work consistently without breaking out-of-range rejection for earlier dates.
- What happens when `BrokenPipe` occurs during any stdout write (single-line, multi-line, or inline mode cleanup)? All stdout writes handle broken pipe cleanly without panicking.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The uninstaller and rollback routines MUST disable pathname glob expansion when iterating over manifest or rollback entries, and MUST validate that every file path to be deleted resides within the expected installation directories (`bin`, `man`, or shell configuration directories) without path traversal or control characters.
- **FR-002**: The installer MUST strictly enforce HTTPS (`https://`) and TLS 1.2 or newer for all network downloads, rejecting any non-HTTPS URL including via environment overrides.
- **FR-003**: The installer path-safety validation MUST reject or safely quote single quotes, glob metacharacters, and path-separator colons when generating shell instructions or performing path-membership checks.
- **FR-004**: The installer MUST stage its installation manifest atomically within the target manifest directory, arm interrupt/termination cleanup traps during `--setup-path`, and remove working-directory fallback lookups for manual pages.
- **FR-005**: The application MUST sanitize all terminal-bound warning strings—including file paths, filenames, configuration keys/values, and parse error messages—by stripping ASCII control characters, ANSI/OSC escape sequences, and Unicode bidirectional override characters before printing to standard error or rendering in the UI warning banner.
- **FR-006**: Full-screen and inline interactive terminal modes MUST handle `SIGTERM` and `SIGHUP` signals so the event loop exits cleanly and restores terminal state (raw mode disabled, cursor visible, alternate screen exited).
- **FR-007**: All non-error standard output writes MUST handle broken-pipe errors gracefully by exiting cleanly with a success status instead of panicking.
- **FR-008**: Date-target parsing and inline interactive navigation MUST consistently accept the lower boundary Jalali month `1278-10` (and `1278-11`, `1278-12`) matching the `1900–2100` Gregorian support window, while continuing to reject out-of-range earlier dates.
- **FR-009**: Configuration and event file loaders MUST enforce a bounded maximum read size (e.g., 1 MiB per file) to prevent unbounded memory allocation, and default event seeding MUST NOT follow or overwrite symlinks (including dangling symlinks).
- **FR-010**: The application MUST load settings and emit configuration warnings at most once per invocation, MUST print warnings before entering raw mode (or render them within the UI), and MUST verify both standard input and standard output are interactive terminals before entering raw or alternate-screen mode.
- **FR-011**: Interactive TUI and inline sessions MUST periodically refresh the current local date so the "today" highlight updates automatically when a session spans midnight.
- **FR-012**: The release workflow MUST create releases as drafts, run smoke tests against digest-pinned container images before publishing the release publicly, pin the compiler toolchain, produce deterministic release archives, and include the installer script in checksums and build provenance attestations.
- **FR-013**: Release build configuration MUST enable integer overflow checks and symbol stripping, and automated property-based tests MUST cover date-target parsing, jump-date parsing, and TOML configuration/event loading.
- **FR-014**: The repository MUST include a `SECURITY.md` policy documenting supported versions and private vulnerability reporting, and MUST replace all machine-specific absolute local paths in `specs/` markdown files with repository-relative links.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% of the 17 audit findings (`INS-01`..`04`, `APP-01`..`09`, `CI-01`..`02`, `REPO-01`..`02`) have a corresponding verified fix and automated regression test or static check.
- **SC-002**: Zero control characters, ANSI/OSC escape sequences, or Unicode bidirectional overrides appear in standard error or rendered UI banners when tested against malicious configuration, event, and path inputs.
- **SC-003**: Uninstalling or rolling back with wildcard or out-of-scope paths in a manifest deletes 0 files outside the installer's own directories, and non-HTTPS download URLs fail 100% of the time in dry-run and live modes.
- **SC-004**: Sending `SIGTERM` or `SIGHUP` to an interactive session restores terminal state 100% of the time, and piping large CLI output to a closing consumer exits with status 0 and 0 panics.
- **SC-005**: All existing and newly added unit, integration, snapshot, and installer tests pass alongside zero compiler warnings, zero linter warnings, and clean formatting checks.

## Assumptions

- The `YC_BASE_URL` environment variable in `install.sh` is not needed to allow plaintext `http://` in production; any installer tests continue to use mocked download tools (`curl`/`wget`) or `https://` URLs.
- A 1 MiB per-file limit for `settings.toml` and individual event `.toml` files is far larger than any legitimate configuration or calendar event file while preventing memory exhaustion.
- Adding a minimal signal-handling crate (or standard POSIX signal flag mechanism) and property-testing dev-dependency aligns with Constitution Section VIII ("few well-chosen, well-maintained crates") and Section VI (no `unsafe` unless explicitly justified).
