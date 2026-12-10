<div align="center">
  <h1>vhs-rs</h1>
  <p>
    Record terminal GIFs and videos from tape scripts
  </p>

  <p>
    <a href="https://github.com/cesarferreira/vhs-rs/actions/workflows/rust-tests.yml"><img alt="Tests" src="https://img.shields.io/github/actions/workflow/status/cesarferreira/vhs-rs/rust-tests.yml?branch=main&logo=github&color=007ACC&label=tests"></a>
    <a href="https://crates.io/crates/vhs-rs"><img alt="Crates.io" src="https://img.shields.io/crates/v/vhs-rs?color=blue"></a>
    <a href="https://crates.io/crates/vhs-rs"><img alt="Downloads" src="https://img.shields.io/crates/d/vhs-rs.svg?color=blue"></a>
    <img alt="Rust" src="https://img.shields.io/badge/rust-1.100+-orange?logo=rust">
    <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  </p>

  <img src="public/demo.gif" width="900" alt="vhs-rs demo: macos frame on the sonoma wallpaper">
</div>

---

A Rust take on [charmbracelet/vhs](https://github.com/charmbracelet/vhs). It reads the same `.tape` language, but renders natively, with no browser and no ttyd: a real shell runs in a PTY, a VT emulator tracks the screen, and frames are rasterized in Rust. It adds window frames, wallpapers, a MacBook device, and an agent skill.

## Install

Requires [Rust](https://rustup.rs) **1.100+** and `~/.cargo/bin` on your `PATH`.

```bash
cargo install vhs-rs
```

Verify:

```bash
vhs-rs --help
```

## Quick start

```bash
vhs-rs new demo        # writes demo.tape
vhs-rs demo.tape       # records demo.gif
```

```tape
Output demo.gif
Output demo.mp4

Set Width 1200
Set Height 640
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
> The GIF above is [`examples/demo.tape`](examples/demo.tape). Re-record it with `vhs-rs examples/demo.tape`.

## Options

```bash
vhs-rs demo.tape -o demo.mp4                 # override outputs (.gif .mp4 .webm .png .txt dir/)
vhs-rs demo.tape --set Frame=gnome --set Background=ocean   # override any Set
vhs-rs - < demo.tape                         # read the tape from stdin
vhs-rs preview --set Device=macbook          # still of the look in <1s, no shell
vhs-rs validate *.tape                       # parse-check without running
vhs-rs settings | themes | frames | backgrounds   # list options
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
vhs-rs frames macos > my-frame.toml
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

<img src="public/screenshot.png" width="700" alt="vhs-rs MacBook device with the macos-seamless frame">

## Agent skill

The binary ships a `SKILL.md` that teaches any coding agent to plan, preview, write, record, and verify tapes.

```bash
vhs-rs skill --install              # ~/.claude/skills/vhs-rs/SKILL.md
vhs-rs skill --install ./.agents    # any other skills dir
vhs-rs skill > SKILL.md             # print it
```

Source: [`skills/vhs-rs/SKILL.md`](skills/vhs-rs/SKILL.md).

## Tape compatibility

These VHS commands are supported: `Output`, `Require`, `Set`, `Env`, `Type`, `Sleep`, `Hide`, `Show`, `Wait[+Line|+Screen]`, `Screenshot`, `Copy`, `Paste`, `Source`, every key (`Enter`, `Ctrl+C`, `Alt+.`, `Shift+Tab`, …), and the `WindowBar`, `MarginFill`, `BorderRadius` and `LoopOffset` settings.

Additions: `Frame`, `Title`, `Background`, `Device`, `Backdrop`.

## Requirements

- `ffmpeg` on `PATH` for GIF, MP4 and WebM. PNG, `.txt` and frame directories don't need it.
- A monospace font. The default is JetBrains Mono, falling back to any installed monospace font. Pin one with `Set FontFamily "/path/Font.ttf"`.
- `bash`, `zsh`, `fish` or `sh`. Each starts without your rc files and with a `> ` prompt.

## Troubleshooting

- **`Wait timed out`**: the error prints the screen it saw. Raise the timeout (`Wait@30s`) or change the pattern (`Set WaitPattern`).
- **`terminal area is only NxM cells`**: increase `Width`/`Height`, or lower `FontSize`/`Padding`/`Margin`.
- **Hidden setup still visible after `Show`**: end the hidden block with `clear`.

> [!TIP]
> Iterate on the look with `vhs-rs preview`. It renders in under a second and doesn't start a shell.

## License

MIT. See `LICENSE`.
