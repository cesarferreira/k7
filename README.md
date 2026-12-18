<div align="center">
  <h1>k7</h1>
  <p>
    Record animated SVGs, GIFs and videos from terminal scripts
  </p>

  <p>
    <a href="https://github.com/cesarferreira/k7/actions/workflows/rust-tests.yml"><img alt="Tests" src="https://img.shields.io/github/actions/workflow/status/cesarferreira/k7/rust-tests.yml?branch=main&logo=github&color=007ACC&label=tests"></a>
    <a href="https://crates.io/crates/k7"><img alt="Crates.io" src="https://img.shields.io/crates/v/k7?color=blue"></a>
    <a href="https://crates.io/crates/k7"><img alt="Downloads" src="https://img.shields.io/crates/d/k7.svg?color=blue"></a>
    <img alt="Rust" src="https://img.shields.io/badge/rust-1.100+-orange?logo=rust">
    <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  </p>

  <img src="public/demo.gif" width="900" alt="k7 promo: a frosted-glass terminal over a Sonoma wallpaper opens on an animated pixel-art cassette, zooms and spotlights a real .tape script, runs k7 demo.tape, then showcases 3D perspective tilt and live PTY window resize before looping seamlessly.">
</div>

---

`k7` (say it in French: *ka-sept*, cassette) is a fast, native Rust take on [charmbracelet/vhs](https://github.com/charmbracelet/vhs) — no browser, no ttyd, no FFmpeg needed for SVG/GIF/PNG. Write a `.tape` script (or record your shell) and render crisp animated SVGs, GIFs, and videos with window frames, wallpapers, device mockups, 3D tilt, zoom, glassmorphism, typing audio, and a standalone Web Studio.

## Install

```bash
cargo install k7         # from source
cargo binstall k7        # prebuilt binary (Linux, macOS arm64, Windows)
```

<details>
<summary>Docker &amp; GitHub Action</summary>

```yaml
# GitHub Action
- uses: cesarferreira/k7@v0.5.0
```

```bash
# Docker (build once, render into ./renders)
docker build -t k7 .
mkdir -p renders
docker run --rm --user "$(id -u):$(id -g)" -v "$PWD/renders:/work" k7 demo.tape
```

</details>

## Quick start

```bash
k7 new demo              # scaffold demo.tape
k7 record > demo.tape    # or record a live shell session
k7 demo.tape             # render demo.gif / demo.svg / demo.mp4
```

```tape
Output demo.svg
Output demo.gif

Set Theme "Catppuccin Mocha"
Set Frame "macos"
Set Background "sonoma"

Type "cargo test"
Enter
Wait+Screen@60s /test result/
Sleep 2s
```

> [!TIP]
> The hero animation above is recorded from [`examples/demo.tape`](examples/demo.tape) (`k7 examples/demo.tape --preview` to play inline, `make header` to regenerate).

Run `make gifs` to install the local build and regenerate all README images, or `make screenshots` for just the MacBook preview and Web Studio screenshot using the installed `k7`. Only the Studio screenshot needs a browser: run `npm install -g agent-browser && agent-browser install` once.

## Examples

Every animation below is a **self-contained SVG** rendered from its `.tape` in [`examples/`](examples/) — click any title to view the script or run `k7 examples/<name>.tape`.

### [The Last Uplink](examples/space-crawl.tape) — 3D Star Wars crawl (31 KB SVG)

<img src="public/examples/space-crawl.svg" width="900" alt="The Last Uplink: cyan terminal commands and gold mission logs recede toward a blue planetary sunrise under a ringed moon.">

Add `Set SpaceCrawl 26s` to any `.tape` to project the final terminal screen into a 3D SVG crawl.

### [Zoom & Captions](examples/zoom-and-caption.tape) · [3D Tilt & Live Resize](examples/tilt-and-resize.tape)

| [Zoom & Captions](examples/zoom-and-caption.tape) | [3D Tilt & Live Resize](examples/tilt-and-resize.tape) |
|---|---|
| <img src="public/examples/zoom-and-caption.svg" width="440" alt="Zoom and Caption example"> | <img src="public/examples/tilt-and-resize.svg" width="440" alt="3D Tilt and Live Resize example"> |

### [Glassmorphism & Animated Background](examples/glassmorphism.tape) · [AutoZoom & Smooth Cursor](examples/auto-zoom.tape)

| [Glassmorphism & Animated Background](examples/glassmorphism.tape) | [AutoZoom, Human Typing & Smooth Cursor](examples/auto-zoom.tape) |
|---|---|
| <img src="public/examples/glassmorphism.svg" width="440" alt="Glassmorphism and AnimatedBackground example"> | <img src="public/examples/auto-zoom.svg" width="440" alt="AutoZoom following typing with smooth cursor"> |

### [Spotlight, Keystroke HUD & Watermark](examples/spotlight-and-hud.tape) · [Title Cards, Emoji & Ligatures](examples/title-cards.tape)

| [Spotlight, Keystroke HUD & Watermark](examples/spotlight-and-hud.tape) | [Title Cards, Color Emoji & Ligatures](examples/title-cards.tape) |
|---|---|
| <img src="public/examples/spotlight-and-hud.svg" width="440" alt="Row spotlight, keystroke HUD, and watermark example"> | <img src="public/examples/title-cards.svg" width="440" alt="TitleCard, OutroCard, color emoji, and ligatures example"> |

### [Quickstart](examples/quickstart.tape) · [Scrollback](examples/scrollback.tape)

| [Quickstart (`Columns` / `Rows`)](examples/quickstart.tape) | [Scrollback (`ScrollUp` / `ScrollDown`)](examples/scrollback.tape) |
|---|---|
| <img src="public/examples/quickstart.svg" width="440" alt="Quickstart example with Set Columns, Set Rows, and Catppuccin Mocha"> | <img src="public/examples/scrollback.svg" width="440" alt="ScrollUp and ScrollDown example"> |

### [Animated SVG](examples/animated-svg.tape) · [Side-by-Side Compare](examples/compare-left.tape)

| [Pure-Vector Animated SVG](examples/animated-svg.tape) | [`k7 compare` Dark vs. Light](examples/compare-left.tape) |
|---|---|
| <img src="public/examples/animated-svg.svg" width="440" alt="Pure-vector animated SVG example"> | <img src="public/examples/compare.svg" width="440" alt="k7 compare side-by-side recording example"> |

### [Device Mockups](examples/macbook.tape) — `macbook`, `browser`, `ipad`, and `iphone`

| [MacBook](examples/macbook.tape) | [Browser](examples/browser.tape) |
|---|---|
| <img src="public/examples/macbook.png" width="420" alt="MacBook device bezel example"> | <img src="public/examples/browser.png" width="420" alt="Browser window mockup example"> |

| [iPad Pro](examples/ipad.tape) | [iPhone](examples/iphone.tape) |
|---|---|
| <img src="public/examples/ipad.png" width="420" alt="iPad Pro device bezel example"> | <img src="public/examples/iphone.png" width="240" alt="iPhone Dynamic Island mockup example"> |

## Web Studio (Offline Browser Editor)

Capture a recording once, then open a self-contained HTML studio in your browser — no server or network required:

```bash
# 1. Capture once into a portable .k7 recording
k7 capture demo.tape -o demo.k7

# 2. Generate the standalone browser studio and open it
k7 studio --web demo.k7 -o studio.html
open studio.html
```

<img src="public/studio.png" width="900" alt="k7 Web Studio showing live preview, preset switcher, timeline clips, zoom/caption controls, and tape editor">

**What you can do in Web Studio:**
- **Switch styles live** across 5 pre-rendered presets (`Clean`, `Apple`, `Cinematic`, `Minimal`, `Product Hunt`) and download any animated SVG directly.
- **Edit non-destructively on the timeline** — scrub frame-by-frame, split, trim in/out, drag clip edges, delete gaps, set click-to-center zoom, and add captions.
- **Export final renders from the CLI** — click **Save edits** to download `edit.json`, then render MP4/GIF/SVG with the same `.k7` capture:

```bash
k7 render demo.k7 --edits edit.json --preset apple -o final.mp4
```

<details>
<summary>Terminal Interactive Studio (Kitty / Ghostty / WezTerm)</summary>

Prefer staying in the terminal? Run `k7 studio [demo.tape]` to cycle themes (`t`), frames (`f`), wallpapers (`b`), devices (`d`), 3D tilt (`p`/`y`), and zoom (`z`) live, then press `w` to print the `Set ...` lines.

</details>

## Common Workflows

```bash
# Preview a look in <1s without running a shell
k7 preview --preset apple --set Device=macbook --preview

# Capture once, re-render offline in any preset/format (never re-runs the shell)
k7 capture demo.tape -o demo.k7
k7 render demo.k7 --preset cinematic -o hero.svg -o hero.mp4

# Social canvases (vertical 1080x1920, square 1080x1080, landscape 1920x1080)
k7 demo.tape --format vertical -o reel.mp4

# Adaptive dark + light SVGs and <picture> snippet in one run
k7 demo.tape --adaptive

# Side-by-side comparison of two tapes
k7 compare a.tape b.tape -o diff.svg

# Watch mode, asciinema .cast import, and offline theme gallery
k7 watch demo.tape
k7 session.cast -o demo.gif
k7 gallery -o gallery.html
```

<details>
<summary>More workflows: redaction, smart capture, profiles, batch, CI, MCP &amp; LSP</summary>

- **Redaction & idle capping**: `k7 capture demo.tape --max-idle 800 --redact --mask "customer-[0-9]+"` (best-effort masking; use fake secrets). `k7 audit demo.tape` scans source lines statically.
- **Smart capture**: `k7 capture demo.tape --smart` auto-follows typing, caps static holds, and briefly zooms on result lines (`error:`, `Finished`).
- **Size budgets & hardware encoders**: `k7 render demo.k7 -o demo.mp4 --set MaxBytes=2000000 --set VideoEncoder=h264_videotoolbox` (also `h264_nvenc`, `h264_qsv`).
- **Screen assertions & regex camera**: `Assert /passed/`, `AssertNot /failed/`, `Focus@300ms /passed/` (1.5× zoom), `Spotlight /passed/`.
- **Profiles & parallel batch**: `k7 init` creates `k7.toml` + `.k7/`; run `k7 preview --profile k7.toml` or `k7 batch *.k7 --jobs 4 --extension svg --out-dir renders`.
- **Docs & CI freshness**: `k7 docs --adaptive --out-dir docs/assets` (`--check` verifies committed outputs byte-for-byte), `k7 check demo.tape`.
- **Diagnostics & JSON catalogs**: `k7 doctor`, `k7 explain`, `k7 lint`, `k7 fmt`, `k7 migrate old.tape`, `k7 thumbnail demo.k7 --at 1.5 -o cover.png`, and `--json` on `inspect`, `validate`, `themes`, `presets`, `frames`, `backgrounds`, `settings`.
- **Animation engines**: `--engine auto|svg|native|ffmpeg` (or `Set Engine svg`). `native` never needs FFmpeg; `svg` writes pure-vector animations.
- **Read-only MCP server**: `k7 mcp [demo.k7]` exposes themes, presets, previews, `validate_tape`, and SVG export over stdio (`--trusted-tape` caches one startup render).
- **LSP & VS Code**: `k7 lsp` provides diagnostics and setting completions; see `editors/vscode/` for the VS Code extension.
- **Shell completions**: `k7 completions bash|zsh|fish|powershell|elvish`.

</details>

## Frames

| Frame | Look |
|---|---|
| `none` | Plain terminal (default) |
| `minimal` | Rounded corners, thin border, shadow |
| `macos` | Traffic lights, centered title, grey bar |
| `macos-seamless` | Bar blends into the terminal, left title |
| `macos-light` | Light title bar |
| `rings` | Outlined traffic lights |
| `windows` | Windows 11 controls on the right |
| `gnome` | GNOME/Ubuntu header bar |

Make your own by exporting a built-in and editing the TOML:

```bash
k7 frames macos > my-frame.toml
```

```tape
Set Frame "my-frame.toml"
```

## Terminal themes

Run `k7 themes` to browse 358 built-in palettes, including all 348 [VHS themes](https://github.com/charmbracelet/vhs/blob/4aa19596a84f8acf90e53ab3111dcb1550208fe2/THEMES.md). The catalog is bundled offline with its [license](src/vhs/LICENSE) and [palette credits](src/vhs/themes.json).

```tape
Set Theme "Dracula+"
Set Background "sonoma"
```

`Theme` controls terminal colors; `Background` controls the wallpaper. Use the exact spelling to distinguish palettes such as `Dracula` and `Dracula+`. Otherwise k7 ignores case, spacing and punctuation.

## Backgrounds and devices

```tape
# Built-in presets (`k7 backgrounds` lists all 21 with color swatches)
Set Background "sonoma"
# Solid hex color
Set Background "#1e1e2e"
# Two-stop gradient
Set Background "#ff0080 #7928ca"
# Image file (cover-fit)
Set Background "wallpaper.jpg"

# Device bezel: none | macbook | ipad | iphone | browser
Set Device "macbook"
# Color around the device
Set Backdrop "#ffffff"
```

A background or frame automatically adds a margin around the window. Set it yourself with `Set Margin`.

<img src="public/screenshot.png" width="700" alt="k7 MacBook device with the macos-seamless frame">

## Agent skill

The binary ships a `SKILL.md` that teaches any coding agent to plan, preview, write, record, and verify tapes.

```bash
# Install to ~/.claude/skills/k7/SKILL.md
k7 skill --install

# Install to any other skills directory
k7 skill --install ./.agents

# Print SKILL.md to stdout
k7 skill > SKILL.md
```

Source: [`skills/k7/SKILL.md`](skills/k7/SKILL.md).

## Effects: Zoom, 3D Tilt, Resize, and Captions

Beyond VHS commands, `k7` adds animated compositor effects that run concurrently with typing and output (controlled by `Set Easing` and `Set Transition`):

```tape
# Easing curve: linear | ease-in | ease-out | ease-in-out | spring
Set Easing "ease-out"
# Default duration when @duration is omitted
Set Transition 350ms
# Caption bar position: bottom | top
Set CaptionPosition "bottom"

Caption "Install k7"
Type "cargo install k7"
Enter

# Zoom onto cursor, center, X% Y%, or row N
Zoom@400ms 1.6 cursor
# 3D perspective pitch, yaw, and optional roll in degrees
Tilt@500ms 8 -12
# Resize window and send SIGWINCH to the PTY
Resize@400ms 800 500

# Reset zoom, tilt, or window size
Zoom@400ms reset
Tilt@400ms reset
Resize@400ms reset

# Dim everything except rows 3..5 (alias: Spotlight)
Highlight@350ms "row 3..5"
Highlight@350ms reset

# Crossfade the wallpaper mid-tape (preset, color, gradient, image, or reset)
Background@600ms "aurora"
Background@600ms reset

# Clear caption (or use Caption@3s "..." to auto-dismiss)
Caption ""
```

Static `Set Tilt`, `Set Zoom`, `Set Highlight`, and `Set Caption` also work with `k7 preview`.

## Keystroke HUD, Watermarks, Typing Audio & Subtitles

```tape
Output demo.mp4
# SubRip subtitles generated from Caption commands
Output demo.srt
# WebVTT subtitles
Output demo.vtt
# YouTube-ready MM:SS chapter markers
Output demo.chapters

# Live keycap HUD for special keys & chords
Set Keystrokes on
Set KeystrokesPosition "bottom-right"

# Text label or PNG/JPG image path
Set Watermark "k7.dev"
Set WatermarkPosition "top-right"
Set WatermarkOpacity 0.6

# Procedural typing clicks (mechanical | thock | soft | custom.wav) muxed into MP4/WebM
Set Sound "thock"

# Smaller GIFs (20fps cap, 128-color palette, optional gifsicle pass)
Set Optimize on
```

## Tape compatibility

These VHS commands are supported: `Output`, `Require`, `Set`, `Env`, `Type`, `Sleep`, `Hide`, `Show`, `Wait[+Line|+Screen]`, `ScrollUp`, `ScrollDown`, `Screenshot`, `Copy`, `Paste`, `Source`, every key (`Enter`, `Ctrl+C`, `Alt+.`, `Shift+Tab`, …), and the `Columns`, `Rows`, `WindowBar`, `MarginFill`, `BorderRadius` and `LoopOffset` settings, plus `k7 record`.

Additions:
- Commands: `Zoom`, `Tilt`, `Caption`, `Resize`, `Highlight` (`Spotlight`), `Background`, `TitleCard`, `OutroCard`
- Settings: `Frame`, `Title`, `Background`, `Device`, `Backdrop`, `Easing`, `Transition`, `Zoom`, `Tilt`, `Caption`, `CaptionPosition`, `CaptionSize`, `CaptionColor`, `CaptionBackground`, `Highlight`, `Keystrokes`, `KeystrokesPosition`, `Watermark`, `WatermarkPosition`, `WatermarkOpacity`, `Sound`, `Optimize`, `WindowOpacity`, `BackdropBlur`, `AnimatedBackground`, `HumanTyping`, `SmoothCursor`, `AutoZoom`, `Ligatures`
- Subcommands: `k7 watch`, `k7 compare`, `k7 studio` (timeline scrubber + keyframe editor), `k7 check`
- Formats & rendering: animated `.svg`, asciinema v2 `.cast` import & export, pure-Rust GIF fallback (no `ffmpeg` required for GIF/SVG/PNG), `rayon` parallel frame rendering, color emoji & OpenType ligatures, `.srt`, `.vtt`, `.chapters`

## Requirements

- `ffmpeg` on `PATH` for MP4 and WebM (and recommended for optimised GIFs; GIF automatically falls back to a built-in pure-Rust encoder when `ffmpeg` is absent). SVG, PNG, `.cast`, `.txt` and frame directories never need `ffmpeg`.
- A monospace font. The default is JetBrains Mono, falling back to any installed monospace font. Pin one with `Set FontFamily "/path/Font.ttf"`.
- `bash`, `zsh`, `fish` or `sh`. Each starts without your rc files and with a `> ` prompt.

## Troubleshooting

- **`Wait timed out`**: the error prints the screen it saw. Raise the timeout (`Wait@30s`) or change the pattern (`Set WaitPattern`).
- **`terminal area is only NxM cells`**: increase `Width`/`Height`, or lower `FontSize`/`Padding`/`Margin`.
- **Hidden setup still visible after `Show`**: end the hidden block with `clear`.

> [!TIP]
> Iterate on the look with `k7 preview`. It renders in under a second and doesn't start a shell.

## License

MIT. See `LICENSE`.
