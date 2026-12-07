# Feature Specification: Year Overview & Quick Date Jumping

**Feature Branch**: `005-year-view-quick-jump`

**Created**: 2026-12-07

**Status**: Draft

**Input**: User description: "Add a year overview and quick date jumping to Yalda Calendar."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Year Overview Grid & Responsive Drill-Down (Priority: P1)

As a user, I want to zoom out from the month view to see all twelve months of the Gregorian or Jalali year in a compact mini-month grid, with today highlighted and event days subtly marked, so I can scan the whole year and open any month with a single keystroke.

**Why this priority**: The year overview is the primary macro-navigation capability, giving users an immediate bird's-eye view of the entire 12-month cycle and a fast way to jump into any month.

**Independent Test**: Toggle into the year view from the month view in both Gregorian-primary and Jalali-primary modes, navigate among the 12 mini-months, press the confirm key to open a selected month in the full month view, and resize across wide, medium, narrow, and undersized terminal widths.

**Acceptance Scenarios**:

1. **Given** the user is in the month view (in either Gregorian-primary or Jalali-primary mode), **When** the user presses the year-view shortcut shown in the footer, **Then** all twelve months of the active year render as compact mini-months with consistent weekdays, month lengths, today highlighted, and event days subtly marked.
2. **Given** the year view is open, **When** the user navigates to a different month (or previous/next year) and presses the open-month key, **Then** the application switches to the full month view focused on that exact month and year.
3. **Given** the user resizes the terminal from wide to narrower widths, **When** the available width decreases, **Then** the mini-month grid adapts its column count (fewer columns on narrower terminals) cleanly without breaking alignment, or displays a clear, friendly message when the terminal is too small.
4. **Given** the user is viewing any screen, **When** the user checks the footer, **Then** keyboard shortcuts for switching between day/month and year views (as well as quick-jump prompts) are clearly displayed.

---

### User Story 2 - Go to Date Prompt for Either Calendar (Priority: P2)

As a user, I want to open a "go to date" prompt and enter any date in either Gregorian or Jalali format (such as `2027-03-21` or `1406-01-01`) with a clear way to indicate which calendar is meant, so I can jump directly to distant or specific dates without paging month by month.

**Why this priority**: Direct date entry eliminates tedious multi-year navigation and lets users convert or inspect any date across the entire supported range in seconds.

**Independent Test**: Open the "go to date" prompt, enter valid Gregorian and Jalali dates across multiple centuries within the supported range, test explicit calendar selection/prefixing, and test invalid or out-of-range inputs to confirm friendly error handling.

**Acceptance Scenarios**:

1. **Given** the user opens the "go to date" prompt, **When** the user enters a valid date in either calendar (e.g., `2027-03-21` for Gregorian or `1406-01-01` for Jalali) using the calendar indicator/toggle, **Then** the prompt closes and the calendar jumps directly to that exact date in the month view with the day selected.
2. **Given** the user is in Gregorian-primary mode and jumps to a Jalali date (or vice versa), **When** the jump completes, **Then** the cursor lands on the exact equivalent dual date without requiring manual mode switching first.
3. **Given** the user enters malformed text, an impossible calendar date (such as `1405-12-30` in a non-leap Jalali year or `2026-02-29`), or a date outside the supported range, **When** the user submits the input, **Then** a friendly, descriptive error message is displayed inside the prompt and the application does not crash.

---

### User Story 3 - Go to Event Search (Priority: P3)

As a user, I want to open a "go to event" search prompt, type part of an event name in English or Persian, and jump straight to its next occurrence from today, so I can immediately find upcoming festivals, holidays, or seasonal markers—including movable ones.

**Why this priority**: Users often know the name of an occasion (like "Nowruz", "Yalda", "Thanksgiving", or "یلدا") rather than its exact date in the current year; searching by name makes event lookup effortless.

**Independent Test**: Open the "go to event" search prompt, search using partial English names (case-insensitive), Persian substrings, and movable-event names (such as Easter, Chaharshanbe Suri, or Thanksgiving), and verify the calendar jumps to the next occurrence on or after today.

**Acceptance Scenarios**:

1. **Given** the user opens the "go to event" prompt and types a partial English or Persian event name (e.g., `"nowruz"`, `"yalda"`, `"یلدا"`, or `"thanksgiving"`), **When** the user submits the search, **Then** the calendar jumps to the next occurrence of the matching event on or after today (including movable/computed events).
2. **Given** the user types a query that matches multiple events, **When** the user submits or browses matches, **Then** the system selects the earliest upcoming occurrence from today (or lets the user see/pick among matching upcoming occurrences).
3. **Given** the user types a query that matches no known event, **When** the user submits the search, **Then** a friendly "no matching event found" message is shown without crashing or altering the current view.

---

### Edge Cases

- **Leap-year Esfand & Feb 29 in Year View and Go-To-Date**: Entering `1403-12-30` (valid leap year) succeeds and jumps to `2025-03-20`, while `1405-12-30` (non-leap year) is rejected with a friendly message; mini-month 12 (Esfand) and month 2 (February) show 30 or 29 days accurately in leap years and 29 or 28 in common years.
- **Boundary dates**: Jumping to `1900-01-01` or `2100-12-31` (or equivalent Jalali boundary dates) succeeds; navigating years in the year view clamps cleanly at the supported range boundaries without panicking.
- **Ambiguous numeric year vs. explicit calendar choice**: If a user types a date without an explicit calendar prefix, the prompt clearly indicates which calendar is active (or infers/defaults consistently while offering an obvious toggle or prefix such as `g:` / `j:`).
- **Event occurrence already passed this year**: Searching for an event whose occurrence in the current year has already passed (relative to today) MUST find its next occurrence in the following year.
- **Event occurring today**: Searching for an event that falls on today's date MUST return today's occurrence rather than skipping to next year.
- **Narrow or tiny terminals**: On narrow terminals, the year view reduces columns (e.g., 4 -> 3 -> 2 -> 1); below the minimum readable size for a year grid, it shows a clear, friendly resize message instead of clipping or panicking.
- **Canceling prompts**: Pressing `Esc` in either the "go to date" or "go to event" prompt cancels and returns cleanly to the previous view without changing the selected date.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST provide a year overview displaying all 12 months in a compact grid of mini-months for the active primary calendar year (Gregorian year in Gregorian-primary mode, Jalali year in Jalali-primary mode).
- **FR-002**: Year overview MUST display dates, weekdays, and month lengths that are 100% consistent with the month view, highlight today, mark days that have events subtly, and clearly indicate the currently focused month.
- **FR-003**: Users MUST be able to navigate across months and years within the year overview and open the selected month in the full month view with a keystroke.
- **FR-004**: Year overview MUST adapt its column count to the available terminal width (fewer columns on narrower terminals) and display a clear, friendly message when the terminal is too small to render the year grid cleanly.
- **FR-005**: System MUST provide an interactive "go to date" prompt accepting dates in either Gregorian or Jalali format (e.g., `YYYY-MM-DD`) with a clear mechanism to specify or toggle which calendar is meant.
- **FR-006**: "Go to date" MUST support jumping in both directions (Gregorian-to-Jalali and Jalali-to-Gregorian) across the entire supported date range (`1900-01-01` to `2100-12-31` Gregorian and equivalent Jalali dates), and MUST display a friendly error message on invalid or out-of-range input without crashing.
- **FR-007**: System MUST provide an interactive "go to event" search prompt that matches partial English (case-insensitive) and Persian event names and jumps to the event's next occurrence on or after today, including movable/computed events.
- **FR-008**: "Go to event" MUST handle empty queries or queries with no matches gracefully by showing a friendly message without crashing.
- **FR-009**: Footer MUST display keyboard shortcuts for switching between day/month and year views as well as invoking quick-jump prompts.
- **FR-010**: All new UI elements (year view mini-months, event markers, today/selection highlights, and quick-jump prompts) MUST consume styles exclusively from the central theme definition, with zero hard-coded color values.

### Key Entities *(include if feature involves data)*

- **YearGrid**: A 12-month overview structure for a given primary calendar mode and year, containing 12 mini-month grids aligned consistently with the month view rules.
- **QuickJumpPrompt**: An interactive modal/overlay input state supporting either Date Jump mode (with calendar selector/prefix and validation feedback) or Event Search mode (with query text and live/submitted match resolution).
- **ViewMode**: The active top-level screen state (Month View with Day Detail, Year Overview, or Upcoming Events List).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% of dates, weekday alignments, and month lengths in the year overview match the month view across both Gregorian and Jalali calendars, including leap years.
- **SC-002**: Users can jump from any date to any valid Gregorian or Jalali date in the `1900–2100` supported range in a single prompt submission, with 0 crashes on invalid inputs.
- **SC-003**: Searching for any built-in or configured event by partial English or Persian name resolves its next occurrence on or after today (including movable events) accurately across year boundaries.
- **SC-004**: The year overview adapts cleanly across wide, medium, and narrow terminal widths without layout corruption or clipped mini-months, and clearly notifies the user when below minimum size.

## Assumptions

- **Out of Scope**: Personal/user-created event editing UI and calendar import/export (ICS/CSV) are explicitly excluded from this specification.
- **Supported Date Range**: Consistent with existing calendar rules, supported dates span Gregorian `1900-01-01` through `2100-12-31` (and their exact Jalali equivalents).
- **Next Occurrence Definition**: "Next occurrence from today" means the earliest occurrence on or after `today` (so an event occurring today resolves to today).
- **Default Calendar in Go-To-Date**: When no explicit calendar prefix (`g:` or `j:`) is typed, the prompt defaults to the currently active primary calendar mode (or allows toggling the target calendar with a single key inside the prompt) and displays the active target calendar clearly.
