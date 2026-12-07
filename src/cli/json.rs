//! Plain, escaped JSON formatters for CLI one-shot commands.

use std::fmt::Write as _;

use crate::calendar::{CalendarMode, DualDate, GregorianDate, JalaliDate, MonthGrid};
use crate::events::{EventCategory, EventOccurrence};

fn escape_json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Formats a [`DualDate`] as JSON (used by `today --json` and `convert --json`).
#[must_use]
pub fn dual_date_json(dual: DualDate) -> String {
    let g = dual.gregorian;
    let j = dual.jalali;
    let g_name = GregorianDate::month_name(g.month()).unwrap_or("");
    let j_names = JalaliDate::month_name(j.month());
    let j_en = j_names.as_ref().map_or("", |n| n.en);
    let j_fa = j_names.as_ref().map_or("", |n| n.fa);
    let w_names = dual.weekday.name();

    format!(
        concat!(
            "{{",
            "\"gregorian\":{{\"year\":{},\"month\":{},\"day\":{},\"month_name\":{},\"formatted\":\"{:04}-{:02}-{:02}\"}},",
            "\"jalali\":{{\"year\":{},\"month\":{},\"day\":{},\"month_name_en\":{},\"month_name_fa\":{},\"formatted\":\"{:04}-{:02}-{:02}\"}},",
            "\"weekday\":{{\"en\":{},\"fa\":{}}}",
            "}}"
        ),
        g.year(),
        g.month(),
        g.day(),
        escape_json_str(g_name),
        g.year(),
        g.month(),
        g.day(),
        j.year(),
        j.month(),
        j.day(),
        escape_json_str(j_en),
        escape_json_str(j_fa),
        j.year(),
        j.month(),
        j.day(),
        escape_json_str(w_names.en),
        escape_json_str(w_names.fa),
    )
}

const fn category_slug(cat: EventCategory) -> &'static str {
    match cat {
        EventCategory::IranianFestival => "iranian_festival",
        EventCategory::GregorianHoliday => "gregorian_holiday",
        EventCategory::SeasonMarker => "season_marker",
    }
}

/// Formats an `events` range query result as JSON.
#[must_use]
pub fn events_json(from: DualDate, days: u16, occurrences: &[EventOccurrence]) -> String {
    let mut items = Vec::with_capacity(occurrences.len());
    for occ in occurrences {
        let g = occ.date.gregorian;
        let j = occ.date.jalali;
        let fa_json = occ
            .event
            .name_fa
            .as_deref()
            .map_or_else(|| "null".to_owned(), escape_json_str);
        items.push(format!(
            concat!(
                "{{",
                "\"gregorian\":\"{:04}-{:02}-{:02}\",",
                "\"jalali\":\"{:04}-{:02}-{:02}\",",
                "\"category\":\"{}\",",
                "\"name_en\":{},",
                "\"name_fa\":{},",
                "\"description\":{}",
                "}}"
            ),
            g.year(),
            g.month(),
            g.day(),
            j.year(),
            j.month(),
            j.day(),
            category_slug(occ.event.category),
            escape_json_str(&occ.event.name_en),
            fa_json,
            escape_json_str(&occ.event.description),
        ));
    }

    format!(
        "{{\"from\":\"{:04}-{:02}-{:02}\",\"days\":{},\"events\":[{}]}}",
        from.gregorian.year(),
        from.gregorian.month(),
        from.gregorian.day(),
        days,
        items.join(",")
    )
}

/// Formats a [`MonthGrid`] as JSON (used by `month --json`).
#[must_use]
pub fn month_json(grid: &MonthGrid) -> String {
    let mode_str = match grid.mode {
        CalendarMode::GregorianPrimary => "gregorian",
        CalendarMode::JalaliPrimary => "jalali",
    };
    let weekdays_json: Vec<String> = grid
        .weekdays
        .iter()
        .map(|w| escape_json_str(w.name().en))
        .collect();

    let mut weeks_json = Vec::with_capacity(grid.weeks.len());
    for week in &grid.weeks {
        let mut cells_json = Vec::with_capacity(7);
        for cell in week {
            if let Some(dual) = cell.dual {
                let g = dual.gregorian;
                let j = dual.jalali;
                cells_json.push(format!(
                    "{{\"gregorian\":\"{:04}-{:02}-{:02}\",\"jalali\":\"{:04}-{:02}-{:02}\",\"in_month\":{},\"is_today\":{},\"is_weekend\":{}}}",
                    g.year(),
                    g.month(),
                    g.day(),
                    j.year(),
                    j.month(),
                    j.day(),
                    cell.in_current_month,
                    cell.is_today,
                    cell.is_weekend,
                ));
            } else {
                cells_json.push("null".to_owned());
            }
        }
        weeks_json.push(format!("[{}]", cells_json.join(",")));
    }

    format!(
        "{{\"mode\":\"{}\",\"primary_title\":{},\"secondary_overlap\":{},\"weekdays\":[{}],\"weeks\":[{}]}}",
        mode_str,
        escape_json_str(&grid.header.primary_title),
        escape_json_str(&grid.header.secondary_overlap),
        weekdays_json.join(","),
        weeks_json.join(","),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dual_date_json_outputs_valid_fields() {
        let g = GregorianDate::new(2026, 12, 7).unwrap();
        let dual = DualDate {
            gregorian: g,
            jalali: g.to_jalali(),
            weekday: g.weekday(),
        };
        let json = dual_date_json(dual);
        assert!(json.contains("\"formatted\":\"2026-12-07\""));
        assert!(json.contains("\"formatted\":\"1405-09-16\""));
        assert!(json.contains("\"en\":\"Monday\""));
        assert!(!json.contains('\x1b'));
    }
}
