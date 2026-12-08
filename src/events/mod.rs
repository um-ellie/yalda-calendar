//! Cultural, holiday, and astronomical event loading and date queries.

pub mod loader;
pub mod model;
pub mod rules;

use std::collections::HashMap;
use std::path::Path;

use crate::calendar::{DualDate, GregorianDate, MAX_GREGORIAN_YEAR, MIN_GREGORIAN_YEAR};

pub use model::{
    CalendarEvent, ComputedRule, DateRule, EventCategory, EventLoadReport, EventOccurrence,
};

/// In-memory store of validated calendar events with fast per-year/per-day lookup.
#[derive(Debug, Clone, Default)]
pub struct EventStore {
    events: Vec<CalendarEvent>,
}

impl EventStore {
    /// Creates an [`EventStore`] from an explicit list of events.
    #[must_use]
    pub fn new(events: Vec<CalendarEvent>) -> Self {
        Self { events }
    }

    /// Loads events from the user's config directory (`~/.config/yalda-calendar/events/`),
    /// seeding default TOML files on first run.
    ///
    /// If the config directory cannot be determined or seeded, falls back to the
    /// embedded default TOML files and records a friendly warning.
    #[must_use]
    pub fn load_default() -> (Self, Vec<String>) {
        if let Some(dir) = loader::default_events_dir() {
            if let Err(err) = loader::seed_default_events_dir(&dir) {
                let mut report = EventLoadReport::default();
                report.warnings.push(format!(
                    "Using built-in defaults (could not seed {}): {err}",
                    dir.display()
                ));
                loader::parse_toml_into_report(
                    "jalali.toml",
                    loader::DEFAULT_JALALI_TOML,
                    &mut report,
                );
                loader::parse_toml_into_report(
                    "gregorian.toml",
                    loader::DEFAULT_GREGORIAN_TOML,
                    &mut report,
                );
                return (Self::new(report.events), report.warnings);
            }
            return Self::load_from_dir(&dir);
        }

        let mut report = EventLoadReport::default();
        loader::parse_toml_into_report("jalali.toml", loader::DEFAULT_JALALI_TOML, &mut report);
        loader::parse_toml_into_report(
            "gregorian.toml",
            loader::DEFAULT_GREGORIAN_TOML,
            &mut report,
        );
        (Self::new(report.events), report.warnings)
    }

    /// Loads events from a specific directory of `.toml` files.
    #[must_use]
    pub fn load_from_dir(dir: &Path) -> (Self, Vec<String>) {
        let report = loader::load_events_from_dir(dir);
        (Self::new(report.events), report.warnings)
    }

    /// Returns all event definitions currently loaded.
    #[must_use]
    pub fn definitions(&self) -> &[CalendarEvent] {
        &self.events
    }

    /// Returns all events occurring on `date`.
    #[must_use]
    pub fn events_on(&self, date: GregorianDate) -> Vec<&CalendarEvent> {
        let year = date.year();
        self.events
            .iter()
            .filter(|ev| rules::resolve_for_gregorian_year(ev.rule, year).contains(&date))
            .collect()
    }

    /// Builds a map of `GregorianDate -> Vec<&CalendarEvent>` for all events in `year`.
    #[must_use]
    pub fn events_in_gregorian_year(
        &self,
        year: i32,
    ) -> HashMap<GregorianDate, Vec<&CalendarEvent>> {
        self.events_in_gregorian_year_range(year, year)
    }

    /// Builds a map of `GregorianDate -> Vec<&CalendarEvent>` across `start_year..=end_year`.
    #[must_use]
    pub fn events_in_gregorian_year_range(
        &self,
        start_year: i32,
        end_year: i32,
    ) -> HashMap<GregorianDate, Vec<&CalendarEvent>> {
        let mut map: HashMap<GregorianDate, Vec<&CalendarEvent>> = HashMap::new();
        let lo = start_year.max(MIN_GREGORIAN_YEAR);
        let hi = end_year.min(MAX_GREGORIAN_YEAR);
        for year in lo..=hi {
            for ev in &self.events {
                for date in rules::resolve_for_gregorian_year(ev.rule, year) {
                    map.entry(date).or_default().push(ev);
                }
            }
        }
        map
    }

    /// Finds the earliest occurrence on or after `from` whose English (case-insensitive)
    /// or Persian name contains `query`.
    #[must_use]
    pub fn find_next_occurrence(&self, from: DualDate, query: &str) -> Option<EventOccurrence> {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return None;
        }
        let query_lower = trimmed.to_ascii_lowercase();
        let start_jdn = from.gregorian.to_jdn();
        let min_year = from.gregorian.year().max(MIN_GREGORIAN_YEAR);
        let max_year = (from.gregorian.year() + 2).min(MAX_GREGORIAN_YEAR);

        let mut best: Option<(i32, EventOccurrence)> = None;
        for year in min_year..=max_year {
            for ev in &self.events {
                let en_match = ev.name_en.to_ascii_lowercase().contains(&query_lower);
                let fa_match = ev.name_fa.as_deref().is_some_and(|fa| fa.contains(trimmed));
                if !en_match && !fa_match {
                    continue;
                }
                for g_date in rules::resolve_for_gregorian_year(ev.rule, year) {
                    let jdn = g_date.to_jdn();
                    if jdn >= start_jdn {
                        let candidate = EventOccurrence {
                            date: DualDate {
                                gregorian: g_date,
                                jalali: g_date.to_jalali(),
                                weekday: g_date.weekday(),
                            },
                            event: ev.clone(),
                        };
                        match &best {
                            Some((best_jdn, _)) if jdn >= *best_jdn => {}
                            _ => best = Some((jdn, candidate)),
                        }
                    }
                }
            }
        }

        best.map(|(_, occ)| occ)
    }

    /// Returns all events occurring in `[from, from + days]` in ascending chronological order,
    /// mixing both Jalali and Gregorian events.
    #[must_use]
    pub fn upcoming_events(&self, from: DualDate, days: u16) -> Vec<EventOccurrence> {
        let start_jdn = from.gregorian.to_jdn();
        let end_jdn = start_jdn.saturating_add(i32::from(days));
        let clamped_end_jdn = end_jdn.min(crate::calendar::gregorian::MAX_JDN);
        let end_year = GregorianDate::from_jdn_unchecked(clamped_end_jdn).year();
        let min_year = from.gregorian.year().max(MIN_GREGORIAN_YEAR);
        let max_year = end_year.clamp(min_year, MAX_GREGORIAN_YEAR);

        let mut occurrences = Vec::new();
        for year in min_year..=max_year {
            for ev in &self.events {
                for g_date in rules::resolve_for_gregorian_year(ev.rule, year) {
                    let jdn = g_date.to_jdn();
                    if jdn >= start_jdn && jdn <= end_jdn {
                        occurrences.push(EventOccurrence {
                            date: DualDate {
                                gregorian: g_date,
                                jalali: g_date.to_jalali(),
                                weekday: g_date.weekday(),
                            },
                            event: ev.clone(),
                        });
                    }
                }
            }
        }

        occurrences.sort_by_key(|occ| occ.date.gregorian);
        occurrences
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_store() -> EventStore {
        let mut report = EventLoadReport::default();
        loader::parse_toml_into_report("jalali.toml", loader::DEFAULT_JALALI_TOML, &mut report);
        loader::parse_toml_into_report(
            "gregorian.toml",
            loader::DEFAULT_GREGORIAN_TOML,
            &mut report,
        );
        EventStore::new(report.events)
    }

    #[test]
    fn find_next_occurrence_resolves_english_persian_and_movable_events() {
        let store = sample_store();
        let dec_7 = GregorianDate::new(2026, 12, 7).unwrap();
        let from = DualDate {
            gregorian: dec_7,
            jalali: dec_7.to_jalali(),
            weekday: dec_7.weekday(),
        };

        // Yalda Night (Dec 21, 2026) via English and Persian queries
        let yalda_en = store.find_next_occurrence(from, "yalda").unwrap();
        assert_eq!(
            yalda_en.date.gregorian,
            GregorianDate::new(2026, 12, 21).unwrap()
        );

        let yalda_fa = store.find_next_occurrence(from, "یلدا").unwrap();
        assert_eq!(
            yalda_fa.date.gregorian,
            GregorianDate::new(2026, 12, 21).unwrap()
        );

        // Nowruz wraps to 2027-03-21
        let nowruz = store.find_next_occurrence(from, "nowruz").unwrap();
        assert_eq!(
            nowruz.date.gregorian,
            GregorianDate::new(2027, 3, 21).unwrap()
        );

        // Movable Easter wraps to 2027-03-28
        let easter = store.find_next_occurrence(from, "easter").unwrap();
        assert_eq!(
            easter.date.gregorian,
            GregorianDate::new(2027, 3, 28).unwrap()
        );

        // No match
        assert!(store
            .find_next_occurrence(from, "nonexistent-event")
            .is_none());
    }

    #[test]
    fn upcoming_events_covers_multi_year_ranges() {
        let store = sample_store();
        let jan_1 = GregorianDate::new(2026, 1, 1).unwrap();
        let from = DualDate {
            gregorian: jan_1,
            jalali: jan_1.to_jalali(),
            weekday: jan_1.weekday(),
        };
        let occs = store.upcoming_events(from, 800);
        assert!(occs.iter().any(|o| o.date.gregorian.year() == 2028));
    }
}
