# Research: Media Pipeline, Repository Facts, and Documentation Migration

**Feature**: `013-readme-bilingual-landing`  
**Date**: 2026-12-08

## 1. Media Conversion & Tooling

### Available Tools
- `ffmpeg` 7.1.6 and `ffprobe` 7.1.6: Installed at `/usr/bin/ffmpeg` and `/usr/bin/ffprobe`.
- ImageMagick 7.1.1-43 (`magick`, `identify`): Installed at `/usr/bin/magick`.
- `gifsicle`, `exiftool`, `jpegoptim`: Not installed. `ffmpeg` + `magick` cover all required conversion, optimization, progressive JPEG encoding, and metadata stripping without needing extra packages.

### Source Asset Measurements
- `assets/source/demo.webm`:
  - Codec: VP9, Dimensions: `2553x1599`, Source FPS: `60/1`, Duration: `34.272s`, Size: `1,476,445` bytes (~1.41 MB).
  - Decision: Scale to `800:-2` (`800x502` even height for VP9 compatibility) for both `assets/demo.gif` and `assets/demo.webm`.
  - GIF strategy: Use `ffmpeg` two-pass `palettegen` / `paletteuse` at `fps=12` (within the 12–15 fps requirement) with `stats_mode=diff` and `dither=bayer:bayer_scale=5:diff_mode=rectangle` and `-loop 0 -map_metadata -1`. If the resulting GIF exceeds 3 MB, step down `max_colors` (e.g., 128 → 64) or width (800 → 720) and record the exact trade-off.
  - WebM strategy: Re-encode `assets/source/demo.webm` with `ffmpeg` (`-vf "scale=800:-2,fps=15"`, `-c:v libvpx-vp9 -crf 34 -b:v 0 -an -map_metadata -1`) to produce a compact `assets/demo.webm`.
- `assets/source/screenshot.png`:
  - Format: PNG, Dimensions: `788x572`, Size: `231,393` bytes (~226 KB).
  - Decision: Do not upscale above 788 px (already ≤ 1440 px and crisp for ~720 px display width). Convert with `magick assets/source/screenshot.png -strip -interlace Plane -quality 90 assets/screenshot.jpg` to produce a progressive JPEG with all metadata stripped, well under 400 KB.
  - Verification: Use `ffprobe` / `identify -verbose` to confirm zero EXIF/comment/encoder metadata remains, and inspect extracted frames of `demo.webm` plus `screenshot.png` visually for any personal info (username, hostname, home path).

## 2. Repository & Badge Facts

Verified directly from `Cargo.toml`, `LICENSE`, `.github/workflows/`, and `install.sh`:
- **Package**: `yalda-calendar` v1.1.0, Rust `edition = "2021"`, binaries `yalda-calendar` and `ycal`.
- **License**: `LICENSE` is MIT License (`Copyright (c) 2026 Ellie Pourreza`). Note: `Cargo.toml` does not yet have `license = "MIT"`, which is out of scope to edit here; the shield badge can link to `LICENSE` with `MIT`.
- **Workflows**: `.github/workflows/release.yml` is the only workflow file (no separate `ci.yml`). Workflow status badge must point to `release.yml`.
- **Platform**: Linux-first (`x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` in `release.yml` — verify exact targets when reading `release.yml` during implementation).
- **Privacy**: Fully offline, zero network calls at runtime, zero telemetry.

## 3. GitHub Flavored Markdown RTL Best Practices

- Wrap Persian prose blocks in `<div dir="rtl">` with a blank line immediately after `<div dir="rtl">` and immediately before `</div>` so GitHub's CommonMark parser renders headings, lists, bold text, and links inside the RTL container.
- Keep fenced code blocks (` ```bash ... ``` `), inline code flags/paths, badges, and centered `<div align="center">` header/media blocks outside or explicitly LTR so commands never scramble visually.
