# Tasks: Pastel Theme System & Signature Visual Design

**Input**: Design documents from `/specs/004-pastel-theme-system/`
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `contracts/theme-settings.md`, `quickstart.md`

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., `US1`, `US2`, `US3`)
- Include exact file paths in descriptions

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Create the `src/theme/` module skeleton and wire it into the crate.

- [X] T001 Create `src/theme/mod.rs` and expose `pub mod theme;` in `src/lib.rs`
- [X] T002 [P] Create empty module stubs `src/theme/color.rs`, `src/theme/palette.rs`, and `src/theme/settings.rs` and declare them in `src/theme/mod.rs`

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core color types, capability detection, central `Theme` struct, and `ResolvedTheme` resolution needed by all user stories.

**⚠️ CRITICAL**: No user story work can begin until this phase is complete.

- [X] T003 Implement `ColorCapability` (`Truecolor`, `Color256`, `Color16`, `Monochrome`) and `ThemeColor` (`ThemeColor.rgb`, `ThemeColor.ansi16`, `ThemeColor.reset` per `data-model.md`) with `to_ratatui_color(ColorCapability)` in `src/theme/color.rs`
- [X] T004 [P] Implement `ThemeId`, `Theme` (all semantic color roles plus `Theme.jalali_seasons` and `Theme.month_accents` per `data-model.md`), and `ResolvedTheme` (pre-resolved `Style` fields + `month_accent` helper) in `src/theme/mod.rs`
- [X] T005 Implement RGB-to-xterm-256 and RGB-to-ANSI-16 quantization helpers and `#RRGGBB` / named-color parsing in `src/theme/color.rs`

**Checkpoint**: Foundation ready — `Theme`, `ThemeColor`, `ColorCapability`, and `ResolvedTheme` compile cleanly.

---

## Phase 3: User Story 1 - Experience the Signature "Pastel Bloom" Visual Design (Priority: P1) 🎯 MVP

**Goal**: Deliver Yalda Calendar's signature "Pastel Bloom" theme with vivid pastel colors, rounded Unicode borders, bilingual decorative header, clear day/event hierarchy, and monthly/Jalali seasonal accents, with zero hard-coded colors outside `src/theme/`.

**Independent Test**: Render the TUI with default settings in truecolor mode and verify that every UI region (borders, decorative bilingual header, weekdays, normal/weekend/dimmed/today/selected/today+selected days, Gregorian vs. Jalali text families, event categories, side panel, and footer) uses `ResolvedTheme` styles from `"pastel-bloom"` and shifts accents across months and Jalali seasons.

### Implementation for User Story 1

- [X] T006 [US1] Define the `"pastel-bloom"` built-in `Theme` constant (`ThemeId::PastelBloom`) with vivid pastel colors, distinct Gregorian vs. Jalali color families, `Theme.jalali_seasons`, and `Theme.month_accents` (per `data-model.md`) in `src/theme/palette.rs`
- [X] T007 [US1] Replace `FunctionalPalette` with `ResolvedTheme` in `src/tui/render.rs` and `src/tui/mod.rs`, removing every `Color::*` literal from `src/tui/render.rs`
- [X] T008 [US1] Update `render_app` and helper widgets in `src/tui/render.rs` to render the bilingual decorative header line with monthly/Jalali seasonal accents, distinct Gregorian/Jalali text styles, today+selected combined styling, and themed side panel/footer while keeping `BorderType::Rounded`
- [X] T009 [P] [US1] Add unit tests for `"pastel-bloom"` seasonal/monthly accent resolution and `Ratatui` `TestBackend` snapshot tests verifying zero hard-coded colors and visual hierarchy in `src/theme/palette.rs` and `src/tui/render.rs`

**Checkpoint**: User Story 1 is complete and independently testable — Yalda Calendar launches with the signature "Pastel Bloom" look.

---

## Phase 4: User Story 2 - Switch Built-In Themes & Customize Colors (Priority: P2)

**Goal**: Provide `"pastel-daylight"` (light-terminal pastel) and `"high-contrast"` (accessibility) built-in themes, plus `settings.toml` theme selection and `[theme_overrides]` customization with layout invariance across all themes.

**Independent Test**: Load each built-in theme and a `settings.toml` with partial `[theme_overrides]` (plus invalid theme/color cases), and verify via `TestBackend` snapshots that layout geometry is 100% identical across themes while colors/styles update and invalid inputs emit non-fatal warnings.

### Implementation for User Story 2

- [X] T010 [P] [US2] Define `"pastel-daylight"` (`ThemeId::PastelDaylight`) and `"high-contrast"` (`ThemeId::HighContrast`) built-in `Theme` constants and `ThemeId::from_key` registry lookup in `src/theme/palette.rs`
- [X] T011 [US2] Implement `ThemeSettings` (`ThemeSettings.theme`, `ThemeSettings.theme_overrides` per `data-model.md` and `contracts/theme-settings.md`) loader from `$XDG_CONFIG_HOME/yalda-calendar/settings.toml` (fallback `~/.config/yalda-calendar/settings.toml`) with `ThemeRole` override application and non-fatal warning collection in `src/theme/settings.rs`
- [X] T012 [US2] Wire `ThemeSettings::load_default()` into `src/tui/mod.rs` and merge theme load warnings into `AppState` / `load_warnings` in `src/tui/state.rs` and `src/tui/mod.rs`
- [X] T013 [P] [US2] Add unit tests for `settings.toml` parsing, valid/invalid `theme` names, valid/malformed `[theme_overrides]`, and `TestBackend` layout-invariance snapshot tests comparing `"pastel-bloom"`, `"pastel-daylight"`, and `"high-contrast"` in `src/theme/settings.rs` and `src/tui/render.rs`

**Checkpoint**: User Stories 1 and 2 both work independently — users can switch built-in themes and override individual colors without changing layout.

---

## Phase 5: User Story 3 - Graceful Color Degradation & Monochrome Support (Priority: P3)

**Goal**: Detect terminal `ColorCapability` (`Truecolor` -> `Color256` -> `Color16` -> `Monochrome` / `NO_COLOR`) and ensure every day state and UI region remains legible and unambiguous across all four tiers.

**Independent Test**: Resolve each built-in theme under `Truecolor`, `Color256`, `Color16`, and `Monochrome` (`NO_COLOR`) and verify no ANSI color sequences are emitted in `Monochrome` while today, selected, and today+selected remain distinct via modifiers.

### Implementation for User Story 3

- [X] T014 [US3] Implement `ColorCapability::detect_from_env` (checking `NO_COLOR`, `TERM`, and `COLORTERM` per `data-model.md`) in `src/theme/color.rs` and use it in `src/tui/mod.rs`
- [X] T015 [US3] Refine `Monochrome` modifier rules (`REVERSED | BOLD` for today, `UNDERLINED | BOLD` for selected, `REVERSED | BOLD | UNDERLINED` for today+selected) and `Color16` distinctness in `ResolvedTheme::from_theme` in `src/theme/mod.rs`
- [X] T016 [P] [US3] Add unit tests covering `ColorCapability::detect_from_env` (`NO_COLOR`, `TERM=dumb`, `COLORTERM=truecolor`, `256color`, basic `xterm`), `Color256`/`Color16` distinctness, and `Monochrome` `Style` output in `src/theme/color.rs` and `src/theme/mod.rs`

**Checkpoint**: All three user stories are independently functional across all four terminal color tiers.

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Final verification, formatting, linting, and quickstart validation.

- [X] T017 Audit `src/tui/` and `src/` to verify zero `Color::*` literals exist outside `src/theme/`
- [X] T018 Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` per `quickstart.md`

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies — start immediately.
- **Foundational (Phase 2)**: Depends on Phase 1 — BLOCKS all user stories.
- **User Story 1 (Phase 3 - P1 MVP)**: Depends on Phase 2.
- **User Story 2 (Phase 4 - P2)**: Depends on Phase 2 (and integrates with `src/tui/mod.rs` / `src/tui/render.rs` from US1).
- **User Story 3 (Phase 5 - P3)**: Depends on Phase 2 (and refines `ResolvedTheme` / `src/tui/mod.rs`).
- **Polish (Phase 6)**: Depends on Phases 3, 4, and 5.

### Parallel Opportunities

- **Phase 1**: `T002` can run in parallel after `T001` creates `src/theme/mod.rs`.
- **Phase 2**: `T003` (`color.rs`) and `T004` (`mod.rs`) can run in parallel.
- **Phase 4**: `T010` (`palette.rs`) and `T011` (`settings.rs`) can run in parallel.
- **Phase 5**: `T014` (`color.rs`) and `T015` (`mod.rs`) can run in parallel.

### Parallel Example: User Story 2

```bash
# Implement additional built-in themes and settings loader in parallel:
Task: "T010 [P] [US2] Define pastel-daylight and high-contrast themes in src/theme/palette.rs"
Task: "T011 [US2] Implement ThemeSettings loader in src/theme/settings.rs"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1 (Setup) and Phase 2 (Foundational).
2. Complete Phase 3 (User Story 1 — `"pastel-bloom"`, rounded borders, bilingual decorative header, seasonal accents, zero hard-coded colors).
3. **STOP and VALIDATE**: Run `cargo test` and visually inspect `cargo run`.

### Incremental Delivery

1. Add Phase 4 (User Story 2 — `"pastel-daylight"`, `"high-contrast"`, `settings.toml` overrides, layout-invariance tests).
2. Add Phase 5 (User Story 3 — `ColorCapability` env detection, 256/16/monochrome refinement, `NO_COLOR` tests).
3. Run Phase 6 (Polish — audit + `cargo fmt --check` + `cargo clippy --all-targets -- -D warnings` + `cargo test`).
