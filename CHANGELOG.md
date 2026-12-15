# Changelog

All notable changes to this project will be documented in this file.

## [0.6.0] - 2026-12-15

### 💼 Other

- Keep smooth cursor from lagging behind typed text
- Streamline README quickstart, lead with examples, and showcase Web Studio
- Refresh README images and regenerate all 18 with make gifs

### 📚 Documentation

- Refresh VHS timings and benchmark PNG frame exports

### ⚡ Performance

- Compress distinct PNG frames in parallel and reuse RGBA buffers
## [0.5.0] - 2026-12-13

### 🚀 Features

- Render terminal images and videos on demand with Docker
- Include all 348 VHS terminal themes
- Browse and apply visual presets offline
- Replay recorded screens and effect timelines without a shell
- Trim idle frames and mask sensitive capture text
- Render adaptive documentation and social canvases
- Target visible output with camera moves and assertions
- Add tape diagnostics and machine-readable catalogs
- Preview and download recording styles in an offline browser studio
- Serve read-only style and recording tools over MCP
- Share visual profiles and render recordings in parallel

### 💼 Other

- Render terminal effects as animated SVGs and choose the output engine ([#5](https://github.com/cesarferreira/k7/issues/5))
- Cut recordings and edit camera and caption tracks in offline Studio
- Follow result lines and enforce video budgets with optional hardware encoding
- Add tape language server, completions, migration and container benchmarks
- Offer downloadable profiles, theme comparisons and a manual GHCR build
- Fit imported grids to social canvases and compare generated documentation assets
- Validate tape text over MCP and preview explicitly trusted tapes in MCP and VS Code
- Trim and restore frames by dragging Studio clip edges
- Compare k7 with VHS v2 and document reproducible GIF benchmarks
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
