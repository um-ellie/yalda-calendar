# Events and Themes

[Back to README](../README.md) · [Usage & Settings](usage.md)

## Cultural & Civic Events

On first run, Yalda Calendar copies its built-in event files ([`data/events/jalali.toml`](../data/events/jalali.toml) and [`data/events/gregorian.toml`](../data/events/gregorian.toml)) into:

```text
${XDG_CONFIG_HOME:-$HOME/.config}/yalda-calendar/events/
```

if that directory does not already exist. You can add, edit, or remove `.toml` entries in your user `events/` directory at any time without recompiling.

- **Jalali events**: Ancient and cultural Iranian festivals and celebrations (such as Nowruz, Chaharshanbe Suri, Sizdah Bedar, Tirgan, Mehregan, Sadeh, Yalda, and Sepandarmazgan).
- **Gregorian events**: Standard secular and civic holidays and observances.

## Pastel Themes

Yalda Calendar defines all colors centrally and supports three built-in palettes configurable in `settings.toml` (`theme = "..."`):

- `pastel-bloom` (default)
- `pastel-daylight`
- `high-contrast`

You can customize individual color roles under `[theme_overrides]` in `settings.toml`:

```toml
theme = "pastel-bloom"

[theme_overrides]
today = "#F4B8E4"
```

Color rendering uses 24-bit truecolor when supported by your terminal and degrades gracefully through 256-color, 16-color, and plain monochrome modes. Setting `NO_COLOR` in your environment disables all ANSI color output.
