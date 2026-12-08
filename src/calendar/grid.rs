//! Pure month-grid layout calculation, view settings, and range clamping.
//!
//! This module has zero TUI dependencies and can be tested headlessly.

use super::{
    format_number, DateError, DigitStyle, DualDate, GregorianDate, JalaliDate, WeekStart, Weekday,
    MAX_GREGORIAN_YEAR, MIN_GREGORIAN_YEAR,
};

/// Active calendar display mode for the month grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CalendarMode {
    /// Gregorian month grid with secondary Jalali day numbers (default).
    #[default]
    GregorianPrimary,
    /// Jalali month grid (starting Saturday) with secondary Gregorian day numbers.
    JalaliPrimary,
}

impl CalendarMode {
    /// Toggles between [`CalendarMode::GregorianPrimary`] and [`CalendarMode::JalaliPrimary`].
    #[must_use]
    pub const fn toggle(self) -> Self {
        match self {
            Self::GregorianPrimary => Self::JalaliPrimary,
            Self::JalaliPrimary => Self::GregorianPrimary,
        }
    }
}

/// Controls how leading and trailing days from adjacent months are displayed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OutOfMonthDisplay {
    /// Render adjacent-month days dimmed (default).
    #[default]
    Dimmed,
    /// Leave adjacent-month cells blank.
    Hidden,
}

/// User-configurable preferences for the month view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewSettings {
    /// First day of the week in Gregorian-primary mode (`Sunday` or `Monday`).
    pub gregorian_week_start: WeekStart,
    /// Weekdays treated as weekend in Gregorian-primary mode.
    pub gregorian_weekends: Vec<Weekday>,
    /// Weekdays treated as weekend in Jalali-primary mode.
    pub jalali_weekends: Vec<Weekday>,
    /// Whether leading/trailing adjacent-month days are dimmed or hidden.
    pub out_of_month: OutOfMonthDisplay,
    /// Digit rendering style (`Latin` default or `Persian`).
    pub digit_style: DigitStyle,
}

impl Default for ViewSettings {
    fn default() -> Self {
        Self {
            gregorian_week_start: WeekStart::Sunday,
            gregorian_weekends: vec![Weekday::Saturday, Weekday::Sunday],
            jalali_weekends: vec![Weekday::Friday],
            out_of_month: OutOfMonthDisplay::Dimmed,
            digit_style: DigitStyle::Latin,
        }
    }
}

impl ViewSettings {
    /// Returns the effective [`WeekStart`] for the given [`CalendarMode`].
    ///
    /// Jalali-primary mode always starts on Saturday; Gregorian-primary mode
    /// uses `gregorian_week_start` (`Sunday` or `Monday`, falling back to `Sunday`).
    #[must_use]
    pub const fn week_start_for(&self, mode: CalendarMode) -> WeekStart {
        match mode {
            CalendarMode::JalaliPrimary => WeekStart::Saturday,
            CalendarMode::GregorianPrimary => match self.gregorian_week_start {
                WeekStart::Monday => WeekStart::Monday,
                WeekStart::Sunday | WeekStart::Saturday => WeekStart::Sunday,
            },
        }
    }

    /// Returns `true` if `weekday` is configured as a weekend in `mode`.
    #[must_use]
    pub fn is_weekend(&self, mode: CalendarMode, weekday: Weekday) -> bool {
        match mode {
            CalendarMode::GregorianPrimary => self.gregorian_weekends.contains(&weekday),
            CalendarMode::JalaliPrimary => self.jalali_weekends.contains(&weekday),
        }
    }
}

/// A single cell in the 7-column month grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DayCell {
    /// Synchronized Gregorian + Jalali date, or `None` if an adjacent-month cell
    /// falls outside the supported `1900-01-01..=2100-12-31` range.
    pub dual: Option<DualDate>,
    /// Whether this cell belongs to the currently focused month.
    pub in_current_month: bool,
    /// Whether this cell represents today's local date.
    pub is_today: bool,
    /// Whether this cell's weekday is a configured weekend.
    pub is_weekend: bool,
}

/// Header titles for a rendered month grid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonthHeader {
    /// Primary calendar month and year title.
    pub primary_title: String,
    /// Overlapping secondary calendar month(s) and year(s).
    pub secondary_overlap: String,
}

/// A complete 7-column × 4–6-row month grid ready for rendering.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonthGrid {
    /// Display mode used to build this grid.
    pub mode: CalendarMode,
    /// Header titles for primary and overlapping secondary calendars.
    pub header: MonthHeader,
    /// Ordered 7 weekday column headers.
    pub weekdays: [Weekday; 7],
    /// Week rows (each with 7 day cells).
    pub weeks: Vec<[DayCell; 7]>,
}

impl MonthGrid {
    /// Builds a Gregorian-primary [`MonthGrid`] for `(year, month)`.
    ///
    /// # Errors
    ///
    /// Returns [`DateError`] if `(year, month)` is outside `1900-01..=2100-12`.
    pub fn build_gregorian(
        year: i32,
        month: u8,
        today: DualDate,
        settings: &ViewSettings,
    ) -> Result<Self, DateError> {
        let first = GregorianDate::new(year, month, 1)?;
        let total_days = GregorianDate::days_in_month(year, month)?;
        let last = GregorianDate::new(year, month, total_days)?;

        let week_start = settings.week_start_for(CalendarMode::GregorianPrimary);
        let weekdays = week_start.weekdays();
        let leading = weekday_offset(weekdays, first.weekday());
        let first_jdn = first.to_jdn();

        let weeks = build_week_rows(
            first_jdn,
            leading,
            total_days,
            today,
            CalendarMode::GregorianPrimary,
            settings,
        );

        let month_name = GregorianDate::month_name(month)?;
        let primary_title = format!("{month_name} {}", format_number(year, settings.digit_style));
        let secondary_overlap =
            format_jalali_overlap(first.to_jalali(), last.to_jalali(), settings.digit_style);

        Ok(Self {
            mode: CalendarMode::GregorianPrimary,
            header: MonthHeader {
                primary_title,
                secondary_overlap,
            },
            weekdays,
            weeks,
        })
    }

    /// Builds a Jalali-primary [`MonthGrid`] for `(year, month)`.
    ///
    /// # Errors
    ///
    /// Returns [`DateError`] if the Jalali month has no days within `1900-01-01..=2100-12-31`.
    pub fn build_jalali(
        year: i32,
        month: u8,
        today: DualDate,
        settings: &ViewSettings,
    ) -> Result<Self, DateError> {
        let total_days = JalaliDate::days_in_month(year, month)?;
        // Clamp to the supported range if viewing boundary months (1278-10 or 1479-10).
        let (first_valid_day, last_valid_day) = valid_jalali_day_bounds(year, month, total_days)?;
        let first_valid = JalaliDate::new(year, month, first_valid_day)?;
        let last_valid = JalaliDate::new(year, month, last_valid_day)?;

        let first_month_jdn = first_valid.to_gregorian().to_jdn() - i32::from(first_valid_day - 1);
        let first_weekday = crate::calendar::weekday::Weekday::from_jdn(first_month_jdn);

        let week_start = settings.week_start_for(CalendarMode::JalaliPrimary);
        let weekdays = week_start.weekdays();
        let leading = weekday_offset(weekdays, first_weekday);

        let weeks = build_week_rows(
            first_month_jdn,
            leading,
            total_days,
            today,
            CalendarMode::JalaliPrimary,
            settings,
        );

        let j_name = JalaliDate::month_name(month)?;
        let primary_title = format!(
            "{} {} ({})",
            j_name.en,
            format_number(year, settings.digit_style),
            j_name.fa
        );
        let secondary_overlap = format_gregorian_overlap(
            first_valid.to_gregorian(),
            last_valid.to_gregorian(),
            settings.digit_style,
        );

        Ok(Self {
            mode: CalendarMode::JalaliPrimary,
            header: MonthHeader {
                primary_title,
                secondary_overlap,
            },
            weekdays,
            weeks,
        })
    }
}

/// Compact 12-month overview structure for a Gregorian or Jalali year.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct YearGrid {
    /// Active primary calendar mode.
    pub mode: CalendarMode,
    /// Primary year being displayed.
    pub year: i32,
    /// Twelve month slots (`index 0..12` for months `1..=12`); `None` only for
    /// out-of-range months in boundary Jalali years (`1278` and `1479`).
    pub months: Vec<Option<MonthGrid>>,
}

impl YearGrid {
    /// Builds a 12-month [`YearGrid`] for a Gregorian `year` (`1900..=2100`).
    ///
    /// # Errors
    ///
    /// Returns [`DateError`] if `year` is outside `1900..=2100`.
    pub fn build_gregorian(
        year: i32,
        today: DualDate,
        settings: &ViewSettings,
    ) -> Result<Self, DateError> {
        if !(MIN_GREGORIAN_YEAR..=MAX_GREGORIAN_YEAR).contains(&year) {
            return Err(DateError::OutOfRange {
                details: format!("Gregorian year {year} is outside 1900..=2100"),
            });
        }
        let mut months = Vec::with_capacity(12);
        for m in 1..=12 {
            months.push(Some(MonthGrid::build_gregorian(year, m, today, settings)?));
        }
        Ok(Self {
            mode: CalendarMode::GregorianPrimary,
            year,
            months,
        })
    }

    /// Builds a 12-month [`YearGrid`] for a Jalali `year` (`1278..=1479`).
    ///
    /// Boundary years (`1278` and `1479`) have `None` for months outside `1900-01-01..=2100-12-31`.
    ///
    /// # Errors
    ///
    /// Returns [`DateError`] if no month of `year` overlaps the supported range.
    pub fn build_jalali(
        year: i32,
        today: DualDate,
        settings: &ViewSettings,
    ) -> Result<Self, DateError> {
        let mut months = Vec::with_capacity(12);
        let mut any_valid = false;
        for m in 1..=12 {
            match MonthGrid::build_jalali(year, m, today, settings) {
                Ok(grid) => {
                    any_valid = true;
                    months.push(Some(grid));
                }
                Err(_) => months.push(None),
            }
        }
        if !any_valid {
            return Err(DateError::OutOfRange {
                details: format!("Jalali year {year} is outside supported range"),
            });
        }
        Ok(Self {
            mode: CalendarMode::JalaliPrimary,
            year,
            months,
        })
    }
}

/// Parses a user "go to date" string (`YYYY-MM-DD` or `YYYY/MM/DD`, with optional `g:` / `j:` prefix)
/// into a validated [`DualDate`] within `1900-01-01..=2100-12-31`.
///
/// # Errors
///
/// Returns a friendly error message if the format, date, or range is invalid.
pub fn parse_jump_date(input: &str, default_mode: CalendarMode) -> Result<DualDate, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("Enter a date such as 2027-03-21 or j:1406-01-01".to_owned());
    }

    let (mode, date_part) = if let Some(rest) = trimmed
        .strip_prefix("g:")
        .or_else(|| trimmed.strip_prefix("G:"))
    {
        (CalendarMode::GregorianPrimary, rest.trim())
    } else if let Some(rest) = trimmed
        .strip_prefix("j:")
        .or_else(|| trimmed.strip_prefix("J:"))
    {
        (CalendarMode::JalaliPrimary, rest.trim())
    } else {
        (default_mode, trimmed)
    };

    let normalized = date_part.replace('/', "-");
    let parts: Vec<&str> = normalized.split('-').collect();
    if parts.len() != 3 {
        return Err("Expected YYYY-MM-DD (e.g. 2027-03-21 or j:1406-01-01)".to_owned());
    }

    let year: i32 = parts[0]
        .parse()
        .map_err(|_| format!("Invalid year '{}'", parts[0]))?;
    let month: u8 = parts[1]
        .parse()
        .map_err(|_| format!("Invalid month '{}'", parts[1]))?;
    let day: u8 = parts[2]
        .parse()
        .map_err(|_| format!("Invalid day '{}'", parts[2]))?;

    match mode {
        CalendarMode::GregorianPrimary => {
            let g = GregorianDate::new(year, month, day).map_err(|e| e.to_string())?;
            Ok(DualDate {
                gregorian: g,
                jalali: g.to_jalali(),
                weekday: g.weekday(),
            })
        }
        CalendarMode::JalaliPrimary => {
            let j = JalaliDate::new(year, month, day).map_err(|e| e.to_string())?;
            let g = j.to_gregorian();
            if !(MIN_GREGORIAN_YEAR..=MAX_GREGORIAN_YEAR).contains(&g.year()) {
                return Err(format!(
                    "Date {year:04}-{month:02}-{day:02} is outside supported range (1900-01-01 to 2100-12-31)"
                ));
            }
            Ok(DualDate {
                gregorian: g,
                jalali: j,
                weekday: g.weekday(),
            })
        }
    }
}

/// Clamps a Gregorian `(year, month)` to `1900-01..=2100-12`.
#[must_use]
pub fn clamp_gregorian_month(year: i32, month: i32) -> (i32, u8) {
    let total_months = i64::from(year) * 12 + (i64::from(month) - 1);
    let min_months = i64::from(MIN_GREGORIAN_YEAR) * 12;
    let max_months = i64::from(MAX_GREGORIAN_YEAR) * 12 + 11;
    let clamped = total_months.clamp(min_months, max_months);
    (
        clamped.div_euclid(12) as i32,
        (clamped.rem_euclid(12) + 1) as u8,
    )
}

/// Clamps a Jalali `(year, month)` to `1278-10..=1479-10`.
#[must_use]
pub fn clamp_jalali_month(year: i32, month: i32) -> (i32, u8) {
    let min_date = GregorianDate::new(MIN_GREGORIAN_YEAR, 1, 1)
        .expect("MIN_GREGORIAN_YEAR is valid")
        .to_jalali();
    let max_date = GregorianDate::new(MAX_GREGORIAN_YEAR, 12, 31)
        .expect("MAX_GREGORIAN_YEAR is valid")
        .to_jalali();

    let total_months = i64::from(year) * 12 + (i64::from(month) - 1);
    let min_months = i64::from(min_date.year()) * 12 + i64::from(min_date.month() - 1);
    let max_months = i64::from(max_date.year()) * 12 + i64::from(max_date.month() - 1);
    let clamped = total_months.clamp(min_months, max_months);
    (
        clamped.div_euclid(12) as i32,
        (clamped.rem_euclid(12) + 1) as u8,
    )
}

fn valid_jalali_day_bounds(year: i32, month: u8, total_days: u8) -> Result<(u8, u8), DateError> {
    let mut first = None;
    let mut last = None;
    for day in 1..=total_days {
        if JalaliDate::new(year, month, day).is_ok() {
            if first.is_none() {
                first = Some(day);
            }
            last = Some(day);
        }
    }
    match (first, last) {
        (Some(f), Some(l)) => Ok((f, l)),
        _ => Err(DateError::OutOfRange {
            details: format!("Jalali {year:04}-{month:02} has no days in 1900-2100 Gregorian"),
        }),
    }
}

fn weekday_offset(weekdays: [Weekday; 7], target: Weekday) -> usize {
    weekdays.iter().position(|&w| w == target).unwrap_or(0)
}

fn build_week_rows(
    first_month_jdn: i32,
    leading: usize,
    total_days: u8,
    today: DualDate,
    mode: CalendarMode,
    settings: &ViewSettings,
) -> Vec<[DayCell; 7]> {
    let total_cells = leading + usize::from(total_days);
    let num_weeks = total_cells.div_ceil(7);
    let start_jdn = first_month_jdn - (leading as i32);

    let mut weeks = Vec::with_capacity(num_weeks);
    for week_idx in 0..num_weeks {
        let mut row = [DayCell {
            dual: None,
            in_current_month: false,
            is_today: false,
            is_weekend: false,
        }; 7];
        for (col_idx, cell) in row.iter_mut().enumerate() {
            let offset = (week_idx * 7 + col_idx) as i32;
            let jdn = start_jdn + offset;
            let day_index = offset - (leading as i32);
            let in_current_month = day_index >= 0 && day_index < i32::from(total_days);
            let dual = dual_from_jdn(jdn);
            let is_today = dual.is_some_and(|d| d.gregorian == today.gregorian);
            let is_weekend = dual.is_some_and(|d| settings.is_weekend(mode, d.weekday));
            *cell = DayCell {
                dual,
                in_current_month,
                is_today,
                is_weekend,
            };
        }
        weeks.push(row);
    }
    weeks
}

fn dual_from_jdn(jdn: i32) -> Option<DualDate> {
    if !(super::gregorian::MIN_JDN..=super::gregorian::MAX_JDN).contains(&jdn) {
        return None;
    }
    let gregorian = GregorianDate::from_jdn_unchecked(jdn);
    let jalali = gregorian.to_jalali();
    let weekday = gregorian.weekday();
    Some(DualDate {
        gregorian,
        jalali,
        weekday,
    })
}

fn format_jalali_overlap(first: JalaliDate, last: JalaliDate, style: DigitStyle) -> String {
    let n1 = JalaliDate::month_name(first.month()).expect("valid month");
    let n2 = JalaliDate::month_name(last.month()).expect("valid month");
    let y1 = format_number(first.year(), style);
    let y2 = format_number(last.year(), style);

    if first.year() == last.year() && first.month() == last.month() {
        format!("{} {y1} ({})", n1.en, n1.fa)
    } else if first.year() == last.year() {
        format!("{} - {} {y1} ({} - {})", n1.en, n2.en, n1.fa, n2.fa)
    } else {
        format!("{} {y1} - {} {y2} ({} - {})", n1.en, n2.en, n1.fa, n2.fa)
    }
}

fn format_gregorian_overlap(
    first: GregorianDate,
    last: GregorianDate,
    style: DigitStyle,
) -> String {
    let m1 = short_gregorian_month(first.month());
    let m2 = short_gregorian_month(last.month());
    let y1 = format_number(first.year(), style);
    let y2 = format_number(last.year(), style);

    if first.year() == last.year() && first.month() == last.month() {
        format!("{m1} {y1}")
    } else if first.year() == last.year() {
        format!("{m1} - {m2} {y1}")
    } else {
        format!("{m1} {y1} - {m2} {y2}")
    }
}

const fn short_gregorian_month(month: u8) -> &'static str {
    match month {
        1 => "Jan",
        2 => "Feb",
        3 => "Mar",
        4 => "Apr",
        5 => "May",
        6 => "Jun",
        7 => "Jul",
        8 => "Aug",
        9 => "Sep",
        10 => "Oct",
        11 => "Nov",
        _ => "Dec",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_today() -> DualDate {
        let g = GregorianDate::new(2026, 12, 7).unwrap();
        DualDate {
            gregorian: g,
            jalali: g.to_jalali(),
            weekday: g.weekday(),
        }
    }

    #[test]
    fn gregorian_month_grid_december_2026_header_and_today() {
        let settings = ViewSettings::default();
        let grid = MonthGrid::build_gregorian(2026, 12, sample_today(), &settings).unwrap();

        assert_eq!(grid.header.primary_title, "December 2026");
        assert_eq!(grid.header.secondary_overlap, "Azar - Dey 1405 (آذر - دی)");
        assert_eq!(grid.weekdays[0], Weekday::Sunday);

        let today_cells: Vec<_> = grid.weeks.iter().flatten().filter(|c| c.is_today).collect();
        assert_eq!(today_cells.len(), 1);
        assert_eq!(today_cells[0].dual.unwrap().gregorian.day(), 7);
        assert_eq!(today_cells[0].dual.unwrap().jalali.day(), 16);
    }

    #[test]
    fn jalali_month_grid_azar_1405_starts_saturday_with_friday_weekend() {
        let settings = ViewSettings::default();
        let grid = MonthGrid::build_jalali(1405, 9, sample_today(), &settings).unwrap();

        assert_eq!(grid.weekdays[0], Weekday::Saturday);
        assert_eq!(grid.header.primary_title, "Azar 1405 (آذر)");
        assert_eq!(grid.header.secondary_overlap, "Nov - Dec 2026");

        // Column 6 is Friday (default Jalali weekend).
        for row in &grid.weeks {
            if row[6].dual.is_some() {
                assert!(row[6].is_weekend);
            }
            if row[0].dual.is_some() {
                assert!(!row[0].is_weekend);
            }
        }
    }

    #[test]
    fn custom_weekend_setting_is_respected() {
        let settings = ViewSettings {
            gregorian_weekends: vec![Weekday::Friday],
            ..ViewSettings::default()
        };
        let grid = MonthGrid::build_gregorian(2026, 12, sample_today(), &settings).unwrap();
        // Sunday is col 0, Friday is col 5, Saturday is col 6.
        assert!(!grid.weeks[1][0].is_weekend);
        assert!(grid.weeks[1][5].is_weekend);
        assert!(!grid.weeks[1][6].is_weekend);
    }

    #[test]
    fn four_week_month_february_2026_and_boundary_months() {
        let settings = ViewSettings::default();
        // Feb 2026 starts on Sunday with 28 days -> exact 4 rows!
        let feb_2026 = MonthGrid::build_gregorian(2026, 2, sample_today(), &settings).unwrap();
        assert_eq!(feb_2026.weeks.len(), 4);

        // Boundary months build without panic.
        let jan_1900 = MonthGrid::build_gregorian(1900, 1, sample_today(), &settings).unwrap();
        assert!(jan_1900.weeks[0][0].dual.is_none());

        let dec_2100 = MonthGrid::build_gregorian(2100, 12, sample_today(), &settings).unwrap();
        assert!(dec_2100.weeks.last().unwrap()[6].dual.is_none());
    }

    #[test]
    fn clamp_month_boundaries() {
        assert_eq!(clamp_gregorian_month(1900, 0), (1900, 1));
        assert_eq!(clamp_gregorian_month(2100, 13), (2100, 12));
        assert_eq!(clamp_jalali_month(1278, 9), (1278, 10));
        assert_eq!(clamp_jalali_month(1479, 11), (1479, 10));
    }

    #[test]
    fn year_grid_matches_month_grids_for_both_calendars() {
        let settings = ViewSettings::default();
        let today = sample_today();

        let g_year = YearGrid::build_gregorian(2026, today, &settings).unwrap();
        assert_eq!(g_year.months.len(), 12);
        for m in 1..=12u8 {
            let expected = MonthGrid::build_gregorian(2026, m, today, &settings).unwrap();
            assert_eq!(g_year.months[usize::from(m - 1)].as_ref(), Some(&expected));
        }

        let j_year = YearGrid::build_jalali(1405, today, &settings).unwrap();
        assert_eq!(j_year.months.len(), 12);
        for m in 1..=12u8 {
            let expected = MonthGrid::build_jalali(1405, m, today, &settings).unwrap();
            assert_eq!(j_year.months[usize::from(m - 1)].as_ref(), Some(&expected));
        }
    }

    #[test]
    fn parse_jump_date_supports_both_calendars_and_rejects_invalid() {
        let g = parse_jump_date("2027-03-21", CalendarMode::GregorianPrimary).unwrap();
        assert_eq!(g.gregorian, GregorianDate::new(2027, 3, 21).unwrap());
        assert_eq!(g.jalali, JalaliDate::new(1406, 1, 1).unwrap());

        let j = parse_jump_date("j:1406-01-01", CalendarMode::GregorianPrimary).unwrap();
        assert_eq!(j, g);

        let leap_j = parse_jump_date("1403-12-30", CalendarMode::JalaliPrimary).unwrap();
        assert_eq!(leap_j.gregorian, GregorianDate::new(2025, 3, 20).unwrap());

        assert!(parse_jump_date("1405-12-30", CalendarMode::JalaliPrimary).is_err());
        assert!(parse_jump_date("2026-02-29", CalendarMode::GregorianPrimary).is_err());
        assert!(parse_jump_date("1850-01-01", CalendarMode::GregorianPrimary).is_err());
        assert!(parse_jump_date("not-a-date", CalendarMode::GregorianPrimary).is_err());
    }
}
