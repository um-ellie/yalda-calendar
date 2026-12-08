//! Fast, non-interactive, scrollback-friendly compact calendar renderer.

use std::io::IsTerminal;

use ratatui::style::Style;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use crate::calendar::{
    clamp_gregorian_month, clamp_jalali_month, format_digits, format_number, today, CalendarMode,
    DateTarget, DigitStyle, DualDate, GregorianDate, JalaliDate, MonthGrid, ViewSettings, Weekday,
};
use crate::events::EventStore;
use crate::theme::{paint_ansi, AppSettings, ColorCapability, CompactLayout, ResolvedTheme};

use super::args::CompactOptions;

/// Minimum terminal width for `Single` compact layout without warning.
pub const MIN_COMPACT_WIDTH: u16 = 24;
/// Minimum resolved width for `Auto` to choose `Merged` layout.
pub const MERGED_AUTO_THRESHOLD: u16 = 42;
/// Minimum resolved width for `Auto` to choose `Dual` layout.
pub const DUAL_AUTO_THRESHOLD: u16 = 48;

/// Resolves output width in exact order:
/// 1. `-w N` override
/// 2. Real terminal width when `stdout` is a TTY
/// 3. `COLUMNS` environment variable
/// 4. Built-in default `80`
#[must_use]
pub fn resolve_output_width(width_override: Option<u16>, is_tty: bool) -> u16 {
    if let Some(w) = width_override {
        return w;
    }
    if is_tty {
        if let Ok((cols, _)) = crossterm::terminal::size() {
            if cols > 0 {
                return cols;
            }
        }
    }
    if let Ok(cols_str) = std::env::var("COLUMNS") {
        if let Ok(cols) = cols_str.trim().parse::<u16>() {
            if cols > 0 {
                return cols;
            }
        }
    }
    80
}

/// Selects the effective [`CompactLayout`] for `requested` and `width`.
#[must_use]
pub const fn select_layout(requested: CompactLayout, width: u16) -> CompactLayout {
    match requested {
        CompactLayout::Auto => {
            if width >= DUAL_AUTO_THRESHOLD {
                CompactLayout::Dual
            } else if width >= MERGED_AUTO_THRESHOLD {
                CompactLayout::Merged
            } else {
                CompactLayout::Single
            }
        }
        explicit => explicit,
    }
}

struct StylePainter {
    use_color: bool,
    theme: ResolvedTheme,
}

impl StylePainter {
    fn from_settings(settings: &AppSettings, is_tty: bool) -> Self {
        let use_color = is_tty && settings.resolved_theme.capability != ColorCapability::Monochrome;
        Self {
            use_color,
            theme: settings.resolved_theme.clone(),
        }
    }

    fn paint(&self, style: Style, text: &str) -> String {
        if self.use_color {
            paint_ansi(style, text)
        } else {
            text.to_owned()
        }
    }
}

/// Renders compact mode output using live environment (`stdout` TTY detection, settings, today).
///
/// # Errors
///
/// Returns a friendly English error message if the target date is invalid or out of range.
pub fn render_compact(opts: &CompactOptions) -> Result<String, String> {
    let is_tty = std::io::stdout().is_terminal();
    let cap = if is_tty {
        ColorCapability::detect_from_env()
    } else {
        ColorCapability::Monochrome
    };
    let settings = AppSettings::load_default(cap);
    for w in &settings.warnings {
        eprintln!("{w}");
    }
    let local_today = today().map_err(|e| e.to_string())?;
    let (events, event_warnings) = EventStore::load_default();
    for w in &event_warnings {
        eprintln!("{w}");
    }
    let width = resolve_output_width(opts.width_override, is_tty);
    render_compact_with(opts, &settings, local_today, &events, width, is_tty)
}

/// Renders compact mode output with explicit inputs (headless/snapshot-test friendly).
///
/// # Errors
///
/// Returns a friendly English error message if the target date is invalid or out of range.
pub fn render_compact_with(
    opts: &CompactOptions,
    settings: &AppSettings,
    local_today: DualDate,
    events: &EventStore,
    width: u16,
    is_tty: bool,
) -> Result<String, String> {
    let primary = opts
        .primary_calendar
        .or(settings.primary_calendar)
        .unwrap_or(CalendarMode::GregorianPrimary);
    let requested_layout = opts
        .layout
        .or(settings.layout)
        .unwrap_or(CompactLayout::Auto);
    let layout = select_layout(requested_layout, width);
    let show_events = opts.show_events.unwrap_or(settings.show_events);
    let digit_style = if settings.persian_digits {
        DigitStyle::Persian
    } else {
        DigitStyle::Latin
    };

    let mut view_settings = ViewSettings {
        digit_style,
        ..ViewSettings::default()
    };
    if let Some(ws) = settings.week_start {
        view_settings.gregorian_week_start = ws;
    }

    let target = crate::calendar::parse_date_target_tokens(&opts.target_tokens, primary)?;
    let (focus_cal, focus_year, focus_month, target_is_year) =
        resolve_focus(target, primary, local_today)?;

    let painter = StylePainter::from_settings(settings, is_tty);
    let mut lines: Vec<String> = Vec::new();

    if width < MIN_COMPACT_WIDTH {
        lines.push(format!(
            "Terminal width {width} < {MIN_COMPACT_WIDTH}; showing minimal single grid:"
        ));
    }

    if opts.show_today_line {
        lines.push(format_today_summary(local_today, digit_style, &painter));
    }

    if opts.whole_year || target_is_year {
        render_year_compact(
            focus_cal,
            focus_year,
            local_today,
            &view_settings,
            width,
            &painter,
            &mut lines,
        )?;
    } else if opts.three_months {
        render_three_months_compact(
            focus_cal,
            focus_year,
            focus_month,
            local_today,
            &view_settings,
            width,
            &painter,
            &mut lines,
        )?;
    } else {
        match layout {
            CompactLayout::Single | CompactLayout::Auto => {
                let grid = build_month_grid(
                    focus_cal,
                    focus_year,
                    focus_month,
                    local_today,
                    &view_settings,
                )?;
                render_single_block(&grid, width, digit_style, &painter, &mut lines);
            }
            CompactLayout::Merged => {
                let grid = build_month_grid(
                    focus_cal,
                    focus_year,
                    focus_month,
                    local_today,
                    &view_settings,
                )?;
                render_merged_block(&grid, width, digit_style, &painter, &mut lines);
            }
            CompactLayout::Dual => {
                render_dual_block(
                    focus_cal,
                    focus_year,
                    focus_month,
                    local_today,
                    &view_settings,
                    width,
                    &painter,
                    &mut lines,
                )?;
            }
        }
    }

    if show_events && !opts.whole_year && !target_is_year {
        append_month_events(
            focus_cal,
            focus_year,
            focus_month,
            events,
            digit_style,
            width,
            &painter,
            &mut lines,
        )?;
    }

    Ok(lines.join("\n"))
}

pub(crate) fn resolve_focus(
    target: DateTarget,
    primary: CalendarMode,
    local_today: DualDate,
) -> Result<(CalendarMode, i32, u8, bool), String> {
    match target {
        DateTarget::Current => match primary {
            CalendarMode::GregorianPrimary => Ok((
                CalendarMode::GregorianPrimary,
                local_today.gregorian.year(),
                local_today.gregorian.month(),
                false,
            )),
            CalendarMode::JalaliPrimary => Ok((
                CalendarMode::JalaliPrimary,
                local_today.jalali.year(),
                local_today.jalali.month(),
                false,
            )),
        },
        DateTarget::Month {
            calendar,
            year,
            month,
        } => {
            let y = match year {
                Some(y) => y,
                None => match calendar {
                    CalendarMode::GregorianPrimary => local_today.gregorian.year(),
                    CalendarMode::JalaliPrimary => local_today.jalali.year(),
                },
            };
            Ok((calendar, y, month, false))
        }
        DateTarget::Year { calendar, year } => Ok((calendar, year, 1, true)),
        DateTarget::RelativeMonths(delta) => match primary {
            CalendarMode::GregorianPrimary => {
                let (y, m) = shift_months(
                    local_today.gregorian.year(),
                    local_today.gregorian.month(),
                    delta,
                );
                let (cy, cm) = clamp_gregorian_month(y, m);
                Ok((CalendarMode::GregorianPrimary, cy, cm, false))
            }
            CalendarMode::JalaliPrimary => {
                let (y, m) =
                    shift_months(local_today.jalali.year(), local_today.jalali.month(), delta);
                let (cy, cm) = clamp_jalali_month(y, m);
                Ok((CalendarMode::JalaliPrimary, cy, cm, false))
            }
        },
    }
}

fn shift_months(year: i32, month: u8, delta: i32) -> (i32, i32) {
    let total = year * 12 + i32::from(month - 1) + delta;
    let ny = total.div_euclid(12);
    let nm = total.rem_euclid(12) + 1;
    (ny, nm)
}

fn build_month_grid(
    cal: CalendarMode,
    year: i32,
    month: u8,
    today: DualDate,
    settings: &ViewSettings,
) -> Result<MonthGrid, String> {
    match cal {
        CalendarMode::GregorianPrimary => {
            MonthGrid::build_gregorian(year, month, today, settings).map_err(|e| e.to_string())
        }
        CalendarMode::JalaliPrimary => {
            MonthGrid::build_jalali(year, month, today, settings).map_err(|e| e.to_string())
        }
    }
}

fn format_today_summary(today: DualDate, digits: DigitStyle, painter: &StylePainter) -> String {
    let g = today.gregorian;
    let j = today.jalali;
    let g_month = GregorianDate::month_name(g.month()).unwrap_or("");
    let j_name = JalaliDate::month_name(j.month()).map_or("", |n| n.en);
    let wd = today.weekday.name().en;
    let g_part = painter.paint(
        painter.theme.gregorian_text,
        &format_digits(
            &format!("{wd}, {g_month} {}, {}", g.day(), g.year()),
            digits,
        ),
    );
    let j_part = painter.paint(
        painter.theme.jalali_text,
        &format_digits(&format!("{} {j_name} {}", j.day(), j.year()), digits),
    );
    format!("Today: {g_part} · {j_part}")
}

fn weekday_abbrev(wd: Weekday) -> &'static str {
    match wd {
        Weekday::Saturday => "Sa",
        Weekday::Sunday => "Su",
        Weekday::Monday => "Mo",
        Weekday::Tuesday => "Tu",
        Weekday::Wednesday => "We",
        Weekday::Thursday => "Th",
        Weekday::Friday => "Fr",
    }
}

fn day_number_for(dual: DualDate, cal: CalendarMode, digits: DigitStyle) -> String {
    let n = match cal {
        CalendarMode::GregorianPrimary => i32::from(dual.gregorian.day()),
        CalendarMode::JalaliPrimary => i32::from(dual.jalali.day()),
    };
    format_number(n, digits)
}

fn render_single_grid_lines(
    grid: &MonthGrid,
    digits: DigitStyle,
    painter: &StylePainter,
    include_overlap: bool,
    max_width: usize,
) -> Vec<String> {
    let mut out = Vec::with_capacity(9);
    let raw_title = if include_overlap {
        format!(
            "{} ({})",
            grid.header.primary_title, grid.header.secondary_overlap
        )
    } else {
        grid.header.primary_title.clone()
    };
    let title = truncate_display(&raw_title, max_width.max(20));
    out.push(painter.paint(painter.theme.header_primary, &title));

    let wd_line: String = grid
        .weekdays
        .iter()
        .map(|w| weekday_abbrev(*w))
        .collect::<Vec<_>>()
        .join(" ");
    out.push(painter.paint(painter.theme.weekday_header, &wd_line));

    for week in &grid.weeks {
        let mut cells = Vec::with_capacity(7);
        for cell in week {
            if !cell.in_current_month {
                cells.push("  ".to_owned());
                continue;
            }
            let Some(dual) = cell.dual else {
                cells.push("  ".to_owned());
                continue;
            };
            let num = day_number_for(dual, grid.mode, digits);
            let padded = pad_left_display(&num, 2);
            let style = if cell.is_today {
                painter.theme.day_today
            } else if cell.is_weekend {
                painter.theme.day_weekend
            } else {
                painter.theme.day_normal
            };
            cells.push(painter.paint(style, &padded));
        }
        out.push(cells.join(" "));
    }
    out
}

fn render_single_block(
    grid: &MonthGrid,
    width: u16,
    digits: DigitStyle,
    painter: &StylePainter,
    out: &mut Vec<String>,
) {
    out.extend(render_single_grid_lines(
        grid,
        digits,
        painter,
        true,
        usize::from(width),
    ));
}

fn render_merged_block(
    grid: &MonthGrid,
    width: u16,
    digits: DigitStyle,
    painter: &StylePainter,
    out: &mut Vec<String>,
) {
    let raw_title = format!(
        "{} · {}",
        grid.header.primary_title, grid.header.secondary_overlap
    );
    let title = truncate_display(&raw_title, usize::from(width).max(41));
    out.push(painter.paint(painter.theme.header_primary, &title));

    let wd_line: String = grid
        .weekdays
        .iter()
        .map(|w| format!(" {}  ", weekday_abbrev(*w)))
        .collect::<Vec<_>>()
        .join(" ");
    out.push(painter.paint(painter.theme.weekday_header, &wd_line));

    for week in &grid.weeks {
        let mut cells = Vec::with_capacity(7);
        for cell in week {
            if !cell.in_current_month {
                cells.push("     ".to_owned());
                continue;
            }
            let Some(dual) = cell.dual else {
                cells.push("     ".to_owned());
                continue;
            };
            let p_str = pad_left_display(&day_number_for(dual, grid.mode, digits), 2);
            let s_str = pad_right_display(&day_number_for(dual, grid.mode.toggle(), digits), 2);
            if cell.is_today {
                cells.push(painter.paint(painter.theme.day_today, &format!("{p_str}/{s_str}")));
            } else {
                let p_style = if cell.is_weekend {
                    painter.theme.day_weekend
                } else {
                    painter.theme.gregorian_text
                };
                let s_style = painter.theme.jalali_text;
                cells.push(format!(
                    "{}/{}",
                    painter.paint(p_style, &p_str),
                    painter.paint(s_style, &s_str)
                ));
            }
        }
        out.push(cells.join(" "));
    }
}

#[allow(clippy::too_many_arguments)]
fn render_dual_block(
    primary_cal: CalendarMode,
    year: i32,
    month: u8,
    local_today: DualDate,
    settings: &ViewSettings,
    width: u16,
    painter: &StylePainter,
    out: &mut Vec<String>,
) -> Result<(), String> {
    let primary_grid = build_month_grid(primary_cal, year, month, local_today, settings)?;
    let (sec_cal, sec_year, sec_month) =
        matching_secondary_month(primary_cal, year, month, local_today)?;
    let sec_grid = build_month_grid(sec_cal, sec_year, sec_month, local_today, settings)?;

    let title = truncate_display(
        &format!(
            "{}  |  {}",
            primary_grid.header.primary_title, primary_grid.header.secondary_overlap
        ),
        usize::from(width),
    );
    out.push(painter.paint(painter.theme.header_primary, &title));

    let left = render_single_grid_lines(&primary_grid, settings.digit_style, painter, false, 20);
    let right = render_single_grid_lines(&sec_grid, settings.digit_style, painter, false, 20);

    // Skip index 0 (each side's standalone title) because we rendered the combined title line above.
    let left_body = &left[1..];
    let right_body = &right[1..];
    let rows = left_body.len().max(right_body.len());
    for i in 0..rows {
        let l = left_body.get(i).map_or("", String::as_str);
        let r = right_body.get(i).map_or("", String::as_str);
        let l_pad = pad_right_ansi_aware(l, 20);
        out.push(format!("{l_pad} │ {r}"));
    }
    Ok(())
}

fn matching_secondary_month(
    primary_cal: CalendarMode,
    year: i32,
    month: u8,
    local_today: DualDate,
) -> Result<(CalendarMode, i32, u8), String> {
    match primary_cal {
        CalendarMode::GregorianPrimary => {
            if year == local_today.gregorian.year() && month == local_today.gregorian.month() {
                return Ok((
                    CalendarMode::JalaliPrimary,
                    local_today.jalali.year(),
                    local_today.jalali.month(),
                ));
            }
            let first = GregorianDate::new(year, month, 1)
                .map_err(|e| e.to_string())?
                .to_jalali();
            Ok((CalendarMode::JalaliPrimary, first.year(), first.month()))
        }
        CalendarMode::JalaliPrimary => {
            if year == local_today.jalali.year() && month == local_today.jalali.month() {
                return Ok((
                    CalendarMode::GregorianPrimary,
                    local_today.gregorian.year(),
                    local_today.gregorian.month(),
                ));
            }
            let first = (1..=31)
                .find_map(|d| JalaliDate::new(year, month, d).ok())
                .ok_or_else(|| format!("Jalali {year:04}-{month:02} is out of range"))?
                .to_gregorian();
            Ok((CalendarMode::GregorianPrimary, first.year(), first.month()))
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_three_months_compact(
    cal: CalendarMode,
    year: i32,
    month: u8,
    local_today: DualDate,
    settings: &ViewSettings,
    width: u16,
    painter: &StylePainter,
    out: &mut Vec<String>,
) -> Result<(), String> {
    let mut blocks = Vec::with_capacity(3);
    for delta in [-1, 0, 1] {
        let (sy, sm) = shift_months(year, month, delta);
        let (cy, cm) = match cal {
            CalendarMode::GregorianPrimary => clamp_gregorian_month(sy, sm),
            CalendarMode::JalaliPrimary => clamp_jalali_month(sy, sm),
        };
        let grid = build_month_grid(cal, cy, cm, local_today, settings)?;
        blocks.push(render_single_grid_lines(
            &grid,
            settings.digit_style,
            painter,
            false,
            20,
        ));
    }
    let cols = multi_month_columns(width);
    join_month_blocks(&blocks, cols, out);
    Ok(())
}

fn render_year_compact(
    cal: CalendarMode,
    year: i32,
    local_today: DualDate,
    settings: &ViewSettings,
    width: u16,
    painter: &StylePainter,
    out: &mut Vec<String>,
) -> Result<(), String> {
    let title = format_number(year, settings.digit_style);
    out.push(painter.paint(painter.theme.header_primary, &title));
    let mut blocks = Vec::with_capacity(12);
    let mut last_err = None;
    for m in 1..=12 {
        match build_month_grid(cal, year, m, local_today, settings) {
            Ok(grid) => blocks.push(render_single_grid_lines(
                &grid,
                settings.digit_style,
                painter,
                false,
                20,
            )),
            Err(e) => last_err = Some(e),
        }
    }
    if blocks.is_empty() {
        return Err(last_err.unwrap_or_else(|| format!("Year {year} is outside supported range")));
    }
    let cols = multi_month_columns(width);
    join_month_blocks(&blocks, cols, out);
    Ok(())
}

const fn multi_month_columns(width: u16) -> usize {
    if width >= 66 {
        3
    } else if width >= 43 {
        2
    } else {
        1
    }
}

fn join_month_blocks(blocks: &[Vec<String>], cols: usize, out: &mut Vec<String>) {
    for (chunk_idx, chunk) in blocks.chunks(cols).enumerate() {
        if chunk_idx > 0 {
            out.push(String::new());
        }
        let max_rows = chunk.iter().map(Vec::len).max().unwrap_or(0);
        for row in 0..max_rows {
            let mut row_parts = Vec::with_capacity(chunk.len());
            for (c_idx, block) in chunk.iter().enumerate() {
                let line = block.get(row).map_or("", String::as_str);
                if c_idx + 1 < chunk.len() {
                    row_parts.push(pad_right_ansi_aware(line, 20));
                } else {
                    row_parts.push(line.to_owned());
                }
            }
            out.push(row_parts.join("   "));
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn append_month_events(
    cal: CalendarMode,
    year: i32,
    month: u8,
    events: &EventStore,
    digits: DigitStyle,
    width: u16,
    painter: &StylePainter,
    out: &mut Vec<String>,
) -> Result<(), String> {
    let (start_g, days) = match cal {
        CalendarMode::GregorianPrimary => {
            let d = GregorianDate::new(year, month, 1).map_err(|e| e.to_string())?;
            let len = GregorianDate::days_in_month(year, month).map_err(|e| e.to_string())?;
            (d, u16::from(len.saturating_sub(1)))
        }
        CalendarMode::JalaliPrimary => {
            let len = JalaliDate::days_in_month(year, month).map_err(|e| e.to_string())?;
            let first_j = (1..=len)
                .find_map(|d| JalaliDate::new(year, month, d).ok())
                .ok_or_else(|| format!("Jalali {year:04}-{month:02} is out of range"))?;
            let last_j = (1..=len)
                .rev()
                .find_map(|d| JalaliDate::new(year, month, d).ok())
                .unwrap_or(first_j);
            let first_g = first_j.to_gregorian();
            let last_g = last_j.to_gregorian();
            let span = (last_g.to_jdn() - first_g.to_jdn()).max(0) as u16;
            (first_g, span)
        }
    };
    let start = DualDate {
        gregorian: start_g,
        jalali: start_g.to_jalali(),
        weekday: start_g.weekday(),
    };
    let occs = events.upcoming_events(start, days);
    out.push(String::new());
    if occs.is_empty() {
        out.push(painter.paint(painter.theme.panel_muted, "No events this month."));
        return Ok(());
    }
    let max_w = usize::from(width);
    for occ in occs {
        let day_num = match cal {
            CalendarMode::GregorianPrimary => occ.date.gregorian.day(),
            CalendarMode::JalaliPrimary => occ.date.jalali.day(),
        };
        let day_str = pad_left_display(&format_number(i32::from(day_num), digits), 2);
        let title = match occ.event.name_fa.as_deref() {
            Some(fa) if !fa.is_empty() => format!("{} ({fa})", occ.event.name_en),
            _ => occ.event.name_en.clone(),
        };
        let line = truncate_display(&format!("{day_str} · {title}"), max_w);
        out.push(painter.paint(painter.theme.category_style(occ.event.category), &line));
    }
    Ok(())
}

fn pad_left_display(s: &str, target_width: usize) -> String {
    let w = s.width();
    if w >= target_width {
        s.to_owned()
    } else {
        format!("{}{}", " ".repeat(target_width - w), s)
    }
}

fn pad_right_display(s: &str, target_width: usize) -> String {
    let w = s.width();
    if w >= target_width {
        s.to_owned()
    } else {
        format!("{}{}", s, " ".repeat(target_width - w))
    }
}

fn pad_right_ansi_aware(s: &str, target_width: usize) -> String {
    let visible = strip_ansi_len(s);
    if visible >= target_width {
        s.to_owned()
    } else {
        format!("{}{}", s, " ".repeat(target_width - visible))
    }
}

fn strip_ansi_len(s: &str) -> usize {
    let mut visible = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            for c in chars.by_ref() {
                if c == 'm' {
                    break;
                }
            }
        } else {
            visible.push(ch);
        }
    }
    visible.width()
}

fn truncate_display(s: &str, max_width: usize) -> String {
    if s.width() <= max_width {
        return s.to_owned();
    }
    let mut out = String::new();
    let mut cur = 0;
    for ch in s.chars() {
        let cw = ch.width().unwrap_or(0);
        if cur + cw > max_width {
            break;
        }
        out.push(ch);
        cur += cw;
    }
    out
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

    fn assert_no_line_wraps(rendered: &str, max_width: u16) {
        for line in rendered.lines() {
            let w = strip_ansi_len(line);
            assert!(
                w <= usize::from(max_width),
                "line width {w} exceeded {max_width}: {line:?}"
            );
        }
    }

    #[test]
    fn auto_layout_selects_dual_merged_single_by_width() {
        assert_eq!(select_layout(CompactLayout::Auto, 80), CompactLayout::Dual);
        assert_eq!(select_layout(CompactLayout::Auto, 48), CompactLayout::Dual);
        assert_eq!(
            select_layout(CompactLayout::Auto, 44),
            CompactLayout::Merged
        );
        assert_eq!(
            select_layout(CompactLayout::Auto, 36),
            CompactLayout::Single
        );
        assert_eq!(
            select_layout(CompactLayout::Auto, 24),
            CompactLayout::Single
        );
    }

    #[test]
    fn compact_snapshots_never_wrap_across_widths_and_calendars() {
        let today = sample_today();
        let settings = AppSettings::defaults(ColorCapability::Monochrome);
        let store = EventStore::default();

        for width in [24_u16, 36, 42, 48, 80, 120] {
            for cal in [CalendarMode::GregorianPrimary, CalendarMode::JalaliPrimary] {
                let opts = CompactOptions {
                    primary_calendar: Some(cal),
                    width_override: Some(width),
                    ..CompactOptions::default()
                };
                let out = render_compact_with(&opts, &settings, today, &store, width, false)
                    .expect("compact render should succeed");
                assert_no_line_wraps(&out, width);
                assert!(!out.contains('\x1b'));
            }
        }
    }

    #[test]
    fn straddling_month_title_and_persian_digits_align_cleanly() {
        let today = sample_today();
        let mut settings = AppSettings::defaults(ColorCapability::Monochrome);
        settings.persian_digits = true;
        let store = EventStore::default();

        // December 2026 straddles Azar and Dey 1405
        let opts = CompactOptions {
            layout: Some(CompactLayout::Dual),
            primary_calendar: Some(CalendarMode::GregorianPrimary),
            width_override: Some(80),
            ..CompactOptions::default()
        };
        let out = render_compact_with(&opts, &settings, today, &store, 80, false).unwrap();
        assert!(out.contains("Azar"));
        assert!(out.contains("Dey"));
        assert!(out.contains("۱۴۰۵"));
        assert_no_line_wraps(&out, 80);
    }

    #[test]
    fn three_months_and_year_views_never_wrap_at_various_widths() {
        let today = sample_today();
        let settings = AppSettings::defaults(ColorCapability::Monochrome);
        let store = EventStore::default();

        for width in [24_u16, 45, 70, 100] {
            let opts3 = CompactOptions {
                three_months: true,
                width_override: Some(width),
                ..CompactOptions::default()
            };
            let out3 = render_compact_with(&opts3, &settings, today, &store, width, false).unwrap();
            assert_no_line_wraps(&out3, width);

            let optsy = CompactOptions {
                whole_year: true,
                width_override: Some(width),
                ..CompactOptions::default()
            };
            let outy = render_compact_with(&optsy, &settings, today, &store, width, false).unwrap();
            assert_no_line_wraps(&outy, width);
        }
    }

    #[test]
    fn boundary_jalali_1278_10_and_1479_render_cleanly() {
        let today = sample_today();
        let settings = AppSettings::defaults(ColorCapability::Monochrome);
        let store = EventStore::default();

        let opts_1479 = CompactOptions {
            primary_calendar: Some(CalendarMode::JalaliPrimary),
            whole_year: true,
            target_tokens: vec!["1479".into()],
            width_override: Some(80),
            ..CompactOptions::default()
        };
        let out_1479 =
            render_compact_with(&opts_1479, &settings, today, &store, 80, false).unwrap();
        assert!(out_1479.contains("Dey"));

        let mut out_1278 = Vec::new();
        render_dual_block(
            CalendarMode::JalaliPrimary,
            1278,
            10,
            today,
            &ViewSettings::default(),
            80,
            &StylePainter::from_settings(&settings, false),
            &mut out_1278,
        )
        .unwrap();
        append_month_events(
            CalendarMode::JalaliPrimary,
            1278,
            10,
            &store,
            DigitStyle::Latin,
            80,
            &StylePainter::from_settings(&settings, false),
            &mut out_1278,
        )
        .unwrap();
        let joined_1278 = out_1278.join("\n");
        assert!(joined_1278.contains("Dey 1278"));
    }
}
