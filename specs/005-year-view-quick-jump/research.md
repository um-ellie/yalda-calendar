# Research: Year Overview & Quick Date Jumping

**Feature**: `005-year-view-quick-jump`  
**Date**: 2026-12-07

## 1. Year Grid Consistency with Month View

- **Decision**: Build `YearGrid` in `src/calendar/` by composing 12 `MonthGrid` instances via `MonthGrid::build_gregorian` or `MonthGrid::build_jalali`.
- **Rationale**: Reusing `MonthGrid` guarantees 100% consistency for weekday ordering, leap-year month lengths (February 29 and Esfand 30), weekend flags, and `today` detection with zero duplicated calendar logic.
- **Alternatives Considered**:
  - Writing a separate compact day-layout calculator for mini-months: Rejected to avoid any risk of divergence between month-view and year-view dates.

## 2. Responsive Mini-Month Grid & Scrolling

- **Decision**: Render each mini-month as a 20-column compact block (`"Su Mo Tu We Th Fr Sa"` header + up to 6 week rows) inside an outer rounded-border frame, dynamically selecting column count from terminal width (`4` cols for width >= 86, `3` cols for width >= 66, `2` cols for width >= 44) and auto-scrolling vertically when terminal height cannot fit all rows at once; below `44x14`, show a friendly resize message.
- **Rationale**: Standard `80x24` terminals comfortably fit 3 columns of 20-char mini-months with clean spacing, while wide terminals (`>= 86` cols) show 4×3 and narrow terminals (`44..65` cols) show 2×6. Auto-scrolling to the focused month row ensures all 12 months remain accessible even on shorter terminals like `80x24`.
- **Alternatives Considered**:
  - Requiring a minimum height of 40+ rows for 3×4: Rejected because standard 24-row terminals would be blocked with a "too small" message.

## 3. Go-to-Date Disambiguation & Validation

- **Decision**: Support `YYYY-MM-DD` (and `YYYY/MM/DD`) with optional explicit prefixes `g:` (Gregorian) and `j:` (Jalali), plus a `Tab` toggle inside the prompt to switch the default target calendar (`Gregorian` <-> `Jalali`, initialized from the active primary mode). Validate using `GregorianDate::new` and `JalaliDate::new` + `to_gregorian()` bounds checks (`1900-01-01..=2100-12-31`).
- **Rationale**: Users can type `2027-03-21` or `1406-01-01` naturally, disambiguate explicitly with `j:1406-01-01` or `Tab`, and receive immediate, friendly error messages for impossible dates (e.g., `1405-12-30` or `2026-02-29`) without panicking.
- **Alternatives Considered**:
  - Guessing calendar solely from year magnitude (`< 1700` = Jalali): Rejected because explicit prefixes and a visible calendar indicator are unambiguous and handle edge cases cleanly.

## 4. Go-to-Event Next-Occurrence Search

- **Decision**: Add `EventStore::find_next_occurrence(from: DualDate, query: &str)` in `src/events/mod.rs`, matching `query` (trimmed, case-insensitive) against `name_en` and `name_fa` across `from.gregorian.year()..=(from.gregorian.year() + 2).min(MAX_GREGORIAN_YEAR)` and returning the earliest `EventOccurrence` with `jdn >= from.gregorian.to_jdn()`.
- **Rationale**: Reuses `rules::resolve_for_gregorian_year` so fixed, nth-weekday, Easter, Chaharshanbe Suri, and astronomical equinox/solstice events all resolve identically to the rest of the application. Checking `from_year..=from_year + 2` handles events that already passed earlier in `from_year` as well as Jalali-year boundary wrap-arounds.
- **Alternatives Considered**:
  - Scanning only the current year: Rejected because an event earlier in the year (e.g., Nowruz searched in December) would not be found for the upcoming year.

## 5. Theme Compliance

- **Decision**: Style all new UI components (mini-month borders/titles, focused month highlight, event day markers, today highlight, prompt overlay, and error text) exclusively through `ResolvedTheme` fields from `src/theme/`.
- **Rationale**: Preserves the zero-hardcoded-colors guarantee established in feature `004-pastel-theme-system`.
