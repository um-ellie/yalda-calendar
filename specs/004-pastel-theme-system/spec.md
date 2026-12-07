# Feature Specification: Pastel Theme System & Signature Visual Design

**Feature Branch**: `004-pastel-theme-system`

**Created**: 2026-12-07

**Status**: Draft

**Input**: User description: "Give Yalda Calendar its signature look: a vivid pastel, gorgeous terminal interface, driven by one central theme."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Experience the Signature "Pastel Bloom" Visual Design (Priority: P1)

As a user opening Yalda Calendar, I want to see a vivid, harmonious pastel terminal interface with rounded borders, balanced spacing, a bilingual decorative header, and clear visual hierarchy so that the calendar feels inviting and easy to scan at a glance rather than looking like a plain text dump.

**Why this priority**: This is the core visual identity of Yalda Calendar. Without the central theme system, "Pastel Bloom" palette, rounded borders, and clear day/calendar differentiation, the application lacks its signature look and readability.

**Independent Test**: Launch the calendar with default settings in a truecolor-capable terminal and verify that every UI region (header, weekday labels, day cells, today, selected day, weekends, dimmed days, Gregorian/Jalali text, event categories, side panel, and footer) renders with rounded Unicode borders, distinct pastel colors from the central "Pastel Bloom" theme, and clear visual hierarchy.

**Acceptance Scenarios**:

1. **Given** a truecolor terminal with default settings, **When** the user opens Yalda Calendar, **Then** the "Pastel Bloom" theme is active with vivid pastel colors (soft pink, peach, mint, sky blue, lavender, butter yellow) across all UI regions and rounded Unicode borders framing the calendar and side panel.
2. **Given** a calendar month view displaying both Gregorian and Jalali dates, **When** the user looks at any day cell or the decorative header, **Then** Gregorian text and Jalali text are immediately distinguishable by their assigned pastel color families, and the decorative header line displays the month names in both languages.
3. **Given** the current month is displayed, **When** the user scans the grid, **Then** today is the most eye-catching element, the selected day is clearly distinct from today and from normal days, weekends have their own subtle tint, and out-of-month dimmed days are visibly subdued.
4. **Given** the user navigates through different months and switches between Jalali-primary and Gregorian-primary modes, **When** the displayed month or season changes, **Then** the header/accent color shifts gently per month, and in Jalali-primary mode the four Jalali seasons (spring, summer, autumn, winter) visibly influence the seasonal accent.

---

### User Story 2 - Switch Built-In Themes & Customize Colors (Priority: P2)

As a user with a light terminal background, accessibility needs, or personal color preferences, I want to choose from built-in themes (including a light-terminal-friendly pastel theme and a high-contrast theme) and override individual color roles in a plain settings file without altering the calendar's layout.

**Why this priority**: Terminals vary widely between dark, light, and accessibility-focused setups. Supporting built-in theme selection and per-color overrides ensures every user gets a readable, personalized experience while preserving layout consistency.

**Independent Test**: Configure each built-in theme ("Pastel Bloom", the light-terminal pastel theme, and the high-contrast theme) and add individual color overrides in the plain settings file; verify that only colors and text styles change while cell widths, borders, and alignment remain identical.

**Acceptance Scenarios**:

1. **Given** a user running a light-background terminal, **When** the user selects the built-in light-terminal-friendly pastel theme in settings, **Then** all text, borders, events, and highlights remain crisp and legible against a light background.
2. **Given** a user who requires maximum legibility, **When** the user selects the built-in high-contrast theme in settings, **Then** all text, borders, today, selection, and event indicators render with high-contrast foreground/background separation.
3. **Given** any two built-in themes, **When** the user switches between them, **Then** the layout geometry (borders, spacing, column widths, row heights, and text alignment) remains 100% identical, changing only colors and text styles.
4. **Given** a user edits the plain settings file to override specific theme color roles (such as today's highlight, weekend tint, or an event category), **When** the application starts, **Then** those overridden roles use the user's specified colors while all non-overridden roles continue using the selected base theme.

---

### User Story 3 - Graceful Color Degradation & Monochrome Support (Priority: P3)

As a user running over SSH, inside a minimal terminal multiplexer, or with `NO_COLOR` enabled, I want Yalda Calendar to degrade gracefully across color capability tiers (truecolor, 256-color, 16-color, and monochrome) so that no element ever becomes invisible, unreadable, or ambiguous.

**Why this priority**: Terminal environments vary in color support. Ensuring reliable fallback behavior guarantees that Yalda Calendar remains usable and clear everywhere, including strict monochrome or `NO_COLOR` environments.

**Independent Test**: Render the calendar under simulated truecolor, 256-color, 16-color, and monochrome/`NO_COLOR` environments and verify that all text, borders, today, selected day, weekends, and event indicators remain visible and distinguishable.

**Acceptance Scenarios**:

1. **Given** a terminal supporting only 256 colors or 16 ANSI colors, **When** the user opens Yalda Calendar, **Then** all theme colors map cleanly to the available palette without invisible text (e.g., matching foreground and background) or broken contrast.
2. **Given** the `NO_COLOR` environment variable is set (to any non-empty value) or the terminal only supports monochrome output, **When** the user opens Yalda Calendar, **Then** no color sequences are emitted and today and the selected day remain immediately obvious using non-color styling such as bold, reverse video, or brackets.

---

### Edge Cases

- **Today is also the selected day**: When the cursor rests on today's date, the styling MUST combine or prioritize indicators so the user can still tell both that it is today and that it is currently selected (in both color and monochrome modes).
- **Weekend is also today or selected**: Today and selected-day styling MUST take visual precedence over weekend tinting without losing weekend context in the rest of the column.
- **Invalid theme name in settings**: If the settings file specifies an unknown theme name, the application MUST fall back to the default "Pastel Bloom" theme rather than crashing or rendering unstyled text.
- **Malformed or invalid color override in settings**: If an individual color override cannot be parsed, the application MUST ignore that invalid override, retain the base theme's color for that role, and continue running normally.
- **Empty or missing settings file**: When no settings file exists, the application MUST start cleanly using the default "Pastel Bloom" theme.
- **Light vs. dark terminal ambiguity in 16-color/monochrome mode**: In 16-color and monochrome modes, the theme MUST avoid hard-coding assumptions that cause text to vanish against either dark or light default terminal backgrounds.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST define every visual color and style role in one central theme definition covering: main background, panel/surface background, grid and panel borders, decorative header and title text, weekday labels, normal days, weekends, today, selected day, dimmed (out-of-month) days, Gregorian text, Jalali text, each supported event category, footer, and side panel.
- **FR-002**: System MUST NOT hard-code any color value outside the central theme definition.
- **FR-003**: System MUST provide "Pastel Bloom" as the default built-in theme, using vivid, readable pastel colors (soft pink, peach, mint, sky blue, lavender, butter yellow) where Gregorian and Jalali text belong to distinct, at-a-glance pastel color families.
- **FR-004**: System MUST provide at least two additional built-in themes: a light-terminal-friendly pastel theme and a high-contrast accessibility theme.
- **FR-005**: System MUST visually prioritize today as the most eye-catching element in the calendar grid, make the selected day clearly distinct from today and normal days, give weekends their own distinct tint, and subdue out-of-month dimmed days.
- **FR-006**: System MUST apply a gentle per-month accent color, and in Jalali-primary mode MUST vary the accent across the four Jalali seasons (spring, summer, autumn, winter) so the interface reflects the time of year.
- **FR-007**: System MUST render rounded Unicode box-drawing borders, consistent spacing, and a decorative header line displaying month names in both languages (Gregorian and Jalali).
- **FR-008**: System MUST ensure that switching themes changes only colors and text styles and never alters layout geometry, spacing, or alignment.
- **FR-009**: Users MUST be able to select the active built-in theme via a setting in a plain, human-editable settings file.
- **FR-010**: Users MUST be able to override any individual theme color role in the plain settings file, with un-overridden roles inheriting from the selected theme.
- **FR-011**: System MUST degrade color rendering gracefully across four capability tiers: truecolor (24-bit) -> 256-color -> 16-color -> monochrome.
- **FR-012**: System MUST respect the `NO_COLOR` environment variable by disabling all color output and rendering in monochrome mode.
- **FR-013**: In monochrome mode, system MUST keep today, the selected day, and key structural elements clearly distinguishable using non-color attributes (such as bold, reverse video, or brackets).
- **FR-014**: System MUST handle missing or invalid theme names and malformed color overrides gracefully by falling back to safe defaults without crashing.

### Key Entities *(include if feature involves data)*

- **Theme**: A complete, named visual specification mapping every UI color and style role (surfaces, borders, text families, day states, event categories, header, footer, side panel, and monthly/seasonal accents) to color values and text attributes.
- **ThemeSettings**: User-configurable preferences stored in a plain settings file, specifying the selected theme name and an optional map of per-role color overrides.
- **ColorCapability**: The detected terminal rendering tier (truecolor, 256-color, 16-color, or monochrome) that determines how theme colors are resolved for display.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% of rendered UI elements (backgrounds, borders, header, weekdays, day states, Gregorian/Jalali text, event categories, footer, and side panel) resolve their colors exclusively from the central theme definition, with zero hard-coded color values elsewhere.
- **SC-002**: Switching between all built-in themes ("Pastel Bloom", light-terminal pastel, and high-contrast) produces 0 layout or alignment differences across all calendar views.
- **SC-003**: Users can change the active theme or override any individual color role in the settings file and see the change take effect on the next launch in under 100 ms cold startup time.
- **SC-004**: All three built-in themes maintain clear visual legibility on their target backgrounds (dark and light terminals), and all four degradation tiers (truecolor, 256-color, 16-color, monochrome/`NO_COLOR`) keep every day state (normal, weekend, dimmed, today, selected, today+selected) and event category visually distinguishable without invisible elements.

## Assumptions

- **Out of Scope**: Animations, inline images, and mouse support are explicitly excluded from this specification.
- **Settings Location**: Theme selection and color overrides live in the application's standard plain-text user configuration file under the user's config directory (`~/.config/yalda-calendar/`), consistent with existing configuration practices.
- **Default Behavior**: When no theme setting is configured, "Pastel Bloom" is used automatically.
- **Restart vs. Live Reload**: Applying settings file changes on application launch satisfies the configuration requirement; live file-watching reload while running is not required unless added separately.
- **Event Categories**: The theme defines distinct colors for each event category supported by the calendar's event system (such as cultural/ancient Iranian festivals, secular/civic holidays, and observances).
