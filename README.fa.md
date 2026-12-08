<div align="center">

# Yalda Calendar

تقویم سریع، آفلاین و دوزبانهٔ میلادی و جلالی (شمسی) در ترمینال، نوشته شده با Rust.

[English](README.md) | **فارسی**

<br />

[![آخرین نسخه](https://img.shields.io/github/v/release/um-ellie/yalda-calendar?style=flat-square&color=f4b8e4&label=release&labelColor=303446)](https://github.com/um-ellie/yalda-calendar/releases/latest)
[![وضعیت ساخت و انتشار](https://img.shields.io/github/actions/workflow/status/um-ellie/yalda-calendar/release.yml?style=flat-square&color=a6d189&label=build&labelColor=303446)](.github/workflows/release.yml)
[![لایسنس MIT](https://img.shields.io/badge/license-MIT-babbf1?style=flat-square&labelColor=303446)](LICENSE)
[![زبان Rust 2021](https://img.shields.io/badge/rust-2021-ef9f76?style=flat-square&labelColor=303446)](Cargo.toml)
[![پلتفرم لینوکس](https://img.shields.io/badge/platform-linux-85c1dc?style=flat-square&labelColor=303446)](docs/installation.fa.md#پلتفرمها-و-شلهای-پشتیبانی‌شده)
[![آفلاین و بدون تله‌متری](https://img.shields.io/badge/offline-no%20telemetry-81c8be?style=flat-square&labelColor=303446)](#حریم-خصوصی)

<br />

<img src="assets/demo.gif" alt="نمایش زندهٔ تقویم یلدا در ترمینال شامل نصب، حالت فشرده و پیمایش تعاملی تمام‌صفحه" width="800" />

<sub>نسخهٔ ویدیویی: <a href="assets/demo.webm">مشاهدهٔ فایل WebM</a> (۲۱۷ کیلوبایت)</sub>

</div>

<br />

<div dir="rtl">

**تقویم یلدا (Yalda Calendar)** با زبان Rust برای کاربرانی ساخته شده است که روزانه با هر دو تقویم میلادی و تقویم جلالی (شمسی) کار می‌کنند. این ابزار تاریخ‌های دو تقویم را به‌صورت کنار هم یا تلفیقی در ترمینال نمایش می‌دهد، تبدیل تاریخ را از سال ۱۹۰۰ تا ۲۱۰۰ میلادی (۱۲۷۹ تا ۱۴۷۹ شمسی) با دقت کامل انجام می‌دهد و جشن‌های باستانی ایران را در کنار مناسبت‌های مدنی نشان می‌دهد.

</div>

<div align="center">

<img src="assets/screenshot.jpg" alt="نمای حالت فشردهٔ تقویم یلدا برای دسامبر ۲۰۲۶ و آذر تا دی ۱۴۰۵ همراه با رویدادهای پیش‌رو" width="720" />

</div>

---

<div dir="rtl">

## ویژگی‌ها

| ویژگی | توضیح |
| --- | --- |
| **تبدیل دقیق دو تقویم** | تبدیل دوسویه و دقیق تقویم میلادی و تقویم جلالی (شمسی) در بازهٔ `1900–2100` میلادی (`1279–1479` شمسی) با سال‌های کبیسه. |
| **حالت فشرده (`ycal`)** | چاپ سریع تقویم در خروجی ترمینال با چیدمان‌های `dual`، `merged` و `single` متناسب با عرض صفحه. |
| **حالت تمام‌صفحه (`yalda-calendar`)** | رابط کاربری تعاملی شامل نمای ماه، نمای سال، رویدادهای ۶۰ روز آینده، پرش سریع (`g`) و جست‌وجو (`/`). |
| **حالت تعاملی خطی** | پیمایش ماه‌ها و سال‌ها در ۱۰ تا ۱۲ خط از اسکرول‌بک عادی ترمینال با پرچم `-i` / `--inline`. |
| **رویدادهای فرهنگی و مدنی** | جشن‌های باستانی ایران (نوروز، یلدا، مهرگان، تیرگان، سده) و تعطیلات مدنی در فایل‌های قابل ویرایش TOML. |
| **تم‌های پاستلی** | تم‌های داخلی `pastel-bloom`، `pastel-daylight` و `high-contrast` با پشتیبانی کامل از `NO_COLOR`. |

---

## نصب

</div>

```sh
curl -fsSL https://github.com/um-ellie/yalda-calendar/releases/latest/download/install.sh | sh
```

<div dir="rtl">

اسکریپت نصب پیش از هر تغییری برنامهٔ کامل خود را نمایش می‌دهد، چک‌سام‌های SHA-256 را بررسی می‌کند، هرگز از `root` یا `sudo` استفاده نمی‌کند و پیش از ویرایش فایل‌های شل از شما اجازه می‌گیرد. برای گزینه‌های پیش‌نمایش، نصب دستی، به‌روزرسانی و حذف، [راهنمای نصب](docs/installation.fa.md) را ببینید.

---

## شروع سریع

</div>

```sh
ycal                 # Compact calendar for this month
ycal -3e             # 3-month compact view with events
ycal -j azar 1405    # Jump to Azar 1405 with Jalali primary
ycal -i              # Inline interactive mode in terminal scrollback
yalda-calendar       # Full-screen interactive TUI
ycal events --days 14 --json   # Upcoming events in JSON
ycal convert -j 1405-09-16     # Convert Jalali date to Gregorian
```

<div dir="rtl">

---

## مستندات

- [راهنمای نصب](docs/installation.fa.md) — گزینه‌های نصب‌کننده، تضمین‌های شفافیت، نصب دستی با بررسی چک‌سام، به‌روزرسانی و حذف.
- [راهنمای استفاده و تنظیمات](docs/usage.fa.md) — مرجع کامل دستورهای خط فرمان، میانبرهای صفحه‌کلید، حالت‌های نمایش و فایل `settings.toml`.
- [رویدادها و تم‌ها](docs/events-and-themes.md) *(این صفحه به زبان انگلیسی است)* — ویرایش فایل‌های رویداد TOML، پالت‌های رنگی و `NO_COLOR`.
- [توسعه و ساخت](docs/development.md) *(این صفحه به زبان انگلیسی است)* — ساخت از سورس، اجرای تست‌ها، ساختار پروژه و روند انتشار نسخه.

---

## حریم خصوصی

برنامه‌های `yalda-calendar` و `ycal` به‌صورت ۱۰۰٪ آفلاین و بدون هیچ دسترسی شبکه، تله‌متری یا حساب کاربری اجرا می‌شوند.
اسکریپت نصب تنها آرشیو نسخهٔ درخواستی و فایل `SHA256SUMS` را از طریق HTTPS از GitHub Releases دریافت می‌کند.

---

## مشارکت و لایسنس

گزارش خطاها و پیشنهادها در [GitHub Issues](https://github.com/um-ellie/yalda-calendar/issues) با آغوش باز پذیرفته می‌شود.
این پروژه تحت [لایسنس MIT](LICENSE) منتشر شده است.

</div>
