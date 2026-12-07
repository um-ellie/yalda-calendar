# Contract: User Theme Settings (`settings.toml`)

**Feature**: `004-pastel-theme-system`  
**File Location**: `$XDG_CONFIG_HOME/yalda-calendar/settings.toml` (or `~/.config/yalda-calendar/settings.toml`)

## Schema

```toml
# Optional built-in theme selector.
# Supported values: "pastel-bloom" (default), "pastel-daylight", "high-contrast"
theme = "pastel-bloom"

# Optional per-role color overrides.
# Values may be "#RRGGBB" hex strings, named colors ("pink", "cyan", "yellow", etc.), or "reset".
[theme_overrides]
bg_main = "reset"
bg_panel = "#1E1B2E"
border_grid = "#C8B6FF"
border_panel = "#8ED8FF"
border_header = "#FF9EBB"
header_primary = "#FF9EBB"
header_secondary = "#8ED8FF"
header_decoration = "#FFE58F"
weekday_header = "#C8B6FF"
day_normal_fg = "#F8F4F9"
day_weekend_fg = "#FFB5A7"
day_dimmed_fg = "#6E6780"
day_today_fg = "#1E1B2E"
day_today_bg = "#FFE58F"
day_selected_fg = "#1E1B2E"
day_selected_bg = "#98F5C8"
day_today_selected_fg = "#1E1B2E"
day_today_selected_bg = "#FF9EBB"
gregorian_text = "#8ED8FF"
jalali_text = "#FF9EBB"
event_iranian = "#98F5C8"
event_gregorian = "#FFB5A7"
event_season = "#C8B6FF"
panel_heading = "#FFE58F"
panel_body = "#F8F4F9"
panel_muted = "#9B93B0"
footer_text = "#9B93B0"
footer_key = "#8ED8FF"
warning = "#FFE58F"
```

## Resolution & Error Handling Rules

1. **Missing file**: Treated as default settings (`theme = "pastel-bloom"`, empty overrides); no warning emitted.
2. **Malformed TOML**: Non-fatal load warning recorded for display in the warning banner; falls back to default `PastelBloom` theme.
3. **Unknown `theme` value**: Non-fatal load warning recorded; falls back to `PastelBloom`.
4. **Unknown override key**: Non-fatal load warning recorded; key is ignored.
5. **Invalid color string**: Non-fatal load warning recorded; base theme's color for that role is preserved.
6. **Valid `#RRGGBB` override**: Parsed to `(r, g, b)` and quantized automatically to xterm-256 / ANSI-16 when running in lower color capability tiers.
7. **`NO_COLOR` precedence**: When `NO_COLOR` is set and non-empty, all colors are disabled regardless of `theme` or `[theme_overrides]`.
