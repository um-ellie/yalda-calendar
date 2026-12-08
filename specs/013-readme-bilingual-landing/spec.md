# Feature Specification: Bilingual README Landing Page & Modular Docs

**Feature Branch**: `013-readme-bilingual-landing`  
**Created**: 2026-12-08  
**Status**: Draft  
**Input**: User description: "Redesign the GitHub README of this project (Yalda Calendar) into a short, elegant, professional landing page in two languages (English and Persian), with a lightweight demo animation at the top and an app screenshot below it. Move all long-form content into separate docs files."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Five-Second Landing Page & One-Line Install (Priority: P1)

A first-time visitor opens the GitHub repository page (`README.md`) and immediately sees a calm, uncluttered landing page: a centered header with language switcher (`English | فارسی`), a tidy row of accurate status badges, an auto-playing demo animation, a brief 2–3 sentence explanation, a crisp application screenshot, a concise feature summary (at most 6 items), a single-line install command, a compact quick-start block, and clear links to deeper documentation. Within five seconds, they understand what Yalda Calendar does, see it running, and know how to install it.

**Why this priority**: The primary goal of the redesign is converting the overloaded single-file README into an immediately scannable, trustworthy landing page that drives quick understanding and safe installation.

**Independent Test**: Open `README.md` in a Markdown/GitHub renderer (or inspect structure and links) and verify the exact section order, readable length (1–2 screens), working media embeds, accurate badges, and valid relative links to `docs/` and `README.fa.md`.

**Acceptance Scenarios**:

1. **Given** a visitor opens the repository root on GitHub, **When** `README.md` renders, **Then** the sections appear in the exact required order: centered header (title, one-line tagline, `English | فارسی` switcher) → centered badges (6–8 max) → centered `assets/demo.gif` → short 2–3 sentence "why" paragraph → centered `assets/screenshot.jpg` (displayed around 720 px wide) → concise features (max 6 items, no emoji) → one-line install block with safety note and link → quick-start block (5–8 commands) → links to `docs/` → two-line offline/no-telemetry privacy note → contributing, issues, and license.
2. **Given** a visitor wants to read more about installation, usage, events/themes, or development, **When** they click any documentation link in `README.md`, **Then** it resolves cleanly via a relative path to the corresponding file in `docs/`.
3. **Given** a visitor inspects the badges, **When** comparing each badge against the repository's actual license, workflows, platform support, and release state, **Then** every badge reflects verified facts with no invented claims or broken workflow links.

---

### User Story 2 - Natural Persian Landing Page & Docs (Priority: P2)

A Persian-speaking visitor clicks `فارسی` at the top of `README.md` and lands on `README.fa.md`. They see the exact same calm visual structure (centered header, badges, demo GIF, screenshot) paired with natural, idiomatic Persian prose rendered right-to-left (`<div dir="rtl">`), while all shell commands, flags, file paths, and badges remain left-to-right in English. Links point to Persian documentation where available (`docs/installation.fa.md`, `docs/usage.fa.md`) and clearly note when a linked doc is in English (`docs/events-and-themes.md`, `docs/development.md`).

**Why this priority**: Yalda Calendar serves both Gregorian and Jalali (Solar Hijri) users; providing a first-class, properly formatted RTL Persian landing page and core user docs makes the project welcoming and accessible without sacrificing technical accuracy.

**Independent Test**: Render `README.fa.md`, `docs/installation.fa.md`, and `docs/usage.fa.md` in a GitHub-compatible Markdown viewer and verify RTL text alignment, LTR code blocks/commands/paths, consistent terminology (`تقویم میلادی`, `تقویم جلالی (شمسی)`, `حالت تمام‌صفحه`, `حالت فشرده`), and working relative links.

**Acceptance Scenarios**:

1. **Given** a visitor clicks `فارسی` on `README.md`, **When** `README.fa.md` loads, **Then** it mirrors the exact section order and centered media layout of `README.md`, uses `<div dir="rtl">` blocks with blank lines around Markdown content, and keeps all code blocks, flags, and paths LTR.
2. **Given** a Persian-speaking user follows links from `README.fa.md`, **When** they open installation or usage docs, **Then** they land on `docs/installation.fa.md` and `docs/usage.fa.md`; when they open events/themes or development docs, the link includes a short note indicating the target page is in English.

---

### User Story 3 - Optimized, Privacy-Safe Media Assets (Priority: P2)

The provided source recordings (`assets/source/demo.webm` and `assets/source/screenshot.png` / `.jpg`) are converted and optimized into `assets/demo.gif`, `assets/demo.webm`, and `assets/screenshot.jpg` with all metadata (EXIF, etc.) stripped, file sizes kept lightweight for fast page loads, source files excluded from git tracking if large, and final assets committed. Any personal information visible in the media frames (such as usernames, hostnames, or home paths) is identified and reported to the maintainer without altering the visual content.

**Why this priority**: Lightweight, reliable auto-playing media at the top of the README is essential for the "understand in five seconds" goal, and stripping metadata plus checking for leaked personal info protects maintainer privacy.

**Independent Test**: Inspect `assets/demo.gif`, `assets/demo.webm`, `assets/screenshot.jpg`, and `.gitignore` to verify dimensions, file sizes, zero EXIF/metadata, and git tracking rules.

**Acceptance Scenarios**:

1. **Given** the source media files in `assets/source/`, **When** converted and optimized, **Then** `assets/demo.gif` is at most 800 px wide, 12–15 fps, looping forever, under 5 MB (target under 3 MB); `assets/demo.webm` matches those dimensions at a small file size; and `assets/screenshot.jpg` is at most 1440 px wide, progressive JPEG, under 400 KB.
2. **Given** the final media files in `assets/`, **When** inspected for metadata and git status, **Then** all metadata is stripped, `assets/` output files are tracked by git (not ignored), and `assets/source/` is ignored by `.gitignore`.
3. **Given** frames of the demo and the screenshot are reviewed, **When** any personal information (username, hostname, home path) is visible, **Then** it is reported to the user without editing or cropping the media content.

---

### User Story 4 - Complete Modular Documentation Without Information Loss (Priority: P3)

All detailed content from the previous monolithic README—including installer transparency ("what it does and never does"), manual verified installation (checksums and build provenance), update/uninstall, troubleshooting, full CLI reference, keybindings, settings reference, events/themes, and development/release workflow—is preserved in organized `docs/` files, sanitized of any local machine paths (`/home/...`, `file:///...`) or broken links.

**Why this priority**: Moving long-form content out of the README must not discard any factual documentation, installer transparency guarantees, or developer instructions.

**Independent Test**: Compare all factual sections of the existing `README.md` against the new `docs/` files and verify 100% retention of factual information, zero `/home/...` or `file:///...` links, zero emoji, and accurate alignment with the current CLI `--help`, `install.sh`, and `.github/workflows/release.yml`.

**Acceptance Scenarios**:

1. **Given** the existing `README.md` content, **When** migrated to `docs/installation.md`, `docs/installation.fa.md`, `docs/usage.md`, `docs/usage.fa.md`, `docs/events-and-themes.md`, and `docs/development.md`, **Then** no factual information is lost, and all commands, flags, paths, and behaviors match the actual codebase and scripts.
2. **Given** any file in `docs/` or `README*.md`, **When** scanned for personal paths, broken links, emoji, or prohibited content, **Then** zero `/home/...` or `file:///...` links, zero emoji, and zero religious holidays/ceremonies exist, and the release workflow link uses a relative path to `.github/workflows/release.yml`.

---

### Edge Cases

- What happens if `assets/demo.gif` exceeds 3 MB (or 5 MB) at 800 px width and 15 fps? Step down frame rate, width, or palette color count incrementally until under target size, and document the exact trade-off made.
- What happens if a required media processing tool (e.g., `ffmpeg`, `gifsicle`, `exiftool`, `convert`) is missing on the system? Stop and provide the exact install and run commands rather than skipping optimization or metadata stripping.
- What happens if the source screenshot is `.png` instead of `.jpg` (e.g., `assets/source/screenshot.png`)? Convert from the existing source file to `assets/screenshot.jpg` without altering content.
- How do relative links behave when viewed from the repository root (`README.md`, `README.fa.md`) versus inside `docs/` (`docs/*.md` linking to `../.github/workflows/release.yml` or `../assets/demo.webm`)? Every link must be verified from its own directory context.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: `README.md` MUST be replaced with a concise English landing page following the exact 11-part layout order: centered header (project name, one-line tagline, `English | فارسی` switcher), centered badges (6–8 max, `flat-square` style, harmonized pastel palette, `alt` text on each), centered `assets/demo.gif`, 2–3 sentence "why" paragraph (mentioning Rust, dual Gregorian/Jalali dates, ancient Iranian festivals), centered `assets/screenshot.jpg` (~720 px display width), concise features (max 6 items, bold name + one-line description), single-line install command + safety summary + link, quick-start block (5–8 commands), links to `docs/`, two-line offline/no-telemetry privacy note, and contributing/issues/license links.
- **FR-002**: `README.fa.md` MUST mirror `README.md` in structure, section order, centered media, and LTR code blocks/commands/flags/paths/badges, with natural Persian prose wrapped in `<div dir="rtl">` blocks (with blank lines after `<div dir="rtl">` and before `</div>`) and consistent Persian terminology (`تقویم میلادی`, `تقویم جلالی (شمسی)`, `حالت تمام‌صفحه`, `حالت فشرده`).
- **FR-003**: Long-form documentation MUST be organized into `docs/installation.md`, `docs/installation.fa.md`, `docs/usage.md`, `docs/usage.fa.md`, `docs/events-and-themes.md`, and `docs/development.md`, preserving all factual information from the previous `README.md`.
- **FR-004**: `README.fa.md` MUST link to Persian docs where available (`docs/installation.fa.md`, `docs/usage.fa.md`) and to English docs (`docs/events-and-themes.md`, `docs/development.md`) with a short note that those pages are in English.
- **FR-005**: Media conversion MUST produce `assets/demo.gif` (≤ 800 px wide, original aspect ratio, 12–15 fps, optimized limited palette, infinite loop, target < 3 MB, hard limit < 5 MB), `assets/demo.webm` (same dimensions, small file size), and `assets/screenshot.jpg` (≤ 1440 px wide, progressive JPEG, target < 400 KB) solely from user-provided files in `assets/source/`, with all metadata stripped and meaningful `alt` text in both languages.
- **FR-006**: The maintainer MUST be informed of any personal information (username, hostname, home path) observed in the demo frames or screenshot, without editing or cropping the media content.
- **FR-007**: `.gitignore` MUST ignore `assets/source/` (keeping raw source files untracked) while ensuring `assets/demo.gif`, `assets/demo.webm`, and `assets/screenshot.jpg` are tracked and committed.
- **FR-008**: All documentation and badges MUST be strictly verified against the actual codebase, `--help` output, `Cargo.toml`, `LICENSE`, `install.sh`, and `.github/workflows/`—containing zero emoji, zero religious ceremonies/holidays, zero `dual-cal` references, and zero local machine paths (`/home/...`, `file:///...`).
- **FR-009**: Application source code, installer behavior, release workflow, and license MUST remain unchanged.
- **FR-010**: After completion, README and `.gitignore` hygiene MUST be checked and reported, along with a manual checklist of GitHub repository settings (About description, topics, social preview image).

### Key Entities

- **Landing Page (`README.md`, `README.fa.md`)**: Concise bilingual entry points presenting identity, live demo, screenshot, core features, one-line install, quick start, and navigation to `docs/`.
- **Modular Docs (`docs/*.md`)**: Topic-focused reference files covering installation/security, usage/settings, events/themes, and development/releases.
- **Media Assets (`assets/*`, `assets/source/*`)**: Optimized web-ready visual assets (`demo.gif`, `demo.webm`, `screenshot.jpg`) derived from untracked source captures.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A new visitor can view the header, badges, demo animation, "why" summary, screenshot, features, and install command in order without horizontal scrolling, and read the full `README.md` in approximately 1 minute (1–2 screens).
- **SC-002**: 100% of factual details, CLI flags, keybindings, settings, and installer guarantees from the prior `README.md` are present and verified accurate across `docs/`.
- **SC-003**: `assets/demo.gif` is under 5 MB (target under 3 MB), `assets/screenshot.jpg` is under 400 KB, `assets/demo.webm` is optimized, and 0 bytes of EXIF/personal metadata remain in any committed asset.
- **SC-004**: 100% of internal relative links, image embeds, and workflow links resolve without error from both the repository root and `docs/`.
- **SC-005**: Zero emoji, zero local `/home/...` or `file:///...` paths, and zero prohibited content appear in any README or `docs/` file.

## Assumptions

- The source screenshot on disk is `assets/source/screenshot.png` (rather than `.jpg`), which will be converted into `assets/screenshot.jpg` without altering image content.
- Although the project constitution (Section VII) specifies English for documentation, the user explicitly requested a bilingual Persian landing page (`README.fa.md`) and Persian user guides (`docs/installation.fa.md`, `docs/usage.fa.md`) alongside the primary English documentation.
- Existing `Cargo.toml`, `LICENSE`, `install.sh`, `.github/workflows/`, and binary `--help` outputs are the single source of truth for all documented facts.
