# Research: Dual-Calendar Date Conversion Core

**Feature**: `001-date-conversion-core` | **Date**: 2026-12-07

## 1. Jalali Leap-Year & Conversion Algorithm (1900–2100 Gregorian)

- **Decision**: Use Julian Day Number (JDN) as the universal intermediate integer representation between `GregorianDate` and `JalaliDate`, paired with the **33-year Jalali leap-year cycle** (verified against the official Iranian Solar Hijri calendar for 1278–1479 SH / 1900–2100 CE) anchored to `1 Farvardin 1404 = 2025-03-21` (JDN `2460756`).
- **Rationale**:
  - Converting both calendars through an exact integer Julian Day Number (using Howard Hinnant's civil-from-days / days-from-civil algorithm for Gregorian and exact year/month day-accumulation for Jalali) makes Gregorian ↔ Jalali conversion symmetric, O(1), and easy to reason about.
  - The commonly cited Birashk 2820-year arithmetic formula disagrees with the official Iranian calendar in 1407/1408 SH (2029 CE): Birashk marks 1407 as leap instead of 1408, whereas the official Iranian calendar (and the 33-year cycle `year % 33 ∈ {1, 5, 9, 13, 17, 22, 26, 30}`) marks `1403` as leap (`1403 % 33 = 17`), `1404`–`1407` as common, and `1408` as leap (`1408 % 33 = 22`).
  - Over the bounded range `1900-01-01` to `2100-12-31` (`1278` to `1479` Jalali), the 33-year cycle matches the constitutional anchors (`30 Esfand 1403 = 2025-03-20`, `1 Farvardin 1404 = 2025-03-21`, `1 Farvardin 1405 = 2026-03-21`, `16 Azar 1405 = 2026-12-07`) and has zero known drift across the 201-year span.
  - Per Constitution Principle II, the exact supported range (`1900-01-01` through `2100-12-31` Gregorian) and the 33-year rule's scope are documented explicitly in code and docs, and dates outside the range return an explicit error rather than a silent approximation.
- **Alternatives Considered**:
  - *Birashk 2820-year algorithm*: Rejected due to known 1407/1408 SH discrepancy with the official Iranian calendar.
  - *Full astronomical vernal equinox calculation (VSOP87 / Meeus)*: Rejected as unnecessary complexity for a 201-year range where the 33-year rule is exact, and harder to audit for O(1) simplicity.

## 2. Local System Date ("Today") Without `unsafe`

- **Decision**: Use `chrono::Local::now().date_naive()` (with `chrono` configured with `default-features = false, features = ["clock", "std"]`) solely to obtain the system's local `(year, month, day)` for `today()`.
- **Rationale**:
  - Rust's `std::time::SystemTime` only provides UTC timestamps without local timezone offsets.
  - Calling POSIX `localtime_r` directly via `libc` requires `unsafe` code, which Constitution Principle VI prohibits unless justified.
  - `chrono` is a single, well-maintained crate that handles Linux and macOS local timezone resolution safely without `unsafe` in our codebase, and provides an independent reference in dev/tests if needed.
- **Alternatives Considered**:
  - *Raw `libc::localtime_r`*: Rejected to avoid `unsafe` code and platform-specific `tm` struct differences.
  - *`std::time::SystemTime` only*: Rejected because UTC date can differ from the user's local calendar date near midnight.

## 3. Digit Formatting & Bilingual Naming

- **Decision**: Represent `DigitStyle` as an enum (`Latin` default, `Persian` optional) with a pure string-formatting helper that maps ASCII `'0'..='9'` to `'۰'..='۹'` (`U+06F0`–`U+06F9`). Store Jalali month names and weekday names as static data tables pairing English and Persian strings (`LocalizedName { en: &'static str, fa: &'static str }`).
- **Rationale**:
  - Satisfies Constitution Principles V and VII cleanly with zero heap allocations for name lookups and deterministic digit rendering.
- **Alternatives Considered**:
  - *Locale-dependent OS formatting (`LC_NUMERIC`)*: Rejected because terminal locale settings vary across systems and would violate deterministic, offline behavior.
