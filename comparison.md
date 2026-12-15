# k7 vs. VHS

Both tools turn `.tape` scripts into terminal demos. **Choose k7** if you want to run a command once, then edit the recording or export it in several styles and formats. **Choose VHS** if you rely on Charm’s GIF hosting, its built-in SSH server, or an existing VHS workflow whose output you want to preserve.

This comparison covers [k7](README.md) at `f37519a` and [VHS v2.0.0](https://github.com/charmbracelet/vhs/releases/tag/v2.0.0). **Neither requires a browser to render.** VHS v2 replaced Chrome and `ttyd` with its own renderer built on CVT. Older comparisons that cite those dependencies describe VHS v1.

## What changes in practice?

| Workflow | k7 | VHS v2 |
| --- | --- | --- |
| Script a demo | Run a `.tape` or create one with `k7 record`. | Run a `.tape` or create one with `vhs record`. |
| Export several files | Multiple `Output` lines or repeated `-o` flags. | Multiple `Output` lines or repeated `-o` flags. |
| Revisit a recording | Save terminal screens, timing and effects to `.k7`. Render later without running the commands again. Also imports asciinema v2 `.cast`. | `vhs record` saves an editable **script**. Running it again executes the commands again. |
| Pick a format | GIF, MP4, WebM, PNG, frame sequences, animated SVG, `.cast`, text, subtitles and chapters. | GIF, MP4, WebM, PNG screenshots and frame sequences, `.txt` and `.ascii` for testing. |
| Install dependencies | FFmpeg for MP4 and WebM. GIF has a native fallback; SVG and PNG need no FFmpeg. | The [installation guide](https://github.com/charmbracelet/vhs/blob/v2.0.0/README.md#installation) requires FFmpeg on `PATH`. |
| Style a recording | 358 themes, including all 348 VHS v2 theme names, plus presets, wallpapers, device frames, camera moves and watermarks. | 348 themes, custom palettes, typography, window bars, margins and rounded corners. |
| Edit a demo | Trim and split clips, position the camera and add captions in [offline Studio](README.md#edit-a-recording-in-studio). Export the edits for CLI rendering. | Edit the tape’s commands, waits and settings, then render it again. |
| Test documentation | `k7 validate`, screen assertions, `k7 check` and `k7 docs --check` for byte-for-byte asset comparisons. | `vhs validate`, [text snapshots and the VHS GitHub Action](https://github.com/charmbracelet/vhs/blob/v2.0.0/README.md#continuous-integration). |
| Share the result | Generate files locally, including paired light/dark SVGs and a `<picture>` snippet for your own site or README. | `vhs publish` uploads a GIF to `vhs.charm.sh`; `vhs serve` starts a self-hosted SSH service. |

## Try both on the same tape

The [benchmark tape](benchmarks/demo.tape) uses Bash to run `echo hello`. With both CLIs installed, run these commands from the repository root:

```sh
vhs benchmarks/demo.tape -o vhs.gif
k7 benchmarks/demo.tape -o k7.gif
```

Both tools can generate several outputs in one pass. The difference shows up **after** the original run. For example, if a demo starts a slow build or depends on data that changes, capture it once and reuse the same result:

```sh
k7 capture benchmarks/demo.tape -o demo.k7
k7 render demo.k7 --preset minimal -o readme.svg
k7 render demo.k7 --preset cinematic --format vertical -o story.mp4
k7 studio --web demo.k7 -o studio.html
```

Open `studio.html`, trim a clip and select **Save edits**. Put the downloaded `edit.json` next to `demo.k7`, then run `k7 render demo.k7 --edits edit.json -o edited.mp4`. The HTML embeds the original footage, including any sections you cut. Share the final render rather than the Studio file if the original contains private material.

## Benchmark: one short GIF

On this tape, k7 finished **0.40 seconds sooner** at the median (12% less wall time than VHS). The two tools render differently, so the smaller GIF is not evidence of better compression at equal quality.

| Renderer | Median wall time | Range | GIF size (all five runs) |
| --- | ---: | ---: | ---: |
| k7 `f37519a` | 2.971 s | 2.869–3.121 s | 4,793 bytes |
| VHS v2.0.0 | 3.370 s | 3.270–3.371 s | 5,380 bytes |

The [benchmark script](benchmarks/compare.py) ran each image once to warm up, then five times with networking disabled. The host ran Linux x86-64 on an AMD EPYC 7763 with Docker 27.4.0. Both runs requested 640×360, 15 fps, an 18 px font and 50 ms typing intervals. The timer includes container startup, typing, a one-second sleep and GIF encoding, but not image builds or pulls. It measures the whole command, not just rendering speed. It does not predict performance on long recordings or high-resolution video.

To reproduce from the repository root at `f37519a`:

```sh
vhs_image=ghcr.io/charmbracelet/vhs@sha256:7aeb3b71e4bb872e0177b6945a622c252ee9ced46b7a0007ede1b96c557799ca
docker pull "$vhs_image"
docker build -t k7:f37519a .
python3 benchmarks/compare.py --runs 5 --k7 k7:f37519a --vhs "$vhs_image"
```

## Separate benchmark: PNG frame export in k7

This compares **two k7 builds, not k7 against VHS**. Exporting a [10-second recording with pauses](benchmarks/holds.cast) took **8.478 s** before the optimization (`5d6d414`) and **0.515 s** after (`fdfe4f4`) at the median. That's a **16.5× speedup** with all 500 PNGs byte-for-byte identical.

The recording has only 10 distinct terminal screens. At 50 fps, many frames repeat, so k7 can reuse compressed PNGs within each 64-frame batch. Expect less benefit when every frame changes. This result does not measure GIF or video encoding.

The [frame benchmark](benchmarks/frames.py) runs local release binaries without Docker on the same host, alternating run order. It discards one warm-up per build, times three exports each and checks the files outside the timer. We used DejaVu Sans Mono at 22 px (1274×824). Pass paths to the two binaries built with `cargo build --locked --release` in the order shown:

```sh
python3 benchmarks/frames.py /path/to/k7-5d6d414 /path/to/k7-fdfe4f4
```

## Moving an existing VHS tape

1. Run `k7 validate demo.tape` first. Common instructions such as `Type`, `Enter`, `Wait`, `Source`, `Hide` and `Show` work in both tools. See [tape compatibility](README.md#tape-compatibility).
2. If you want k7’s setting names, run `k7 migrate demo.tape > demo-k7.tape`. This rewrites top-level `WindowBar` and `MarginFill` settings, not included files. Keep the original if you still use VHS.
3. Compare the result visually. Pin the same font, grid dimensions and theme, and check line wrapping, cursor placement and waits. A matching theme name does not guarantee identical pixels or timing.

Both tools run real shell commands. Review tapes and included files before executing them. Validation is not a sandbox.
