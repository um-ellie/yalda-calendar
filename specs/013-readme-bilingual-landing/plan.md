# Implementation Plan: Bilingual README Landing Page & Modular Docs

**Branch**: `013-readme-bilingual-landing` | **Date**: 2026-12-08 | **Spec**: [spec.md](file:///home/ellie/Documents/Projects/yalda-calendar/specs/013-readme-bilingual-landing/spec.md)  
**Input**: Feature specification from `/specs/013-readme-bilingual-landing/spec.md`

## Summary

Redesign the monolithic `README.md` into a concise, calm, bilingual (`README.md` + `README.fa.md`) GitHub landing page, move all long-form documentation into structured files under `docs/` (`installation.md`, `installation.fa.md`, `usage.md`, `usage.fa.md`, `events-and-themes.md`, `development.md`), and convert the user-supplied `assets/source/demo.webm` and `assets/source/screenshot.png` into metadata-stripped, web-optimized `assets/demo.gif`, `assets/demo.webm`, and `assets/screenshot.jpg` while keeping `assets/source/` untracked in `.gitignore`.

## Technical Context

**Language/Version**: Markdown (GitHub Flavored Markdown + HTML `<div align="center">` / `<div dir="rtl">` layout blocks); Rust 2021 edition codebase (`yalda-calendar` v1.1.0) is read-only reference.  
**Primary Dependencies**: `ffmpeg` 7.1.6 & `ffprobe` 7.1.6 (GIF/WebM transcoding, palette optimization, metadata stripping), ImageMagick 7.1.1-43 `magick` / `identify` (progressive JPEG conversion, EXIF/metadata stripping & verification).  
**Storage**: Static repository files (`README.md`, `README.fa.md`, `docs/*.md`, `assets/*`, `.gitignore`).  
**Testing**: Automated/scripted validation of file sizes, dimensions, metadata absence (`ffprobe`/`identify`), relative link resolution, zero-emoji & zero-`/home/` path checks, and `.gitignore` tracking verification.  
**Target Platform**: GitHub repository web UI (desktop and mobile viewports, LTR and RTL rendering).  
**Project Type**: Documentation & media asset pipeline (zero Rust source/installer/workflow changes).  
**Performance Goals**: `assets/demo.gif` < 3 MB (hard cap 5 MB); `assets/screenshot.jpg` < 400 KB; `README.md` readable in ~1 minute (1–2 screens).  
**Constraints**: No source code, installer, workflow, or license edits; no synthetic/cropped/edited media content; no emoji; no religious holidays/ceremonies; no `dual-cal` references; no local `/home/` or `file:///...` paths.  
**Scale/Scope**: 2 root landing pages (`README.md`, `README.fa.md`), 6 docs files in `docs/`, 3 optimized media files in `assets/`, and `.gitignore` update.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **I. Language and Platform**: PASS — Documentation accurately reflects Rust `yalda-calendar` + `ycal`, Linux-first Unix-like support, offline/no-telemetry operation, and zero `dual-cal` references.
- **II. Date Correctness**: PASS — Existing date range limits (1900–2100 Gregorian / ~1279–1479 Jalali) and anchor/conversion notes from the old README are preserved in `docs/usage.md` and `docs/usage.fa.md`.
- **III. Content Policy**: PASS — Zero Islamic religious holidays, mourning days, or lunar Hijri references; examples use only ancient Iranian festivals (Nowruz, Yalda, Mehregan, etc.).
- **VII. Project Language**: JUSTIFIED EXCEPTION — Constitution Section VII specifies English for documentation, whereas the user explicitly requested a bilingual Persian landing page (`README.fa.md`) and Persian user guides (`docs/installation.fa.md`, `docs/usage.fa.md`) alongside the primary English `README.md` and `docs/*.md`. All code comments, shell commands, and primary docs remain in English.
- **X. Documentation and Repository Hygiene**: PASS — `README.md`, `docs/`, and `.gitignore` are updated together, verified against `--help`, `Cargo.toml`, `LICENSE`, `install.sh`, and `.github/workflows/release.yml`, and explicitly reported upon completion.
- **XI. Respect for the User in Everything We Ship**: PASS — All installer transparency guarantees ("what it does and never does", checksums, provenance, dry-run, no `root`/`sudo`, consent before shell edits, uninstall) are preserved in `docs/installation.md` and `docs/installation.fa.md`.

## Project Structure

### Documentation (this feature)

```text
specs/013-readme-bilingual-landing/
├── plan.md              # This file (/speckit-plan command output)
├── research.md          # Phase 0 output
├── data-model.md        # Phase 1 output
├── quickstart.md        # Phase 1 output
├── contracts/           # Phase 1 output
│   └── landing-page-contract.md
└── tasks.md             # Phase 2 output (/speckit-tasks command)
```

### Repository Target Layout

```text
.
├── .gitignore                 # Ignore assets/source/, keep assets/{demo.gif,demo.webm,screenshot.jpg} tracked
├── README.md                  # Concise English landing page
├── README.fa.md               # Concise Persian landing page (RTL prose, LTR code/paths)
├── assets/
│   ├── source/                # Untracked raw captures (demo.webm, screenshot.png)
│   ├── demo.gif               # <=800px wide, 12-15fps, infinite loop, <3MB (max 5MB), no metadata
│   ├── demo.webm              # <=800px wide, optimized VP9, no metadata
│   └── screenshot.jpg         # <=1440px wide (788x572 source, no upscaling), progressive JPEG, <400KB, no metadata
└── docs/
    ├── installation.md        # Installer options, what it does/never does, walkthrough, verified manual install, update, uninstall, troubleshooting
    ├── installation.fa.md     # Persian translation of installation guide
    ├── usage.md               # Full CLI reference, keybindings, modes, settings reference
    ├── usage.fa.md            # Persian translation of usage guide
    ├── events-and-themes.md   # Events data format, custom events, pastel theme & NO_COLOR
    └── development.md         # Build, test, project layout, release process (relative link to ../.github/workflows/release.yml)
```

**Structure Decision**: Keep root clean with only `README.md` and `README.fa.md`, isolate all raw captures in `assets/source/` (gitignored), place web-ready media in `assets/`, and organize long-form documentation in `docs/` by user lifecycle (`installation`, `usage`, `events-and-themes`, `development`).

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|-------------------------------------|
| Bilingual Persian docs (`README.fa.md`, `docs/*.fa.md`) vs. Constitution VII (English-only docs) | Explicitly requested by the user for Persian-speaking Jalali calendar users | English-only docs would not fulfill the core bilingual landing page requirement |
