# Changelog

All notable changes to this project will be documented in this file.

## [Unreleased]

- Drag clip edges in Studio to trim and restore frames on the original timeline.

- Add inline MCP validation, host-selected tape previews and VS Code highlighting and confirmed previews.

- Fit imported grids to social formats and check documentation assets with `docs --check`.

- Community profile gallery and optional GHCR builds.

- Editor support, migration, thumbnails and benchmarks.

- Smart capture and export limits.

- Edit a recording in Studio.

- Visual profiles, parallel batch export and benchmarking.

- Read-only MCP tools.

- Offline browser studio.

- Developer diagnostics and JSON catalogs.

- Screen assertions and regex camera targets.

- Social canvases and adaptive documentation.

- Idle trimming and best-effort capture masking.

- Capture once and render offline.

- Visual presets and searchable offline gallery.

- Include all 348 VHS terminal themes. Exact names take priority, and Dracula, Catppuccin Mocha, Catppuccin Latte, GitHub Dark and Rose Pine now use the VHS palettes.

- Add a Dockerfile for rendering images and videos from tape files or stdin.

- Smooth AutoZoom tracking during typing, hold the shot after Enter and animate the SVG camera independently of terminal updates.

- Fix hairline seams in SVG terminal block art at fractional zoom levels.

- Preserve perspective during SVG tilt and resize, including projected window shadows and layered preset wallpapers.

- Turn a terminal’s final screen into a looping SVG perspective crawl with `Set SpaceCrawl 26s`.

- Render camera effects, live resize, smooth cursors, overlays, cards, device frames and animated backgrounds in SVG. Export synchronized side-by-side SVGs with `k7 compare`.

- Choose an animation engine with `--engine` or `Set Engine`: auto, svg, native or ffmpeg.

## [0.4.0] - 2026-12-12

### 🚀 Features

- Add SVG/cast I/O, parallel rendering, visual polish, and studio timeline ([#1](https://github.com/cesarferreira/k7/issues/1))

### 💼 Other

- Improve preview feedback and refresh the README demo
- Record the full README demo in one tape
- Loop the README demo back to the MacBook opener

### 📚 Documentation

- Add v0.4 visual examples (auto-zoom, glassmorphism, title cards, animated SVG) ([#4](https://github.com/cesarferreira/k7/issues/4))

### ⚙️ Miscellaneous Tasks

- Regenerate demo and example GIFs ([#2](https://github.com/cesarferreira/k7/issues/2))
## [0.3.0] - 2026-12-11

### 🚀 Features

- Add spotlight, keystroke HUD, watermarks, device mockups, audio, subtitles, optimize, watch, compare, and studio
- Render colorful 24-bit theme swatches in k7 themes
- Add 10 background presets and colorful swatch bars in k7 backgrounds

### 🐛 Bug Fixes

- Match device screen corner radius to bezel and use real commands in examples

### 📚 Documentation

- Place explanatory comments above lines in README code blocks
- Add interactive k7 studio section and keybindings to README
## [0.2.0] - 2026-12-11

### 🚀 Features

- Add --preview flag for live Kitty graphics terminal playback
- Make install use the release recipe
- Add Columns/Rows, ScrollUp/ScrollDown, k7 record, and README examples gallery

### 🐛 Bug Fixes

- Scale terminal previews to fit the window

### ⚙️ Miscellaneous Tasks

- Add make gifs target to regenerate README assets
## [0.1.0] - 2026-12-11

### 🚀 Features

- Record terminal GIFs and videos from tape scripts
- Add Zoom, 3D Tilt, Resize, and Caption effects
- Detect live terminal palette with Set Theme auto and k7 themes detect

### 🐛 Bug Fixes

- Anchor terminal text to window top-left during resize

### 🚜 Refactor

- Rename vhs-rs to k7

### ⚙️ Miscellaneous Tasks

- Smooth tilt projection and demo transitions
- Update README demo GIF to showcase colorful terminal output
- Exclude public assets and add crates.io metadata
