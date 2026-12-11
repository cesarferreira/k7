//! Turns a recording into files: GIF/MP4/WebM via ffmpeg, PNG (last frame),
//! a PNG frame directory, or a plain-text transcript.

use crate::render::Renderer;
use crate::runner::Recording;
use crate::settings::Settings;
use anyhow::{Context, Result, anyhow, bail};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Gif,
    Mp4,
    Webm,
    Png,
    Frames,
    Text,
}

pub fn kind_of(path: &Path) -> Result<Kind> {
    if path.to_string_lossy().ends_with('/') {
        return Ok(Kind::Frames);
    }
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    Ok(match ext.as_str() {
        "gif" => Kind::Gif,
        "mp4" => Kind::Mp4,
        "webm" => Kind::Webm,
        "png" => Kind::Png,
        "txt" | "ascii" => Kind::Text,
        "" => Kind::Frames,
        _ => bail!(
            "unsupported output `{}` (gif, mp4, webm, png, txt, or a directory/)",
            path.display()
        ),
    })
}

pub fn ensure_parent(path: &Path) -> Result<()> {
    if let Some(p) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(p).with_context(|| format!("creating {}", p.display()))?;
    }
    Ok(())
}

/// Frame order after LoopOffset rotation.
pub fn frame_order(rec: &Recording, s: &Settings) -> Vec<usize> {
    let n = rec.frames.len();
    let offset = if s.loop_offset_percent {
        (s.loop_offset / 100.0 * n as f32).round() as usize
    } else {
        s.loop_offset.round() as usize
    } % n.max(1);
    (0..n).map(|i| (i + offset) % n).collect()
}

fn cursor_on(frame: usize, s: &Settings) -> bool {
    !s.cursor_blink || (frame as u64 * 1000 / s.framerate as u64 / 500).is_multiple_of(2)
}

fn ffmpeg(kind: Kind, path: &Path, s: &Settings, w: u32, h: u32) -> Result<Child> {
    let bin = which::which("ffmpeg")
        .map_err(|_| anyhow!("ffmpeg not found; install it to write {}", path.display()))?;
    let in_rate = format!("{}", s.framerate as f32 * s.playback_speed);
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
    .args(["-s", &format!("{w}x{h}"), "-framerate", &in_rate, "-i", "-"]);
    match kind {
        Kind::Gif => {
            let fps = s.framerate.min(50);
            cmd.args([
                "-filter_complex",
                &format!(
                    "[0:v]fps={fps},split[a][b];[a]palettegen=max_colors=256:stats_mode=diff[p];[b][p]paletteuse=dither=sierra2_4a:diff_mode=rectangle"
                ),
                "-loop",
                "0",
            ]);
        }
        Kind::Mp4 => {
            cmd.args([
                "-vf",
                "scale=trunc(iw/2)*2:trunc(ih/2)*2",
                "-c:v",
                "libx264",
                "-pix_fmt",
                "yuv420p",
            ])
            .args([
                "-crf",
                "18",
                "-preset",
                "medium",
                "-movflags",
                "+faststart",
                "-r",
            ])
            .arg(s.framerate.to_string());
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
            ])
            .args(["-row-mt", "1", "-deadline", "good", "-cpu-used", "4", "-r"])
            .arg(s.framerate.to_string());
        }
        _ => unreachable!("not an ffmpeg output"),
    }
    cmd.arg(path)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    cmd.spawn()
        .with_context(|| format!("starting ffmpeg for {}", path.display()))
}

/// Raw RGBA (straight alpha) for ffmpeg; our canvases are opaque except a
/// transparent Backdrop, which only survives in PNG.
fn rgba(pm: &tiny_skia::Pixmap) -> Vec<u8> {
    pm.pixels()
        .iter()
        .flat_map(|p| {
            let c = p.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        })
        .collect()
}

pub fn write_outputs(
    rec: &Recording,
    renderer: &mut Renderer,
    outputs: &[PathBuf],
    s: &Settings,
    log: &dyn Fn(&str),
) -> Result<()> {
    let order = frame_order(rec, s);
    let (w, h) = (renderer.layout.width, renderer.layout.height);
    let mut procs: Vec<(PathBuf, Child)> = Vec::new();
    let mut frame_dirs = Vec::new();
    for out in outputs {
        match kind_of(out)? {
            k @ (Kind::Gif | Kind::Mp4 | Kind::Webm) => {
                ensure_parent(out)?;
                procs.push((out.clone(), ffmpeg(k, out, s, w, h)?));
            }
            Kind::Frames => {
                std::fs::create_dir_all(out)?;
                frame_dirs.push(out.clone());
            }
            Kind::Png | Kind::Text => {}
        }
    }

    if !procs.is_empty() || !frame_dirs.is_empty() {
        let mut last: Option<((u32, bool, _), Vec<u8>, tiny_skia::Pixmap)> = None;
        for (n, &fi) in order.iter().enumerate() {
            let fx = rec.timeline.evaluate(fi);
            let key = (rec.frames[fi], cursor_on(fi, s), fx.cache_key());
            if last.as_ref().map(|l| &l.0) != Some(&key) {
                let pm = renderer.render_with_effects(&rec.snapshots[key.0 as usize], key.1, &fx);
                last = Some((key, rgba(&pm), pm));
            }
            let (_, raw, pm) = last.as_ref().expect("just rendered");
            for (path, child) in &mut procs {
                let stdin = child.stdin.as_mut().expect("piped stdin");
                if let Err(e) = stdin.write_all(raw) {
                    return Err(anyhow!(
                        "ffmpeg stopped while writing {}: {e}",
                        path.display()
                    ));
                }
            }
            for dir in &frame_dirs {
                pm.save_png(dir.join(format!("frame-{:05}.png", n + 1)))?;
            }
        }
    }
    for (path, mut child) in procs {
        drop(child.stdin.take());
        let out = child.wait_with_output()?;
        if !out.status.success() {
            bail!(
                "ffmpeg failed for {}: {}",
                path.display(),
                String::from_utf8_lossy(&out.stderr).trim()
            );
        }
        log(&format!("wrote {}", path.display()));
    }
    for dir in &frame_dirs {
        log(&format!(
            "wrote {} frames to {}",
            order.len(),
            dir.display()
        ));
    }

    for out in outputs {
        match kind_of(out)? {
            Kind::Png => {
                ensure_parent(out)?;
                let last_idx = rec.frames.len().saturating_sub(1);
                let last = rec.frames[last_idx];
                let fx = rec.timeline.evaluate(last_idx);
                renderer
                    .render_with_effects(&rec.snapshots[last as usize], true, &fx)
                    .save_png(out)?;
                log(&format!("wrote {}", out.display()));
            }
            Kind::Text => {
                ensure_parent(out)?;
                std::fs::write(out, transcript(rec))?;
                log(&format!("wrote {}", out.display()));
            }
            _ => {}
        }
    }
    Ok(())
}

/// Each distinct screen once, separated by a rule. Handy for golden tests.
pub fn transcript(rec: &Recording) -> String {
    let mut out = String::new();
    let mut prev: Option<String> = None;
    for &i in &rec.frames {
        let s = &rec.snapshots[i as usize];
        let cols = s.size().1.get();
        let text: Vec<String> = s.rows(0, cols).map(|r| r.trim_end().to_string()).collect();
        let text = text.join("\n");
        if prev.as_ref() == Some(&text) {
            continue;
        }
        out.push_str(&text);
        out.push('\n');
        out.push_str(&"─".repeat(cols as usize));
        out.push('\n');
        prev = Some(text);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds() {
        assert_eq!(kind_of(Path::new("a.GIF")).unwrap(), Kind::Gif);
        assert_eq!(kind_of(Path::new("frames/")).unwrap(), Kind::Frames);
        assert!(kind_of(Path::new("a.avi")).is_err());
    }

    #[test]
    fn loop_offset_rotates() {
        let p = vt100::Parser::default();
        let rec = Recording {
            snapshots: vec![p.screen().clone()],
            frames: vec![0; 10],
            timeline: crate::effects::Timeline::new(
                50,
                crate::effects::ZoomSpec::default(),
                crate::effects::TiltAngles::default(),
                (1200.0, 600.0),
                None,
            ),
        };
        let mut s = Settings::default();
        s.apply("LoopOffset", "30%").unwrap();
        assert_eq!(frame_order(&rec, &s)[0], 3);
        s.apply("LoopOffset", "4").unwrap();
        assert_eq!(frame_order(&rec, &s)[0], 4);
    }
}
