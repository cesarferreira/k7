---
name: k7
description: Record terminal demos as GIF, MP4, WebM or PNG from a scripted `.tape` file with the `k7` CLI, optionally inside a macOS/Windows/GNOME window frame, on a wallpaper, or on a MacBook. Use when asked for a terminal GIF/video/screenshot, a README or launch demo of a CLI/TUI, or to write or fix a `.tape` file (charmbracelet/vhs syntax).
---

# k7

`k7` runs a real shell in a PTY, types what a `.tape` script says, and encodes what the screen shows. A tape is the **source of truth** for a demo: you write it, run it and look at the result, and you change the tape rather than editing the output.

## Steps

1. **Plan the take.** Write down what the viewer must see, in order: commands, the output that proves each one worked, and the final screen. Keep it to one idea and 5 to 20 seconds. You're done with this step when every beat maps to a command whose output you know, because you ran each command yourself.
2. **Pick the look as a tracer.** Run `k7 preview --set Frame=… --set Background=… --set Theme=… -o look.png` (add `--set Device=macbook` for a laptop shot) and open the PNG. It renders sample output in under a second without starting a shell, so iterate here until the frame, colours and size look right. Use `k7 frames`, `k7 backgrounds`, `k7 themes` and `k7 settings` for the options. Done when the PNG looks like the target.
3. **Write the tape.** Start from `k7 new demo`, capture an interactive session with `k7 record > demo.tape` (or `k7 record -o demo.tape`), or use the skeleton below. Put every `Set` at the top. Wrap setup (cd, env, `clear`) in `Hide`/`Show`. After each command, pace with `Wait` (it waits for the prompt) rather than a guessed `Sleep`, then add a short `Sleep` so viewers can read the output.
4. **Validate.** Run `k7 validate demo.tape`. Done when it prints `ok`.
5. **Record and inspect.** Run `k7 demo.tape` (or `k7 demo.tape --preview` to play it live in a Kitty-graphics terminal like Ghostty, Kitty, or WezTerm with `Space` pause, `←`/`→` step, `r` restart, `q` quit). Also add an `Output demo.png` (the last frame) or `Screenshot x.png` mid-tape, and **open the PNGs** to check them. A `.txt` output dumps every distinct screen as text, which is useful for asserting on content. Done when the last frame shows the intended end state with no typos, stray prompts, cut-off lines or errors.
6. **Hand off.** Report the output paths, the duration (printed as `captured N frames (X s)`) and the tape path, so the user can re-record later.

## Tape skeleton

```tape
Output demo.gif            # .svg .gif .mp4 .webm .png .txt or frames/ ; repeat for several outputs
Require git                # fail early if a program is missing

Set Width 1200             # whole output canvas in px (or use `Set Columns 80` / `Set Rows 24`)
Set Height 640
Set FontSize 22
Set Theme "Catppuccin Mocha"   # or "auto" for live terminal colors (`k7 themes detect` exports as JSON)
Set Frame "macos"          # window chrome
Set Title "my-tool"
Set Background "sonoma"    # wallpaper behind the window; adds a margin automatically
# Set Device "macbook"     # draw a MacBook around the wallpaper

Hide
Type "cd ~/project && clear"
Enter
Show

Type "my-tool --help"
Sleep 300ms
Enter
Wait                       # until the prompt (`>` by default) returns
Sleep 2s
```

## Command reference

| Command | Meaning |
|---|---|
| `Type[@50ms] "text"` | Type text. Strings are raw (`\n` is typed as two chars); use `'…'` or `` `…` `` to include `"`. |
| `Enter` `Tab` `Space` `Backspace` `Escape` `Up` `Down` `Left` `Right` `PageUp` `PageDown` `Home` `End` `Delete` `Insert` | Keys. Optional `@speed` and repeat count: `Backspace@80ms 5`. |
| `Ctrl+C` `Alt+.` `Shift+Tab` `Ctrl+Alt+X` | Key chords. |
| `Sleep 500ms` / `Sleep 2` | Pause. A bare number means seconds. |
| `Wait` / `Wait+Screen@10s /regex/` | Block until the cursor line (or the whole screen) matches. Times out with the screen in the error message. |
| `Hide` / `Show` | Stop or resume capturing frames. The shell keeps running. |
| `ScrollUp[@50ms] [N]` / `ScrollDown[@50ms] [N]` | Scroll through terminal scrollback history (10,000-line buffer). |
| `Screenshot path.png` | Save the current frame. |
| `Copy "text"` / `Paste` | Internal clipboard. `Paste` types it. |
| `Env KEY "value"` | Environment for the shell. |
| `Source other.tape` | Inline another tape (its `Output` lines are ignored). |
| `Zoom[@400ms] 1.6 [center\|cursor\|X% Y%\|row N]` / `Zoom reset` | Smoothly zoom the camera (non-blocking). `cursor` tracks the terminal cursor. |
| `Tilt[@500ms] pitch yaw [roll]` / `Tilt reset` | 3D perspective tilt of the window in degrees (`-60..60`, non-blocking). |
| `Highlight[@350ms] "row 3..5"` / `Highlight reset` | Dim all rows outside the spotlight range (alias: `Spotlight`). |
| `Caption[@3s] "text"` / `Caption ""` | Show an on-screen caption pill (fades in/out; optional `@duration` auto-dismisses; exports to `.srt`/`.vtt`/`.chapters`). |
| `TitleCard[@2s] "Title" ["Sub"]` / `OutroCard` | Full-canvas faded title or outro card overlay. |
| `Resize[@400ms] W H` / `Resize WxH` / `Resize reset` | Resize the terminal window inside the canvas and send `SIGWINCH` to the PTY. |
| `Set Key value` | Settings: run `k7 settings`. Includes `Keystrokes`, `Watermark`, `Sound`, `Optimize`, `WindowOpacity`, `BackdropBlur`, `AnimatedBackground`, `HumanTyping`, `SmoothCursor`, `AutoZoom`, and `Ligatures`. |

## Look

- **Frames:** `none` `minimal` `macos` `macos-seamless` `macos-light` `rings` `windows` `gnome`. For a custom frame, run `k7 frames macos > my.toml`, edit the colours, bar height and buttons, then `Set Frame "my.toml"` (resolved relative to the tape).
- **Backgrounds:** a preset (`k7 backgrounds`), `"#1e1e2e"`, a gradient `"#ff0080 #7928ca"`, or an image path (cover-fit).
- **Device:** `macbook`, `ipad`, `iphone`, or `browser`. Without a `Background` it defaults to `sonoma`. `Set Backdrop` colours the area around the device.
- **3D crawl:** `Set SpaceCrawl 26s` with `Output story.svg` projects the final visible terminal screen into space instead of playing the timeline. See `examples/space-crawl.tape`. Inspect the SVG in a browser, not `--preview`.
- **Workflows:** `k7 watch demo.tape` re-records on save, `k7 studio [demo.tape|session.cast]` opens an interactive timeline scrubber & keyframe editor (or live style picker with no file), `k7 check demo.tape` verifies committed outputs in CI, `k7 compare a.tape b.tape -o out.svg` composes two tapes side by side without FFmpeg, and `.svg` / `.cast` outputs + `.cast` inputs are supported natively.
- Pair `macos-light` or `paper` with a light theme such as `GitHub Light` or `Catppuccin Latte`.
- `--set Key=Value` on the command line overrides the tape, which is handy for one tape rendered in several looks. `-o file` replaces the tape's outputs.

## Gotchas

- The shell starts clean: bash/zsh/fish run without user rc files and with a `> ` prompt, which is what `Wait` matches. To use another prompt, set `Set WaitPattern`. `Set Shell "nu"` (or any command) runs that program as-is.
- Recording runs in real time, so a tape with 30s of sleeps takes about 30s.
- Only MP4 and WebM require `ffmpeg` by default. Use `--engine svg` to convert tape animation outputs to SVG, `--engine native` for FFmpeg-free GIF/SVG, or `--engine ffmpeg` to require FFmpeg for GIF/video. Explicit `-o` paths must match the engine.
- If the terminal grid is too small, the error tells you so. Raise `Width`/`Height`, or lower `FontSize`/`Padding`/`Margin`.
- Fonts come from the system (default JetBrains Mono, falling back to any monospace font). `Set FontFamily "/path/Font.ttf"` pins a file for reproducible output.
