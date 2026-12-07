# Data Model: Pastel Theme System & Signature Visual Design

**Feature**: `004-pastel-theme-system`  
**Date**: 2026-12-07

## Entities

### 1. `ColorCapability`
Represents the detected terminal color support tier.

| Variant | Description | Resolution Rule |
|---------|-------------|-----------------|
| `Truecolor` | 24-bit RGB (`Color::Rgb(r, g, b)`) | `COLORTERM` is `truecolor`/`24bit` or known truecolor `TERM` |
| `Color256` | 256-color xterm palette (`Color::Indexed(u8)`) | `TERM` contains `256color` |
| `Color16` | Standard 16 ANSI colors | Default fallback when color is supported |
| `Monochrome` | No color sequences; modifier-only styling | `NO_COLOR` is non-empty or `TERM=dumb` |

### 2. `ThemeColor`
A semantic color value with truecolor RGB and curated/quantized fallbacks.

| Field | Type | Description |
|-------|------|-------------|
| `rgb` | `(u8, u8, u8)` | 24-bit RGB value for truecolor terminals |
| `ansi16` | `Ansi16Color` | Curated 16-color ANSI fallback |
| `reset` | `bool` | When `true`, resolves to terminal default (`Color::Reset`) |

**Conversion rules**:
- `Truecolor`: `Color::Rgb(r, g, b)` (or `Color::Reset` if `reset == true`).
- `Color256`: Nearest xterm-256 palette index from `rgb` (or `Color::Reset` if `reset == true`).
- `Color16`: `ansi16` mapped to `ratatui::style::Color` (or `Color::Reset` if `reset == true`).
- `Monochrome`: `None` (no foreground or background color applied).

### 3. `ThemeId`
Identifies a built-in theme.

| Variant | Settings Key | Target Environment |
|---------|--------------|--------------------|
| `PastelBloom` | `"pastel-bloom"` | Default; vivid pastel on dark terminals |
| `PastelDaylight` | `"pastel-daylight"` | Light-background terminals |
| `HighContrast` | `"high-contrast"` | Accessibility / maximum contrast |

### 4. `Theme` (Central Theme Definition)
Single source of truth for every visual role in the TUI.

| Role Group | Fields | Purpose |
|------------|--------|---------|
| **Metadata** | `id: ThemeId`, `name: &'static str` | Theme identification |
| **Surfaces & Borders** | `bg_main`, `bg_panel`, `border_grid`, `border_panel`, `border_header` | Main background, side panel surface, rounded border colors |
| **Header & Chrome** | `header_primary`, `header_secondary`, `header_decoration`, `weekday_header`, `footer_text`, `footer_key`, `warning` | Bilingual decorative header, weekday labels, footer hints, warning banner |
| **Day States** | `day_normal_fg`, `day_weekend_fg`, `day_dimmed_fg`, `day_today_fg`, `day_today_bg`, `day_selected_fg`, `day_selected_bg`, `day_today_selected_fg`, `day_today_selected_bg` | Day cell hierarchy including combined today+selected state |
| **Calendar Families** | `gregorian_text`, `jalali_text` | Distinct pastel color families for Gregorian vs. Jalali text |
| **Event Categories** | `event_iranian`, `event_gregorian`, `event_season` | Distinct colors for `IranianFestival`, `GregorianHoliday`, `SeasonMarker` |
| **Side Panel** | `panel_heading`, `panel_body`, `panel_muted` | Detail panel and upcoming events pane typography |
| **Accents** | `jalali_seasons: [ThemeColor; 4]`, `month_accents: [ThemeColor; 12]` | Spring/Summer/Autumn/Winter accents and 12-month gentle accents |

### 5. `ThemeSettings` & `ThemeOverrides`
Loaded from `~/.config/yalda-calendar/settings.toml`.

| Field | Type | Validation / Fallback |
|-------|------|-----------------------|
| `theme` | `Option<String>` | Defaults to `"pastel-bloom"`; unknown names emit warning and fall back to `PastelBloom` |
| `theme_overrides` | `BTreeMap<String, String>` | Each key maps to a `ThemeRole`; valid `#RRGGBB` or named ANSI color overrides that role; invalid keys/values emit non-fatal warning and are skipped |

### 6. `ResolvedTheme`
Pre-resolved `ratatui::style::Style` set for the active `ColorCapability` and `ThemeSettings`, consumed by `render_app`.

- Contains resolved `Style` for every role in `Theme`, plus `month_accent(mode: CalendarMode, month: u8) -> Style`.
- Guarantees **zero** `Color::*` literals in `src/tui/render.rs`.
- Layout metrics (`MIN_WIDTH`, `MIN_HEIGHT`, cell padding, `BorderType::Rounded`) are completely independent of `ResolvedTheme`.
