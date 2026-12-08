[English](installation.md) | **فارسی** · [بازگشت به صفحهٔ اصلی](../README.fa.md)

<div dir="rtl">

# راهنمای نصب

با یک دستور می‌توانید هر دو برنامهٔ `yalda-calendar` و `ycal` را در پوشهٔ باینری کاربر (`~/.local/bin` یا `$XDG_BIN_HOME`) و صفحات راهنمای `man` را در `~/.local/share/man/man1` نصب کنید:

</div>

```sh
curl -fsSL https://github.com/um-ellie/yalda-calendar/releases/latest/download/install.sh | sh
```

<div dir="rtl">

## بررسی اسکریپت پیش از اجرا

اگر ترجیح می‌دهید ابتدا کد نصب‌کننده را بخوانید و سپس با گزینه‌های دلخواه اجرا کنید:

</div>

```sh
# 1. Download the installer without running it
curl -fsSL https://github.com/um-ellie/yalda-calendar/releases/latest/download/install.sh -o install.sh

# 2. Read it at your own pace
less install.sh

# 3. Run it (or preview first with: sh install.sh --dry-run)
sh install.sh
```

<div dir="rtl">

## نصب‌کننده چه کارهایی انجام می‌دهد و چه کارهایی هرگز انجام نمی‌دهد

**کارهایی که انجام می‌دهد:**
- سیستم‌عامل و معماری پردازنده را بررسی می‌کند و پیش از هر نصبی چک‌سام SHA-256 آرشیو را راستی‌آزمایی می‌کند.
- پیش از ایجاد هر تغییری در سیستم، برنامهٔ کامل خود را نمایش می‌دهد.
- باینری‌های `yalda-calendar` و `ycal` را به‌صورت اتمیک در `${XDG_BIN_HOME:-$HOME/.local/bin}` و صفحات راهنمای `man` (`ycal.1` و `yalda-calendar.1`) را در `${XDG_DATA_HOME:-$HOME/.local/share}/man/man1` قرار می‌دهد (برای نصب سیستمی، مسیر استاندارد `/usr/local/share/man/man1` است).
- پیش از پیشنهاد ویرایش فایل شل، بررسی می‌کند که آیا `PATH` فعلی یا یک نشست تازهٔ شل شما از پیش `yalda-calendar` را پیدا می‌کند یا نه.
- دسترسی به ترمینال را از طریق `/dev/tty` بررسی می‌کند و پیش از افزودن مسیر به **انتهای** `PATH` (پس از تهیهٔ نسخهٔ پشتیبان زمان‌دار) از شما اجازه می‌گیرد. اگر ترمینالی در دسترس نباشد و `--yes` هم نداده باشید، باینری‌ها را بدون دست زدن به فایل‌های شل نصب می‌کند و دستورهای دستی را چاپ می‌کند.
- پس از ویرایش فایل شل، یکتایی نشانگر و نحو شل (`bash -n`، `zsh -n`، `fish --no-execute`، `sh -n`) را بررسی می‌کند و در صورت خطا نسخهٔ پشتیبان را خودکار بازمی‌گرداند.
- فهرست فایل‌های نصب‌شده و تغییرات را در `${XDG_DATA_HOME:-$HOME/.local/share}/yalda-calendar/install-manifest.tsv` ثبت می‌کند تا `--setup-path`، `--status` و `--uninstall` دقیقاً بدانند چه چیزهایی متعلق به تقویم یلدا است.

**کارهایی که هرگز انجام نمی‌دهد:**
- هرگز از `root` یا `sudo` استفاده نمی‌کند و در صورت اجرا با `root` متوقف می‌شود.
- هیچ تله‌متری، آمار یا داده‌ای را از دستگاه شما ارسال نمی‌کند.
- به هیچ فایلی خارج از برنامهٔ نمایش‌داده‌شده دست نمی‌زند.
- اگر دستور `ycal` دیگری از قبل روی سیستم شما باشد، روی آن نمی‌نویسد.
- تنظیمات و داده‌های رویداد شما را حذف نمی‌کند، مگر اینکه `--uninstall --purge` را اجرا و به‌صورت تعاملی تأیید کنید.

## هنگام اجرا چه می‌بینید

۱. **برنامهٔ نصب (The Plan)**: پیش از دست زدن به هر فایلی، نسخهٔ هدف، آدرس دانلود، چک‌سام SHA-256 مورد انتظار، پوشهٔ مقصد، فایل‌های دقیق قابل ایجاد و خطوط پیشنهادی `PATH` را چاپ می‌کند.
۲. **بررسی پیش از ویرایش و پرسش اجازه**: اگر پوشهٔ نصب در `PATH` نباشد، یک نشست تازهٔ شل را آزمایش می‌کند. در صورت نیاز و در دسترس بودن ترمینال، `[y/N]` می‌پرسد. اگر مخالفت کنید یا ترمینال در دسترس نباشد، باینری‌ها همچنان نصب می‌شوند و مراحل دستی به همراه `--setup-path` نمایش داده می‌شوند.
۳. **راستی‌آزمایی و خلاصه**: ویرایش شل بررسی نحوی می‌شود و در خلاصهٔ پایانی دستور `export` برای استفادهٔ فوری در همین ترمینال چاپ می‌شود.

## گزینه‌های نصب‌کننده

| گزینه | توضیح |
| --- | --- |
| `--dry-run` | چاپ برنامهٔ کامل بدون ایجاد هیچ تغییری در فایل‌ها |
| `--yes` | پذیرش خودکار ویرایش `PATH` شل بدون پرسش (تأیید `--purge` را دور نمی‌زند) |
| `--no-modify-path` | نصب باینری‌ها بدون ویرایش هیچ فایل راه‌اندازی شل |
| `--setup-path` | اجرای تنها مرحلهٔ تنظیم `PATH` برای نصب موجود بر اساس مانیفست |
| `--version <tag>` | نصب یک تگ مشخص (مثلاً `v1.1.0`)؛ اجازهٔ بازگشت به نسخهٔ قبل را نیز می‌دهد |
| `--shell <name>` | تعیین دستی شل (`bash`، `zsh`، `fish` یا `sh`) |
| `--status` | نمایش نسخهٔ نصب‌شده، مسیر باینری‌ها و فایل‌های ویرایش‌شده همراه با مسیر پشتیبان |
| `--uninstall` | حذف باینری‌ها، بلوک‌های `PATH` و مانیفست نصب |
| `--purge` | همراه با `--uninstall` برای حذف تنظیمات و داده‌های کاربر پس از تأیید صریح |
| `--help` | نمایش راهنمای نصب‌کننده و خروج |

## پلتفرم‌ها و شل‌های پشتیبانی‌شده

- **پلتفرم‌ها**: لینوکس `x86_64` و لینوکس `aarch64` (باینری‌های استاتیک `musl`).
- **شل‌ها**:
  - `bash`: فایل `~/.bashrc` (یا `~/.bash_profile` در نبود `~/.bashrc`)
  - `zsh`: فایل `${ZDOTDIR:-$HOME}/.zshrc`
  - `fish`: فایل `${XDG_CONFIG_HOME:-$HOME/.config}/fish/conf.d/yalda-calendar.fish`
  - سایر شل‌ها: `~/.profile`

## نصب دستی و راستی‌آزمایی بدون اسکریپت

</div>

```sh
# 1. Download the archive for your architecture and SHA256SUMS
TAG="v1.1.0"
TARGET="x86_64-unknown-linux-musl"   # or aarch64-unknown-linux-musl
ARCHIVE="yalda-calendar-${TAG}-${TARGET}.tar.gz"
BASE="https://github.com/um-ellie/yalda-calendar/releases/download/${TAG}"

curl -fsSLO "${BASE}/${ARCHIVE}"
curl -fsSLO "${BASE}/SHA256SUMS"

# 2. Verify the SHA-256 checksum
sha256sum -c SHA256SUMS --ignore-missing

# 3. Verify GitHub build provenance with the GitHub CLI (optional but recommended)
gh attestation verify "${ARCHIVE}" --repo um-ellie/yalda-calendar

# 4. Extract and place the binaries into ~/.local/bin
mkdir -p ~/.local/bin
tar -xzf "${ARCHIVE}" yalda-calendar ycal
mv yalda-calendar ycal ~/.local/bin/
chmod +x ~/.local/bin/yalda-calendar ~/.local/bin/ycal
```

<div dir="rtl">

## به‌روزرسانی و حذف

برای **به‌روزرسانی** کافی است نصب‌کننده را دوباره اجرا کنید. نسخهٔ قبلی و جدید را گزارش می‌دهد و از بازگشت ناخواسته به نسخهٔ قدیمی جلوگیری می‌کند:

</div>

```sh
curl -fsSL https://github.com/um-ellie/yalda-calendar/releases/latest/download/install.sh | sh
```

<div dir="rtl">

برای **حذف کامل** باینری‌ها و بلوک‌های `PATH` (بدون دست زدن به تنظیمات و رویدادهای شخصی):

</div>

```sh
curl -fsSL https://github.com/um-ellie/yalda-calendar/releases/latest/download/install.sh | sh -s -- --uninstall
```

<div dir="rtl">

برای حذف تنظیمات (`${XDG_CONFIG_HOME:-$HOME/.config}/yalda-calendar`) و داده‌های شخصی (`${XDG_DATA_HOME:-$HOME/.local/share}/yalda-calendar`) نیز پرچم `--purge` را اضافه کنید (همیشه تأیید تعاملی می‌خواهد):

</div>

```sh
curl -fsSL https://github.com/um-ellie/yalda-calendar/releases/latest/download/install.sh | sh -s -- --uninstall --purge
```

<div dir="rtl">

## عیب‌یابی

- **خطای `command not found` پس از نصب**: ترمینالی که از قبل باز بوده تغییرات فایل شل را نمی‌بیند؛ یک ترمینال جدید باز کنید، فایل شل را `source` کنید، یا موقتاً دستور `export PATH="$PATH:${XDG_BIN_HOME:-$HOME/.local/bin}"` را اجرا کنید. همچنین می‌توانید بعداً با `--setup-path` تنظیم `PATH` را انجام دهید.
- **تداخل نام با `ycal`**: اگر از قبل برنامهٔ دیگری با نام `ycal` روی سیستم شما وجود داشته باشد، نصب‌کننده به آن دست نمی‌زند و فقط `yalda-calendar` را نصب می‌کند.
- **مدیریت فایل‌های شل با ابزارهای dotfiles (مانند chezmoi، stow، Nix)**: با پرچم `--no-modify-path` نصب کنید و مسیر را خودتان در منبع dotfiles اضافه کنید.
- **پیدا کردن نسخه‌های پشتیبان**: پیش از ویرایش هر فایل شل، یک کپی زمان‌دار کنار همان فایل ساخته می‌شود (مثلاً `~/.bashrc.bak.20261208163000`). دستور `sh install.sh --status` فهرست فایل‌ها و پشتیبان‌ها را نمایش می‌دهد.

</div>
