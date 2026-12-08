---

description: "Task list for bilingual README landing page and modular documentation"
---

# Tasks: Bilingual README Landing Page & Modular Docs

**Input**: Design documents from `/specs/013-readme-bilingual-landing/`
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `contracts/landing-page-contract.md`, `quickstart.md`

**Tests**: Validation checks are included in the Polish phase per `quickstart.md` (no application source code tests needed as Rust source is out of scope).

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (`US1`, `US2`, `US3`, `US4`)
- Exact file paths are included in every task description.

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Prepare directory structure and git tracking rules before media conversion and documentation migration.

- [X] T001 Create `docs/` directory at repository root (`docs/`)
- [X] T002 Update `.gitignore` to ignore `assets/source/` while ensuring `assets/demo.gif`, `assets/demo.webm`, and `assets/screenshot.jpg` remain tracked

---

## Phase 2: Foundational (Source-of-Truth Verification)

**Purpose**: Extract and verify all factual details from the codebase, CLI, installer, license, and workflows before writing any documentation.

**CRITICAL**: No documentation writing can begin until all facts are verified against the live repository.

- [X] T003 [P] Capture current `README.md` full contents as migration baseline (`README.md`)
- [X] T004 [P] Run `cargo run --quiet -- --help` and `cargo run --quiet --bin ycal -- --help` to verify exact CLI flags, subcommands, and descriptions (`src/main.rs`, `src/bin/ycal.rs`)
- [X] T005 [P] Inspect `install.sh`, `LICENSE`, `Cargo.toml`, and `.github/workflows/release.yml` to verify installer options, checksum/provenance flow, license text, and release targets

**Checkpoint**: All factual references verified — documentation and media tasks can proceed.

---

## Phase 3: User Story 1 - Five-Second Landing Page & One-Line Install (Priority: P1) 🎯 MVP

**Goal**: Replace `README.md` with a concise, calm English landing page following the exact 11-section layout contract.

**Independent Test**: Render `README.md` and verify all 11 sections appear in order, badges are accurate, relative links to `README.fa.md` and `docs/*.md` resolve, and no emoji or local paths appear.

### Implementation for User Story 1

- [X] T006 [US1] Author concise English landing page in `README.md` following all 11 ordered sections in `specs/013-readme-bilingual-landing/contracts/landing-page-contract.md` and `data-model.md` (`Landing Page` entity), including `English | فارسی` switcher, 6–8 `flat-square` pastel badges, centered `assets/demo.gif` and `assets/screenshot.jpg` (`width="720"`), ≤6 features without emoji, one-line install block, 5–8 quick-start commands, `docs/` links, 2-line offline/no-telemetry note, and contributing/issues/license links

**Checkpoint**: `README.md` landing page is complete (image rendering verified once US3 assets are generated).

---

## Phase 4: User Story 2 - Natural Persian Landing Page & Docs (Priority: P2)

**Goal**: Create `README.fa.md`, `docs/installation.fa.md`, and `docs/usage.fa.md` with natural Persian RTL prose, LTR code/commands/paths, and consistent terminology.

**Independent Test**: Render `README.fa.md`, `docs/installation.fa.md`, and `docs/usage.fa.md` and verify `<div dir="rtl">` blocks render RTL prose with blank lines around Markdown, code blocks remain LTR, terminology matches (`تقویم میلادی`, `تقویم جلالی (شمسی)`, `حالت تمام‌صفحه`, `حالت فشرده`), and links resolve properly.

### Implementation for User Story 2

- [X] T007 [P] [US2] Author Persian landing page in `README.fa.md` mirroring the 11-section layout of `README.md` with `<div dir="rtl">` prose blocks, LTR code/paths/badges, Persian `alt` text, links to `docs/installation.fa.md` and `docs/usage.fa.md`, and English-noted links to `docs/events-and-themes.md` and `docs/development.md`
- [X] T008 [P] [US2] Author Persian installation guide in `docs/installation.fa.md` covering installer options, what it does/never does, output walkthrough, manual verified install (checksums & provenance), update, uninstall, supported platforms/shells, and troubleshooting
- [X] T009 [P] [US2] Author Persian usage guide in `docs/usage.fa.md` covering full CLI reference, keybindings, compact, full-screen, and inline modes, and settings file reference

**Checkpoint**: All Persian landing and documentation files are complete and consistent.

---

## Phase 5: User Story 3 - Optimized, Privacy-Safe Media Assets (Priority: P2)

**Goal**: Convert `assets/source/demo.webm` and `assets/source/screenshot.png` into metadata-stripped `assets/demo.gif`, `assets/demo.webm`, and `assets/screenshot.jpg`, and inspect frames/screenshot for any personal information.

**Independent Test**: Verify file sizes (`demo.gif` < 5 MB / target < 3 MB, `screenshot.jpg` < 400 KB), dimensions (`demo.*` ≤ 800 px wide, `screenshot.jpg` ≤ 1440 px wide), progressive JPEG, infinite GIF loop, zero metadata, and complete PII inspection report.

### Implementation for User Story 3

- [X] T010 [P] [US3] Convert `assets/source/demo.webm` into `assets/demo.gif` (≤800 px wide, 12–15 fps, optimized palette, infinite loop, `-map_metadata -1`, target <3 MB / max 5 MB) using `ffmpeg`
- [X] T011 [P] [US3] Convert `assets/source/demo.webm` into optimized `assets/demo.webm` (≤800 px wide, VP9, `-an -map_metadata -1`) using `ffmpeg`
- [X] T012 [P] [US3] Convert `assets/source/screenshot.png` into progressive `assets/screenshot.jpg` (788x572, `-strip -interlace Plane`, <400 KB) using `magick`
- [X] T013 [US3] Extract sample frames from `assets/source/demo.webm` (into `/tmp` or scratch, not repo) and visually inspect both demo frames and `assets/source/screenshot.png` to report any visible personal info (username, hostname, home path) without editing content

**Checkpoint**: All 3 final media assets exist in `assets/` with zero metadata and PII inspection complete.

---

## Phase 6: User Story 4 - Complete Modular Documentation Without Information Loss (Priority: P3)

**Goal**: Move all long-form English documentation from the old `README.md` into `docs/installation.md`, `docs/usage.md`, `docs/events-and-themes.md`, and `docs/development.md` with zero information loss and zero local/broken links.

**Independent Test**: Compare migrated `docs/*.md` against the old `README.md` baseline and verify 100% factual retention, zero `/home/` or `file:///...` links, zero emoji, zero religious content, and working relative links (including `../.github/workflows/release.yml`).

### Implementation for User Story 4

- [X] T014 [P] [US4] Author English installation guide in `docs/installation.md` preserving all installer options, "what it does and never does" table, output walkthrough, manual verified install (checksum & provenance), update, uninstall, supported platforms/shells, and troubleshooting
- [X] T015 [P] [US4] Author English usage guide in `docs/usage.md` preserving full CLI reference, keybindings, compact, full-screen, and inline modes, and settings file reference
- [X] T016 [P] [US4] Author events and themes guide in `docs/events-and-themes.md` preserving event data file format, custom events, ancient Iranian festivals examples only, pastel theme system, and `NO_COLOR` support
- [X] T017 [P] [US4] Author development guide in `docs/development.md` preserving build, test, project layout, and release process with relative link to `../.github/workflows/release.yml`

**Checkpoint**: All 4 English docs files are complete and verified against the baseline.

---

## Phase 7: Polish & Cross-Cutting Concerns

**Purpose**: Validate all links, media constraints, metadata stripping, `.gitignore` hygiene, and prepare final maintainer reports.

- [X] T018 Run `specs/013-readme-bilingual-landing/quickstart.md` validation commands to verify media dimensions, sizes, metadata absence, `.gitignore` rules, and zero `/home/`, `file:///`, `dual-cal`, or emoji occurrences across `README.md`, `README.fa.md`, and `docs/`
- [X] T019 Verify all relative links in `README.md`, `README.fa.md`, and `docs/*.md` resolve to existing files in the repository
- [X] T020 Prepare final report including: media trade-offs (if any), PII visual inspection findings, README & `.gitignore` constitution check result, and manual GitHub repository settings checklist (About description, topics, social preview image)

---

## Dependencies & Execution Order

- **Phase 1 (Setup)** → **Phase 2 (Foundational)** → **Phases 3, 4, 5, 6** can proceed in parallel once Phase 2 is complete (with US1 visual verification depending on US3 media generation).
- **Phase 7 (Polish)** runs after Phases 3–6 are complete.

### Parallel Opportunities

- `T003`, `T004`, `T005` in Phase 2 can run in parallel.
- `T007`, `T008`, `T009` (Persian docs), `T010`, `T011`, `T012` (media conversions), and `T014`, `T015`, `T016`, `T017` (English docs) can all run in parallel across their respective files.
