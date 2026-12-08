# Contract: Bilingual Landing Page & Documentation Structure

**Feature**: `013-readme-bilingual-landing`  
**Date**: 2026-12-08

## 1. Landing Page Section Order (`README.md` & `README.fa.md`)

Both files MUST present these 11 sections in exact order:
1. **Centered Header**: Project name (`Yalda Calendar`), one-line tagline, and `English | فارسی` language switcher.
2. **Centered Badges**: 6–8 `shields.io` badges (`style=flat-square`) in a harmonized pastel palette with `alt` text on each, representing verified facts only (latest release, license `MIT`, release workflow `.github/workflows/release.yml`, Rust, Linux, offline/no-telemetry).
3. **Demo GIF**: Centered `assets/demo.gif` directly under badges, with language-appropriate `alt` text (and optional small link to `assets/demo.webm` if helpful).
4. **Why Paragraph**: 2–3 concise sentences mentioning Rust, dual Gregorian and Jalali dates, and ancient Iranian festivals.
5. **Screenshot**: Centered `assets/screenshot.jpg` at ~720 px display width (`width="720"`), with language-appropriate `alt` text.
6. **Features**: Compact 2-column table or list with bold name + one-line description, at most 6 items, zero emoji.
7. **Install**: Single one-line `curl ... | sh` command in a code block, plus one line summarizing transparency (shows plan, verifies checksums, never uses root/sudo, asks before shell edits) and linking to `docs/installation.md` (or `docs/installation.fa.md`).
8. **Quick Start**: Single code block with 5–8 of the most useful commands (`yalda-calendar`, `ycal`, etc.).
9. **Documentation Links**: Relative links to usage, events & themes, installation, and development docs. In `README.fa.md`, link to `docs/installation.fa.md` and `docs/usage.fa.md`, and note `(به انگلیسی)` for `docs/events-and-themes.md` and `docs/development.md`.
10. **Privacy Note**: Two lines stating 100% offline operation and zero telemetry.
11. **Contributing, Issues & License**: Links to GitHub issues/PRs and `LICENSE` (MIT).

## 2. Accuracy & Content Constraints

- Zero emoji anywhere in `README.md`, `README.fa.md`, or `docs/*.md`.
- Zero religious ceremonies or religious holidays; Jalali examples use ancient Iranian festivals only (Nowruz, Yalda, Mehregan, etc.).
- Zero `/home/...` or `file:///...` links; all internal links use relative paths valid from the file's directory.
- Every CLI flag, keybinding, setting key, path, and installer behavior MUST match the actual source code, `--help` output, `install.sh`, and `.github/workflows/release.yml`.
