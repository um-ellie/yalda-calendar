//! Application state, day-cursor navigation, and upcoming-view toggling.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::calendar::{
    clamp_gregorian_month, clamp_jalali_month, parse_jump_date, CalendarMode, DateError, DualDate,
    GregorianDate, JalaliDate, MonthGrid, ViewSettings, YearGrid,
};
use crate::events::EventStore;

/// Responsive layout breakpoint for full-screen mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FullScreenBreakpoint {
    /// Below `40x16`: offers compact mode fallback or quit.
    TooSmall,
    /// `40x16` up to `< 90x28`: single month grid + footer.
    Small,
    /// `90x28` up to `< 160x40`: single month grid + day details panel + footer.
    Medium,
    /// `>= 160x40`: multi-month grid + day details + upcoming events list + footer.
    VeryLarge,
}

impl FullScreenBreakpoint {
    /// Determines the responsive breakpoint from `(width, height)` in columns and rows.
    #[must_use]
    pub const fn from_size(width: u16, height: u16) -> Self {
        if width < 40 || height < 16 {
            Self::TooSmall
        } else if width >= 160 && height >= 40 {
            Self::VeryLarge
        } else if width >= 90 && height >= 28 {
            Self::Medium
        } else {
            Self::Small
        }
    }
}

/// Top-level active screen view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ViewMode {
    /// Standard month grid + selected-day detail panel.
    #[default]
    Month,
    /// Compact 12-month year overview grid.
    Year,
    /// 60-day chronological upcoming events list.
    Upcoming,
}

/// Kind of interactive quick-jump prompt overlay.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JumpPromptKind {
    /// Jump to an explicit Gregorian or Jalali date.
    Date {
        /// Default target calendar when no `g:` / `j:` prefix is supplied.
        target_calendar: CalendarMode,
    },
    /// Search for an event name (English or Persian) and jump to its next occurrence.
    Event,
}

/// Active quick-jump modal prompt state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JumpPrompt {
    /// Prompt mode (`Date` or `Event`).
    pub kind: JumpPromptKind,
    /// Current user input buffer.
    pub input: String,
    /// Friendly validation or search error shown inside the prompt.
    pub error: Option<String>,
}

/// Interactive state for the terminal month view, year overview, upcoming list, and quick-jump prompts.
#[derive(Debug, Clone)]
pub struct AppState {
    /// Active primary calendar mode.
    pub mode: CalendarMode,
    /// Focused `(year, month)` when in `GregorianPrimary` mode.
    pub focus_gregorian: (i32, u8),
    /// Focused `(year, month)` when in `JalaliPrimary` mode.
    pub focus_jalali: (i32, u8),
    /// Currently selected day under the cursor.
    pub selected_day: DualDate,
    /// Today's local dual date.
    pub today: DualDate,
    /// Display and calendar preferences.
    pub settings: ViewSettings,
    /// Loaded cultural/holiday/astronomical event store.
    pub events: EventStore,
    /// Non-fatal warnings produced while loading user event or theme files.
    pub load_warnings: Vec<String>,
    /// Active top-level screen view.
    pub view_mode: ViewMode,
    /// Current responsive column count for Year Overview navigation.
    pub year_columns: usize,
    /// Active quick-jump modal prompt, if open.
    pub jump_prompt: Option<JumpPrompt>,
    /// Set to `true` when the user requests to exit.
    pub should_quit: bool,
    /// Set to `true` when the user chooses compact fallback from a too-small terminal.
    pub should_fallback_compact: bool,
}

impl AppState {
    /// Creates a new [`AppState`] centered on `today` with the given `events` store.
    #[must_use]
    pub fn new(
        today: DualDate,
        settings: ViewSettings,
        events: EventStore,
        load_warnings: Vec<String>,
    ) -> Self {
        Self {
            mode: CalendarMode::GregorianPrimary,
            focus_gregorian: (today.gregorian.year(), today.gregorian.month()),
            focus_jalali: (today.jalali.year(), today.jalali.month()),
            selected_day: today,
            today,
            settings,
            events,
            load_warnings,
            view_mode: ViewMode::Month,
            year_columns: 3,
            jump_prompt: None,
            should_quit: false,
            should_fallback_compact: false,
        }
    }

    /// Builds the [`YearGrid`] for the currently focused year and mode.
    ///
    /// # Errors
    ///
    /// Returns [`DateError`] if the focused year cannot be constructed.
    pub fn current_year_grid(&self) -> Result<YearGrid, DateError> {
        match self.mode {
            CalendarMode::GregorianPrimary => {
                YearGrid::build_gregorian(self.focus_gregorian.0, self.today, &self.settings)
            }
            CalendarMode::JalaliPrimary => {
                YearGrid::build_jalali(self.focus_jalali.0, self.today, &self.settings)
            }
        }
    }

    /// Jumps directly to `target`, updating selection, focused month, and switching to `ViewMode::Month`.
    pub fn jump_to_dual_date(&mut self, target: DualDate) {
        self.selected_day = target;
        self.focus_gregorian = (target.gregorian.year(), target.gregorian.month());
        self.focus_jalali = (target.jalali.year(), target.jalali.month());
        self.view_mode = ViewMode::Month;
    }

    /// Opens the currently focused month from Year Overview in `ViewMode::Month`.
    pub fn open_focused_year_month(&mut self) {
        match self.mode {
            CalendarMode::GregorianPrimary => {
                let (y, m) = self.focus_gregorian;
                let target_day =
                    if y == self.today.gregorian.year() && m == self.today.gregorian.month() {
                        self.today.gregorian.day()
                    } else {
                        1
                    };
                if let Ok(g) = GregorianDate::new(y, m, target_day) {
                    let j = g.to_jalali();
                    self.selected_day = DualDate {
                        gregorian: g,
                        jalali: j,
                        weekday: g.weekday(),
                    };
                    self.focus_jalali = (j.year(), j.month());
                }
            }
            CalendarMode::JalaliPrimary => {
                let (y, m) = self.focus_jalali;
                let target_day = if y == self.today.jalali.year() && m == self.today.jalali.month()
                {
                    self.today.jalali.day()
                } else {
                    1
                };
                if let Ok(j) =
                    JalaliDate::new(y, m, target_day).or_else(|_| JalaliDate::new(y, m, 15))
                {
                    let g = j.to_gregorian();
                    self.selected_day = DualDate {
                        gregorian: g,
                        jalali: j,
                        weekday: g.weekday(),
                    };
                    self.focus_gregorian = (g.year(), g.month());
                }
            }
        }
        self.view_mode = ViewMode::Month;
    }

    /// Builds the [`MonthGrid`] for the currently focused month and mode.
    ///
    /// # Errors
    ///
    /// Returns [`DateError`] if the focused month cannot be constructed.
    pub fn current_grid(&self) -> Result<MonthGrid, DateError> {
        match self.mode {
            CalendarMode::GregorianPrimary => MonthGrid::build_gregorian(
                self.focus_gregorian.0,
                self.focus_gregorian.1,
                self.today,
                &self.settings,
            ),
            CalendarMode::JalaliPrimary => MonthGrid::build_jalali(
                self.focus_jalali.0,
                self.focus_jalali.1,
                self.today,
                &self.settings,
            ),
        }
    }

    /// Moves the day cursor by `delta_days`, clamping to `1900-01-01..=2100-12-31`
    /// and updating the focused month to follow the cursor.
    pub fn move_days(&mut self, delta_days: i32) {
        let min_jdn = GregorianDate::new(1900, 1, 1)
            .expect("valid min date")
            .to_jdn();
        let max_jdn = GregorianDate::new(2100, 12, 31)
            .expect("valid max date")
            .to_jdn();

        let next_jdn = (self.selected_day.gregorian.to_jdn() + delta_days).clamp(min_jdn, max_jdn);
        let g = GregorianDate::from_jdn_unchecked(next_jdn);
        let j = g.to_jalali();
        self.selected_day = DualDate {
            gregorian: g,
            jalali: j,
            weekday: g.weekday(),
        };
        self.focus_gregorian = (g.year(), g.month());
        self.focus_jalali = (j.year(), j.month());
    }

    /// Moves focus backward by one month, clamped to the supported range.
    pub fn prev_month(&mut self) {
        self.shift_months(-1);
    }

    /// Moves focus forward by one month, clamped to the supported range.
    pub fn next_month(&mut self) {
        self.shift_months(1);
    }

    /// Moves focus backward by one year, clamped to the supported range.
    pub fn prev_year(&mut self) {
        self.shift_months(-12);
    }

    /// Moves focus forward by one year, clamped to the supported range.
    pub fn next_year(&mut self) {
        self.shift_months(12);
    }

    /// Jumps back to today's date and month in both calendars.
    pub fn jump_today(&mut self) {
        self.selected_day = self.today;
        self.focus_gregorian = (self.today.gregorian.year(), self.today.gregorian.month());
        self.focus_jalali = (self.today.jalali.year(), self.today.jalali.month());
    }

    /// Toggles between `GregorianPrimary` and `JalaliPrimary`, keeping `selected_day`
    /// in focus in the new mode.
    pub fn toggle_mode(&mut self) {
        self.mode = self.mode.toggle();
        self.focus_gregorian = (
            self.selected_day.gregorian.year(),
            self.selected_day.gregorian.month(),
        );
        self.focus_jalali = (
            self.selected_day.jalali.year(),
            self.selected_day.jalali.month(),
        );
    }

    /// Processes a single keyboard event.
    pub fn handle_key(&mut self, key: KeyEvent) {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            self.should_quit = true;
            return;
        }

        if self.jump_prompt.is_some() {
            self.handle_prompt_key(key);
            return;
        }

        match key.code {
            KeyCode::Char('q') => self.should_quit = true,
            KeyCode::Esc => {
                if self.view_mode == ViewMode::Month {
                    self.should_quit = true;
                } else {
                    self.view_mode = ViewMode::Month;
                }
            }
            KeyCode::Char('1') => self.view_mode = ViewMode::Month,
            KeyCode::Char('2') | KeyCode::Char('y') => {
                self.view_mode = if self.view_mode == ViewMode::Year {
                    ViewMode::Month
                } else {
                    ViewMode::Year
                };
            }
            KeyCode::Char('3') | KeyCode::Char('u') => {
                self.view_mode = if self.view_mode == ViewMode::Upcoming {
                    ViewMode::Month
                } else {
                    ViewMode::Upcoming
                };
            }
            KeyCode::Char('g') => {
                self.jump_prompt = Some(JumpPrompt {
                    kind: JumpPromptKind::Date {
                        target_calendar: self.mode,
                    },
                    input: String::new(),
                    error: None,
                });
            }
            KeyCode::Char('/') => {
                self.jump_prompt = Some(JumpPrompt {
                    kind: JumpPromptKind::Event,
                    input: String::new(),
                    error: None,
                });
            }
            KeyCode::Char('t') => {
                self.view_mode = ViewMode::Month;
                self.jump_today();
            }
            KeyCode::Tab | KeyCode::Char('m') => self.toggle_mode(),
            _ => match self.view_mode {
                ViewMode::Month => self.handle_month_key(key),
                ViewMode::Year => self.handle_year_key(key),
                ViewMode::Upcoming => {}
            },
        }
    }

    fn handle_month_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Left | KeyCode::Char('h') => self.move_days(-1),
            KeyCode::Right | KeyCode::Char('l') => self.move_days(1),
            KeyCode::Up | KeyCode::Char('k') => self.move_days(-7),
            KeyCode::Down | KeyCode::Char('j') => self.move_days(7),
            KeyCode::Char('[') | KeyCode::PageUp => self.prev_month(),
            KeyCode::Char(']') | KeyCode::PageDown => self.next_month(),
            KeyCode::Char('{') => self.prev_year(),
            KeyCode::Char('}') => self.next_year(),
            _ => {}
        }
    }

    fn handle_year_key(&mut self, key: KeyEvent) {
        let cols = i32::try_from(self.year_columns.max(1)).unwrap_or(3);
        match key.code {
            KeyCode::Left | KeyCode::Char('h') => self.shift_months(-1),
            KeyCode::Right | KeyCode::Char('l') => self.shift_months(1),
            KeyCode::Up | KeyCode::Char('k') => self.shift_months(-cols),
            KeyCode::Down | KeyCode::Char('j') => self.shift_months(cols),
            KeyCode::Char('[') | KeyCode::PageUp | KeyCode::Char('{') => self.prev_year(),
            KeyCode::Char(']') | KeyCode::PageDown | KeyCode::Char('}') => self.next_year(),
            KeyCode::Enter => self.open_focused_year_month(),
            _ => {}
        }
    }

    fn handle_prompt_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => {
                self.jump_prompt = None;
            }
            KeyCode::Tab => {
                if let Some(prompt) = &mut self.jump_prompt {
                    if let JumpPromptKind::Date { target_calendar } = &mut prompt.kind {
                        *target_calendar = target_calendar.toggle();
                        prompt.error = None;
                    }
                }
            }
            KeyCode::Backspace => {
                if let Some(prompt) = &mut self.jump_prompt {
                    prompt.input.pop();
                    prompt.error = None;
                }
            }
            KeyCode::Char(c) => {
                if let Some(prompt) = &mut self.jump_prompt {
                    prompt.input.push(c);
                    prompt.error = None;
                }
            }
            KeyCode::Enter => {
                let Some(prompt) = self.jump_prompt.take() else {
                    return;
                };
                match prompt.kind {
                    JumpPromptKind::Date { target_calendar } => {
                        match parse_jump_date(&prompt.input, target_calendar) {
                            Ok(dual) => self.jump_to_dual_date(dual),
                            Err(err) => {
                                self.jump_prompt = Some(JumpPrompt {
                                    kind: prompt.kind,
                                    input: prompt.input,
                                    error: Some(err),
                                });
                            }
                        }
                    }
                    JumpPromptKind::Event => {
                        let query = prompt.input.trim();
                        if query.is_empty() {
                            self.jump_prompt = Some(JumpPrompt {
                                kind: prompt.kind,
                                input: prompt.input,
                                error: Some(
                                    "Enter part of an event name (English or Persian)".to_owned(),
                                ),
                            });
                            return;
                        }
                        if let Some(occ) = self.events.find_next_occurrence(self.today, query) {
                            self.jump_to_dual_date(occ.date);
                        } else {
                            let msg = format!("No upcoming event matching '{query}'");
                            self.jump_prompt = Some(JumpPrompt {
                                kind: prompt.kind,
                                input: prompt.input,
                                error: Some(msg),
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }

    fn shift_months(&mut self, delta: i32) {
        match self.mode {
            CalendarMode::GregorianPrimary => {
                let (y, m) = self.focus_gregorian;
                let (ny, nm) = clamp_gregorian_month(y, i32::from(m) + delta);
                self.focus_gregorian = (ny, nm);
                let max_d = GregorianDate::days_in_month(ny, nm).unwrap_or(28);
                let d = self.selected_day.gregorian.day().min(max_d);
                if let Ok(g) = GregorianDate::new(ny, nm, d) {
                    let j = g.to_jalali();
                    self.selected_day = DualDate {
                        gregorian: g,
                        jalali: j,
                        weekday: g.weekday(),
                    };
                    self.focus_jalali = (j.year(), j.month());
                }
            }
            CalendarMode::JalaliPrimary => {
                let (y, m) = self.focus_jalali;
                let (ny, nm) = clamp_jalali_month(y, i32::from(m) + delta);
                self.focus_jalali = (ny, nm);
                let max_d = JalaliDate::days_in_month(ny, nm).unwrap_or(29);
                let d = self.selected_day.jalali.day().min(max_d);
                if let Ok(j) = JalaliDate::new(ny, nm, d).or_else(|_| JalaliDate::new(ny, nm, 15)) {
                    let g = j.to_gregorian();
                    self.selected_day = DualDate {
                        gregorian: g,
                        jalali: j,
                        weekday: g.weekday(),
                    };
                    self.focus_gregorian = (g.year(), g.month());
                }
            }
        }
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
    fn arrow_and_vim_keys_move_day_cursor_across_months() {
        let mut state = AppState::new(
            sample_today(),
            ViewSettings::default(),
            EventStore::default(),
            Vec::new(),
        );
        assert_eq!(state.selected_day.gregorian.day(), 7);

        state.handle_key(KeyEvent::from(KeyCode::Right));
        assert_eq!(state.selected_day.gregorian.day(), 8);

        state.handle_key(KeyEvent::from(KeyCode::Char('h')));
        assert_eq!(state.selected_day.gregorian.day(), 7);

        state.handle_key(KeyEvent::from(KeyCode::Down));
        assert_eq!(state.selected_day.gregorian.day(), 14);

        state.handle_key(KeyEvent::from(KeyCode::Char('k')));
        assert_eq!(state.selected_day.gregorian.day(), 7);
    }

    #[test]
    fn month_and_year_navigation_clamps_to_supported_range() {
        let mut state = AppState::new(
            sample_today(),
            ViewSettings::default(),
            EventStore::default(),
            Vec::new(),
        );
        state.focus_gregorian = (1900, 1);
        state.prev_month();
        assert_eq!(state.focus_gregorian, (1900, 1));
        state.prev_year();
        assert_eq!(state.focus_gregorian, (1900, 1));

        state.focus_gregorian = (2100, 12);
        state.next_month();
        assert_eq!(state.focus_gregorian, (2100, 12));
        state.next_year();
        assert_eq!(state.focus_gregorian, (2100, 12));
    }

    #[test]
    fn jump_today_toggle_mode_and_upcoming_work() {
        let mut state = AppState::new(
            sample_today(),
            ViewSettings::default(),
            EventStore::default(),
            Vec::new(),
        );
        state.next_year();
        assert_eq!(state.focus_gregorian, (2027, 12));

        state.handle_key(KeyEvent::from(KeyCode::Char('t')));
        assert_eq!(state.focus_gregorian, (2026, 12));

        state.handle_key(KeyEvent::from(KeyCode::Tab));
        assert_eq!(state.mode, CalendarMode::JalaliPrimary);
        assert_eq!(state.focus_jalali, (1405, 9));

        state.handle_key(KeyEvent::from(KeyCode::Char('u')));
        assert_eq!(state.view_mode, ViewMode::Upcoming);
        state.handle_key(KeyEvent::from(KeyCode::Char('u')));
        assert_eq!(state.view_mode, ViewMode::Month);

        state.handle_key(KeyEvent::from(KeyCode::Char('y')));
        assert_eq!(state.view_mode, ViewMode::Year);
        state.handle_key(KeyEvent::from(KeyCode::Enter));
        assert_eq!(state.view_mode, ViewMode::Month);
    }

    #[test]
    fn quit_keys_set_should_quit() {
        for key in [
            KeyEvent::from(KeyCode::Char('q')),
            KeyEvent::from(KeyCode::Esc),
            KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
        ] {
            let mut state = AppState::new(
                sample_today(),
                ViewSettings::default(),
                EventStore::default(),
                Vec::new(),
            );
            assert!(!state.should_quit);
            state.handle_key(key);
            assert!(state.should_quit);
        }
    }

    #[test]
    fn jump_prompts_handle_date_event_and_cancel() {
        let mut report = crate::events::EventLoadReport::default();
        crate::events::loader::parse_toml_into_report(
            "jalali.toml",
            crate::events::loader::DEFAULT_JALALI_TOML,
            &mut report,
        );
        let events = EventStore::new(report.events);
        let mut state = AppState::new(sample_today(), ViewSettings::default(), events, Vec::new());

        // Open Go-to-Date, type j:1406-01-01, press Enter
        state.handle_key(KeyEvent::from(KeyCode::Char('g')));
        assert!(state.jump_prompt.is_some());
        for c in "j:1406-01-01".chars() {
            state.handle_key(KeyEvent::from(KeyCode::Char(c)));
        }
        state.handle_key(KeyEvent::from(KeyCode::Enter));
        assert!(state.jump_prompt.is_none());
        assert_eq!(
            state.selected_day.gregorian,
            GregorianDate::new(2027, 3, 21).unwrap()
        );

        // Open Go-to-Date, submit bad date -> stays open with error, Esc cancels
        state.handle_key(KeyEvent::from(KeyCode::Char('g')));
        for c in "2026-02-29".chars() {
            state.handle_key(KeyEvent::from(KeyCode::Char(c)));
        }
        state.handle_key(KeyEvent::from(KeyCode::Enter));
        assert!(state.jump_prompt.as_ref().unwrap().error.is_some());
        state.handle_key(KeyEvent::from(KeyCode::Esc));
        assert!(state.jump_prompt.is_none());

        // Open Go-to-Event, search "yalda", press Enter
        state.handle_key(KeyEvent::from(KeyCode::Char('/')));
        for c in "yalda".chars() {
            state.handle_key(KeyEvent::from(KeyCode::Char(c)));
        }
        state.handle_key(KeyEvent::from(KeyCode::Enter));
        assert!(state.jump_prompt.is_none());
        assert_eq!(
            state.selected_day.gregorian,
            GregorianDate::new(2026, 12, 21).unwrap()
        );
    }
}
