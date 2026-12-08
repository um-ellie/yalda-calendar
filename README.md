<div align="center">

# Yalda Calendar

A fast, offline, dual Gregorian and Jalali (Solar Hijri) terminal calendar written in Rust.

**English** | [فارسی](README.fa.md)

<br />

[![Latest release](https://img.shields.io/github/v/release/um-ellie/yalda-calendar?style=flat-square&color=f4b8e4&label=release&labelColor=303446)](https://github.com/um-ellie/yalda-calendar/releases/latest)
[![Release workflow](https://img.shields.io/github/actions/workflow/status/um-ellie/yalda-calendar/release.yml?style=flat-square&color=a6d189&label=build&labelColor=303446)](.github/workflows/release.yml)
[![MIT License](https://img.shields.io/badge/license-MIT-babbf1?style=flat-square&labelColor=303446)](LICENSE)
[![Rust 2021](https://img.shields.io/badge/rust-2021-ef9f76?style=flat-square&labelColor=303446)](Cargo.toml)
[![Platform Linux](https://img.shields.io/badge/platform-linux-85c1dc?style=flat-square&labelColor=303446)](docs/installation.md#supported-platforms-and-shells)
[![Offline and no telemetry](https://img.shields.io/badge/offline-no%20telemetry-81c8be?style=flat-square&labelColor=303446)](#privacy)

<br />

<img src="assets/demo.gif" alt="Yalda Calendar terminal demo showing installation, compact mode, and full-screen interactive navigation" width="800" />

<sub>Prefer video? <a href="assets/demo.webm">Watch the WebM recording</a> (217 KB).</sub>

</div>

<br />

Yalda Calendar is built in Rust for people who work across Gregorian and Jalali (Solar Hijri) dates every day. It displays both calendars side by side or merged in the terminal, converts dates accurately between 1900 and 2100 Gregorian (1279–1479 Jalali), and highlights ancient Iranian festivals alongside secular civic holidays.

<div align="center">

<img src="assets/screenshot.jpg" alt="Yalda Calendar compact output showing December 2026 alongside Azar - Dey 1405 and upcoming events" width="720" />

</div>

---

## Features

| Feature | Description |
| --- | --- |
| **Dual Calendar Engine** | Exact bidirectional Gregorian and Jalali conversion (`1900–2100` / `1279–1479`) with accurate leap years. |
| **Compact Mode (`ycal`)** | Prints a scrollback-friendly `dual`, `merged`, or `single` calendar in milliseconds and exits. |
| **Full-Screen Mode (`yalda-calendar`)** | Interactive TUI with Month, Year, and 60-day Upcoming Events views, quick jump (`g`), and search (`/`). |
| **Inline Interactive Mode** | Browse months and years in ~10–12 lines of normal terminal scrollback with `-i` / `--inline`. |
| **Cultural & Civic Events** | Ancient Iranian festivals (Nowruz, Yalda, Mehregan, Tirgan, Sadeh) and secular holidays in editable TOML files. |
| **Pastel Themes** | Built-in `pastel-bloom`, `pastel-daylight`, and `high-contrast` palettes with `NO_COLOR` support. |

---

## Install

```sh
curl -fsSL https://github.com/um-ellie/yalda-calendar/releases/latest/download/install.sh | sh
```

The installer shows a complete plan before changing anything, verifies SHA-256 checksums, never uses `root` or `sudo`, and asks before editing any shell file. See the [Installation Guide](docs/installation.md) for dry-run, manual verification, updates, and uninstall.

---

## Quick Start

```sh
ycal                 # Compact calendar for this month
ycal -3e             # 3-month compact view with events
ycal -j azar 1405    # Jump to Azar 1405 with Jalali primary
ycal -i              # Inline interactive mode in terminal scrollback
yalda-calendar       # Full-screen interactive TUI
ycal events --days 14 --json   # Upcoming events in JSON
ycal convert -j 1405-09-16     # Convert Jalali date to Gregorian
```

---

## Documentation

- [Installation Guide](docs/installation.md) — installer options, transparency guarantees, manual checksum verification, update, and uninstall.
- [Usage & Settings](docs/usage.md) — full CLI reference, keybindings, display modes, and `settings.toml` options.
- [Events & Themes](docs/events-and-themes.md) — editing TOML event files, theme palettes, and `NO_COLOR`.
- [Development](docs/development.md) — building from source, running tests, project layout, and the release workflow.

---

## Privacy

`yalda-calendar` and `ycal` run 100% offline with zero network access, zero telemetry, and zero user accounts.
The installer only downloads the requested release archive and `SHA256SUMS` from GitHub Releases over HTTPS.

---

## Contributing & License

Bug reports and pull requests are welcome on [GitHub Issues](https://github.com/um-ellie/yalda-calendar/issues).
Licensed under the [MIT License](LICENSE).
