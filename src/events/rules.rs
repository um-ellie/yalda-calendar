//! Algorithmic event date resolution across `1900–2100` Gregorian.

use crate::calendar::{GregorianDate, JalaliDate, Weekday, MAX_GREGORIAN_YEAR, MIN_GREGORIAN_YEAR};

use super::model::{ComputedRule, DateRule};

/// Resolves a [`DateRule`] for a given Gregorian `year` (`1900..=2100`),
/// returning zero, one, or more matching [`GregorianDate`]s in that Gregorian year.
#[must_use]
pub fn resolve_for_gregorian_year(rule: DateRule, year: i32) -> Vec<GregorianDate> {
    if !(MIN_GREGORIAN_YEAR..=MAX_GREGORIAN_YEAR).contains(&year) {
        return Vec::new();
    }

    match rule {
        DateRule::FixedGregorian { month, day } => GregorianDate::new(year, month, day)
            .ok()
            .into_iter()
            .collect(),
        DateRule::NthWeekdayGregorian {
            month,
            weekday,
            nth,
        } => nth_weekday_of_month(year, month, weekday.into(), nth)
            .into_iter()
            .collect(),
        DateRule::LastWeekdayGregorian { month, weekday } => {
            last_weekday_of_month(year, month, weekday.into())
                .into_iter()
                .collect()
        }
        DateRule::FixedJalali { month, day } => resolve_jalali_in_gregorian_year(year, month, day),
        DateRule::Computed { rule } => resolve_computed(rule, year).into_iter().collect(),
    }
}

/// Computes Gregorian Easter Sunday for `year` using the Meeus/Jones/Butcher algorithm.
#[must_use]
pub fn compute_easter_sunday(year: i32) -> Option<GregorianDate> {
    let a = year.rem_euclid(19);
    let b = year.div_euclid(100);
    let c = year.rem_euclid(100);
    let d = b.div_euclid(4);
    let e = b.rem_euclid(4);
    let f = (b + 8).div_euclid(25);
    let g = (b - f + 1).div_euclid(3);
    let h = (19 * a + b - d - g + 15).rem_euclid(30);
    let i = c.div_euclid(4);
    let k = c.rem_euclid(4);
    let l = (32 + 2 * e + 2 * i - h - k).rem_euclid(7);
    let m = (a + 11 * h + 22 * l).div_euclid(451);
    let month = ((h + l - 7 * m + 114).div_euclid(31)) as u8;
    let day = ((h + l - 7 * m + 114).rem_euclid(31) + 1) as u8;
    GregorianDate::new(year, month, day).ok()
}

/// Computes Chaharshanbe Suri (the Tuesday immediately before Nowruz / 1 Farvardin)
/// falling in Gregorian `year`.
#[must_use]
pub fn compute_chaharshanbe_suri(gregorian_year: i32) -> Option<GregorianDate> {
    // 1 Farvardin of Jalali year (gregorian_year - 621) always falls around March 20/21.
    let jalali_year = gregorian_year - 621;
    let nowruz = JalaliDate::new(jalali_year, 1, 1).ok()?.to_gregorian();
    let nowruz_jdn = nowruz.to_jdn();

    // Step backward from the day before Nowruz to find the last Tuesday.
    for offset in 1..=7 {
        let candidate = GregorianDate::from_jdn_unchecked(nowruz_jdn - offset);
        if candidate.weekday() == Weekday::Tuesday {
            return GregorianDate::new(candidate.year(), candidate.month(), candidate.day()).ok();
        }
    }
    None
}

/// Astronomical season event kind for Meeus Chapter 27 calculation.
#[derive(Debug, Clone, Copy)]
enum SeasonEvent {
    MarchEquinox,
    JuneSolstice,
    SeptemberEquinox,
    DecemberSolstice,
}

/// Computes the UTC Gregorian date of an equinox or solstice in `year`
/// using Jean Meeus (*Astronomical Algorithms*, Chapter 27).
#[must_use]
fn compute_astronomical_season(year: i32, kind: SeasonEvent) -> Option<GregorianDate> {
    let y = (f64::from(year) - 2000.0) / 1000.0;
    let y2 = y * y;
    let y3 = y2 * y;
    let y4 = y3 * y;

    let jde0 = match kind {
        SeasonEvent::MarchEquinox => {
            2_451_623.809_84 + 365_242.374_04 * y + 0.051_69 * y2 - 0.004_11 * y3 - 0.000_57 * y4
        }
        SeasonEvent::JuneSolstice => {
            2_451_716.567_67 + 365_241.626_03 * y + 0.003_25 * y2 + 0.008_88 * y3 - 0.000_30 * y4
        }
        SeasonEvent::SeptemberEquinox => {
            2_451_810.217_15 + 365_242.017_67 * y - 0.115_75 * y2 + 0.003_37 * y3 + 0.000_78 * y4
        }
        SeasonEvent::DecemberSolstice => {
            2_451_900.059_52 + 365_242.740_49 * y - 0.062_23 * y2 - 0.008_23 * y3 + 0.000_32 * y4
        }
    };

    let t = (jde0 - 2_451_545.0) / 36_525.0;
    let w_deg = 35_999.373 * t - 2.47;
    let w_rad = w_deg.to_radians();
    let dl = 1.0 + 0.0334 * w_rad.cos() + 0.0007 * (2.0 * w_rad).cos();

    // 24 periodic terms from Meeus Table 27.C: (A, B, C).
    const TERMS: [(f64, f64, f64); 24] = [
        (485.0, 324.96, 1934.136),
        (203.0, 337.23, 32964.467),
        (199.0, 342.08, 20.186),
        (182.0, 27.85, 445267.112),
        (156.0, 73.14, 45036.886),
        (136.0, 171.52, 22518.443),
        (77.0, 222.54, 65928.934),
        (74.0, 296.72, 3034.906),
        (70.0, 243.58, 9037.513),
        (58.0, 119.81, 33718.147),
        (52.0, 297.17, 150.678),
        (50.0, 21.02, 2281.226),
        (45.0, 247.54, 29929.562),
        (44.0, 325.15, 31555.956),
        (29.0, 60.93, 4443.417),
        (18.0, 155.12, 67555.328),
        (17.0, 288.79, 4562.452),
        (16.0, 198.04, 62894.029),
        (14.0, 199.76, 31436.921),
        (12.0, 95.39, 14577.848),
        (12.0, 287.11, 31931.756),
        (12.0, 320.81, 34777.259),
        (9.0, 227.73, 1222.114),
        (8.0, 15.45, 16859.074),
    ];

    let s: f64 = TERMS
        .iter()
        .map(|&(a, b, c)| a * (b + c * t).to_radians().cos())
        .sum();

    let jde = jde0 + (0.000_01 * s) / dl;
    let jdn = (jde + 0.5).floor() as i32;
    let date = GregorianDate::from_jdn_unchecked(jdn);
    GregorianDate::new(date.year(), date.month(), date.day()).ok()
}

fn resolve_computed(rule: ComputedRule, year: i32) -> Option<GregorianDate> {
    match rule {
        ComputedRule::EasterSunday => compute_easter_sunday(year),
        ComputedRule::ChaharshanbeSuri => compute_chaharshanbe_suri(year),
        ComputedRule::MarchEquinox => compute_astronomical_season(year, SeasonEvent::MarchEquinox),
        ComputedRule::JuneSolstice => compute_astronomical_season(year, SeasonEvent::JuneSolstice),
        ComputedRule::SeptemberEquinox => {
            compute_astronomical_season(year, SeasonEvent::SeptemberEquinox)
        }
        ComputedRule::DecemberSolstice => {
            compute_astronomical_season(year, SeasonEvent::DecemberSolstice)
        }
    }
}

fn nth_weekday_of_month(year: i32, month: u8, target: Weekday, nth: u8) -> Option<GregorianDate> {
    if nth == 0 || nth > 5 {
        return None;
    }
    let first = GregorianDate::new(year, month, 1).ok()?;
    let max_day = GregorianDate::days_in_month(year, month).ok()?;
    let first_wd = first.weekday();
    let offset = days_until_weekday(first_wd, target);
    let day = 1 + offset + (nth - 1) * 7;
    if day <= max_day {
        GregorianDate::new(year, month, day).ok()
    } else {
        None
    }
}

fn last_weekday_of_month(year: i32, month: u8, target: Weekday) -> Option<GregorianDate> {
    let max_day = GregorianDate::days_in_month(year, month).ok()?;
    let last = GregorianDate::new(year, month, max_day).ok()?;
    let back = days_until_weekday(target, last.weekday());
    let day = max_day - back;
    GregorianDate::new(year, month, day).ok()
}

const fn days_until_weekday(from: Weekday, to: Weekday) -> u8 {
    let a = weekday_index(from);
    let b = weekday_index(to);
    (b + 7 - a) % 7
}

const fn weekday_index(w: Weekday) -> u8 {
    match w {
        Weekday::Saturday => 0,
        Weekday::Sunday => 1,
        Weekday::Monday => 2,
        Weekday::Tuesday => 3,
        Weekday::Wednesday => 4,
        Weekday::Thursday => 5,
        Weekday::Friday => 6,
    }
}

fn resolve_jalali_in_gregorian_year(
    gregorian_year: i32,
    j_month: u8,
    j_day: u8,
) -> Vec<GregorianDate> {
    // A Gregorian year overlaps two Jalali years: (gy - 622) and (gy - 621).
    let mut out = Vec::with_capacity(1);
    for jy in [gregorian_year - 622, gregorian_year - 621] {
        if let Ok(j) = JalaliDate::new(jy, j_month, j_day) {
            let g = j.to_gregorian();
            if g.year() == gregorian_year {
                out.push(g);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easter_2026_and_known_years() {
        assert_eq!(
            compute_easter_sunday(2026),
            Some(GregorianDate::new(2026, 4, 5).unwrap())
        );
        assert_eq!(
            compute_easter_sunday(2025),
            Some(GregorianDate::new(2025, 4, 20).unwrap())
        );
        assert_eq!(
            compute_easter_sunday(2024),
            Some(GregorianDate::new(2024, 3, 31).unwrap())
        );
    }

    #[test]
    fn thanksgiving_and_memorial_day_2026() {
        let tg = nth_weekday_of_month(2026, 11, Weekday::Thursday, 4).unwrap();
        assert_eq!(tg, GregorianDate::new(2026, 11, 26).unwrap());

        let mem = last_weekday_of_month(2026, 5, Weekday::Monday).unwrap();
        assert_eq!(mem, GregorianDate::new(2026, 5, 25).unwrap());
    }

    #[test]
    fn chaharshanbe_suri_is_last_tuesday_before_nowruz() {
        let cs_2026 = compute_chaharshanbe_suri(2026).unwrap();
        assert_eq!(cs_2026, GregorianDate::new(2026, 3, 17).unwrap());
        assert_eq!(cs_2026.weekday(), Weekday::Tuesday);

        // Also check across all years 1900..=2100.
        for year in 1900..=2100 {
            let cs = compute_chaharshanbe_suri(year).unwrap();
            assert_eq!(cs.weekday(), Weekday::Tuesday);
            let nowruz = JalaliDate::new(year - 621, 1, 1).unwrap().to_gregorian();
            let diff = nowruz.to_jdn() - cs.to_jdn();
            assert!((1..=7).contains(&diff));
        }
    }

    #[test]
    fn astronomical_equinoxes_and_solstices_2026() {
        assert_eq!(
            compute_astronomical_season(2026, SeasonEvent::MarchEquinox),
            Some(GregorianDate::new(2026, 3, 20).unwrap())
        );
        assert_eq!(
            compute_astronomical_season(2026, SeasonEvent::JuneSolstice),
            Some(GregorianDate::new(2026, 6, 21).unwrap())
        );
        assert_eq!(
            compute_astronomical_season(2026, SeasonEvent::SeptemberEquinox),
            Some(GregorianDate::new(2026, 9, 23).unwrap())
        );
        assert_eq!(
            compute_astronomical_season(2026, SeasonEvent::DecemberSolstice),
            Some(GregorianDate::new(2026, 12, 21).unwrap())
        );
    }
}
