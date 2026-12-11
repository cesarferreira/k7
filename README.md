<div align="center">
  <h1>k7</h1>
  <p>
    Record terminal GIFs and videos from tape scripts
  </p>

  <p>
    <a href="https://github.com/cesarferreira/k7/actions/workflows/rust-tests.yml"><img alt="Tests" src="https://img.shields.io/github/actions/workflow/status/cesarferreira/k7/rust-tests.yml?branch=main&logo=github&color=007ACC&label=tests"></a>
    <a href="https://crates.io/crates/k7"><img alt="Crates.io" src="https://img.shields.io/crates/v/k7?color=blue"></a>
    <a href="https://crates.io/crates/k7"><img alt="Downloads" src="https://img.shields.io/crates/d/k7.svg?color=blue"></a>
    <img alt="Rust" src="https://img.shields.io/badge/rust-1.100+-orange?logo=rust">
    <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  </p>

  <img src="public/demo.gif" width="900" alt="k7 demo: macOS frame on the sonoma wallpaper with 3D tilt, zoom, resize, and captions">
</div>

---

`k7` (say it in French: *ka-sept*, cassette) is a Rust take on [charmbracelet/vhs](https://github.com/charmbracelet/vhs). It reads the same `.tape` language, but renders natively, with no browser and no ttyd: a real shell runs in a PTY, a VT emulator tracks the screen, and frames are rasterized in Rust. It adds window frames, wallpapers, a MacBook device, and an agent skill.

## Install

Requires [Rust](https://rustup.rs) **1.100+** and `~/.cargo/bin` on your `PATH`.

```bash
cargo install k7
```

Verify:

```bash
k7 --help
```

## Quick start

```bash
k7 new demo            # writes demo.tape
k7 record > demo.tape  # record an interactive shell session into a tape (or `-o demo.tape`)
k7 demo.tape           # records demo.gif
```

```tape
Output demo.gif
Output demo.mp4

Set Width 1200
Set Height 640
Set Theme "Catppuccin Mocha"       # or "auto" to match your live terminal palette (`k7 themes detect` exports it as JSON)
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
> The GIF above is [`examples/demo.tape`](examples/demo.tape). Re-record it with `k7 examples/demo.tape`.

## Options

```bash
k7 demo.tape --preview                   # play live in a Kitty-graphics terminal (Ghostty, Kitty, WezTerm)
k7 record > demo.tape                    # record an interactive shell session (`--shell zsh`, `-o demo.tape`)
k7 demo.tape -o demo.mp4                 # override outputs (.gif .mp4 .webm .png .txt dir/)
k7 demo.tape --set Frame=gnome --set Background=ocean   # override any Set
k7 - < demo.tape                         # read the tape from stdin
k7 preview --set Device=macbook          # still of the look in <1s, no shell (add --preview to show inline)
k7 validate *.tape                       # parse-check without running
k7 settings | themes | frames | backgrounds   # list options
```

Inline previews scale to fit the terminal while preserving the aspect ratio. Resize the terminal to make live playback larger, even while paused.

## Examples

Every example below is a self-contained `.tape` in [`examples/`](examples/) — click any title to view the tape or re-record it with `k7 examples/<name>.tape`.

### [Quickstart](examples/quickstart.tape) — cell-based `Columns` / `Rows` sizing & Catppuccin Mocha

<img src="public/examples/quickstart.gif" width="720" alt="Quickstart example with Set Columns, Set Rows, and Catppuccin Mocha">

### [Zoom & Captions](examples/zoom-and-caption.tape) — focus pull with subtitle overlay

<img src="public/examples/zoom-and-caption.gif" width="720" alt="Zoom and Caption example">

### [3D Tilt & Live Resize](examples/tilt-and-resize.tape) — perspective tilt and live PTY reflow

<img src="public/examples/tilt-and-resize.gif" width="720" alt="3D Tilt and Live Resize example">

### [Scrollback](examples/scrollback.tape) — smooth `ScrollUp` / `ScrollDown` through history

<img src="public/examples/scrollback.gif" width="720" alt="ScrollUp and ScrollDown example">

### [MacBook Device Frame](examples/macbook.tape) — `Set Device "macbook"` static PNG

<img src="public/examples/macbook.png" width="720" alt="MacBook device bezel example">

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

## Backgrounds and devices

```tape
Set Background "sonoma"            # sonoma ventura ocean sunset forest aurora graphite paper
Set Background "#1e1e2e"           # solid
Set Background "#ff0080 #7928ca"   # gradient
Set Background "wallpaper.jpg"     # image, cover-fit
Set Device "macbook"               # draw a MacBook around it
Set Backdrop "#ffffff"             # color around the device
```

A background or frame automatically adds a margin around the window. Set it yourself with `Set Margin`.

<img src="public/screenshot.png" width="700" alt="k7 MacBook device with the macos-seamless frame">

## Agent skill

The binary ships a `SKILL.md` that teaches any coding agent to plan, preview, write, record, and verify tapes.

```bash
k7 skill --install              # ~/.claude/skills/k7/SKILL.md
k7 skill --install ./.agents    # any other skills dir
k7 skill > SKILL.md             # print it
```

Source: [`skills/k7/SKILL.md`](skills/k7/SKILL.md).

## Effects: Zoom, 3D Tilt, Resize, and Captions

Beyond VHS commands, `k7` adds animated compositor effects that run concurrently with typing and output (controlled by `Set Easing` and `Set Transition`):

```tape
Set Easing "ease-out"               # linear | ease-in | ease-out | ease-in-out | spring
Set Transition 350ms                # default duration when @duration is omitted
Set CaptionPosition "bottom"        # bottom | top

Caption "Install k7"
Type "cargo install k7"
Enter

Zoom@400ms 1.6 cursor               # zoom onto cursor, center, X% Y%, or row N
Tilt@500ms 8 -12                    # 3D perspective pitch yaw [roll] in degrees
Resize@400ms 800 500                # resize window + send SIGWINCH to PTY

Zoom@400ms reset                    # reset zoom / tilt / window size
Tilt@400ms reset
Resize@400ms reset
Caption ""                          # clear caption (or use Caption@3s "..." to auto-dismiss)
```

Static `Set Tilt`, `Set Zoom`, and `Set Caption` also work with `k7 preview`.

## Tape compatibility

These VHS commands are supported: `Output`, `Require`, `Set`, `Env`, `Type`, `Sleep`, `Hide`, `Show`, `Wait[+Line|+Screen]`, `ScrollUp`, `ScrollDown`, `Screenshot`, `Copy`, `Paste`, `Source`, every key (`Enter`, `Ctrl+C`, `Alt+.`, `Shift+Tab`, …), and the `Columns`, `Rows`, `WindowBar`, `MarginFill`, `BorderRadius` and `LoopOffset` settings, plus `k7 record`.

Additions:
- Commands: `Zoom`, `Tilt`, `Caption`, `Resize`
- Settings: `Frame`, `Title`, `Background`, `Device`, `Backdrop`, `Easing`, `Transition`, `Zoom`, `Tilt`, `Caption`, `CaptionPosition`, `CaptionSize`, `CaptionColor`, `CaptionBackground`

## Requirements

- `ffmpeg` on `PATH` for GIF, MP4 and WebM. PNG, `.txt` and frame directories don't need it.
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
