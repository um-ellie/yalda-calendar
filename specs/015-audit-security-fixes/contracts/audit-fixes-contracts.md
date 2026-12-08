# Interface & Behavior Contracts: Audit Security & Correctness Fixes

## 1. CLI & TUI Stdout / Signal Contract (`APP-02`, `APP-03`, `APP-06`, `APP-07`, `APP-08`)
- **Broken Pipe (`EPIPE`)**: Any stdout write encountering `io::ErrorKind::BrokenPipe` MUST terminate cleanly with `ExitCode::SUCCESS` (exit code `0`) and zero panic output.
- **Signals (`SIGTERM`, `SIGHUP`)**: Interactive full-screen (`yalda-calendar`) and inline (`ycal -i`) modes MUST intercept `SIGTERM` and `SIGHUP`, exit their event loops, and run terminal restoration (`LeaveAlternateScreen`, `Show`, `disable_raw_mode`) before exiting.
- **TTY Precondition**: Entering raw mode or alternate screen MUST require `io::stdout().is_terminal() && io::stdin().is_terminal()`.
- **Settings Warnings**: Loaded once per CLI/TUI invocation; printed to `stderr` before entering raw mode (never while raw mode is active).
- **Midnight Refresh**: Interactive event loops refresh `today()` periodically and update state when the calendar date changes.

## 2. Installer Security Contract (`INS-01`, `INS-02`, `INS-03`, `INS-04`)
- **HTTPS-Only**: `yc_require_https_url` MUST reject any non-`https://` URL (including `http://` via `YC_BASE_URL`). `curl` MUST always receive `--proto '=https' --tlsv1.2` and `wget` MUST always receive `--https-only --secure-protocol=TLSv1_2`.
- **Uninstall & Rollback**: `set -f` (noglob) MUST be active during line iteration, and every path MUST pass prefix and metacharacter validation before `rm -f` or restore.
- **Manifest Staging & Traps**: `install-manifest.tsv` is staged in `YC_MANIFEST_DIR` and moved atomically. `yc_cmd_setup_path` arms `INT`/`TERM` traps for rollback.

## 3. Release Workflow Contract (`CI-01`, `CI-02`)
- **Draft-Then-Publish**: `release` job creates a draft release (`--draft`), `smoke-test` validates the staged artifacts in a container, and `publish` undrafts the release (`--draft=false`) only on `smoke-test` success.
- **Reproducibility & Checksums**: `rust-toolchain.toml` pins the Rust version; `tar` uses `--sort=name --mtime="@${SOURCE_DATE_EPOCH:-0}" --owner=0 --group=0 --numeric-owner`; `SHA256SUMS` and `attest-build-provenance` include both release tarballs and `install.sh`.
