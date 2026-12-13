//! Side-by-side comparison renderer (`k7 compare left.tape right.tape -o out.gif`).

use crate::encode::{self, Kind};
use crate::render::Renderer;
use crate::runner::{self, Recording};
use crate::settings::Settings;
use crate::tape::Tape;
use crate::theme::Rgba;
use anyhow::{Context, Result, anyhow, bail};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use tiny_skia::{Pixmap, PixmapPaint, Transform};

pub struct CompareOpts {
    pub left: PathBuf,
    pub right: PathBuf,
    pub output: Option<PathBuf>,
    pub gap: u32,
    pub optimize: bool,
    pub preview: bool,
    pub quiet: bool,
}

fn record_side(path: &Path, quiet: bool) -> Result<(Recording, Settings, PathBuf)> {
    let tape = Tape::load(path)?;
    let mut settings = Settings::default();
    for (line, cmd) in &tape.commands {
        if let crate::tape::Command::Set(k, v) = cmd {
            settings
                .apply(k, v)
                .with_context(|| format!("{}:{line}", path.display()))?;
        }
    }
    let base_dir = path.parent().unwrap_or(Path::new(".")).to_path_buf();
    let mut renderer = Renderer::new(&settings, &base_dir)?;
    let log = |m: &str| {
        if !quiet {
            eprintln!("  [{}:] {m}", path.display());
        }
    };
    let rec = runner::run(&tape, &settings, &mut renderer, &log)?;
    Ok((rec, settings, base_dir))
}

fn compose_side_by_side(left: &Pixmap, right: &Pixmap, gap: u32, bg: Rgba) -> Pixmap {
    let mut w = left.width() + right.width() + gap;
    let mut h = left.height().max(right.height());
    // Ensure even dimensions for H.264/VP9 encoders
    w += w % 2;
    h += h % 2;
    let mut canvas = Pixmap::new(w, h).expect("compare canvas");
    canvas.fill(bg.skia());
    let ly = ((h - left.height()) / 2) as i32;
    let ry = ((h - right.height()) / 2) as i32;
    let rx = (left.width() + gap) as i32;
    canvas.draw_pixmap(
        0,
        ly,
        left.as_ref(),
        &PixmapPaint::default(),
        Transform::identity(),
        None,
    );
    canvas.draw_pixmap(
        rx,
        ry,
        right.as_ref(),
        &PixmapPaint::default(),
        Transform::identity(),
        None,
    );
    canvas
}

fn rgba(pm: &Pixmap) -> Vec<u8> {
    pm.pixels()
        .iter()
        .flat_map(|p| {
            let c = p.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        })
        .collect()
}

pub fn run(opts: CompareOpts) -> Result<()> {
    let quiet = opts.quiet;
    let left_path = opts.left.clone();
    let right_path = opts.right.clone();

    if !quiet {
        eprintln!(
            "  comparing {} vs {}...",
            left_path.display(),
            right_path.display()
        );
    }

    // Record both tapes in parallel.
    let h_left = std::thread::spawn(move || record_side(&left_path, quiet));
    let h_right = std::thread::spawn(move || record_side(&right_path, quiet));
    let (rec_l, set_l, base_l) = h_left
        .join()
        .map_err(|_| anyhow!("left recording thread panicked"))??;
    let (rec_r, set_r, base_r) = h_right
        .join()
        .map_err(|_| anyhow!("right recording thread panicked"))??;
    let mut ren_l = Renderer::new(&set_l, &base_l)?;
    let mut ren_r = Renderer::new(&set_r, &base_r)?;

    let fps = set_l.framerate.max(set_r.framerate).min(50);
    let dur_l = rec_l.frames.len() as f64 / (set_l.framerate as f64 * set_l.playback_speed as f64);
    let dur_r = rec_r.frames.len() as f64 / (set_r.framerate as f64 * set_r.playback_speed as f64);
    let total_secs = dur_l.max(dur_r);
    let total_frames = ((total_secs * fps as f64).ceil() as usize).max(1);
    let bg = set_l.theme.bg;

    let render_pair = |i: usize, rl: &mut Renderer, rr: &mut Renderer| -> Pixmap {
        let t = i as f64 / fps as f64;
        let fl = ((t * set_l.framerate as f64 * set_l.playback_speed as f64).floor() as usize)
            .min(rec_l.frames.len().saturating_sub(1));
        let fr = ((t * set_r.framerate as f64 * set_r.playback_speed as f64).floor() as usize)
            .min(rec_r.frames.len().saturating_sub(1));
        let fxl = rec_l.timeline.evaluate(fl);
        let fxr = rec_r.timeline.evaluate(fr);
        let cl = !set_l.cursor_blink
            || (fl as u64 * 1000 / set_l.framerate as u64 / 500).is_multiple_of(2);
        let cr = !set_r.cursor_blink
            || (fr as u64 * 1000 / set_r.framerate as u64 / 500).is_multiple_of(2);
        let pml = rl.render_with_effects(&rec_l.snapshots[rec_l.frames[fl] as usize], cl, &fxl);
        let pmr = rr.render_with_effects(&rec_r.snapshots[rec_r.frames[fr] as usize], cr, &fxr);
        compose_side_by_side(&pml, &pmr, opts.gap, bg)
    };

    let w = (ren_l.layout.width + opts.gap + ren_r.layout.width).next_multiple_of(2);
    let h = ren_l
        .layout
        .height
        .max(ren_r.layout.height)
        .next_multiple_of(2);

    if let Some(out) = &opts.output {
        encode::ensure_parent(out)?;
        match encode::kind_of(out)? {
            Kind::Svg => {
                let svg = crate::svg::comparison(
                    (&rec_l, &ren_l, &set_l),
                    (&rec_r, &ren_r, &set_r),
                    opts.gap,
                    total_secs,
                );
                std::fs::write(out, svg)?;
            }
            Kind::Png => {
                let last = render_pair(total_frames - 1, &mut ren_l, &mut ren_r);
                last.save_png(out)?;
            }
            k @ (Kind::Gif | Kind::Mp4 | Kind::Webm) => {
                let bin = which::which("ffmpeg").map_err(|_| {
                    anyhow!("ffmpeg not found; install it to write {}", out.display())
                })?;
                let mut cmd = Command::new(bin);
                cmd.args([
                    "-hide_banner",
                    "-loglevel",
                    "error",
                    "-y",
                    "-f",
                    "rawvideo",
                    "-pix_fmt",
                    "rgba",
                ])
                .args([
                    "-s",
                    &format!("{w}x{h}"),
                    "-framerate",
                    &fps.to_string(),
                    "-i",
                    "-",
                ]);
                match k {
                    Kind::Gif => {
                        let filter = if opts.optimize {
                            format!(
                                "[0:v]fps={},split[a][b];[a]palettegen=max_colors=128:stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=3:diff_mode=rectangle",
                                fps.min(20)
                            )
                        } else {
                            format!(
                                "[0:v]fps={fps},split[a][b];[a]palettegen=max_colors=256:stats_mode=diff[p];[b][p]paletteuse=dither=sierra2_4a:diff_mode=rectangle"
                            )
                        };
                        cmd.args(["-filter_complex", &filter, "-loop", "0"]);
                    }
                    Kind::Mp4 => {
                        cmd.args([
                            "-c:v",
                            "libx264",
                            "-pix_fmt",
                            "yuv420p",
                            "-crf",
                            "18",
                            "-preset",
                            "medium",
                            "-movflags",
                            "+faststart",
                        ]);
                    }
                    Kind::Webm => {
                        cmd.args([
                            "-c:v",
                            "libvpx-vp9",
                            "-pix_fmt",
                            "yuv420p",
                            "-crf",
                            "30",
                            "-b:v",
                            "0",
                        ]);
                    }
                    _ => unreachable!(),
                }
                let mut child = cmd
                    .arg(out)
                    .stdin(Stdio::piped())
                    .stdout(Stdio::null())
                    .stderr(Stdio::piped())
                    .spawn()?;
                {
                    let stdin = child.stdin.as_mut().expect("stdin");
                    for i in 0..total_frames {
                        let pm = render_pair(i, &mut ren_l, &mut ren_r);
                        stdin.write_all(&rgba(&pm))?;
                    }
                }
                let res = child.wait_with_output()?;
                if !res.status.success() {
                    bail!(
                        "ffmpeg failed for {}: {}",
                        out.display(),
                        String::from_utf8_lossy(&res.stderr).trim()
                    );
                }
            }
            _ => bail!("`k7 compare` supports svg, gif, mp4, webm, or png outputs"),
        }
        if !quiet {
            eprintln!("  wrote {} ({w}x{h}, {total_frames} frames)", out.display());
        }
    }

    if opts.preview {
        let last = render_pair(total_frames - 1, &mut ren_l, &mut ren_r);
        let png = last.encode_png()?;
        crate::preview::show_still(&png, w, h)?;
    }

    Ok(())
}
