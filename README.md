# Yalda Calendar (تقویم یلدا)

**A dual Gregorian and Jalali (Solar Hijri) terminal calendar built with Rust.**

[English](#english) | [فارسی](#persian)

---

<a id="english"></a>

## English

### Overview

Yalda Calendar (`yalda-calendar`) is a fast, terminal-only calendar application that pairs the Gregorian and Jalali (Solar Hijri) calendars side by side. It provides both an interactive Terminal User Interface (TUI) powered by `ratatui` and `crossterm`, and script-friendly one-shot CLI commands with human-readable text or structured JSON output.

### Features

- **Exact Dual-Calendar Core**: Bidirectional conversion between Gregorian and Jalali dates with leap-year handling.
- **Interactive TUI**:
  - **Month View**: Dual-calendar month grid showing primary and secondary dates, weekdays, today highlight, and event markers.
  - **Year View**: 12-month overview with quick month selection.
  - **Upcoming Events View**: Chronological list of upcoming occasions and holidays.
  - **Quick Jump & Search**: Jump directly to any Gregorian or Jalali date (`g`) or search events by keyword (`/`).
- **One-Shot CLI Mode**: Query today's date, convert dates, list upcoming events, or print static month grids directly from the shell, with optional `--json` output.
- **Customizable Events**: Ships with default Jalali and Gregorian event files and loads user-defined `.toml` event files from your configuration directory.
- **Pastel Theme System**: Built-in themes (`pastel-bloom`, `pastel-daylight`, `high-contrast`) with automatic terminal color capability detection and per-role color overrides in `settings.toml`.

### Requirements

- Rust toolchain (Edition 2021, `cargo` and `rustc`)

### Build and Run

```bash
# Clone the repository
git clone https://github.com/your-username/yalda-calendar.git
cd yalda-calendar

# Build in release mode
cargo build --release

# Run the interactive TUI
cargo run --release

# Or install locally
cargo install --path .
```

### Running Tests

```bash
cargo test
```

### CLI Usage

Running `yalda-calendar` with no arguments launches the interactive TUI. Subcommands provide non-interactive output suitable for scripts and pipelines:

```text
yalda-calendar                       Launch interactive TUI
yalda-calendar today [--json]        Print today's date in both calendars
yalda-calendar convert (-g|--gregorian | -j|--jalali) <YYYY-MM-DD> [--json]
yalda-calendar convert (g:|j:)<YYYY-MM-DD> [--json]
yalda-calendar events [--from <DATE>] [--days <N>] [--json]
yalda-calendar month [-g|--gregorian | -j|--jalali] [<YYYY-MM>] [--json]
yalda-calendar --help | -h           Show help message
yalda-calendar --version | -V        Show version
```

#### Examples

```bash
# Show today's date in both calendars
yalda-calendar today

# Convert a Jalali date to Gregorian (JSON output)
yalda-calendar convert --jalali 1405-09-16 --json

# Convert using prefix shorthand
yalda-calendar convert g:2026-12-07

# List events for the next 14 days starting from a specific date
yalda-calendar events --from 2026-12-07 --days 14

# Print a static Jalali month grid
yalda-calendar month -j 1405-09
```

### Interactive TUI Keybindings

| Key | Action |
| --- | --- |
| `h` / `Left`, `l` / `Right` | Move one day (Month view) or one month (Year view) |
| `k` / `Up`, `j` / `Down` | Move one week (Month view) or one row (Year view) |
| `[` / `PageUp`, `]` / `PageDown` | Previous / next month (Month view) or year (Year view) |
| `{`, `}` | Previous / next year |
| `Tab` or `m` | Toggle primary calendar (Jalali / Gregorian) |
| `t` | Jump to today |
| `y` | Toggle Year overview (`Enter` opens selected month) |
| `u` | Toggle Upcoming events view |
| `g` | Open quick date jump prompt |
| `/` | Open event search prompt |
| `q`, `Esc`, `Ctrl+c` | Quit (or return to Month view from sub-views) |

### Configuration

Configuration files are stored in `$XDG_CONFIG_HOME/yalda-calendar/` (falling back to `~/.config/yalda-calendar/`):

- **Theme (`settings.toml`)**:
  Supported built-in themes are `pastel-bloom` (default), `pastel-daylight`, and `high-contrast`.

  ```toml
  theme = "pastel-bloom"
  ```

- **Events (`events/*.toml`)**:
  Default event definitions (`jalali.toml` and `gregorian.toml` from `data/events/`) are seeded automatically when the user events directory does not yet exist. You can add or edit `.toml` files in the `events/` directory to manage custom events.

### Project Structure

```text
yalda-calendar/
├── Cargo.toml
├── data/
│   └── events/
│       ├── gregorian.toml
│       └── jalali.toml
├── src/
│   ├── calendar/    # Date conversion, formatting, weekdays, and month grids
│   ├── cli/         # CLI argument parsing and text/JSON output
│   ├── events/      # TOML event loading and recurrence rules
│   ├── theme/       # Pastel palettes, color capability, and settings.toml
│   ├── tui/         # Interactive state machine and ratatui renderer
│   ├── lib.rs
│   └── main.rs
└── tests/           # Integration and snapshot tests
```

---

<a id="persian"></a>

<div dir="rtl">

## فارسی

### معرفی

**تقویم یلدا** (`yalda-calendar`) یک تقویم سریع و مبتنی بر ترمینال است که تقویم‌های **جلالی (هجری شمسی)** و **میلادی** را به صورت همزمان در کنار هم نمایش می‌دهد. این ابزار هم دارای رابط کاربری تعاملی در ترمینال (TUI) مبتنی بر `ratatui` و `crossterm` است و هم از دستورات تک‌مرحله‌ای خط فرمان (CLI) با خروجی متنی یا JSON پشتیبانی می‌کند.

### ویژگی‌ها

- **تبدیل دقیق دوطرفه تاریخ**: تبدیل کامل بین تاریخ جلالی و میلادی با محاسبه دقیق سال‌های کبیسه.
- **رابط کاربری تعاملی ترمینال (TUI)**:
  - **نمای ماهانه**: نمایش جدول ماه با تاریخ اصلی و فرعی، روزهای هفته، نشانگر امروز و رویدادها.
  - **نمای سالانه**: نمایش ۱۲ ماه سال برای مرور سریع و انتخاب ماه.
  - **نمای رویدادهای پیش‌رو**: فهرست زمانی مناسبت‌ها و تعطیلات آینده.
  - **پرش سریع و جستجو**: انتقال مستقیم به هر تاریخ دلخواه (`g`) یا جستجو در عنوان رویدادها (`/`).
- **حالت خط فرمان (CLI)**: دریافت تاریخ امروز، تبدیل تاریخ، مشاهده رویدادها و چاپ جدول ماه به صورت ایستا در خروجی استاندارد، همراه با پشتیبانی از `--json`.
- **رویدادهای قابل شخصی‌سازی**: دارای فایل‌های پیش‌فرض مناسبت‌های جلالی و میلادی با امکان افزودن فایل‌های `.toml` شخصی در پوشه تنظیمات کاربر.
- **سیستم تم پاستلی**: شامل سه تم آماده (`pastel-bloom`، `pastel-daylight` و `high-contrast`) با تشخیص خودکار پشتیبانی رنگ ترمینال و امکان شخصی‌سازی رنگ‌ها در `settings.toml`.

### پیش‌نیازها

- ابزارهای زبان Rust (نسخه Edition 2021 شامل `cargo` و `rustc`)

### ساخت و اجرا

</div>

```bash
# دریافت مخزن پروژه
git clone https://github.com/your-username/yalda-calendar.git
cd yalda-calendar

# ساخت نسخه نهایی (Release)
cargo build --release

# اجرای رابط تعاملی ترمینال
cargo run --release

# یا نصب مستقیم روی سیستم
cargo install --path .
```

<div dir="rtl">

### اجرای تست‌ها

</div>

```bash
cargo test
```

<div dir="rtl">

### راهنمای خط فرمان (CLI)

اجرای `yalda-calendar` بدون هیچ آرگومانی، رابط تعاملی ترمینال را باز می‌کند. برای استفاده در اسکریپت‌ها و دریافت خروجی مستقیم می‌توانید از زیر دستورات زیر استفاده کنید:

</div>

```text
yalda-calendar                       اجرای رابط تعاملی ترمینال (TUI)
yalda-calendar today [--json]        نمایش تاریخ امروز در هر دو تقویم
yalda-calendar convert (-g|--gregorian | -j|--jalali) <YYYY-MM-DD> [--json]
yalda-calendar convert (g:|j:)<YYYY-MM-DD> [--json]
yalda-calendar events [--from <DATE>] [--days <N>] [--json]
yalda-calendar month [-g|--gregorian | -j|--jalali] [<YYYY-MM>] [--json]
yalda-calendar --help | -h           نمایش راهنما
yalda-calendar --version | -V        نمایش نسخه برنامه
```

<div dir="rtl">

#### مثال‌ها

</div>

```bash
# نمایش تاریخ امروز در هر دو تقویم
yalda-calendar today

# تبدیل تاریخ جلالی به میلادی با خروجی JSON
yalda-calendar convert --jalali 1405-09-16 --json

# تبدیل تاریخ با پیشوند کوتاه
yalda-calendar convert g:2026-12-07

# نمایش رویدادهای ۱۴ روز آینده از یک تاریخ مشخص
yalda-calendar events --from 2026-12-07 --days 14

# چاپ جدول ایستا برای یک ماه جلالی
yalda-calendar month -j 1405-09
```

<div dir="rtl">

### کلیدهای میانبر در رابط ترمینال (TUI)

| کلید | عملکرد |
| --- | --- |
| `h` / `Left` و `l` / `Right` | جابجایی یک روز (نمای ماه) یا یک ماه (نمای سال) |
| `k` / `Up` و `j` / `Down` | جابجایی یک هفته (نمای ماه) یا یک ردیف (نمای سال) |
| `[` / `PageUp` و `]` / `PageDown` | ماه قبل / بعد (نمای ماه) یا سال قبل / بعد (نمای سال) |
| `{` و `}` | سال قبل / بعد |
| `Tab` یا `m` | تغییر تقویم اصلی (جلالی / میلادی) |
| `t` | بازگشت به امروز |
| `y` | تغییر به نمای سالانه (`Enter` برای باز کردن ماه انتخاب‌شده) |
| `u` | نمایش رویدادهای پیش‌رو |
| `g` | باز کردن پنجره پرش سریع به تاریخ |
| `/` | جستجو در رویدادها |
| `q`، `Esc`، `Ctrl+c` | خروج (یا بازگشت به نمای ماه از سایر نماها) |

### پیکربندی و شخصی‌سازی

فایل‌های تنظیمات در مسیر `$XDG_CONFIG_HOME/yalda-calendar/` (و در صورت نبودن، در `~/.config/yalda-calendar/`) نگهداری می‌شوند:

- **تنظیمات تم (`settings.toml`)**:
  تم‌های آماده شامل `pastel-bloom` (پیش‌فرض)، `pastel-daylight` و `high-contrast` هستند.

</div>

```toml
theme = "pastel-bloom"
```

<div dir="rtl">

- **رویدادها (`events/*.toml`)**:
  در اولین اجرا، فایل‌های پیش‌فرض رویدادهای جلالی و میلادی (`jalali.toml` و `gregorian.toml` از پوشه `data/events/`) در مسیر تنظیمات کاربر کپی می‌شوند. می‌توانید فایل‌های `.toml` دلخواه خود را در پوشه `events/` اضافه یا ویرایش کنید.

### ساختار پروژه

</div>

```text
yalda-calendar/
├── Cargo.toml
├── data/
│   └── events/
│       ├── gregorian.toml
│       └── jalali.toml
├── src/
│   ├── calendar/    # تبدیل تاریخ، قالب‌بندی، روزهای هفته و جدول ماه
│   ├── cli/         # پردازش آرگومان‌های خط فرمان و خروجی متنی/JSON
│   ├── events/      # بارگذاری رویدادهای TOML و قوانین تکرار
│   ├── theme/       # پالت‌های رنگی پاستلی و خواندن settings.toml
│   ├── tui/         # مدیریت وضعیت و رندر رابط تعاملی ترمینال
│   ├── lib.rs
│   └── main.rs
└── tests/           # تست‌های یکپارچه‌سازی و اسنپ‌شات
```
