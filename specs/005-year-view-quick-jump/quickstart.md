# Quickstart Validation Guide: Year Overview & Quick Date Jumping

**Feature**: `005-year-view-quick-jump`  
**Date**: 2026-12-07

## Validation Scenarios

### 1. Automated Build, Lint, & Test Suite
```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```
Verify all unit and snapshot tests pass, including:
- `YearGrid` consistency with `MonthGrid` across Gregorian and Jalali leap/common years.
- Bidirectional `parse_jump_date` validation across `1900–2100` and friendly errors on invalid inputs.
- `EventStore::find_next_occurrence` for English, Persian, and movable events across year boundaries.
- Responsive `TestBackend` snapshots of Year View at wide (`100x34`), standard (`80x24`), narrow (`50x30`), and undersized (`36x12`) dimensions.

### 2. Interactive Walkthrough (`cargo run`)
1. Press `y` to open Year Overview; verify 12 mini-months with today highlighted and event days marked.
2. Navigate with arrow keys and press `Enter` to drill into a month.
3. Press `g`, type `j:1406-01-01`, and press `Enter` to verify jump to `2027-03-21` (`1 Farvardin 1406`).
4. Press `g`, type `1405-12-30` (with Jalali selected), and verify a friendly error appears without crashing; press `Esc` to cancel.
5. Press `/`, type `yalda` or `یلدا`, and press `Enter` to verify jumping to the next Yalda Night occurrence.
