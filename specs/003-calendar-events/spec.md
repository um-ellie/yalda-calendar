# Feature Specification: Cultural & Holiday Calendar Events

**Feature Branch**: `003-calendar-events`

**Created**: 2026-12-07

**Status**: Draft

**Input**: User description: "Add events to Yalda Calendar: ancient Iranian festivals on the Jalali side and standard holidays/observances on the Gregorian side."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - External Event Data Files & Rule Evaluation (Priority: P1)

As a user, I want Yalda Calendar to load ancient Iranian festivals (Jalali) and standard US holidays plus astronomical markers (Gregorian) from plain, human-editable data files, so that every special day is accurately computed for any year in `1900–2100` and I can edit or remove events without recompiling.

**Why this priority**: Accurate, data-driven event loading and rule evaluation are the core foundation for marking days, inspecting event details, and listing upcoming events.

**Independent Test**: Can be tested headlessly by loading the shipped data files, evaluating every event rule across `1900–2100`, verifying key dates (`Nowruz 1405` = `2026-03-21`, `Thanksgiving 2026` = `2026-11-26`, `Easter 2026` = `2026-04-05`, `Chaharshanbe Suri` = last Tuesday before Nowruz), confirming removal from a data file removes the event, and verifying malformed entries report friendly errors without crashing.

**Acceptance Scenarios**:

1. **Given** the shipped Jalali and Gregorian event data files, **When** evaluated for year `2026` / `1405`, **Then** `Nowruz` lands on `2026-03-21` (`1 Farvardin 1405`), `Chaharshanbe Suri` lands on `2026-03-17` (the last Tuesday before Nowruz), `Easter Sunday` lands on `2026-04-05`, and `Thanksgiving` lands on `2026-11-26`.
2. **Given** any year in the supported `1900–2100` Gregorian range, **When** evaluating movable rules (`Easter Sunday`, `Chaharshanbe Suri`, `nth weekday of month`, `last weekday of month`, astronomical solstices/equinoxes), **Then** each event is computed algorithmically rather than looked up from a hardcoded year table.
3. **Given** a user removes an event from the plain-text data file and restarts or reloads, **When** querying events for that date, **Then** the removed event no longer appears without recompiling.
4. **Given** a malformed event entry in a user-edited data file, **When** loading events, **Then** the application reports a clear, friendly error message instead of crashing.
5. **Given** all shipped data files and documentation, **When** scanned by an automated content-policy test, **Then** zero Islamic religious occasions, ceremonies, mourning days, or religious public holidays are present.

---

### User Story 2 - Month Grid Event Markers & Selected-Day Details Panel (Priority: P1)

As a user browsing the month view, I want days with events to display a subtle category-colored marker and a day cursor that lets me inspect the selected day's events (English name, Persian name for Jalali events, and short description) in a detail panel, so I can see what is special about any day at a glance.

**Why this priority**: Surfacing events directly inside the main month grid and showing details for the selected day makes the calendar immediately informative.

**Independent Test**: Can be tested by moving the day cursor in the month grid and rendering via headless terminal buffer tests to verify event markers, category color slots, and the detail panel displaying English/Persian names and descriptions.

**Acceptance Scenarios**:

1. **Given** a month containing events (e.g., `December 2026` with `Yalda Night` on `Dec 21` / `30 Azar`, `Winter Solstice`, `Christmas Day`, `New Year's Eve`), **When** the month grid renders, **Then** each day with one or more events shows a small marker styled by its category color slot.
2. **Given** the user moves the day cursor to a day with events, **When** the detail panel renders, **Then** it lists that day's events with their English name, Persian name (for Jalali events), category, and short description.
3. **Given** a user-edited data file has a load error, **When** the TUI starts, **Then** a non-fatal, friendly warning banner displays the parse/validation error without crashing the UI.

---

### User Story 3 - 60-Day Upcoming Events List View (Priority: P2)

As a user, I want an "upcoming events" view showing all events from both calendars over the next 60 days in chronological order, so I can plan ahead across both Gregorian and Jalali calendars in one unified timeline.

**Why this priority**: A unified 60-day lookahead complements the month grid by surfacing approaching festivals and holidays across month boundaries.

**Independent Test**: Can be tested by generating the 60-day upcoming event list from a reference date, verifying chronological mixing of Jalali and Gregorian events, and rendering the list view in a headless terminal buffer.

**Acceptance Scenarios**:

1. **Given** a reference date (today), **When** opening the upcoming events view, **Then** all events falling within `[today, today + 60 days]` from both calendars are listed in ascending date order, showing both Gregorian and Jalali dates, category, and event names.
2. **Given** the user is in the month view, **When** pressing the upcoming-events toggle key, **Then** the view switches to the 60-day upcoming events list and can toggle back to the month grid with one key.

---

### Edge Cases

- **Multiple events on the same day**: E.g., `1 Farvardin` has both `Nowruz (Day 1)` and `First Day of Spring`; `30 Azar` / `Dec 21` can coincide with `Yalda Night` and `December Solstice`. All events on that day MUST be listed in the detail panel and upcoming list.
- **Chaharshanbe Suri across leap and common years**: The Tuesday immediately preceding `1 Farvardin` may fall on `29 Esfand`, `28 Esfand`, `27 Esfand`, etc., depending on the weekday of Nowruz and whether the prior Jalali year is leap (`30 Esfand`). Computation MUST handle all cases.
- **Empty or missing user config file**: If the user has not customized `~/.config/yalda-calendar/events/`, the app initializes or falls back cleanly to the shipped default event definitions without error.
- **Content policy enforcement**: No Islamic religious occasions, ceremonies, mourning days, or lunar Hijri dates appear anywhere in shipped data, tests, or docs.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Events MUST be stored in plain, human-editable data files separate from application code (shipped defaults plus user-editable files under `~/.config/yalda-calendar/`), so users can add, edit, or remove events without recompiling.
- **FR-002**: Each event record MUST include an English name, an optional Persian name (required for Jalali events), a short description, a category, and a date rule.
- **FR-003**: The rule engine MUST support:
  - Fixed Jalali date `(month, day)`
  - Fixed Gregorian date `(month, day)`
  - Nth weekday of a Gregorian month `(month, weekday, nth)`
  - Last weekday of a Gregorian month `(month, weekday)`
  - Computed movable rules: `EasterSunday`, `ChaharshanbeSuri`, `MarchEquinox`, `JuneSolstice`, `SeptemberEquinox`, `DecemberSolstice`
- **FR-004**: Shipped Jalali events MUST include: Nowruz (1–4 Farvardin), Sizdah Bedar (13 Farvardin), Tirgan (13 Tir), Mehregan (16 Mehr), Sadeh (10 Bahman), Yalda Night (30 Azar), Sepandarmazgan (5 Esfand), Chaharshanbe Suri (computed last Tuesday before Nowruz), and the first day of each Jalali season (1 Farvardin, 1 Tir, 1 Mehr, 1 Dey).
- **FR-005**: Shipped Gregorian events (US default region) MUST include: New Year's Day, Martin Luther King Jr. Day, Valentine's Day, Presidents' Day, Easter Sunday (computed), Mother's Day, Memorial Day, Juneteenth, Independence Day, Labor Day, Halloween, Veterans Day, Thanksgiving, Christmas Day, New Year's Eve, and the four astronomical equinox/solstice markers.
- **FR-006**: Each event category (`IranianFestival`, `GregorianHoliday`, `SeasonMarker`) MUST have its own color slot in the UI palette/theme.
- **FR-007**: The month grid MUST show a small event marker on days with events, support a day cursor, and display a detail panel listing the selected day's events (English name, Persian name for Jalali events, and description).
- **FR-008**: The application MUST provide a 60-day upcoming events list view mixing both calendars in chronological order.
- **FR-009**: Malformed entries in user-edited event files MUST produce clear, friendly error messages without crashing the application.
- **FR-010**: Shipped data files, tests, and documentation MUST NOT contain any Islamic religious occasions, ceremonies, mourning days, or religious public holidays.
- **FR-011**: Other countries' holidays, personal timed events, and reminders/notifications are out of scope.

### Key Entities

- **EventCategory**: `IranianFestival`, `GregorianHoliday`, `SeasonMarker` (each mapped to a distinct palette color slot).
- **DateRule**: Declarative rule specifying how an event's date is resolved for any year (`FixedJalali`, `FixedGregorian`, `NthWeekdayGregorian`, `LastWeekdayGregorian`, `Computed(ComputedRule)`).
- **CalendarEvent**: Event definition loaded from data files (`name_en`, `name_fa`, `description`, `category`, `rule`).
- **EventOccurrence**: A resolved `(DualDate, CalendarEvent)` pair for a concrete date.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: All initial events resolve to exact expected dates across 100% of `1900–2100`, including `Nowruz 1405` (`2026-03-21`), `Thanksgiving 2026` (`2026-11-26`), `Easter 2026` (`2026-04-05`), and computed `Chaharshanbe Suri`.
- **SC-002**: Automated content-policy scan passes with zero prohibited Islamic religious terms across all shipped data files and documentation.
- **SC-003**: Removing or editing an event in the external data file immediately reflects in the loaded event set without recompilation, and malformed entries yield clear error messages with zero panics.
- **SC-004**: Month grid event markers, selected-day detail panel, and 60-day upcoming events view render cleanly in headless terminal tests.

## Assumptions

- **A-001**: User-editable event files live in `~/.config/yalda-calendar/events/` (e.g., `jalali.toml` and `gregorian.toml`); on first run, if that directory does not exist, the app creates it with the shipped default files (or loads from an explicit path override for testing).
- **A-002**: Moving the cursor between days in the month view uses `←/→/↑/↓` or `h/j/k/l` (stepping across days and automatically advancing/retreating months at month edges), while `PgUp`/`PgDn` or `[` / `]` (or `H`/`L`) jumps months, `t` jumps to today, `Tab`/`m` toggles Gregorian/Jalali primary mode, `u` toggles the 60-day upcoming events list, and `q`/`Esc` quits.
