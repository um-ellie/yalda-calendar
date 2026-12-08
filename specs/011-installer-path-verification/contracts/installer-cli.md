# CLI & Output Contract: `install.sh`

**Feature**: `011-installer-path-verification`  
**Date**: 2026-12-08

## 1. CLI Options

Existing flags remain unchanged, with one new mode flag:

- `--setup-path`: Run only the PATH configuration step for an existing installation read from `install-manifest.tsv`.
  - Does not download or reinstall binaries.
  - Honors `--yes`, `--dry-run`, `--shell <bash|zsh|fish|sh>`, `--no-color`.
  - Fails cleanly with an actionable message if no manifest or installed binary is found.

## 2. Piped & Download-First Invocation Examples (`--help`, Final Message, `README.md`)

- **Piped with options** (all occurrences):
  `curl -fsSL <url> | sh -s -- <options>`
- **Download-first alternative** (documented in `--help` and `README.md`):
  Download first, read it, then run it with `sh install.sh <options>` (where prompts use the terminal).

## 3. Pre-Edit & Post-Edit Check Contracts

- **Fresh-session check**:
  - Timeout: ~10 seconds (`timeout 10` or POSIX fallback).
  - Stdin: `/dev/null`.
  - Stdout/Stderr: suppressed (only `command -v` / `command -s` result captured).
  - Shell invocations:
    - `bash`: `bash -il -c 'command -v yalda-calendar'`
    - `zsh`: `zsh -il -c 'command -v yalda-calendar'` (honoring `ZDOTDIR`)
    - `fish`: `fish -il -c 'command -s yalda-calendar'`
    - `sh`: `sh -l -c 'command -v yalda-calendar'`
- **Syntax check**:
  - `bash`: `bash -n <file>`
  - `zsh`: `zsh -n <file>`
  - `fish`: `fish --no-execute <file>`
  - `sh`: `sh -n <file>`

## 4. Required Output Contracts

- **Outcome strings (after edit attempt)**:
  - `verified` — fresh session resolves `yalda-calendar` to the installed binary.
  - `edited but not verified` — followed by plain-language reason (e.g., target shell not installed, fresh-session check timed out, or fresh session did not resolve the command).
  - `failed and rolled back` — followed by what backup was restored (or created file removed).
- **Zero false success**: No PATH success claim may be printed unless outcome is `verified` (or `ALREADY_ON_PATH` / `FRESH_SESSION_FOUND` where no edit was needed).
- **Current-terminal export line (always printed at end)**:
  - Exact runnable line with real `${YC_BIN_DIR}`:
    `export PATH="$PATH:<YC_BIN_DIR>"` (and fish equivalent note if fish).
  - Accompanied by one plain sentence explaining that an already-open terminal does not pick up startup-file changes until the user runs `source` (or `.`) or opens a new terminal.
- **When manual steps are needed**:
  - Ready-to-run safe append command (no extra leading spaces).
  - Plain marker block with **zero extra leading spaces** on lines inside the block.
  - Exact `--setup-path` command to finish later (e.g., `curl -fsSL <url> | sh -s -- --setup-path` or `sh install.sh --setup-path`).
