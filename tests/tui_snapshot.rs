//! Headless snapshot-style rendering tests using `ratatui::backend::TestBackend`.

use ratatui::{backend::TestBackend, buffer::Buffer, style::Color, Terminal};
use yalda_calendar::{
    calendar::{DualDate, GregorianDate, MonthGrid, OutOfMonthDisplay, ViewSettings, YearGrid},
    events::{loader, EventLoadReport, EventStore},
    theme::{palette::theme_by_id, ColorCapability, ResolvedTheme, ThemeId},
    tui::{
        render::{render_app, RenderContext, MIN_HEIGHT, MIN_WIDTH},
        state::{JumpPrompt, JumpPromptKind, ViewMode},
    },
};

fn default_theme() -> ResolvedTheme {
    ResolvedTheme::from_theme(
        &theme_by_id(ThemeId::PastelBloom),
        ColorCapability::Truecolor,
    )
}

fn monochrome_theme() -> ResolvedTheme {
    ResolvedTheme::from_theme(
        &theme_by_id(ThemeId::PastelBloom),
        ColorCapability::Monochrome,
    )
}

fn sample_today() -> DualDate {
    let g = GregorianDate::new(2026, 12, 7).unwrap();
    DualDate {
        gregorian: g,
        jalali: g.to_jalali(),
        weekday: g.weekday(),
    }
}

fn default_event_store() -> EventStore {
    let mut report = EventLoadReport::default();
    loader::parse_toml_into_report("jalali.toml", loader::DEFAULT_JALALI_TOML, &mut report);
    loader::parse_toml_into_report(
        "gregorian.toml",
        loader::DEFAULT_GREGORIAN_TOML,
        &mut report,
    );
    EventStore::new(report.events)
}

#[allow(clippy::too_many_arguments)]
fn render_to_buffer(
    width: u16,
    height: u16,
    grid: &MonthGrid,
    selected_day: DualDate,
    today: DualDate,
    settings: &ViewSettings,
    events: &EventStore,
    warnings: &[String],
    show_upcoming: bool,
    theme: &ResolvedTheme,
) -> Buffer {
    let view_mode = if show_upcoming {
        ViewMode::Upcoming
    } else {
        ViewMode::Month
    };
    let backend = TestBackend::new(width, height);
    let mut terminal = Terminal::new(backend).unwrap();
    let ctx = RenderContext {
        grid,
        year_grid: None,
        focused_month: 12,
        selected_day,
        today,
        settings,
        events,
        load_warnings: warnings,
        view_mode,
        jump_prompt: None,
        theme,
    };
    terminal
        .draw(|frame| {
            render_app(frame, &ctx);
        })
        .unwrap();
    terminal.backend().buffer().clone()
}

fn buffer_text(buf: &Buffer) -> String {
    let area = buf.area;
    let mut out = String::new();
    for y in 0..area.height {
        for x in 0..area.width {
            out.push_str(buf[(x, y)].symbol());
        }
        out.push('\n');
    }
    out
}

#[test]
fn gregorian_primary_snapshot_contains_header_grid_markers_and_footer() {
    let settings = ViewSettings::default();
    let theme = default_theme();
    let today = sample_today();
    let events = default_event_store();
    let grid = MonthGrid::build_gregorian(2026, 12, today, &settings).unwrap();

    let buf = render_to_buffer(
        80,
        24,
        &grid,
        today,
        today,
        &settings,
        &events,
        &[],
        false,
        &theme,
    );
    let text = buffer_text(&buf);

    assert!(text.contains("Yalda Calendar [Gregorian]"));
    assert!(text.contains("December 2026"));
    assert!(text.contains("Azar - Dey 1405"));
    assert!(text.contains("آذر - دی"));
    assert!(text.contains("Sun"));
    assert!(text.contains("Sat"));
    assert!(text.contains("7 16"));
    assert!(text.contains("•")); // Event markers on Dec 21, 25, 31
    assert!(text.contains("Upcoming"));
    assert!(text.contains("╭"));
    assert!(text.contains("╯"));
}

#[test]
fn selected_day_detail_panel_displays_persian_and_english_events() {
    let settings = ViewSettings::default();
    let theme = default_theme();
    let today = sample_today();
    let events = default_event_store();
    let grid = MonthGrid::build_gregorian(2026, 12, today, &settings).unwrap();

    // Select Dec 21, 2026 = 30 Azar 1405 (Yalda Night + December Solstice).
    let yalda_g = GregorianDate::new(2026, 12, 21).unwrap();
    let selected = DualDate {
        gregorian: yalda_g,
        jalali: yalda_g.to_jalali(),
        weekday: yalda_g.weekday(),
    };

    let buf = render_to_buffer(
        90,
        28,
        &grid,
        selected,
        today,
        &settings,
        &events,
        &[],
        false,
        &theme,
    );
    let text = buffer_text(&buf);

    assert!(text.contains("Yalda Night"));
    assert!(text.contains("شب یلدا"));
    assert!(text.contains("December Solstice"));
}

#[test]
fn upcoming_events_view_renders_mixed_chronological_list() {
    let settings = ViewSettings::default();
    let theme = default_theme();
    let today = sample_today();
    let events = default_event_store();
    let grid = MonthGrid::build_gregorian(2026, 12, today, &settings).unwrap();

    let buf = render_to_buffer(
        90,
        30,
        &grid,
        today,
        today,
        &settings,
        &events,
        &[],
        true,
        &theme,
    );
    let text = buffer_text(&buf);

    assert!(text.contains("Upcoming Events (Next 60 Days)"));
    assert!(text.contains("Yalda Night"));
    assert!(text.contains("Christmas Day"));
    assert!(text.contains("Sadeh"));
}

#[test]
fn warning_banner_renders_for_malformed_data_files() {
    let settings = ViewSettings::default();
    let theme = default_theme();
    let today = sample_today();
    let events = default_event_store();
    let grid = MonthGrid::build_gregorian(2026, 12, today, &settings).unwrap();
    let warnings = vec!["Invalid TOML in custom.toml".to_owned()];

    let buf = render_to_buffer(
        80, 24, &grid, today, today, &settings, &events, &warnings, false, &theme,
    );
    let text = buffer_text(&buf);

    assert!(text.contains("Warning: Invalid TOML in custom.toml"));
}

#[test]
fn hidden_out_of_month_days_omits_adjacent_cells() {
    let dimmed_settings = ViewSettings::default();
    let hidden_settings = ViewSettings {
        out_of_month: OutOfMonthDisplay::Hidden,
        ..ViewSettings::default()
    };
    let theme = default_theme();
    let today = sample_today();
    let events = EventStore::default();

    let g_dimmed = MonthGrid::build_gregorian(2026, 12, today, &dimmed_settings).unwrap();
    let g_hidden = MonthGrid::build_gregorian(2026, 12, today, &hidden_settings).unwrap();

    let text_dimmed = buffer_text(&render_to_buffer(
        80,
        24,
        &g_dimmed,
        today,
        today,
        &dimmed_settings,
        &events,
        &[],
        false,
        &theme,
    ));
    let text_hidden = buffer_text(&render_to_buffer(
        80,
        24,
        &g_hidden,
        today,
        today,
        &hidden_settings,
        &events,
        &[],
        false,
        &theme,
    ));

    assert!(text_dimmed.contains(" 1 11"));
    assert!(!text_hidden.contains(" 1 11"));
}

#[test]
fn jalali_primary_snapshot_starts_saturday_with_persian_header() {
    let settings = ViewSettings::default();
    let theme = default_theme();
    let today = sample_today();
    let events = default_event_store();
    let grid = MonthGrid::build_jalali(1405, 9, today, &settings).unwrap();

    let buf = render_to_buffer(
        80,
        24,
        &grid,
        today,
        today,
        &settings,
        &events,
        &[],
        false,
        &theme,
    );
    let text = buffer_text(&buf);

    assert!(text.contains("Yalda Calendar [Jalali]"));
    assert!(text.contains("Azar 1405 (آذر)"));
    assert!(text.contains("Nov - Dec 2026"));
    assert!(text.contains("16  7"));
}

#[test]
fn no_color_palette_uses_zero_ansi_colors() {
    let settings = ViewSettings::default();
    let theme = monochrome_theme();
    let today = sample_today();
    let events = default_event_store();
    let grid = MonthGrid::build_gregorian(2026, 12, today, &settings).unwrap();

    let buf = render_to_buffer(
        80,
        24,
        &grid,
        today,
        today,
        &settings,
        &events,
        &[],
        false,
        &theme,
    );
    for cell in buf.content() {
        assert_eq!(cell.fg, Color::Reset);
        assert_eq!(cell.bg, Color::Reset);
    }
}

#[test]
fn minimum_and_undersized_terminals_render_cleanly() {
    let settings = ViewSettings::default();
    let theme = default_theme();
    let today = sample_today();
    let events = default_event_store();
    let grid = MonthGrid::build_gregorian(2026, 12, today, &settings).unwrap();

    let min_text = buffer_text(&render_to_buffer(
        MIN_WIDTH,
        MIN_HEIGHT,
        &grid,
        today,
        today,
        &settings,
        &events,
        &[],
        false,
        &theme,
    ));
    assert!(!min_text.contains("Terminal too small"));
    assert!(min_text.contains("December 2026"));

    for (w, h) in [
        (40, 12),
        (MIN_WIDTH - 1, MIN_HEIGHT),
        (MIN_WIDTH, MIN_HEIGHT - 1),
    ] {
        let small_text = buffer_text(&render_to_buffer(
            w,
            h,
            &grid,
            today,
            today,
            &settings,
            &events,
            &[],
            false,
            &theme,
        ));
        assert!(
            small_text.contains("Terminal too small"),
            "expected fallback for {w}x{h}"
        );
    }
}

#[test]
fn switching_themes_never_changes_layout() {
    let settings = ViewSettings::default();
    let today = sample_today();
    let events = default_event_store();
    let grid = MonthGrid::build_gregorian(2026, 12, today, &settings).unwrap();

    let bloom = ResolvedTheme::from_theme(
        &theme_by_id(ThemeId::PastelBloom),
        ColorCapability::Truecolor,
    );
    let daylight = ResolvedTheme::from_theme(
        &theme_by_id(ThemeId::PastelDaylight),
        ColorCapability::Truecolor,
    );
    let high_contrast = ResolvedTheme::from_theme(
        &theme_by_id(ThemeId::HighContrast),
        ColorCapability::Truecolor,
    );
    let mono = monochrome_theme();

    let baseline = buffer_text(&render_to_buffer(
        80,
        24,
        &grid,
        today,
        today,
        &settings,
        &events,
        &[],
        false,
        &bloom,
    ));

    for theme in [&daylight, &high_contrast, &mono] {
        let rendered = buffer_text(&render_to_buffer(
            80,
            24,
            &grid,
            today,
            today,
            &settings,
            &events,
            &[],
            false,
            theme,
        ));
        assert_eq!(
            rendered, baseline,
            "layout changed when switching to {:?} ({:?})",
            theme.id, theme.capability
        );
    }
}

#[test]
fn jalali_seasons_shift_header_accent_across_year() {
    let settings = ViewSettings::default();
    let today = sample_today();
    let events = default_event_store();
    let theme = default_theme();

    let spring_grid = MonthGrid::build_jalali(1405, 1, today, &settings).unwrap();
    let winter_grid = MonthGrid::build_jalali(1405, 10, today, &settings).unwrap();

    let spring_buf = render_to_buffer(
        80,
        24,
        &spring_grid,
        today,
        today,
        &settings,
        &events,
        &[],
        false,
        &theme,
    );
    let winter_buf = render_to_buffer(
        80,
        24,
        &winter_grid,
        today,
        today,
        &settings,
        &events,
        &[],
        false,
        &theme,
    );

    // Header top-left corner border reflects the seasonal accent.
    assert_ne!(spring_buf[(0, 0)].fg, winter_buf[(0, 0)].fg);
}

#[test]
fn year_view_renders_12_months_and_adapts_to_terminal_width() {
    let settings = ViewSettings::default();
    let today = sample_today();
    let events = default_event_store();
    let theme = default_theme();
    let grid = MonthGrid::build_gregorian(2026, 12, today, &settings).unwrap();
    let year_grid = YearGrid::build_gregorian(2026, today, &settings).unwrap();

    let render_year = |w: u16, h: u16| -> String {
        let backend = TestBackend::new(w, h);
        let mut terminal = Terminal::new(backend).unwrap();
        let ctx = RenderContext {
            grid: &grid,
            year_grid: Some(&year_grid),
            focused_month: 12,
            selected_day: today,
            today,
            settings: &settings,
            events: &events,
            load_warnings: &[],
            view_mode: ViewMode::Year,
            jump_prompt: None,
            theme: &theme,
        };
        terminal.draw(|f| render_app(f, &ctx)).unwrap();
        buffer_text(terminal.backend().buffer())
    };

    // Wide terminal (100x34): all 12 months visible at once in 4x3
    let wide = render_year(100, 34);
    assert!(wide.contains("January"));
    assert!(wide.contains("December"));
    assert!(wide.contains("Gregorian Year Overview"));

    // Narrower terminal (50x30): 2 columns, clean rendering
    let narrow = render_year(50, 30);
    assert!(narrow.contains("Gregorian Year Overview"));
    assert!(!narrow.contains("Terminal too small"));

    // Undersized terminal (36x12): friendly resize message
    let tiny = render_year(36, 12);
    assert!(tiny.contains("Terminal too small for year view"));
}

#[test]
fn jump_prompt_overlay_renders_title_input_and_error() {
    let settings = ViewSettings::default();
    let today = sample_today();
    let events = default_event_store();
    let theme = default_theme();
    let grid = MonthGrid::build_gregorian(2026, 12, today, &settings).unwrap();
    let prompt = JumpPrompt {
        kind: JumpPromptKind::Date {
            target_calendar: yalda_calendar::calendar::CalendarMode::JalaliPrimary,
        },
        input: "1405-12-30".to_owned(),
        error: Some("Invalid Jalali date".to_owned()),
    };

    let backend = TestBackend::new(80, 24);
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
        view_mode: ViewMode::Month,
        jump_prompt: Some(&prompt),
        theme: &theme,
    };
    terminal.draw(|f| render_app(f, &ctx)).unwrap();
    let text = buffer_text(terminal.backend().buffer());
    assert!(text.contains("Go to Date [Jalali]"));
    assert!(text.contains("1405-12-30"));
    assert!(text.contains("Invalid Jalali date"));
}

#[test]
fn year_straddling_dey_1405_marks_events_in_both_gregorian_years() {
    let settings = ViewSettings::default();
    let theme = default_theme();
    let today = sample_today();
    let events = default_event_store();
    // Dey 1405 spans Dec 22, 2026 through Jan 20, 2027.
    // Selected day is in 2026 (Dec 25), while Jan 1, 2027 (New Year's Day) is in 2027.
    let g_dec25 = GregorianDate::new(2026, 12, 25).unwrap();
    let selected = DualDate {
        gregorian: g_dec25,
        jalali: g_dec25.to_jalali(),
        weekday: g_dec25.weekday(),
    };
    let grid = MonthGrid::build_jalali(1405, 10, today, &settings).unwrap();
    let buf = render_to_buffer(
        80,
        24,
        &grid,
        selected,
        today,
        &settings,
        &events,
        &[],
        false,
        &theme,
    );
    let text = buffer_text(&buf);
    // 11 Dey 1405 == 2027-01-01 (New Year's Day) must still show its '•' marker.
    assert!(text.contains("11  1•"));
}
