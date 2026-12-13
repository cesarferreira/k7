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

  <img src="public/demo.svg" width="900" alt="The camera zooms from a MacBook into a pixel-art cassette, shows a git diff spotlight and a live terminal resize, then returns to the opening MacBook shot.">
</div>

---

`k7` (say it in French: *ka-sept*, cassette) is a Rust take on [charmbracelet/vhs](https://github.com/charmbracelet/vhs). It reads the same `.tape` language, but renders natively, with no browser and no ttyd: a real shell runs in a PTY, a VT emulator tracks the screen, and Rust renders the recording as animated vectors or raster frames. It adds window frames, wallpapers, MacBook/iPad/iPhone/Browser mockups, compositor effects (zoom, 3D tilt, spotlight, keystroke HUD, watermarks), procedural typing audio, SRT/VTT/chapters export, side-by-side comparison, watch mode, and an interactive studio.

## Install

```bash
# Cargo
cargo install k7

# Prebuilt binaries via cargo-binstall (Linux, macOS arm64, Windows)
cargo binstall k7

# GitHub Action (in CI workflows)
# uses: cesarferreira/k7@v0.4.0
```

Verify:

```bash
k7 --help
```

### Docker

Build once, then run a fresh container for each render. From the repository root:

```bash
docker build -t k7 .
mkdir -p renders
docker run --rm -i --user "$(id -u):$(id -g)" -v "$PWD/renders:/work" k7 - <<'TAPE'
Output demo.png
Output demo.mp4
Type "echo hello"
Enter
Sleep 1s
TAPE
```

Find the final frame and video in `renders/`. To use an existing tape, put it in that directory and run:

```bash
docker run --rm --user "$(id -u):$(id -g)" -v "$PWD/renders:/work" k7 demo.tape
```

Tapes execute shell commands and can modify mounted files. Only run trusted tapes. The image includes Bash, fonts and FFmpeg; install any extra tools your tape calls in a derived image.

## Quick start

```bash
# Write a starter demo.tape
k7 new demo

# Record an interactive shell session into a tape (or `-o demo.tape`)
k7 record > demo.tape

# Render demo.gif
k7 demo.tape
```

```tape
Output demo.gif
Output demo.mp4

Set Width 1200
Set Height 640
# Or "auto" to match your live terminal palette (`k7 themes detect` exports it as JSON)
Set Theme "Catppuccin Mocha"
Set Frame "macos"
Set Title "demo"
Set Background "sonoma"

Hide
Type "cd ~/project && clear"
Enter
Show

Type "cargo test"
Enter
Wait+Screen@60s /test result/
Sleep 2s
```

> [!TIP]
> The full header is recorded from [`examples/demo.tape`](examples/demo.tape). Run `k7 examples/demo.tape --preview` to play it in the terminal or `make header` to regenerate the animated SVG.

### Visual presets and searchable offline gallery

Run `k7 gallery -o gallery.html` and open it in a browser. Select a snippet to copy it into a tape. Try `k7 preview --preset cinematic --set Theme=Nord`, `k7 demo.tape --surprise-me` or `Set Preset "apple"`. Presets set theme, frame, wallpaper and margin; later settings win. List styles with `k7 presets`.

### Capture once and render offline

Run `k7 capture demo.tape -o demo.k7` then `k7 render demo.k7 --preset cinematic -o demo.svg -o demo.mp4`. Capture runs the tape (including Screenshot commands) but ignores Output lines. The versioned JSON recording stores visible terminal screens, timing, key sound cues, and the effects timeline, not a copy of the script. Treat recordings as sensitive. Replay uses the recorded grid with fresh visual defaults; specify fonts, branding and frame at render time. `render` also accepts `.cast` and never executes a tape.

### Idle trimming and best-effort capture masking

`k7 capture demo.tape --max-idle 800 --redact --mask "customer-[0-9]+"` caps unchanged frames at 800 ms and masks common tokens, assignments, home paths, private IPs, emails and custom regex matches before writing. Affected screens lose styling, key labels are removed and Screenshot commands are rejected. `k7 audit demo.tape` checks source lines without executing them. **Not a security boundary:** partial typing, wrapped text, unknown formats, shell side effects and logs may still expose data. Use fake credentials and inspect recordings before sharing.

### Social canvases and adaptive documentation

`k7 demo.tape --format vertical -o reel.mp4` sets a 1080×1920 canvas. Also available: `square` and `landscape`. Formats override grid dimensions. For imported recordings with a known grid, k7 reduces font size to fit or reports an error below 4 px. `k7 demo.tape --adaptive` writes two SVGs plus a `.picture.html` snippet from one run. `k7 docs [directory] --adaptive --out-dir docs/assets` runs all trusted `.tape` files (default `.k7/`) in filename order; omit `--adaptive` for one SVG per tape. Add `--check` to rerun trusted tapes and compare generated files byte-for-byte without replacing baselines. Use deterministic output and timing; shell commands and `Screenshot` still have side effects.

### Screen assertions and regex camera targets

After `Wait`, use `Assert /passed/` or `AssertNot /failed/` to test the visible screen immediately. `Focus@300ms /passed/` zooms to 1.5× and `Spotlight /passed/` highlights the last matching visible row. Missing targets fail the run. `Hold 1s` is an alias for `Sleep 1s`.

### Developer diagnostics and JSON catalogs

`k7 doctor` checks tool paths and font selection. `k7 explain demo.tape` prints parsed commands (including potentially sensitive inputs) without running them; `k7 lint demo.tape` flags long sleeps and suspicious input. `k7 fmt demo.tape` normalizes whitespace to stdout after checking parsed commands. `k7 inspect [demo.k7] --json` reports capabilities or recording metadata. `validate`, `themes`, `presets`, `settings`, `frames` and `backgrounds` also support `--json`.

### Offline browser studio

After capture, run `k7 studio --web demo.k7 -o studio.html`. Open the standalone page to switch between five pre-rendered styles, scrub, play and download animated SVGs. It needs no server or network. The page embeds all five recordings; treat it like the source recording.

### Read-only MCP tools

Configure a stdio client to start `k7 mcp` to list themes and presets and preview styles as PNG. `k7 mcp demo.k7` additionally grants access to inspect and export that recording as SVG text. Only select recordings you want to share with the client. Clients can check inline text with `validate_tape` (no `Source` resolution). **`k7 mcp --trusted-tape demo.tape` executes the tape and includes once at startup**, ignoring `Output` and rejecting `Screenshot`. `render_tape` returns that cached SVG. Clients cannot supply commands to execute or select files.

### Visual profiles, parallel batch export and benchmarking

`k7 init` creates a starter `k7.toml` and `.k7/`. Use `k7 preview --profile k7.toml` to apply a flat TOML file of visual settings. Profiles override tape settings; presets and `--set` take precedence over profiles. `k7 batch *.k7 --jobs 2 --extension svg --out-dir renders` renders recordings concurrently, rejecting duplicate output names. `k7 benchmark --runs 10 --profile k7.toml` measures sample rendering including font loading and PNG encoding, not shell execution or video encoding.

### Edit a recording in Studio

Scrub to a frame, split, drag either clip edge to trim or restore frames, or delete the selected clip. Gaps show removed footage. The trim buttons keep the current frame. Set a zoom and click the preview to center it. **Save edits** downloads a non-destructive decision list; run `k7 render demo.k7 --edits edit.json -o final.mp4` with the same capture. A zoom above 1× replaces the camera track with cuts; entering a caption replaces the caption track. The preview overlays edits on the original SVG, so use the CLI for an accurate final render. Original SVG includes even deleted footage. The tape editor opens and saves text locally without executing commands.

### Smart capture and export limits

`k7 capture demo.tape --smart` follows typing, caps static holds at one second, samples fast scrolling bursts and briefly zooms in on English result lines like `error:` or `Finished`. Use manual controls instead for precise timing. `--max-idle` applies last.

`k7 render demo.k7 -o demo.mp4 --set MaxBytes=2000000` tries up to four quality levels for software MP4/WebM. Optimized GIF and hardware MP4 get one attempt. Over-budget exports fail without replacing the destination. For compatible FFmpeg builds and devices, select `--set VideoEncoder=h264_videotoolbox`, `h264_nvenc` or `h264_qsv` for MP4. Default: `libx264`.

### Editor support, migration, thumbnails and benchmarks

Generate completion scripts with `k7 completions bash` (also zsh, fish, PowerShell and Elvish). `k7 migrate old.tape > new.tape` rewrites VHS WindowBar and MarginFill settings in the top-level file. Validate the result before running. `k7 capture demo.tape --var PROJECT=demo` sets a child shell variable; reference `$PROJECT` in shell commands. Avoid secrets on command lines. `k7 thumbnail demo.k7 --at 1.5 -o cover.png` renders a still at 1.5 seconds.

Use `k7 lsp` as a stdio language server for .tape files. It checks syntax and settings on full-document changes, skips external sources and offers setting completions. For VS Code, run `npm ci --prefix editors/vscode` with k7 on PATH, then `code --extensionDevelopmentPath="$PWD/editors/vscode" examples/quickstart.tape` in a trusted workspace. The extension highlights tape syntax. Use **k7: Run Trusted Tape and Preview** on a saved tape for an animated SVG beside the editor. Each run requires confirmation because tapes execute shell commands.

Compare end-to-end Docker GIF rendering with `docker build -t k7:roadmap .`, `docker pull ghcr.io/charmbracelet/vhs:latest` and `python3 benchmarks/compare.py --runs 5` on Linux/macOS. Pass pinned images via `--vhs` and `--k7`. The script runs the same public tape offline, discards one warm-up, and reports image IDs, elapsed time including container startup and file sizes. Renderers differ visually; this is not a quality comparison.

### Community profile gallery and optional GHCR builds

Run `k7 gallery --community profiles -o index.html` to build a standalone site with downloadable styles. Expand **Compare themes** to customize two browser-rendered mockups and save a PNG without running shell commands. Try `k7 preview --profile profiles/lagoon.toml`. To contribute, add a flat TOML file named with letters, digits or hyphens (≤8 KiB). Use exact built-in Theme, Frame and Background names, Margin (0–120), and FontFamily (JetBrains Mono, Fira Code or DejaVu Sans Mono). The Docker image includes all three fonts. Community profiles cannot specify assets or commands. For your own branding, add Watermark, WatermarkPosition and WatermarkOpacity in a private `--profile`.

The manual **Build gallery and container** workflow uploads the static site as a workflow artifact. Only selecting **publish_image** on main pushes `ghcr.io/<owner>/k7:sha-<commit>`. No site deployment is configured.

## Options

```bash
# Record and play in a Kitty-graphics terminal (Ghostty, Kitty, WezTerm)
k7 demo.tape --preview

# Smaller GIFs (capped palette, bayer dither, optional gifsicle pass)
k7 demo.tape --optimize

# Re-record automatically whenever demo.tape changes
k7 watch demo.tape

# Interactive live studio (pass a .tape or .cast to scrub timeline & drop keyframes)
k7 studio [demo.tape|session.cast]

# Render an asciinema v2 .cast recording directly into GIF/MP4/SVG/PNG
k7 session.cast -o demo.gif

# CI freshness check (re-record and verify committed outputs; --update refreshes)
k7 check demo.tape

# Record two tapes in parallel and compose side by side
k7 compare a.tape b.tape -o diff.gif
k7 compare a.tape b.tape --engine svg  # writes compare.svg

# Record an interactive shell session (`--shell zsh`, `-o demo.tape`)
k7 record > demo.tape

# Override outputs (.gif .mp4 .webm .svg .cast .png .txt .srt .vtt .chapters dir/)
k7 demo.tape -o demo.svg
k7 demo.tape --engine svg       # demo.gif in the tape becomes demo.svg
k7 demo.tape --engine native -o demo.gif  # force Rust GIF encoding

# Override any Set from the command line
k7 demo.tape --set Frame=gnome --set Background=ocean

# Read the tape from stdin
k7 - < demo.tape

# Still of the look in <1s, no shell (add --preview to show inline)
k7 preview --set Device=macbook

# Parse-check without running
k7 validate *.tape

# List built-in options
k7 settings | themes | frames | backgrounds
```

Tape playback with `--preview` reports elapsed time while recording and shows the font family k7 selected. Inline previews scale to fit the terminal while preserving the aspect ratio. Resize the terminal to make live playback larger, even while paused.

## Examples

Every example below is a self-contained `.tape` in [`examples/`](examples/) — click any title to view the tape or re-record it with `k7 examples/<name>.tape`.

### [The Last Uplink](examples/space-crawl.tape) — a 3D terminal crawl

<img src="public/examples/space-crawl.svg" width="900" alt="The Last Uplink: cyan terminal commands and gold mission logs recede toward a blue planetary sunrise under a ringed moon.">

A dead star sends a recording of tomorrow’s terminal session. The whole 26-second loop is a **31 KB SVG** — no JavaScript, video or external assets.

```sh
k7 examples/space-crawl.tape
```

To use it on your own tape, add `Set SpaceCrawl 26s` and write an `.svg`. Instead of replaying the timeline, k7 projects the **last visible terminal screen** into the distance. Keep the lines you want on screen, use blank rows for pauses, and set the first character’s ANSI color or bold style to tint a row or make it a heading. `Set Title` labels the terminal. Open the SVG in a browser; raster outputs and `--preview` still show the normal recording.

### [Quickstart](examples/quickstart.tape) — cell-based `Columns` / `Rows` sizing & Catppuccin Mocha

<img src="public/examples/quickstart.svg" width="720" alt="Quickstart example with Set Columns, Set Rows, and Catppuccin Mocha">

### [Zoom & Captions](examples/zoom-and-caption.tape) — focus pull with subtitle overlay

<img src="public/examples/zoom-and-caption.svg" width="720" alt="Zoom and Caption example">

### [3D Tilt & Live Resize](examples/tilt-and-resize.tape) — perspective tilt and live PTY reflow

<img src="public/examples/tilt-and-resize.svg" width="720" alt="3D Tilt and Live Resize example">

### [Scrollback](examples/scrollback.tape) — smooth `ScrollUp` / `ScrollDown` through history

<img src="public/examples/scrollback.svg" width="720" alt="ScrollUp and ScrollDown example">

### [Spotlight, Keystroke HUD & Watermark](examples/spotlight-and-hud.tape) — row dimming, live keycap badges, corner watermark & `.srt` export

<img src="public/examples/spotlight-and-hud.svg" width="720" alt="Row spotlight, keystroke HUD, and watermark example">

### [AutoZoom, Human Typing & Smooth Cursor](examples/auto-zoom.tape)

<img src="public/examples/auto-zoom.svg" width="720" alt="The camera follows a long command, holds as the results appear, then eases back out.">

`Set AutoZoom on` follows visible typing without chasing the prompt after Enter. A `Sleep` of at least one second holds the framing for 200 ms, then eases back out over 750 ms. Use `Set SmoothCursor on` for cursor glide and `Set HumanTyping on` for varied keystroke timing.

### [Glassmorphism & Animated Background](examples/glassmorphism.tape) — frosted translucent window (`WindowOpacity` + `BackdropBlur`) over a drifting wallpaper

<img src="public/examples/glassmorphism.svg" width="720" alt="Glassmorphism and AnimatedBackground example">

### [Title Cards, Color Emoji & Ligatures](examples/title-cards.tape) — `TitleCard` / `OutroCard` overlays, RGBA color emoji & OpenType coding ligatures

<img src="public/examples/title-cards.svg" width="720" alt="TitleCard, OutroCard, color emoji, and ligatures example">

### Choosing an animation engine

For tape and cast rendering, use `--engine` or put `Set Engine svg` in a tape. The flag wins over tape settings and `--set`.

| Engine | Animation outputs | Behavior |
| --- | --- | --- |
| `auto` (default) | SVG, GIF, MP4, WebM | Follow extensions. Prefer FFmpeg for GIF unless unavailable or `K7_NATIVE_GIF` is set. |
| `svg` | Animated SVG | Replace GIF, MP4 and WebM extensions in tape outputs with .svg. Without outputs, write out.svg (or input.svg for input.cast). |
| `native` | SVG, GIF | Never use FFmpeg. Reject MP4 and WebM. |
| `ffmpeg` | GIF, MP4, WebM | Require FFmpeg for animation, even if `K7_NATIVE_GIF` is set. |

Explicit `-o` paths are never renamed. Incompatible formats fail before recording. PNGs, transcripts and other non-animation outputs are unchanged.

The header and all animations in this gallery use self-contained SVGs, with no JavaScript or FFmpeg. SVG follows the recording timeline for zoom, tilt, resize, smooth cursors, highlights, captions, keystrokes, watermarks and title cards. For side-by-side SVGs, use `k7 compare a.tape b.tape -o diff.svg`; the shorter recording holds its last frame until both loop.

Use a modern browser for playback. Fonts, emoji and ligatures depend on the viewer. SVG shares the raster renderer’s camera projection and preset wave shapes. Text is projected one row at a time, and device frames, lighting and blur are approximations; custom background images and image watermarks are embedded as PNGs. Use GIF or video when you need the raster renderer’s exact appearance.

### [Animated SVG](examples/animated-svg.tape) — pure-vector self-contained `.svg` output (zero `ffmpeg`)

<img src="public/examples/animated-svg.svg" width="720" alt="Pure-vector animated SVG example">

### [Side-by-Side Comparison](examples/compare-left.tape) — `k7 compare` dark vs. light themes

<img src="public/examples/compare.svg" width="720" alt="k7 compare side-by-side recording example">

### [Device Mockups](examples/macbook.tape) — `macbook`, `browser`, `ipad`, and `iphone`

| [MacBook](examples/macbook.tape) | [Browser](examples/browser.tape) |
|---|---|
| <img src="public/examples/macbook.png" width="420" alt="MacBook device bezel example"> | <img src="public/examples/browser.png" width="420" alt="Browser window mockup example"> |

| [iPad Pro](examples/ipad.tape) | [iPhone](examples/iphone.tape) |
|---|---|
| <img src="public/examples/ipad.png" width="420" alt="iPad Pro device bezel example"> | <img src="public/examples/iphone.png" width="240" alt="iPhone Dynamic Island mockup example"> |

## Interactive Studio

Dial in a look live inside any Kitty-graphics terminal (Ghostty, Kitty, WezTerm, Konsole) without re-recording on every tweak:

```bash
# Start from a blank sample canvas
k7 studio

# Or preload settings from an existing tape
k7 studio examples/demo.tape

# Alias
k7 preview --interactive examples/demo.tape
```

| Key | Action |
|---|---|
| `t` / `T` | Cycle next / previous theme |
| `f` / `F` | Cycle next / previous window frame |
| `b` / `B` | Cycle next / previous background preset |
| `d` / `D` | Cycle device mockup (`none`, `macbook`, `ipad`, `iphone`, `browser`) |
| `p` / `P` | Adjust 3D tilt pitch |
| `y` / `Y` | Adjust 3D tilt yaw |
| `z` / `Z` | Zoom in / out |
| `r` | Reset tilt and zoom |
| `w` | Export the chosen `Set ...` lines to stdout and exit |
| `q` / `Esc` | Quit without exporting |

Pressing `w` prints a ready-to-paste `.tape` block:

```tape
Set Theme "Catppuccin Mocha"
Set Frame "macos"
Set Background "sequoia"
Set Device "macbook"
Set Tilt "4 -6"
```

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
- Commands: `Zoom`, `Tilt`, `Caption`, `Resize`, `Highlight` (`Spotlight`), `TitleCard`, `OutroCard`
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
