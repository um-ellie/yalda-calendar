//! Ratatui rendering for the month grid, event markers, detail panel,
//! 60-day upcoming events list, and small-terminal fallback.

use std::collections::HashMap;

use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::Modifier,
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Paragraph, Wrap},
    Frame,
};
use unicode_width::UnicodeWidthStr;

use crate::calendar::{
    format_number, CalendarMode, DayCell, DualDate, GregorianDate, JalaliDate, MonthGrid,
    OutOfMonthDisplay, ViewSettings, Weekday, YearGrid,
};
use crate::events::{CalendarEvent, EventCategory, EventOccurrence, EventStore};
use crate::theme::ResolvedTheme;
use crate::tui::state::{FullScreenBreakpoint, JumpPrompt, JumpPromptKind, ViewMode};

/// Minimum terminal width (columns) required to render cleanly (`Small` breakpoint).
pub const MIN_WIDTH: u16 = 40;

/// Minimum terminal height (rows) required to render cleanly (`Small` breakpoint).
pub const MIN_HEIGHT: u16 = 16;

/// Minimum terminal width (columns) required for the responsive Year Overview.
pub const MIN_YEAR_WIDTH: u16 = 44;

/// Minimum terminal height (rows) required for the responsive Year Overview.
pub const MIN_YEAR_HEIGHT: u16 = 14;

/// Returns the responsive mini-month column count (`4`, `3`, `2`, or `0` if too narrow)
/// for a given terminal `width`.
#[must_use]
pub const fn year_columns_for_width(width: u16) -> usize {
    if width >= 88 {
        4
    } else if width >= 66 {
        3
    } else if width >= MIN_YEAR_WIDTH {
        2
    } else {
        0
    }
}

/// Parameters required to render the TUI frame.
pub struct RenderContext<'a> {
    /// Active month grid.
    pub grid: &'a MonthGrid,
    /// Active 12-month year grid when in [`ViewMode::Year`].
    pub year_grid: Option<&'a YearGrid>,
    /// Currently focused month (`1..=12`) in [`ViewMode::Year`].
    pub focused_month: u8,
    /// Selected day under the cursor.
    pub selected_day: DualDate,
    /// Today's local date.
    pub today: DualDate,
    /// Display settings.
    pub settings: &'a ViewSettings,
    /// Event store for markers, detail panel, and upcoming list.
    pub events: &'a EventStore,
    /// Non-fatal event-loading and theme-loading warnings.
    pub load_warnings: &'a [String],
    /// Active top-level screen view.
    pub view_mode: ViewMode,
    /// Active quick-jump modal prompt, if open.
    pub jump_prompt: Option<&'a JumpPrompt>,
    /// Pre-resolved central theme styles.
    pub theme: &'a ResolvedTheme,
}

/// Renders the active view (month grid + detail panel, year overview, or 60-day upcoming list),
/// plus any active quick-jump modal overlay.
pub fn render_app(frame: &mut Frame<'_>, ctx: &RenderContext<'_>) {
    let area = frame.area();
    frame.render_widget(Block::default().style(ctx.theme.bg_main), area);

    match ctx.view_mode {
        ViewMode::Year => {
            render_year_view(frame, area, ctx);
            if let Some(prompt) = ctx.jump_prompt {
                render_jump_prompt(frame, area, prompt, ctx.theme);
            }
            return;
        }
        ViewMode::Upcoming => {
            let bp = FullScreenBreakpoint::from_size(area.width, area.height);
            if bp == FullScreenBreakpoint::TooSmall {
                render_too_small(frame, area, ctx.theme);
                return;
            }
            render_upcoming_view(frame, area, ctx);
            if let Some(prompt) = ctx.jump_prompt {
                render_jump_prompt(frame, area, prompt, ctx.theme);
            }
            return;
        }
        ViewMode::Month => {}
    }

    let bp = FullScreenBreakpoint::from_size(area.width, area.height);
    if bp == FullScreenBreakpoint::TooSmall {
        render_too_small(frame, area, ctx.theme);
        return;
    }

    let has_warnings = !ctx.load_warnings.is_empty();
    let show_detail = bp != FullScreenBreakpoint::Small;
    let mut constraints = vec![Constraint::Length(4)];
    if has_warnings {
        constraints.push(Constraint::Length(1));
    }
    constraints.push(Constraint::Min(8));
    if show_detail {
        constraints.push(Constraint::Length(5));
    }
    constraints.push(Constraint::Length(1));

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints)
        .split(area);

    render_header(frame, chunks[0], ctx.grid, ctx.theme);

    let mut idx = 1;
    if has_warnings {
        render_warning_banner(frame, chunks[idx], ctx.load_warnings, ctx.theme);
        idx += 1;
    }
    let main_rect = chunks[idx];
    idx += 1;

    let (min_g_year, max_g_year) = ctx
        .grid
        .weeks
        .iter()
        .flatten()
        .filter_map(|c| c.dual.map(|d| d.gregorian.year()))
        .fold((i32::MAX, i32::MIN), |(lo, hi), y| (lo.min(y), hi.max(y)));
    let year_events = if min_g_year <= max_g_year {
        ctx.events
            .events_in_gregorian_year_range(min_g_year, max_g_year)
    } else {
        HashMap::new()
    };

    if bp == FullScreenBreakpoint::VeryLarge {
        let cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(62), Constraint::Percentage(38)])
            .split(main_rect);
        render_grid(
            frame,
            cols[0],
            ctx.grid,
            ctx.selected_day,
            ctx.settings,
            &year_events,
            ctx.theme,
        );
        render_upcoming_view(frame, cols[1], ctx);
    } else {
        render_grid(
            frame,
            main_rect,
            ctx.grid,
            ctx.selected_day,
            ctx.settings,
            &year_events,
            ctx.theme,
        );
    }

    if show_detail {
        render_detail_panel(
            frame,
            chunks[idx],
            ctx.selected_day,
            ctx.settings,
            ctx.events,
            ctx.theme,
        );
        idx += 1;
    }
    render_footer(frame, chunks[idx], ViewMode::Month, ctx.theme);

    if let Some(prompt) = ctx.jump_prompt {
        render_jump_prompt(frame, area, prompt, ctx.theme);
    }
}

fn render_too_small(frame: &mut Frame<'_>, area: Rect, theme: &ResolvedTheme) {
    let msg = format!(
        "Terminal too small (min {MIN_WIDTH}x{MIN_HEIGHT})\nPress c or Enter for compact mode, or q to quit"
    );
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(45),
            Constraint::Length(3),
            Constraint::Percentage(45),
        ])
        .split(area);

    let p = Paragraph::new(msg)
        .alignment(Alignment::Center)
        .style(theme.header_primary);
    frame.render_widget(p, vertical[1]);
}

fn render_warning_banner(
    frame: &mut Frame<'_>,
    area: Rect,
    warnings: &[String],
    theme: &ResolvedTheme,
) {
    let safe = crate::events::loader::sanitize_terminal_text(&warnings[0]);
    let text = format!("Warning: {safe}");
    let p = Paragraph::new(text).style(theme.warning);
    frame.render_widget(p, area);
}

fn render_header(frame: &mut Frame<'_>, area: Rect, grid: &MonthGrid, theme: &ResolvedTheme) {
    let inner_width = usize::from(area.width.saturating_sub(2));
    let decorated_primary = format!("✦ {} ✦", grid.header.primary_title);
    let primary_line = center_by_display_width(&decorated_primary, inner_width);
    let secondary_line = center_by_display_width(&grid.header.secondary_overlap, inner_width);

    let mode_tag = match grid.mode {
        CalendarMode::GregorianPrimary => "Gregorian",
        CalendarMode::JalaliPrimary => "Jalali",
    };

    let p_month = primary_month(grid);
    let accent_style = match grid.mode {
        CalendarMode::GregorianPrimary => theme.month_accent(grid.mode, p_month),
        CalendarMode::JalaliPrimary => theme.jalali_season_accent(p_month),
    };
    let month_style = theme
        .month_accent(grid.mode, p_month)
        .add_modifier(Modifier::BOLD);

    let block = Block::default()
        .title(Span::styled(
            format!(" Yalda Calendar [{mode_tag}] "),
            theme.header_primary,
        ))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(theme.border_header.patch(accent_style));

    let secondary_style = match grid.mode {
        CalendarMode::GregorianPrimary => theme.jalali_text,
        CalendarMode::JalaliPrimary => theme.gregorian_text,
    };

    let text = vec![
        Line::from(Span::styled(primary_line, month_style)),
        Line::from(Span::styled(secondary_line, secondary_style)),
    ];

    let widget = Paragraph::new(text).block(block);
    frame.render_widget(widget, area);
}

fn render_grid(
    frame: &mut Frame<'_>,
    area: Rect,
    grid: &MonthGrid,
    selected_day: DualDate,
    settings: &ViewSettings,
    year_events: &HashMap<GregorianDate, Vec<&CalendarEvent>>,
    theme: &ResolvedTheme,
) {
    let outer = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(theme.border_grid);
    let inner = outer.inner(area);
    frame.render_widget(outer, area);

    let mut row_constraints = vec![Constraint::Length(1)];
    for _ in 0..grid.weeks.len() {
        row_constraints.push(Constraint::Min(1));
    }

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints(row_constraints)
        .split(inner);

    let col_constraints = [Constraint::Ratio(1, 7); 7];

    let header_cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(col_constraints)
        .split(rows[0]);

    for (idx, weekday) in grid.weekdays.iter().enumerate() {
        let short = short_weekday(*weekday);
        let style = if settings.is_weekend(grid.mode, *weekday) {
            theme.day_weekend.add_modifier(Modifier::BOLD)
        } else {
            theme.weekday_header
        };
        let p = Paragraph::new(short)
            .alignment(Alignment::Center)
            .style(style);
        frame.render_widget(p, header_cols[idx]);
    }

    for (week_idx, week) in grid.weeks.iter().enumerate() {
        let cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints(col_constraints)
            .split(rows[week_idx + 1]);

        for (col_idx, cell) in week.iter().enumerate() {
            let day_events = cell
                .dual
                .and_then(|d| year_events.get(&d.gregorian))
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            render_day_cell(
                frame,
                cols[col_idx],
                *cell,
                selected_day,
                grid.mode,
                settings,
                day_events,
                theme,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_day_cell(
    frame: &mut Frame<'_>,
    area: Rect,
    cell: DayCell,
    selected_day: DualDate,
    mode: CalendarMode,
    settings: &ViewSettings,
    day_events: &[&CalendarEvent],
    theme: &ResolvedTheme,
) {
    let Some(dual) = cell.dual else {
        return;
    };

    if !cell.in_current_month && settings.out_of_month == OutOfMonthDisplay::Hidden {
        return;
    }

    let is_selected = dual.gregorian == selected_day.gregorian;
    let (primary_num, secondary_num) = match mode {
        CalendarMode::GregorianPrimary => (
            i32::from(dual.gregorian.day()),
            i32::from(dual.jalali.day()),
        ),
        CalendarMode::JalaliPrimary => (
            i32::from(dual.jalali.day()),
            i32::from(dual.gregorian.day()),
        ),
    };

    let primary_str = format_number(primary_num, settings.digit_style);
    let secondary_str = format_number(secondary_num, settings.digit_style);

    let (primary_family, secondary_family) = match mode {
        CalendarMode::GregorianPrimary => (
            theme.gregorian_text.add_modifier(Modifier::BOLD),
            theme.jalali_text,
        ),
        CalendarMode::JalaliPrimary => (
            theme.jalali_text.add_modifier(Modifier::BOLD),
            theme.gregorian_text,
        ),
    };

    let (primary_style, secondary_style) = if cell.is_today && is_selected {
        (theme.day_today_selected, theme.day_today_selected)
    } else if cell.is_today {
        (theme.day_today, theme.day_today)
    } else if is_selected {
        (theme.day_selected, theme.day_selected)
    } else if !cell.in_current_month {
        (theme.day_dimmed, theme.day_dimmed)
    } else if cell.is_weekend {
        (
            theme.day_weekend.add_modifier(Modifier::BOLD),
            secondary_family,
        )
    } else {
        (primary_family, secondary_family)
    };

    let mut spans = vec![
        Span::styled(format!("{primary_str:>2}"), primary_style),
        Span::styled(" ", primary_style),
        Span::styled(format!("{secondary_str:>2}"), secondary_style),
    ];

    if let Some(marker_cat) = highest_priority_category(day_events) {
        spans.push(Span::styled("•", theme.category_style(marker_cat)));
    }

    let p = Paragraph::new(Line::from(spans)).alignment(Alignment::Center);
    frame.render_widget(p, area);
}

fn render_detail_panel(
    frame: &mut Frame<'_>,
    area: Rect,
    selected_day: DualDate,
    settings: &ViewSettings,
    events: &EventStore,
    theme: &ResolvedTheme,
) {
    let g = selected_day.gregorian;
    let j = selected_day.jalali;
    let g_month = GregorianDate::month_name(g.month()).unwrap_or("");
    let j_month = JalaliDate::month_name(j.month())
        .map(|n| n.en)
        .unwrap_or("");

    let title = format!(
        " {} {} {} / {} {} {} ",
        g_month,
        format_number(i32::from(g.day()), settings.digit_style),
        format_number(g.year(), settings.digit_style),
        format_number(i32::from(j.day()), settings.digit_style),
        j_month,
        format_number(j.year(), settings.digit_style),
    );

    let block = Block::default()
        .title(Span::styled(title, theme.panel_heading))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(theme.border_panel)
        .style(theme.bg_panel);

    let day_events = events.events_on(g);
    let lines: Vec<Line<'_>> = if day_events.is_empty() {
        vec![Line::from(Span::styled(
            "No events on this day.",
            theme.panel_muted,
        ))]
    } else {
        day_events
            .into_iter()
            .map(|ev| {
                let cat_style = theme.category_style(ev.category);
                let mut spans = vec![
                    Span::styled("• ", cat_style),
                    Span::styled(ev.name_en.clone(), cat_style.add_modifier(Modifier::BOLD)),
                ];
                if let Some(fa) = &ev.name_fa {
                    spans.push(Span::styled(format!(" ({fa})"), cat_style));
                }
                spans.push(Span::styled(
                    format!(" — {}", ev.description),
                    theme.panel_body,
                ));
                Line::from(spans)
            })
            .collect()
    };

    let p = Paragraph::new(lines).block(block).wrap(Wrap { trim: true });
    frame.render_widget(p, area);
}

fn render_upcoming_view(frame: &mut Frame<'_>, area: Rect, ctx: &RenderContext<'_>) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Title
            Constraint::Min(10),   // Upcoming list
            Constraint::Length(1), // Footer
        ])
        .split(area);

    let header_block = Block::default()
        .title(Span::styled(
            " Yalda Calendar [Upcoming 60 Days] ",
            ctx.theme.header_primary,
        ))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(ctx.theme.border_header);
    let header_p = Paragraph::new(Line::from(Span::styled(
        center_by_display_width(
            "Upcoming Events (Next 60 Days)",
            usize::from(area.width.saturating_sub(2)),
        ),
        ctx.theme.header_primary,
    )))
    .block(header_block);
    frame.render_widget(header_p, chunks[0]);

    let upcoming: Vec<EventOccurrence> = ctx.events.upcoming_events(ctx.today, 60);
    let list_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(ctx.theme.border_panel)
        .style(ctx.theme.bg_panel);

    let lines: Vec<Line<'_>> = if upcoming.is_empty() {
        vec![Line::from(Span::styled(
            "No upcoming events in the next 60 days.",
            ctx.theme.panel_muted,
        ))]
    } else {
        upcoming
            .into_iter()
            .map(|occ| {
                let g = occ.date.gregorian;
                let j = occ.date.jalali;
                let j_name = JalaliDate::month_name(j.month())
                    .map(|n| n.en)
                    .unwrap_or("");
                let cat_style = ctx.theme.category_style(occ.event.category);
                let mut spans = vec![
                    Span::styled(
                        format!("{:04}-{:02}-{:02}", g.year(), g.month(), g.day()),
                        ctx.theme.gregorian_text,
                    ),
                    Span::styled(" / ", ctx.theme.panel_muted),
                    Span::styled(
                        format!("{:02} {}  ", j.day(), j_name),
                        ctx.theme.jalali_text,
                    ),
                    Span::styled(format!("[{}] ", occ.event.category.label()), cat_style),
                    Span::styled(occ.event.name_en, cat_style.add_modifier(Modifier::BOLD)),
                ];
                if let Some(fa) = occ.event.name_fa {
                    spans.push(Span::styled(format!(" ({fa})"), cat_style));
                }
                Line::from(spans)
            })
            .collect()
    };

    let list_p = Paragraph::new(lines)
        .block(list_block)
        .wrap(Wrap { trim: true });
    frame.render_widget(list_p, chunks[1]);

    render_footer(frame, chunks[2], ViewMode::Upcoming, ctx.theme);
}

fn render_year_view(frame: &mut Frame<'_>, area: Rect, ctx: &RenderContext<'_>) {
    let cols = year_columns_for_width(area.width);
    if cols == 0 || area.height < MIN_YEAR_HEIGHT {
        let msg =
            format!("Terminal too small for year view (min {MIN_YEAR_WIDTH}x{MIN_YEAR_HEIGHT})");
        let vertical = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Percentage(45),
                Constraint::Length(3),
                Constraint::Percentage(45),
            ])
            .split(area);
        let p = Paragraph::new(msg)
            .alignment(Alignment::Center)
            .style(ctx.theme.header_primary);
        frame.render_widget(p, vertical[1]);
        return;
    }

    let Some(year_grid) = ctx.year_grid else {
        return;
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Year header
            Constraint::Min(10),   // Mini-months grid
            Constraint::Length(1), // Footer
        ])
        .split(area);

    let mode_tag = match year_grid.mode {
        CalendarMode::GregorianPrimary => "Gregorian",
        CalendarMode::JalaliPrimary => "Jalali",
    };
    let year_str = format_number(year_grid.year, ctx.settings.digit_style);
    let header_title = format!("✦ {year_str} ({mode_tag} Year Overview) ✦");
    let header_block = Block::default()
        .title(Span::styled(
            format!(" Yalda Calendar [{mode_tag}] "),
            ctx.theme.header_primary,
        ))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(ctx.theme.border_header);
    let header_p = Paragraph::new(Line::from(Span::styled(
        center_by_display_width(&header_title, usize::from(area.width.saturating_sub(2))),
        ctx.theme.header_primary,
    )))
    .block(header_block);
    frame.render_widget(header_p, chunks[0]);

    let (min_g_year, max_g_year) = match year_grid.mode {
        CalendarMode::GregorianPrimary => (year_grid.year, year_grid.year),
        CalendarMode::JalaliPrimary => {
            let start_g =
                JalaliDate::new(year_grid.year, 1, 1).map_or(1900, |j| j.to_gregorian().year());
            (start_g, start_g + 1)
        }
    };
    let year_events = ctx
        .events
        .events_in_gregorian_year_range(min_g_year, max_g_year);

    let grid_area = chunks[1];
    let mini_h: u16 = 9;
    let total_rows = 12usize.div_ceil(cols);
    let visible_rows = usize::from(grid_area.height / mini_h)
        .max(1)
        .min(total_rows);
    let focused_row = usize::from(ctx.focused_month.saturating_sub(1).min(11)) / cols;
    let start_row = focused_row
        .saturating_sub(visible_rows.saturating_sub(1))
        .min(total_rows.saturating_sub(visible_rows));

    let row_constraints = vec![Constraint::Length(mini_h); visible_rows];
    let row_rects = Layout::default()
        .direction(Direction::Vertical)
        .constraints(row_constraints)
        .split(grid_area);

    let col_constraints = vec![Constraint::Ratio(1, cols as u32); cols];
    for (vis_r, row_rect) in row_rects.iter().enumerate() {
        let r = start_row + vis_r;
        let col_rects = Layout::default()
            .direction(Direction::Horizontal)
            .constraints(col_constraints.clone())
            .split(*row_rect);

        for (c, col_rect) in col_rects.iter().enumerate() {
            let m_idx = r * cols + c;
            if m_idx >= 12 {
                continue;
            }
            let month_num = (m_idx + 1) as u8;
            let is_focused = month_num == ctx.focused_month;
            render_mini_month(
                frame,
                *col_rect,
                year_grid.mode,
                month_num,
                year_grid.months[m_idx].as_ref(),
                is_focused,
                ctx.settings,
                &year_events,
                ctx.theme,
            );
        }
    }

    render_footer(frame, chunks[2], ViewMode::Year, ctx.theme);
}

#[allow(clippy::too_many_arguments)]
fn render_mini_month(
    frame: &mut Frame<'_>,
    area: Rect,
    mode: CalendarMode,
    month_num: u8,
    grid_opt: Option<&MonthGrid>,
    is_focused: bool,
    settings: &ViewSettings,
    year_events: &HashMap<GregorianDate, Vec<&CalendarEvent>>,
    theme: &ResolvedTheme,
) {
    let title = match mode {
        CalendarMode::GregorianPrimary => {
            let name = GregorianDate::month_name(month_num).unwrap_or("");
            format!(" {name} ")
        }
        CalendarMode::JalaliPrimary => {
            let name = JalaliDate::month_name(month_num).map_or("", |n| n.en);
            format!(" {name} ")
        }
    };

    let accent = theme.month_accent(mode, month_num);
    let border_style = if is_focused {
        theme.border_header.add_modifier(Modifier::BOLD)
    } else {
        theme.border_grid
    };
    let title_style = if is_focused {
        theme.day_selected
    } else {
        accent.add_modifier(Modifier::BOLD)
    };

    let block = Block::default()
        .title(Span::styled(title, title_style))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(border_style);

    let Some(grid) = grid_opt else {
        let p = Paragraph::new(Span::styled("Out of range", theme.day_dimmed))
            .alignment(Alignment::Center)
            .block(block);
        frame.render_widget(p, area);
        return;
    };

    let mut lines = Vec::with_capacity(7);
    let weekday_spans: Vec<Span<'_>> = grid
        .weekdays
        .iter()
        .enumerate()
        .map(|(i, w)| {
            let label = &short_weekday(*w)[..2];
            let sep = if i < 6 { " " } else { "" };
            let st = if settings.is_weekend(mode, *w) {
                theme.day_weekend
            } else {
                theme.weekday_header
            };
            Span::styled(format!("{label}{sep}"), st)
        })
        .collect();
    lines.push(Line::from(weekday_spans));

    for week in &grid.weeks {
        let mut spans = Vec::with_capacity(14);
        for (idx, cell) in week.iter().enumerate() {
            let sep = if idx < 6 { " " } else { "" };
            if !cell.in_current_month {
                spans.push(Span::styled(format!("  {sep}"), theme.day_dimmed));
                continue;
            }
            let Some(dual) = cell.dual else {
                spans.push(Span::styled(format!("  {sep}"), theme.day_dimmed));
                continue;
            };
            let day_num = match mode {
                CalendarMode::GregorianPrimary => i32::from(dual.gregorian.day()),
                CalendarMode::JalaliPrimary => i32::from(dual.jalali.day()),
            };
            let day_str = format_number(day_num, settings.digit_style);
            let day_events = year_events
                .get(&dual.gregorian)
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            let event_cat = highest_priority_category(day_events);

            let style = if cell.is_today {
                theme.day_today
            } else if let Some(cat) = event_cat {
                theme
                    .category_style(cat)
                    .add_modifier(Modifier::BOLD | Modifier::UNDERLINED)
            } else if cell.is_weekend {
                theme.day_weekend
            } else {
                theme.day_normal
            };
            spans.push(Span::styled(format!("{day_str:>2}"), style));
            if !sep.is_empty() {
                spans.push(Span::styled(sep, theme.day_normal));
            }
        }
        lines.push(Line::from(spans));
    }

    let p = Paragraph::new(lines)
        .alignment(Alignment::Center)
        .block(block);
    frame.render_widget(p, area);
}

fn render_jump_prompt(
    frame: &mut Frame<'_>,
    area: Rect,
    prompt: &JumpPrompt,
    theme: &ResolvedTheme,
) {
    let popup_w = area.width.saturating_sub(4).clamp(34, 58);
    let popup_h = if prompt.error.is_some() { 7 } else { 6 };

    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Fill(1),
            Constraint::Length(popup_h),
            Constraint::Fill(1),
        ])
        .split(area);
    let horizontal = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Fill(1),
            Constraint::Length(popup_w),
            Constraint::Fill(1),
        ])
        .split(vertical[1]);
    let popup_area = horizontal[1];

    frame.render_widget(Clear, popup_area);

    let (title, hint) = match prompt.kind {
        JumpPromptKind::Date { target_calendar } => {
            let cal_label = match target_calendar {
                CalendarMode::GregorianPrimary => "Gregorian",
                CalendarMode::JalaliPrimary => "Jalali",
            };
            (
                format!(" Go to Date [{cal_label}] "),
                "YYYY-MM-DD (or g:/j:) | Tab: calendar | Enter: go | Esc: cancel",
            )
        }
        JumpPromptKind::Event => (
            " Go to Event ".to_owned(),
            "English or Persian name | Enter: next occurrence | Esc: cancel",
        ),
    };

    let block = Block::default()
        .title(Span::styled(title, theme.header_primary))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(theme.border_header)
        .style(theme.bg_panel);

    let mut lines = vec![
        Line::from(vec![
            Span::styled("> ", theme.footer_key),
            Span::styled(&prompt.input, theme.panel_body),
            Span::styled("▎", theme.header_primary),
        ]),
        Line::from(Span::styled(hint, theme.panel_muted)),
    ];
    if let Some(err) = &prompt.error {
        lines.push(Line::from(Span::styled(err.as_str(), theme.warning)));
    }

    let p = Paragraph::new(lines).block(block).wrap(Wrap { trim: true });
    frame.render_widget(p, popup_area);
}

fn render_footer(frame: &mut Frame<'_>, area: Rect, view_mode: ViewMode, theme: &ResolvedTheme) {
    let pairs: &[(&str, &str)] = match view_mode {
        ViewMode::Month => &[
            ("←/↓/↑/→", " Day  "),
            ("[/]", " Month  "),
            ("y", " Year  "),
            ("g", " Date  "),
            ("/", " Event  "),
            ("u", " Upcoming  "),
            ("m", " Mode  "),
            ("q", " Quit"),
        ],
        ViewMode::Year => &[
            ("←/↓/↑/→", " Month  "),
            ("Enter", " Open  "),
            ("[/]", " Year  "),
            ("g", " Date  "),
            ("/", " Event  "),
            ("y/Esc", " Month View  "),
            ("m", " Mode  "),
            ("q", " Quit"),
        ],
        ViewMode::Upcoming => &[
            ("u/Esc", " Month View  "),
            ("y", " Year  "),
            ("g", " Date  "),
            ("/", " Event  "),
            ("t", " Today  "),
            ("m", " Mode  "),
            ("q", " Quit"),
        ],
    };

    let spans: Vec<Span<'_>> = pairs
        .iter()
        .flat_map(|&(key, label)| {
            [
                Span::styled(key, theme.footer_key),
                Span::styled(label, theme.footer_text),
            ]
        })
        .collect();

    let p = Paragraph::new(Line::from(spans)).alignment(Alignment::Center);
    frame.render_widget(p, area);
}

fn primary_month(grid: &MonthGrid) -> u8 {
    grid.weeks
        .iter()
        .flatten()
        .find(|c| c.in_current_month)
        .and_then(|c| c.dual)
        .map_or(1, |d| match grid.mode {
            CalendarMode::GregorianPrimary => d.gregorian.month(),
            CalendarMode::JalaliPrimary => d.jalali.month(),
        })
}

fn highest_priority_category(events: &[&CalendarEvent]) -> Option<EventCategory> {
    if events
        .iter()
        .any(|e| e.category == EventCategory::IranianFestival)
    {
        Some(EventCategory::IranianFestival)
    } else if events
        .iter()
        .any(|e| e.category == EventCategory::GregorianHoliday)
    {
        Some(EventCategory::GregorianHoliday)
    } else if events
        .iter()
        .any(|e| e.category == EventCategory::SeasonMarker)
    {
        Some(EventCategory::SeasonMarker)
    } else {
        None
    }
}

const fn short_weekday(weekday: Weekday) -> &'static str {
    match weekday {
        Weekday::Saturday => "Sat",
        Weekday::Sunday => "Sun",
        Weekday::Monday => "Mon",
        Weekday::Tuesday => "Tue",
        Weekday::Wednesday => "Wed",
        Weekday::Thursday => "Thu",
        Weekday::Friday => "Fri",
    }
}

/// Centers `text` within `target_width` using terminal display width (`unicode-width`),
/// keeping RTL Persian strings strictly bounded inside the header box.
#[must_use]
fn center_by_display_width(text: &str, target_width: usize) -> String {
    let display_w = text.width();
    if display_w >= target_width {
        return text.to_owned();
    }
    let total_pad = target_width - display_w;
    let left_pad = total_pad / 2;
    let right_pad = total_pad - left_pad;
    format!("{}{}{}", " ".repeat(left_pad), text, " ".repeat(right_pad))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{palette::theme_by_id, ColorCapability, ThemeId};
    use ratatui::{backend::TestBackend, Terminal};

    fn render_text(width: u16, height: u16, view_mode: ViewMode) -> String {
        let g = GregorianDate::new(2026, 12, 7).unwrap();
        let today = DualDate {
            gregorian: g,
            jalali: g.to_jalali(),
            weekday: g.weekday(),
        };
        let settings = ViewSettings::default();
        let grid = MonthGrid::build_gregorian(2026, 12, today, &settings).unwrap();
        let events = EventStore::default();
        let theme = ResolvedTheme::from_theme(
            &theme_by_id(ThemeId::PastelBloom),
            ColorCapability::Monochrome,
        );

        let backend = TestBackend::new(width, height);
        let mut terminal = Terminal::new(backend).unwrap();
        let ctx = RenderContext {
            grid: &grid,
            year_grid: None,
            focused_month: 12,
            selected_day: today,
            today,
            settings: &settings,
            events: &events,
            load_warnings: &[],
            view_mode,
            jump_prompt: None,
            theme: &theme,
        };
        terminal.draw(|f| render_app(f, &ctx)).unwrap();
        let buf = terminal.backend().buffer();
        let mut out = String::new();
        for y in 0..buf.area.height {
            for x in 0..buf.area.width {
                out.push_str(buf[(x, y)].symbol());
            }
            out.push('\n');
        }
        out
    }

    #[test]
    fn breakpoints_render_expected_sections() {
        assert_eq!(
            FullScreenBreakpoint::from_size(39, 16),
            FullScreenBreakpoint::TooSmall
        );
        assert_eq!(
            FullScreenBreakpoint::from_size(40, 16),
            FullScreenBreakpoint::Small
        );
        assert_eq!(
            FullScreenBreakpoint::from_size(90, 28),
            FullScreenBreakpoint::Medium
        );
        assert_eq!(
            FullScreenBreakpoint::from_size(160, 40),
            FullScreenBreakpoint::VeryLarge
        );

        let too_small = render_text(39, 15, ViewMode::Month);
        assert!(too_small.contains("Terminal too small"));
        assert!(too_small.contains("compact mode"));

        let small = render_text(40, 16, ViewMode::Month);
        assert!(small.contains("December 2026"));
        assert!(!small.contains("December 7 2026 / 16 Azar 1405"));

        let medium = render_text(90, 28, ViewMode::Month);
        assert!(medium.contains("December 7 2026 / 16 Azar 1405"));

        let large = render_text(160, 40, ViewMode::Month);
        assert!(large.contains("December 2026"));
        assert!(large.contains("Upcoming Events"));
    }
}
