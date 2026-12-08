//! Compact inline interactive mode (`-i` / `--inline`) in normal terminal flow.

use std::io::{self, IsTerminal, Write};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::time::Duration;

use crossterm::{
    cursor::{Hide, MoveUp, Show},
    event::{self, Event, KeyCode, KeyEvent, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, Clear, ClearType},
};

use crate::calendar::{
    clamp_gregorian_month, clamp_jalali_month, parse_date_target_tokens, today, CalendarMode,
    DualDate, GregorianDate, JalaliDate,
};
use crate::cli::compact::{
    render_compact, render_compact_with, resolve_focus, resolve_output_width,
};
use crate::cli::CompactOptions;
use crate::events::EventStore;
use crate::theme::{AppSettings, ColorCapability};

/// State for inline interactive month browsing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InlineState {
    /// Active primary calendar.
    pub primary: CalendarMode,
    /// Currently focused year in `primary`.
    pub year: i32,
    /// Currently focused month (`1..=12`) in `primary`.
    pub month: u8,
    /// Today's local date.
    pub today: DualDate,
    /// Exit flag.
    pub should_quit: bool,
}

impl InlineState {
    /// Creates a new [`InlineState`] focused on `today`'s month.
    #[must_use]
    pub const fn new(primary: CalendarMode, today: DualDate) -> Self {
        let (year, month) = match primary {
            CalendarMode::GregorianPrimary => (today.gregorian.year(), today.gregorian.month()),
            CalendarMode::JalaliPrimary => (today.jalali.year(), today.jalali.month()),
        };
        Self {
            primary,
            year,
            month,
            today,
            should_quit: false,
        }
    }

    /// Shifts focus by `delta` months, clamped to supported calendar bounds.
    pub fn shift_months(&mut self, delta: i32) {
        let total = self.year * 12 + i32::from(self.month - 1) + delta;
        let ny = total.div_euclid(12);
        let nm = total.rem_euclid(12) + 1;
        let (cy, cm) = match self.primary {
            CalendarMode::GregorianPrimary => clamp_gregorian_month(ny, nm),
            CalendarMode::JalaliPrimary => clamp_jalali_month(ny, nm),
        };
        self.year = cy;
        self.month = cm;
    }

    /// Toggles primary calendar while keeping the focused month aligned.
    pub fn toggle_primary(&mut self) {
        match self.primary {
            CalendarMode::GregorianPrimary => {
                if let Ok(g) = GregorianDate::new(self.year, self.month, 1) {
                    let j = g.to_jalali();
                    self.primary = CalendarMode::JalaliPrimary;
                    self.year = j.year();
                    self.month = j.month();
                }
            }
            CalendarMode::JalaliPrimary => {
                if let Some(j) =
                    (1..=31).find_map(|d| JalaliDate::new(self.year, self.month, d).ok())
                {
                    let g = j.to_gregorian();
                    self.primary = CalendarMode::GregorianPrimary;
                    self.year = g.year();
                    self.month = g.month();
                }
            }
        }
    }

    /// Handles a key event in inline interactive mode.
    pub fn handle_key(&mut self, key: KeyEvent) {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            self.should_quit = true;
            return;
        }
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => self.should_quit = true,
            KeyCode::Right | KeyCode::Char('l' | 'n') => self.shift_months(1),
            KeyCode::Left | KeyCode::Char('h' | 'p') => self.shift_months(-1),
            KeyCode::Down | KeyCode::Char('j') => self.shift_months(12),
            KeyCode::Up | KeyCode::Char('k') => self.shift_months(-12),
            KeyCode::Char('t') => {
                let fresh = Self::new(self.primary, self.today);
                self.year = fresh.year;
                self.month = fresh.month;
            }
            KeyCode::Tab | KeyCode::Char('m') => self.toggle_primary(),
            _ => {}
        }
    }

    fn target_token(&self) -> String {
        format!("{:04}-{:02}", self.year, self.month)
    }
}

struct InlineRawGuard;

impl InlineRawGuard {
    fn enter() -> io::Result<Self> {
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        if let Err(err) = execute!(stdout, Hide) {
            let _ = disable_raw_mode();
            return Err(err);
        }
        Ok(Self)
    }
}

impl Drop for InlineRawGuard {
    fn drop(&mut self) {
        let mut stdout = io::stdout();
        let _ = execute!(stdout, Show);
        let _ = disable_raw_mode();
    }
}

/// Runs compact inline interactive mode (`-i` / `--inline`), falling back to
/// non-interactive compact output when stdout is not a TTY or raw mode fails.
///
/// # Errors
///
/// Returns an [`io::Error`] if date/rendering fails or terminal I/O errors occur.
pub fn run_inline(opts: &CompactOptions) -> io::Result<()> {
    let is_tty = io::stdout().is_terminal() && io::stdin().is_terminal();
    if !is_tty {
        let out = render_compact(opts).map_err(io::Error::other)?;
        crate::write_stdout_line(&out)?;
        return Ok(());
    }

    let cap = ColorCapability::detect_from_env();
    let settings = AppSettings::load_default(cap);
    for w in &settings.warnings {
        eprintln!("{w}");
    }
    let local_today = today().map_err(|e| io::Error::other(e.to_string()))?;
    let (events, event_warnings) = EventStore::load_default();
    for w in &event_warnings {
        eprintln!("{w}");
    }

    crate::tui::install_panic_hook();
    let Ok(guard) = InlineRawGuard::enter() else {
        let out = render_compact(opts).map_err(io::Error::other)?;
        crate::write_stdout_line(&out)?;
        return Ok(());
    };

    let term_flag = Arc::new(AtomicBool::new(false));
    #[cfg(unix)]
    {
        let _ = signal_hook::flag::register(signal_hook::consts::SIGTERM, Arc::clone(&term_flag));
        let _ = signal_hook::flag::register(signal_hook::consts::SIGHUP, Arc::clone(&term_flag));
    }
    let primary = opts
        .primary_calendar
        .or(settings.primary_calendar)
        .unwrap_or(CalendarMode::GregorianPrimary);
    let mut state = if opts.target_tokens.is_empty() {
        InlineState::new(primary, local_today)
    } else {
        let target =
            parse_date_target_tokens(&opts.target_tokens, primary).map_err(io::Error::other)?;
        let (focus_cal, focus_year, focus_month, _) =
            resolve_focus(target, primary, local_today).map_err(io::Error::other)?;
        InlineState {
            primary: focus_cal,
            year: focus_year,
            month: focus_month,
            today: local_today,
            should_quit: false,
        }
    };

    let mut prev_lines: u16 = 0;
    let mut stdout = io::stdout();

    while !state.should_quit && !term_flag.load(Ordering::Relaxed) {
        if let Ok(fresh_today) = today() {
            if fresh_today != state.today {
                state.today = fresh_today;
            }
        }
        let width = resolve_output_width(opts.width_override, true);
        let mut frame_opts = opts.clone();
        frame_opts.primary_calendar = Some(state.primary);
        frame_opts.target_tokens = vec![state.target_token()];

        let rendered =
            render_compact_with(&frame_opts, &settings, state.today, &events, width, true)
                .map_err(io::Error::other)?;
        let footer = "[←/→/h/l/n/p] month  [↑/↓/j/k] year  [t] today  [q/Esc] quit";
        let frame_str = format!("{rendered}\n{footer}");
        let line_count = u16::try_from(frame_str.lines().count()).unwrap_or(12);

        if prev_lines > 0 {
            execute!(stdout, MoveUp(prev_lines), Clear(ClearType::FromCursorDown))?;
        }
        for line in frame_str.lines() {
            write!(stdout, "{line}\r\n")?;
        }
        stdout.flush()?;
        prev_lines = line_count;

        if event::poll(Duration::from_millis(250))? {
            if let Event::Key(key) = event::read()? {
                state.handle_key(key);
            }
        }
    }

    if prev_lines > 0 {
        execute!(stdout, MoveUp(prev_lines), Clear(ClearType::FromCursorDown))?;
        stdout.flush()?;
    }
    drop(guard);

    let width = resolve_output_width(opts.width_override, true);
    let mut final_opts = opts.clone();
    final_opts.primary_calendar = Some(state.primary);
    final_opts.target_tokens = vec![state.target_token()];
    let final_out = render_compact_with(&final_opts, &settings, state.today, &events, width, true)
        .map_err(io::Error::other)?;
    crate::write_stdout_line(&final_out)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calendar::Weekday;

    fn sample_today() -> DualDate {
        let g = GregorianDate::new(2026, 12, 7).unwrap();
        DualDate {
            gregorian: g,
            jalali: g.to_jalali(),
            weekday: Weekday::Monday,
        }
    }

    #[test]
    fn inline_navigation_keys_update_month_year_today_and_quit() {
        let today = sample_today();
        let mut st = InlineState::new(CalendarMode::GregorianPrimary, today);
        assert_eq!((st.year, st.month), (2026, 12));

        st.handle_key(KeyEvent::from(KeyCode::Char('n')));
        assert_eq!((st.year, st.month), (2027, 1));

        st.handle_key(KeyEvent::from(KeyCode::Char('p')));
        assert_eq!((st.year, st.month), (2026, 12));

        st.handle_key(KeyEvent::from(KeyCode::Char('h')));
        assert_eq!((st.year, st.month), (2026, 11));

        st.handle_key(KeyEvent::from(KeyCode::Char('l')));
        assert_eq!((st.year, st.month), (2026, 12));

        st.handle_key(KeyEvent::from(KeyCode::Char('j')));
        assert_eq!((st.year, st.month), (2027, 12));

        st.handle_key(KeyEvent::from(KeyCode::Char('t')));
        assert_eq!((st.year, st.month), (2026, 12));

        st.handle_key(KeyEvent::from(KeyCode::Esc));
        assert!(st.should_quit);
    }

    #[test]
    fn inline_toggle_works_on_boundary_jalali_1278_10() {
        let mut st = InlineState {
            primary: CalendarMode::JalaliPrimary,
            year: 1278,
            month: 10,
            today: sample_today(),
            should_quit: false,
        };
        st.toggle_primary();
        assert_eq!(st.primary, CalendarMode::GregorianPrimary);
        assert_eq!((st.year, st.month), (1900, 1));
    }
}
