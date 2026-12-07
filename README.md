# Yalda Calendar (تقویم یلدا)

**A fast, terminal-only dual Gregorian and Jalali (Solar Hijri) calendar built with Rust.**

[English](#english) | [فارسی](#persian)

---

<a id="english"></a>

## English

### Overview

Yalda Calendar (`yalda-calendar` and `ycal`) is a 100% offline, terminal-only calendar that pairs the **Gregorian** and **Jalali (Solar Hijri)** calendars side by side. Both executables run the exact same program and share the same date-conversion core (`1900–2100` Gregorian / `1279–1479` Jalali), event store, and pastel theme engine:

- **`ycal`** defaults to **Compact Mode**: prints a colorful, scrollback-friendly calendar directly to stdout in a few milliseconds and exits immediately—ideal for quick checks and shell startup banners.
- **`yalda-calendar`** defaults to **Full-Screen Mode**: opens a rich, responsive interactive TUI with month, year, and 60-day upcoming views.
- **`-i` / `--inline`** opens **Compact Interactive Mode**: ~10–12 lines in normal terminal flow without entering the alternate screen.

### Features

- **Exact Dual-Calendar Core**: Bidirectional Gregorian ↔ Jalali conversion (`1900–2100`), accurate leap-year calculation, and straddling-month titles (e.g., `Azar - Dey 1405`).
- **Compact Mode (`ycal` / `-c`)**:
  - Three responsive layouts: `dual` (side-by-side grids with independent week starts), `merged` (single grid with both day numbers per cell), and `single` (minimal footprint down to 24 columns).
  - Automatic width detection (`-w N` > TTY width > `COLUMNS` > `80`), zero alternate-screen sequences, and zero ANSI codes when piped or when `NO_COLOR` is set.
  - Optional extras: `-3` (3 months), `-y` (whole year), `-e` (month events), `-t` (one-line today summary), and shorthand targets (`12`, `2027`, `3 2027`, `azar 1405`, `آذر`, `next [N]`, `prev [N]`, `+N`).
- **Responsive Full-Screen Mode (`yalda-calendar` / `-f`)**:
  - Adapts to terminal size across concrete breakpoints: **Small** (`40×16`: month + footer), **Medium** (`90×28`: month + day details + footer), **Very Large** (`160×40`: month + upcoming events + day details + footer), and **Too Small** (`< 40×16`: offers compact output on `c`/`Enter`).
  - Single-key view switching between Month (`1`/`Esc`), Year (`2`/`y`), and 60-day Upcoming Events (`3`/`u`), plus quick date jump (`g`) and event search (`/`).
- **Compact Interactive Mode (`-i` / `--inline`)**: Browse months/years inline in normal scrollback and leave a clean final calendar on exit (`q`/`Esc`), with automatic fallback to compact mode if stdout is not a TTY.
- **Scriptable One-Shot Commands**: `today` (`t`), `events` (`e`), `month` (`m`), and `convert`, all supporting `--json`.
- **Pastel Theme System**: Built-in themes (`pastel-bloom`, `pastel-daylight`, `high-contrast`) with truecolor → 256 → 16 → monochrome degradation and `NO_COLOR` support.

### Example Output (`ycal`)

```text
December 2026  |  Azar - Dey 1405 (آذر - دی)
Su Mo Tu We Th Fr Sa │ Sa Su Mo Tu We Th Fr
       1  2  3  4  5 │     1  2  3  4  5  6
 6  7  8  9 10 11 12 │  7  8  9 10 11 12 13
13 14 15 16 17 18 19 │ 14 15 16 17 18 19 20
20 21 22 23 24 25 26 │ 21 22 23 24 25 26 27
27 28 29 30 31       │ 28 29 30
```

### Requirements & Installation

- **Requirements**: Rust toolchain (Edition 2021, `cargo` and `rustc`)

```bash
# Clone and build both binaries (yalda-calendar and ycal)
git clone https://github.com/your-username/yalda-calendar.git
cd yalda-calendar
cargo build --release

# Install both yalda-calendar and ycal into ~/.cargo/bin
cargo install --path .
```

### Quick Start

```bash
ycal                 # Compact calendar for this month
ycal -3e             # 3-month view with this month's events
ycal -j              # Jalali-primary compact calendar
ycal azar 1405       # Jump to Azar 1405 (month names pick their own calendar)
ycal 3 2027          # March 2027
ycal next 2          # Two months ahead (also: prev, prev 2, +1)
ycal -i              # Compact inline interactive mode
yalda-calendar       # Full-screen interactive TUI (or: ycal -f / ycal f)
```

### Usage Reference

Matches `ycal --help` / `yalda-calendar --help` (`ycal --help` fits in 22 lines):

```text
Yalda Calendar (ycal / yalda-calendar) - Dual Gregorian & Jalali calendar

QUICK START:
  ycal                 Compact calendar for this month (yalda-calendar: full-screen)
  ycal -3e             3-month view with events        ycal -j     Jalali-primary
  ycal azar 1405       Jump to Azar 1405               ycal next   Next month
  ycal t | e | m | f   Short aliases for today / events / month / full

MODES & FLAGS (last conflicting flag wins for mode, layout, and calendar):
  -c, --compact        Non-interactive scrollback calendar
  -f, --full           Full-screen interactive TUI
  -i, --inline         Compact inline interactive mode (~10-12 lines)
  -d / -m / -s         Force dual, merged, or single layout
  -g / -j              Gregorian or Jalali primary calendar
  -3 / -y / -e / -t    3-month / whole-year / events / today summary
  -w <N>               Force output width in columns

COMMANDS:
  today (t) [--json]   events (e) [--from D] [--days N] [--json]
  month (m) [-g|-j] [<TARGET>] [--json]    full (f)
  -h, --help           Show this help        -V, --version   Show version
  convert (-g|-j) <YYYY-MM-DD> [--json]    Convert a date between calendars
```

**Notes on Precedence & TTY Safety**:
- **Configuration precedence**: Command-line flags always override `settings.toml`, and `settings.toml` always overrides built-in defaults.
- **Last-flag-wins**: Conflicting flags in the same group (`-c`/`-f`/`-i`, `-d`/`-m`/`-s`, `-g`/`-j`) resolve to the last one on the command line.
- **Non-TTY fallback**: When `stdout` is not a TTY (e.g., piped), `-f`, `-i`, and `default_mode = "full"` automatically fall back to non-interactive compact output with zero ANSI color escapes.

### Interactive Keybindings

#### Full-Screen Mode (`yalda-calendar` / `-f`)

| Key | Action |
| --- | --- |
| `h` / `Left`, `l` / `Right` | Move one day (Month view) or one month (Year view) |
| `k` / `Up`, `j` / `Down` | Move one week (Month view) or one row (Year view) |
| `[` / `PageUp`, `]` / `PageDown` | Previous / next month (Month view) or year (Year view) |
| `{`, `}` | Previous / next year |
| `Tab` or `m` | Toggle primary calendar (Gregorian / Jalali) |
| `t` | Jump to today |
| `1` | Switch to Month view |
| `2` or `y` | Toggle Year overview (`Enter` opens selected month) |
| `3` or `u` | Toggle 60-day Upcoming Events view |
| `g` | Open quick date jump prompt |
| `/` | Open event search prompt |
| `c` or `Enter` (when `< 40×16`) | Print compact mode output and exit |
| `q`, `Esc`, `Ctrl+c` | Quit (or return to Month view from sub-views) |

#### Compact Inline Interactive Mode (`-i` / `--inline`)

| Key | Action |
| --- | --- |
| `Left` / `h` / `p`, `Right` / `l` / `n` | Previous / next month |
| `Up` / `k`, `Down` / `j` | Previous / next year |
| `t` | Jump to today's month |
| `Tab` or `m` | Toggle primary calendar |
| `q`, `Esc`, `Ctrl+c` | Quit and leave a clean final calendar in scrollback |

### Settings Reference (`settings.toml`)

Stored at `$XDG_CONFIG_HOME/yalda-calendar/settings.toml` (falling back to `~/.config/yalda-calendar/settings.toml`). Unknown keys or invalid values emit one short warning to `stderr` naming the key and file, ignore only that entry, and continue with defaults:

| Key | Values | Built-in Default |
| --- | --- | --- |
| `default_mode` | `"compact"`, `"full"` | By binary (`ycal` → `compact`, `yalda-calendar` → `full`) |
| `layout` | `"auto"`, `"dual"`, `"merged"`, `"single"` | `"auto"` |
| `primary_calendar` | `"gregorian"`, `"jalali"` | `"gregorian"` |
| `week_start` | `"sunday"`, `"monday"`, `"saturday"` | `"sunday"` (Jalali always starts Saturday) |
| `show_events` | `true`, `false` | `false` |
| `persian_digits` | `true`, `false` | `false` |
| `theme` | `"pastel-bloom"`, `"pastel-daylight"`, `"high-contrast"` | `"pastel-bloom"` |
| `[theme_overrides]` | `<role> = "#RRGGBB" \| "<ansi>" \| "reset"` | None |

### Events Data Files

Default cultural and civic event files (`data/events/jalali.toml` and `data/events/gregorian.toml`) are seeded automatically into `$XDG_CONFIG_HOME/yalda-calendar/events/` (or `~/.config/yalda-calendar/events/`) on first run if that directory does not exist. You can add, edit, or remove `.toml` files there without recompiling.

### Development & Testing

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

### Project Layout

```text
yalda-calendar/
├── Cargo.toml                  # Package & dual binary targets (yalda-calendar, ycal)
├── data/events/
│   ├── gregorian.toml          # Default secular/civic Gregorian events
│   └── jalali.toml             # Default cultural Iranian/Jalali festivals
├── src/
│   ├── bin/ycal.rs             # Short-alias binary entry point
│   ├── calendar/               # Pure date conversion, formatting, shorthand parser, grids
│   ├── cli/                    # Argument parser, compact renderer, JSON/text commands
│   ├── events/                 # TOML event loading and recurrence rules
│   ├── theme/                  # Pastel palettes, color degradation, and settings.toml
│   ├── tui/                    # Full-screen & inline interactive TUI
│   ├── lib.rs                  # Shared application dispatch & mode precedence
│   └── main.rs                 # yalda-calendar binary entry point
└── tests/                      # CLI, events, round-trip, and TUI snapshot tests
```

---

<a id="persian"></a>

<div dir="rtl">

## فارسی

### معرفی

**تقویم یلدا** (`yalda-calendar` و `ycal`) یک تقویم کاملاً آفلاین و مبتنی بر ترمینال است که تقویم‌های **جلالی (هجری شمسی)** و **میلادی** را به صورت همزمان نمایش می‌دهد. هر دو فایل اجرایی یک برنامه واحد را اجرا می‌کنند و از هسته تبدیل تاریخ (`۱۹۰۰–۲۱۰۰` میلادی / `۱۲۷۹–۱۴۷۹` جلالی)، مخزن رویدادها و سیستم تم یکسان استفاده می‌کنند:

- **`ycal`** به صورت پیش‌فرض در **حالت فشرده (Compact)** اجرا می‌شود: جدول تقویم رنگی را مستقیماً در خروجی عادی ترمینال چاپ می‌کند (بدون پاک کردن صفحه یا ورود به صفحه جایگزین) و بلافاصله خارج می‌شود.
- **`yalda-calendar`** به صورت پیش‌فرض در **حالت تمام‌صفحه (Full-Screen)** باز می‌شود: رابط کاربری تعاملی و واکنش‌گرا با نماهای ماه، سال و رویدادهای ۶۰ روز آینده.
- **`-i` / `--inline`** **حالت تعاملی درون‌خطی** را باز می‌کند (حدود ۱۰ تا ۱۲ خط در جریان عادی ترمینال).

### ویژگی‌ها

- **تبدیل دقیق دوطرفه تاریخ**: تبدیل دقیق جلالی و میلادی (`۱۹۰۰–۲۱۰۰`)، محاسبه دقیق سال کبیسه و نمایش عنوان ماه‌های هم‌پوشان (مثلاً `Azar - Dey 1405`).
- **حالت فشرده (`ycal` / `-c`)**:
  - سه چیدمان واکنش‌گرا: `dual` (دو جدول در کنار هم با شروع هفته مستقل هر تقویم)، `merged` (یک جدول با هر دو عدد روز) و `single` (کوچک‌ترین حالت خوانا تا عرض ۲۴ ستون).
  - تشخیص خودکار عرض (`-w N` > عرض واقعی ترمینال > `COLUMNS` > `80`) و خروجی بدون کد رنگ در Pipe یا با `NO_COLOR`.
  - امکانات اختیاری: `-3` (سه‌ماهه)، `-y` (کل سال)، `-e` (رویدادهای ماه)، `-t` (خلاصه یک‌خطی امروز) و تاریخ‌های کوتاه (`12`، `2027`، `3 2027`، `azar 1405`، `آذر`، `next [N]`، `prev [N]`، `+N`).
- **حالت تمام‌صفحه واکنش‌گرا (`yalda-calendar` / `-f`)**:
  - تطبیق خودکار با اندازه ترمینال در نقاط شکست مشخص: **کوچک** (`40×16`: ماه + نوار راهنما)، **متوسط** (`90×28`: ماه + جزئیات روز)، **بسیار بزرگ** (`160×40`: ماه + فهرست رویدادهای پیش‌رو + جزئیات روز) و **خیلی کوچک** (`< 40×16`: پیشنهاد چاپ خروجی فشرده با `c` یا `Enter`).
  - تغییر نما با یک کلید: ماه (`1`/`Esc`)، سال (`2`/`y`) و رویدادهای پیش‌رو (`3`/`u`) به همراه پرش سریع به تاریخ (`g`) و جستجوی رویداد (`/`).
- **دستورات تک‌مرحله‌ای اسکریپت‌پذیر**: `today` (`t`)، `events` (`e`)، `month` (`m`) و `convert` همراه با `--json`.
- **سیستم تم پاستلی**: تم‌های `pastel-bloom`، `pastel-daylight` و `high-contrast` با پشتیبانی از `NO_COLOR` و کاهش خودکار رنگ.

### نمونه خروجی (`ycal`)

</div>

```text
December 2026  |  Azar - Dey 1405 (آذر - دی)
Su Mo Tu We Th Fr Sa │ Sa Su Mo Tu We Th Fr
       1  2  3  4  5 │     1  2  3  4  5  6
 6  7  8  9 10 11 12 │  7  8  9 10 11 12 13
13 14 15 16 17 18 19 │ 14 15 16 17 18 19 20
20 21 22 23 24 25 26 │ 21 22 23 24 25 26 27
27 28 29 30 31       │ 28 29 30
```

<div dir="rtl">

### پیش‌نیازها و نصب

- ابزارهای زبان Rust (نسخه Edition 2021 شامل `cargo` و `rustc`)

</div>

```bash
git clone https://github.com/your-username/yalda-calendar.git
cd yalda-calendar
cargo build --release

# نصب هر دو دستور yalda-calendar و ycal
cargo install --path .
```

<div dir="rtl">

### شروع سریع

</div>

```bash
ycal                 # تقویم فشرده ماه جاری
ycal -3e             # نمای سه‌ماهه همراه با رویدادها
ycal -j              # تقویم فشرده با محوریت جلالی
ycal آذر 1405        # پرش به آذر ۱۴۰۵
ycal 3 2027          # مارس ۲۰۲۷
ycal next 2          # دو ماه بعد (همچنین: prev، prev 2، +1)
ycal -i              # حالت تعاملی درون‌خطی
yalda-calendar       # رابط تعاملی تمام‌صفحه (یا: ycal -f / ycal f)
```

<div dir="rtl">

### مرجع دستورات و پرچم‌ها

خروجی `ycal --help` (در ۲۲ خط برای جا شدن در یک صفحه استاندارد ترمینال):

- **پرچم‌های حالت (آخرین پرچم در خط فرمان برنده است)**: `-c`/`--compact`، `-f`/`--full`، `-i`/`--inline`
- **پرچم‌های چیدمان**: `-d` (`dual`)، `-m` (`merged`)، `-s` (`single`)
- **تقویم اصلی**: `-g` (میلادی)، `-j` (جلالی)
- **گزینه‌های تکمیلی**: `-3` (سه‌ماهه)، `-y` (سالانه)، `-e` (رویدادها)، `-t` (خلاصه امروز)، `-w <N>` (عرض ثابت)
- **زیردستورات و نام‌های کوتاه**: `today` (`t`)، `events` (`e`)، `month` (`m`)، `full` (`f`)، و `convert` (در انتهای راهنما)
- **ترتیب اولویت تنظیمات**: پرچم‌های خط فرمان همیشه بر `settings.toml` و `settings.toml` همیشه بر مقادیر پیش‌فرض غلبه دارد. در صورت نبود TTY، حالت‌های تعاملی به‌طور خودکار به خروجی فشرده برمی‌گردند.

### کلیدهای میانبر تعاملی

#### حالت تمام‌صفحه (`yalda-calendar` / `-f`)

| کلید | عملکرد |
| --- | --- |
| `h` / `Left` و `l` / `Right` | جابجایی یک روز (نمای ماه) یا یک ماه (نمای سال) |
| `k` / `Up` و `j` / `Down` | جابجایی یک هفته (نمای ماه) یا یک ردیف (نمای سال) |
| `[` / `PageUp` و `]` / `PageDown` | ماه یا سال قبل / بعد |
| `{` و `}` | سال قبل / بعد |
| `Tab` یا `m` | تغییر تقویم اصلی (جلالی / میلادی) |
| `t` | بازگشت به امروز |
| `1` | نمای ماه |
| `2` یا `y` | نمای سالانه (`Enter` برای باز کردن ماه) |
| `3` یا `u` | نمای رویدادهای ۶۰ روز آینده |
| `g` | پرش سریع به تاریخ |
| `/` | جستجو در رویدادها |
| `c` یا `Enter` (در ترمینال `< 40×16`) | چاپ خروجی فشرده و خروج |
| `q`، `Esc`، `Ctrl+c` | خروج (یا بازگشت به نمای ماه) |

#### حالت تعاملی درون‌خطی (`-i` / `--inline`)

| کلید | عملکرد |
| --- | --- |
| `Left` / `h` / `p` و `Right` / `l` / `n` | ماه قبل / بعد |
| `Up` / `k` و `Down` / `j` | سال قبل / بعد |
| `t` | بازگشت به ماه جاری |
| `Tab` یا `m` | تغییر تقویم اصلی |
| `q`، `Esc`، `Ctrl+c` | خروج و باقی گذاشتن تقویم نهایی در تاریخچه ترمینال |

### مرجع تنظیمات (`settings.toml`)

مسیر فایل: `$XDG_CONFIG_HOME/yalda-calendar/settings.toml` (یا `~/.config/yalda-calendar/settings.toml`). کلیدهای ناشناخته یا مقادیر نامعتبر یک هشدار کوتاه در `stderr` چاپ می‌کنند و فقط همان مورد نادیده گرفته می‌شود:

| کلید | مقادیر مجاز | پیش‌فرض |
| --- | --- | --- |
| `default_mode` | `"compact"`، `"full"` | بر اساس نام دستور (`ycal` یا `yalda-calendar`) |
| `layout` | `"auto"`، `"dual"`، `"merged"`، `"single"` | `"auto"` |
| `primary_calendar` | `"gregorian"`، `"jalali"` | `"gregorian"` |
| `week_start` | `"sunday"`، `"monday"`، `"saturday"` | `"sunday"` (جلالی همیشه شنبه) |
| `show_events` | `true`، `false` | `false` |
| `persian_digits` | `true`، `false` | `false` |
| `theme` | `"pastel-bloom"`، `"pastel-daylight"`، `"high-contrast"` | `"pastel-bloom"` |
| `[theme_overrides]` | `<role> = "#RRGGBB" \| "<ansi>" \| "reset"` | ندارد |

### فایل‌های رویدادها و تست‌ها

فایل‌های پیش‌فرض `data/events/jalali.toml` و `data/events/gregorian.toml` در اولین اجرا در پوشه `events/` مسیر تنظیمات کاربر قرار می‌گیرند و قابل ویرایش هستند. برای بررسی کد و اجرای تست‌ها:

</div>

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```
