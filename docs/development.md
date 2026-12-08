# Development

[Back to README](../README.md) · [Release Workflow](../.github/workflows/release.yml)

## Building and Testing

```sh
# Build release binaries (yalda-calendar and ycal)
cargo build --release

# Run Rust formatting, linting, and test gates
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test

# Run installer lint and test suite
tests/installer/run_tests.sh
```

## Project Layout

```text
yalda-calendar/
├── Cargo.toml                        # Package & dual binary targets (yalda-calendar, ycal)
├── install.sh                        # Per-user POSIX sh installer (published with releases)
├── .github/workflows/release.yml     # Tag-triggered multi-arch release & attestation pipeline
├── data/events/
│   ├── gregorian.toml                # Default secular/civic Gregorian events
│   └── jalali.toml                   # Default cultural Iranian/Jalali festivals
├── man/
│   ├── ycal.1                        # Hand-written Unix manual page
│   └── yalda-calendar.1              # Manual page redirect to ycal(1)
├── src/
│   ├── bin/ycal.rs                   # Short-alias binary entry point
│   ├── calendar/                     # Pure date conversion, formatting, shorthand parser, grids
│   ├── cli/                          # Argument parser, compact renderer, JSON/text commands
│   ├── events/                       # TOML event loading and recurrence rules
│   ├── theme/                        # Pastel palettes, color degradation, and settings.toml
│   ├── tui/                          # Full-screen & inline interactive TUI
│   ├── lib.rs                        # Shared application dispatch & mode precedence
│   └── main.rs                       # yalda-calendar binary entry point
└── tests/
    ├── installer/                    # Shellcheck, dash/bash, and container test matrix
    └── *.rs                          # CLI, events, round-trip, and TUI snapshot tests
```

## Making a Release

Releases are built and published automatically by [`.github/workflows/release.yml`](../.github/workflows/release.yml) when a semantic version tag matching `Cargo.toml` (for example `v1.1.0`) is pushed:

1. Update `version` in `Cargo.toml` and commit.
2. Create and push the matching tag (`git tag v1.1.0 && git push origin v1.1.0`).
3. The workflow validates the tag, runs Rust and installer gates, builds static `x86_64` and `aarch64` `musl` archives, generates `SHA256SUMS` and build provenance attestations, publishes the GitHub Release with `install.sh`, and runs a post-publish clean-container smoke test.
