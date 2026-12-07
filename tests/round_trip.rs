//! Integration tests for bidirectional Gregorian <-> Jalali conversion.

use yalda_calendar::calendar::{GregorianDate, JalaliDate, MAX_GREGORIAN_YEAR, MIN_GREGORIAN_YEAR};

#[test]
fn constitutional_anchor_dates_convert_both_ways() {
    let anchors = [
        ((2025, 3, 21), (1404, 1, 1)),   // 1 Farvardin 1404 = 2025-03-21
        ((2026, 3, 21), (1405, 1, 1)),   // 1 Farvardin 1405 = 2026-03-21
        ((2025, 3, 20), (1403, 12, 30)), // 30 Esfand 1403 = 2025-03-20 (leap year)
        ((2026, 12, 7), (1405, 9, 16)),  // 16 Azar 1405 = 2026-12-07
    ];

    for ((gy, gm, gd), (jy, jm, jd)) in anchors {
        let g = GregorianDate::new(gy, gm, gd).unwrap();
        let j = JalaliDate::new(jy, jm, jd).unwrap();

        assert_eq!(g.to_jalali(), j, "Gregorian {gy}-{gm:02}-{gd:02} -> Jalali");
        assert_eq!(
            j.to_gregorian(),
            g,
            "Jalali {jy}-{jm:02}-{jd:02} -> Gregorian"
        );
    }
}

#[test]
fn exhaustive_round_trip_1900_to_2100() {
    let mut total_days = 0usize;

    for year in MIN_GREGORIAN_YEAR..=MAX_GREGORIAN_YEAR {
        for month in 1..=12 {
            let max_day = GregorianDate::days_in_month(year, month).unwrap();
            for day in 1..=max_day {
                let g = GregorianDate::new(year, month, day).unwrap();
                let j = g.to_jalali();

                // Verify the converted Jalali date is valid under JalaliDate::new.
                let j_validated = JalaliDate::new(j.year(), j.month(), j.day()).unwrap();
                assert_eq!(j, j_validated);

                // Verify lossless round-trip back to Gregorian.
                let round_tripped = j.to_gregorian();
                assert_eq!(
                    round_tripped, g,
                    "round-trip mismatch for {year:04}-{month:02}-{day:02}"
                );

                // Verify weekday matches between both calendars.
                assert_eq!(g.weekday(), j.weekday());

                total_days += 1;
            }
        }
    }

    assert_eq!(total_days, 73_414);
}
