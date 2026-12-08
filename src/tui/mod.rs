//! Terminal user interface lifecycle, event loop, and guaranteed restoration.

pub mod inline;
pub mod render;
pub mod state;

use std::io::{self, IsTerminal, Stdout};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::time::Duration;

use crossterm::{
    event::{self, Event},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};

use crate::calendar::{today, CalendarMode, DigitStyle, ViewSettings};
use crate::events::EventStore;
use crate::theme::{AppSettings, ColorCapability};
use render::{render_app, year_columns_for_width, RenderContext};
use state::{AppState, FullScreenBreakpoint, ViewMode};

/// RAII guard that enters raw mode and alternate screen on creation,
/// and restores the terminal to its normal state on drop.
struct TerminalGuard {
    terminal: Terminal<CrosstermBackend<Stdout>>,
}

impl TerminalGuard {
    fn new() -> io::Result<Self> {
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        if let Err(err) = execute!(stdout, EnterAlternateScreen) {
            let _ = disable_raw_mode();
            return Err(err);
        }
        let backend = CrosstermBackend::new(stdout);
        let mut terminal = match Terminal::new(backend) {
            Ok(t) => t,
            Err(err) => {
                let mut out = io::stdout();
                let _ = execute!(out, LeaveAlternateScreen);
                let _ = disable_raw_mode();
                return Err(err);
            }
        };
        if let Err(err) = terminal.hide_cursor() {
            let _ = execute!(terminal.backend_mut(), LeaveAlternateScreen);
            let _ = disable_raw_mode();
            return Err(err);
        }
        Ok(Self { terminal })
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(self.terminal.backend_mut(), LeaveAlternateScreen);
        let _ = self.terminal.show_cursor();
    }
}

pub(crate) fn install_panic_hook() {
    let original = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = disable_raw_mode();
        let mut stdout = io::stdout();
        let _ = execute!(stdout, LeaveAlternateScreen);
        original(info);
    }));
}

/// Runs the interactive terminal month view until the user quits (`q`, `Esc`, or `Ctrl+C`).
///
/// # Errors
///
/// Returns an [`io::Error`] if terminal initialization, event polling, or rendering fails,
/// or if the system date falls outside the supported `1900–2100` range.
pub fn run() -> io::Result<()> {
    install_panic_hook();

    let local_today = today().map_err(|e| io::Error::other(e.to_string()))?;
    let (events, mut warnings) = EventStore::load_default();
    let capability = ColorCapability::detect_from_env();
    let app_settings = AppSettings::load_default(capability);
    warnings.extend(app_settings.warnings.clone());

    let mut view_settings = ViewSettings::default();
    if let Some(ws) = app_settings.week_start {
        view_settings.gregorian_week_start = ws;
    }
    if app_settings.persian_digits {
        view_settings.digit_style = DigitStyle::Persian;
    }

    let mut app_state = AppState::new(local_today, view_settings, events, warnings);
    if let Some(primary) = app_settings.primary_calendar {
        app_state.mode = primary;
    }
    let theme = app_settings.resolved_theme.clone();

    if !io::stdout().is_terminal() || !io::stdin().is_terminal() {
        let out = crate::cli::compact::render_compact(&crate::cli::CompactOptions::default())
            .map_err(io::Error::other)?;
        crate::write_stdout_line(&out)?;
        return Ok(());
    }

    let term_flag = Arc::new(AtomicBool::new(false));
    #[cfg(unix)]
    {
        let _ = signal_hook::flag::register(signal_hook::consts::SIGTERM, Arc::clone(&term_flag));
        let _ = signal_hook::flag::register(signal_hook::consts::SIGHUP, Arc::clone(&term_flag));
    }

    let mut guard = TerminalGuard::new()?;

    while !app_state.should_quit && !term_flag.load(Ordering::Relaxed) {
        if let Ok(fresh_today) = today() {
            if fresh_today != app_state.today {
                app_state.today = fresh_today;
            }
        }
        if let Ok((w, _)) = crossterm::terminal::size() {
            let cols = year_columns_for_width(w);
            if cols > 0 {
                app_state.year_columns = cols;
            }
        }

        let grid = app_state
            .current_grid()
            .map_err(|e| io::Error::other(e.to_string()))?;
        let year_grid = if app_state.view_mode == ViewMode::Year {
            Some(
                app_state
                    .current_year_grid()
                    .map_err(|e| io::Error::other(e.to_string()))?,
            )
        } else {
            None
        };
        let focused_month = match app_state.mode {
            CalendarMode::GregorianPrimary => app_state.focus_gregorian.1,
            CalendarMode::JalaliPrimary => app_state.focus_jalali.1,
        };

        let ctx = RenderContext {
            grid: &grid,
            year_grid: year_grid.as_ref(),
            focused_month,
            selected_day: app_state.selected_day,
            today: app_state.today,
            settings: &app_state.settings,
            events: &app_state.events,
            load_warnings: &app_state.load_warnings,
            view_mode: app_state.view_mode,
            jump_prompt: app_state.jump_prompt.as_ref(),
            theme: &theme,
        };

        guard.terminal.draw(|frame| {
            render_app(frame, &ctx);
        })?;

        if event::poll(Duration::from_millis(250))? {
            match event::read()? {
                Event::Key(key) => {
                    let is_too_small = crossterm::terminal::size()
                        .map(|(w, h)| {
                            FullScreenBreakpoint::from_size(w, h) == FullScreenBreakpoint::TooSmall
                        })
                        .unwrap_or(false);
                    if is_too_small
                        && matches!(
                            key.code,
                            crossterm::event::KeyCode::Char('c') | crossterm::event::KeyCode::Enter
                        )
                    {
                        app_state.should_fallback_compact = true;
                        app_state.should_quit = true;
                    } else {
                        app_state.handle_key(key);
                    }
                }
                Event::Resize(_, _) => {
                    // Loop immediately redraws at the new terminal dimensions.
                }
                _ => {}
            }
        }
    }

    let fallback = app_state.should_fallback_compact;
    drop(guard);

    if fallback {
        let out = crate::cli::compact::render_compact(&crate::cli::CompactOptions::default())
            .map_err(io::Error::other)?;
        crate::write_stdout_line(&out)?;
    }

    Ok(())
}
