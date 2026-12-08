# Quickstart Validation Guide

**Feature**: `013-readme-bilingual-landing`  
**Date**: 2026-12-08

## 1. Media Asset Verification

```bash
# Check file sizes (demo.gif < 5MB / target < 3MB, screenshot.jpg < 400KB)
ls -lh assets/demo.gif assets/demo.webm assets/screenshot.jpg

# Check dimensions and metadata absence
ffprobe -v error -show_entries stream=width,height,r_frame_rate -show_entries format_tags -of json assets/demo.gif
ffprobe -v error -show_entries stream=width,height -show_entries format_tags -of json assets/demo.webm
identify -verbose assets/screenshot.jpg | grep -E "Geometry|Interlace|exif|Profile|Comment"
```

## 2. Content & Hygiene Verification

```bash
# Check for forbidden local paths, dual-cal, or common emoji ranges
rg -n "/home/|file:///|dual-cal" README.md README.fa.md docs/

# Verify gitignore status: assets/source/ ignored, final assets tracked/unignored
git status --short assets/
git check-ignore -v assets/source/demo.webm assets/demo.gif assets/demo.webm assets/screenshot.jpg
```

## 3. CLI & Installer Fact Alignment

```bash
# Verify actual CLI help output against docs/usage.md
cargo run --quiet -- --help
cargo run --quiet --bin ycal -- --help
```
