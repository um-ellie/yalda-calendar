# Data Model: Documentation & Media Artifacts

**Feature**: `013-readme-bilingual-landing`  
**Date**: 2026-12-08

## Entities

### 1. Landing Page (`README.md`, `README.fa.md`)
- **Attributes**:
  - Language (`en` | `fa`)
  - Text direction (`ltr` | `rtl` prose wrappers)
  - 11 ordered sections (header + switcher, badges, demo GIF, "why" summary, screenshot, features ≤6, install block, quick-start 5–8 commands, docs links, privacy note, contributing/issues/license)
- **Relationships**:
  - Links reciprocally via `English | فارسی`
  - Embeds `assets/demo.gif` and `assets/screenshot.jpg`
  - Links to `docs/*.md` (or `docs/*.fa.md` where available)

### 2. Modular Documentation (`docs/*.md`)
- **`docs/installation.md` & `docs/installation.fa.md`**:
  - Installer one-liner, installer flags/options, "what it does and never does" table, installer output walkthrough, manual verified install (SHA-256 checksums + GitHub build provenance), update, uninstall, supported platforms/shells, troubleshooting.
- **`docs/usage.md` & `docs/usage.fa.md`**:
  - Full CLI reference (`yalda-calendar`, `ycal`, flags, date/range arguments), keybindings, compact/full-screen/inline modes, settings file (`~/.config/yalda-calendar/settings.toml`) reference.
- **`docs/events-and-themes.md`**:
  - Shipped event files, custom user events format, ancient Iranian festivals policy, pastel theme system, terminal color degradation, `NO_COLOR`.
- **`docs/development.md`**:
  - Build/test commands (`cargo build`, `cargo test`, `cargo clippy`, `cargo fmt`), repository layout, release workflow (relative link `../.github/workflows/release.yml`).

### 3. Media Assets (`assets/`)
- **`assets/source/demo.webm`, `assets/source/screenshot.png`**: Raw user captures, gitignored via `.gitignore`.
- **`assets/demo.gif`**: ≤ 800 px wide, 12–15 fps, infinite loop, < 3 MB (max 5 MB), metadata stripped, git-tracked.
- **`assets/demo.webm`**: ≤ 800 px wide, optimized VP9, metadata stripped, git-tracked.
- **`assets/screenshot.jpg`**: ≤ 1440 px wide (788x572), progressive JPEG, < 400 KB, metadata stripped, git-tracked.
