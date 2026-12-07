# Feature Specification: Terminal Month View

**Feature Branch**: `002-month-view-tui`

**Created**: 2026-12-07

**Status**: Draft

**Input**: User description: "Build the main month view of Yalda Calendar on top of the existing date-conversion core."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Dual-Calendar Month Grid Display (Priority: P1)

As a user, I open Yalda Calendar in my terminal and immediately see the current month as a clean 7-column calendar grid where every day cell displays both its Gregorian day number and its matching Jalali day number, with today clearly highlighted, so I can read both calendars at a glance.

**Why this priority**: Viewing the current month with synchronized Gregorian and Jalali dates is the primary purpose of launching the application.

**Independent Test**: Can be tested by rendering the month view for known months (including today and boundary months) into a headless virtual terminal buffer and verifying the header, 7-column × up-to-6-row grid alignment, dual day numbers, dimmed adjacent-month days, weekend distinction, and today highlight.

**Acceptance Scenarios**:

1. **Given** the application is launched, **When** the main screen renders, **Then** it displays the current local month in Gregorian-primary mode with a header showing the Gregorian month and year alongside the overlapping Jalali month(s) and year (for example, `December 2026 / Azar - Dey 1405` with Persian script month names).
2. **Given** any month in the supported range (`1900-01` through `2100-12`), **When** the 7-column grid renders, **Then** each day cell displays the primary calendar day number prominently and the secondary calendar day number smaller/secondary in the same cell, with all columns and borders perfectly aligned even when Persian text appears in the header.
3. **Given** the current month contains today's local date, **When** rendered, **Then** today's cell is visually highlighted distinctly from ordinary days, weekends, and adjacent-month days.
4. **Given** leading or trailing days from the previous or next month in the grid, **When** rendered with default settings, **Then** they appear dimmed; **When** the setting to hide out-of-month days is enabled, **Then** those cells appear blank.
5. **Given** default weekend settings in Gregorian-primary mode, **When** rendered, **Then** Saturday and Sunday are visually distinguished as weekends; **When** the user customizes which weekdays count as weekend via settings, **Then** the configured weekend days are distinguished instead.

---

### User Story 2 - Interactive Navigation and Mode Switching (Priority: P1)

As a user, I want to navigate across months and years using either arrow keys or vim-style keys (`h`, `j`, `k`, `l`), jump back to today, switch between Gregorian-primary and Jalali-primary display modes with a single key, and quit cleanly with `q` or `Esc` (or `Ctrl+C`), while seeing a concise keybinding footer.

**Why this priority**: Interactive navigation and instant switching between Gregorian-primary and Jalali-primary views are essential to make the calendar genuinely usable.

**Independent Test**: Can be tested by sending simulated key events (arrow keys, `h`/`j`/`k`/`l`, mode-switch key, today key, `q`, `Esc`) to the application state/controller and verifying month/year transitions, boundary clamping (`1900-01` to `2100-12`), mode toggling, and clean exit.

**Acceptance Scenarios**:

1. **Given** the user is viewing a month, **When** pressing Right arrow or `l`, **Then** the view advances to the next month; **When** pressing Left arrow or `h`, **Then** it moves to the previous month.
2. **Given** the user is viewing a month, **When** pressing Down arrow or `j` (or Up arrow / `k`), **Then** the view moves by one year (forward/backward) while staying within `1900`–`2100` Gregorian.
3. **Given** the user has navigated to another month or year, **When** pressing the jump-to-today key (`t`), **Then** the view immediately returns to the current local month and year.
4. **Given** the app is in Gregorian-primary mode, **When** pressing the mode-switch key (`Tab` or `m`), **Then** the grid switches to Jalali-primary mode where the Jalali month is the primary grid (starting on Saturday, with Jalali weekends distinguished and Gregorian dates shown secondary, plus a header showing the Jalali month/year and overlapping Gregorian month(s)/year).
5. **Given** the user is on the main screen, **When** viewing the bottom of the screen, **Then** a concise footer lists the active navigation, mode-switch, today, and quit keys.
6. **Given** the user presses `q`, `Esc`, or `Ctrl+C`, **When** the application exits, **Then** the terminal is restored to its normal state (raw mode disabled, alternate screen exited, cursor visible).

---

### User Story 3 - Terminal Resize & Graceful Small-Terminal Handling (Priority: P2)

As a user, when I resize my terminal window—even below the minimum readable dimensions—I want the calendar layout to adapt cleanly or display a short, friendly "terminal too small" message rather than garbling the grid, and I want any unexpected error to still restore my terminal cleanly.

**Why this priority**: Terminal emulators are frequently resized; broken Unicode grids or stuck raw-mode terminals are major usability failures.

**Independent Test**: Can be tested by rendering into virtual buffers of various dimensions (large, minimum viable, and undersized) and verifying either clean aligned output or the friendly "terminal too small" message without panics or broken borders.

**Acceptance Scenarios**:

1. **Given** a terminal resized to any dimensions at or above the minimum required size, **When** the screen redraws, **Then** the header, 7-column grid, and footer remain aligned without wrapping or clipped borders.
2. **Given** a terminal smaller than the minimum required width or height, **When** the screen redraws, **Then** the app displays a short, friendly message (e.g., "Terminal too small") instead of a broken grid.
3. **Given** a runtime rendering or I/O error occurs, **When** the application terminates, **Then** the terminal state is restored before the error is reported.

---

### Edge Cases

- **Supported range boundaries**: Navigating backward from `January 1900` (or `Dey 1278` in Jalali-primary mode) or forward from `December 2100` (or `Dey 1479`) MUST clamp cleanly at the supported `1900-01-01..=2100-12-31` range without panicking or producing invalid dates.
- **Gregorian months spanning two Jalali months vs. single-month overlap**: Almost every Gregorian month overlaps two Jalali months (e.g., `December 2026` spans `Azar - Dey 1405`); similarly, Jalali months span two Gregorian months (e.g., `Azar 1405` spans `Nov - Dec 2026`). Headers in both modes MUST display the overlapping range accurately, including year transitions (e.g., `Dey - Bahman` or `Dec 2026 - Jan 2027`).
- **Persian script width in headers**: Persian month names in the header MUST be measured by terminal display width rather than byte or char count so box borders never misalign.
- **5-row vs 6-row vs 4-row months**: Months like `February 2026` starting on Sunday (4 weeks) vs months starting late in the week with 31 days (6 weeks) MUST render cleanly without layout shifts.
- **`NO_COLOR` / monochrome terminals**: When `NO_COLOR` is set or color support is absent, today, weekends, and dimmed days MUST still be distinguishable using text attributes (such as bold, reverse video, or dim) or clear markers.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The application MUST launch directly into the current local month in the terminal using the existing `yalda-calendar` date-conversion core.
- **FR-002**: The main view MUST render a 7-column calendar grid (up to 6 week rows) where every day cell displays both the primary calendar day number prominently and the secondary calendar day number as secondary text.
- **FR-003**: The header MUST display the primary month and year alongside the overlapping secondary calendar month(s) and year, including Persian month names for Jalali months.
- **FR-004**: Today's date MUST be visually highlighted distinctly in the grid.
- **FR-005**: Days outside the active month (leading/trailing cells) MUST be displayed dimmed by default, and MUST be hidden when the user's setting disables showing adjacent-month days.
- **FR-006**: The application MUST support two display modes—Gregorian-primary and Jalali-primary—switchable with a single keystroke (`Tab` or `m`), where Jalali-primary mode starts the week on Saturday.
- **FR-007**: Weekends MUST be visually distinguished; defaults are Saturday–Sunday for Gregorian-primary mode and Friday for Jalali-primary mode, and which weekdays count as weekend MUST be configurable via a user setting.
- **FR-008**: The application MUST support keyboard navigation for previous/next month (`Left`/`Right`, `h`/`l`), previous/next year (`Up`/`Down`, `k`/`j`), jump to today (`t`), mode switch (`Tab`/`m`), and quit (`q`, `Esc`, `Ctrl+C`), all bounded safely within the `1900-01-01..=2100-12-31` supported range.
- **FR-009**: A concise footer MUST list the available keybindings.
- **FR-010**: All alignment with Persian strings MUST use terminal display width so borders and columns remain aligned on every month.
- **FR-011**: Below a sensible minimum terminal size, the view MUST display a short, friendly "terminal too small" message instead of a broken grid.
- **FR-012**: The terminal MUST always be restored to its normal state on exit, including on `q`, `Esc`, `Ctrl+C`, panics, or I/O errors.
- **FR-013**: Events, holidays, custom color themes beyond a plain functional palette, and year view are explicitly out of scope for this specification.

### Key Entities

- **Calendar View Mode**: Either `GregorianPrimary` (Gregorian grid with secondary Jalali day numbers) or `JalaliPrimary` (Jalali grid starting Saturday with secondary Gregorian day numbers).
- **View Settings**: User preferences controlling Gregorian week-start (Sunday/Monday), weekend days per mode, whether adjacent-month days are dimmed or hidden, and digit style (Latin default / Persian optional).
- **View State**: Currently focused `(year, month)` in the active calendar mode, constrained to `1900-01-01..=2100-12-31`.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Every month in `1900-01` through `2100-12` (both Gregorian-primary and Jalali-primary modes) renders with 100% aligned 7-column borders and accurate dual dates matching the date-conversion core.
- **SC-002**: Resizing to any size below the minimum threshold renders the "terminal too small" message cleanly with zero layout corruption or panics.
- **SC-003**: Exiting via `q`, `Esc`, `Ctrl+C`, or simulated error restores the terminal cleanly 100% of the time.
- **SC-004**: Cold startup and month-to-month navigation respond in well under 100 ms.

## Assumptions

- **A-001**: Default weekend in Gregorian-primary mode is Saturday + Sunday; default weekend in Jalali-primary mode is Friday (users can customize weekend days via settings).
- **A-002**: Default Gregorian week-start is Sunday (configurable to Monday).
- **A-003**: Default behavior for leading/trailing out-of-month days is dimmed display (configurable to hidden).
- **A-004**: Visual styling uses a plain functional palette (respecting `NO_COLOR`); the vivid pastel theme system will be introduced in a subsequent feature.
