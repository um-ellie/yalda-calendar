# Implementation Plan: Automated GitHub Releases for Yalda Calendar

**Branch**: `008-automated-github-releases` | **Date**: 2026-12-07 | **Spec**: [spec.md](file:///home/ellie/Documents/Projects/yalda-calendar/specs/008-automated-github-releases/spec.md)

**Input**: Feature specification from `/specs/008-automated-github-releases/spec.md`

## Summary

Implement an automated, tag-triggered GitHub Actions release pipeline (`.github/workflows/release.yml`) for Yalda Calendar targeting Linux `x86_64` (`x86_64-unknown-linux-gnu`). On `vMAJOR.MINOR.PATCH` tag pushes, the pipeline validates tag-to-`Cargo.toml` version consistency, formatting, linting, and tests; builds both `yalda-calendar` and `ycal` in release mode; packages them into `yalda-calendar-<TAG>-x86_64-unknown-linux-gnu.tar.gz`; verifies archive contents; generates `SHA256SUMS`; and publishes the GitHub Release immediately in a final least-privilege gated job. `README.md` and all application source code remain completely untouched.

## Technical Context

**Language/Version**: Rust (2021 edition, stable toolchain; local `rustc 1.100.1` / `cargo 1.100.1`) + GitHub Actions YAML  
**Primary Dependencies**: Existing Cargo dependencies (`chrono`, `crossterm`, `ratatui`, `serde`, `toml`, `unicode-width` — all pure Rust); GitHub-hosted `ubuntu-22.04` runner with preinstalled `gh` CLI and `sha256sum`  
**Storage**: N/A (release artifacts stored on GitHub Releases)  
**Testing**: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --locked`, plus `tar -tzf` archive verification and `sha256sum -c SHA256SUMS`  
**Target Platform**: Linux `x86_64` (`x86_64-unknown-linux-gnu`) exclusively  
**Project Type**: CI/CD release pipeline for an existing dual-binary Rust CLI/TUI project  
**Performance Goals**: Fast feedback on validation failures before release build; Cargo caching to minimize CI duration  
**Constraints**: Least-privilege `GITHUB_TOKEN` (`contents: read` default, `contents: write` scoped to `release` job only); third-party actions pinned to immutable commit SHAs; `README.md` and application source code MUST remain byte-for-byte unchanged  
**Scale/Scope**: Single workflow file (`.github/workflows/release.yml`) producing 1 target archive (`x86_64-unknown-linux-gnu`) + `SHA256SUMS` per `vMAJOR.MINOR.PATCH` tag

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle / Gate | Pre-Design | Post-Design | Notes |
|------------------|------------|-------------|-------|
| I. Language and Platform | PASS | PASS | Stable Rust (2021 edition), `yalda-calendar` & `ycal`, Linux-first (`x86_64-unknown-linux-gnu`), zero `dual-cal` references |
| II. Date Correctness | PASS | PASS | Unchanged; enforced via `cargo test --locked` gate |
| III. Content Policy | PASS | PASS | No data/content files modified |
| IV. Visual Quality & V. Persian Text | PASS | PASS | No TUI/rendering code modified |
| VI. Code Quality | PASS | PASS | Enforces `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --locked` |
| VII. Project Language | PASS | PASS | Workflow, comments, and documentation in English |
| VIII. Simplicity and Growth | PASS | PASS | Single 3-job workflow using built-in `gh` CLI; no unnecessary external actions |
| IX. Quick Access First | PASS | PASS | No CLI/TUI behavior modified |
| X. Documentation & Hygiene | PASS (Exempted) | PASS (Exempted) | `README.md` is explicitly excluded by feature scope (`FR-015`) as this is a CI/CD-only change; `.gitignore` and `Cargo.toml` remain clean and synchronized |

## Project Structure

### Documentation (this feature)

```text
specs/008-automated-github-releases/
├── plan.md              # This file (/speckit-plan command output)
├── research.md          # Phase 0 output (/speckit-plan command)
├── data-model.md        # Phase 1 output (/speckit-plan command)
├── quickstart.md        # Phase 1 output (/speckit-plan command)
├── contracts/           # Phase 1 output (/speckit-plan command)
│   └── release-workflow-contract.md
├── checklists/
│   └── requirements.md  # Spec quality checklist
└── spec.md              # Feature specification
```

### Source Code (repository root)

```text
.github/
└── workflows/
    └── release.yml      # Automated tag-triggered Linux x86_64 release workflow

# Unchanged existing project files (must remain untouched):
Cargo.toml
Cargo.lock
README.md
src/
├── main.rs              # yalda-calendar binary
└── bin/
    └── ycal.rs          # ycal binary
data/
tests/
```

**Structure Decision**: Implement the entire release pipeline in a single dedicated workflow file `.github/workflows/release.yml` with three sequential jobs (`validate` -> `build` -> `release`). No custom shell scripts or modifications to existing application files are required.

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|-------------------------------------|
| Constitution X.1 (`README.md` not updated) | Explicit feature requirement (`FR-015`): `README.md` must remain byte-for-byte unchanged, and no user-visible CLI/TUI behavior is modified. | Updating `README.md` with release badges or download instructions directly violates the feature specification's strict scope boundary. |
