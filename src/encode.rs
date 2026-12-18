//! Turns a recording into files: GIF/MP4/WebM via ffmpeg, PNG (last frame),
//! a PNG frame directory, or a plain-text transcript.

use crate::effects::EffectsCacheKey;
use crate::render::Renderer;
use crate::runner::Recording;
use crate::settings::{Engine, Settings};
use anyhow::{Context, Result, anyhow, bail};
use rayon::prelude::*;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Gif,
    Mp4,
    Webm,
    Png,
    Svg,
    Cast,
    Frames,
    Text,
    Srt,
    Vtt,
    Chapters,
}

pub fn validate_outputs(outputs: &[PathBuf], engine: Engine) -> Result<()> {
    for out in outputs {
        match (engine, kind_of(out)?) {
            (Engine::Svg, Kind::Gif | Kind::Mp4 | Kind::Webm) => bail!(
                "SVG engine cannot write {}; use a .svg output",
                out.display()
            ),
            (Engine::Native, Kind::Mp4 | Kind::Webm) => {
                bail!("{} requires ffmpeg; use auto or ffmpeg", out.display())
            }
            (Engine::Ffmpeg, Kind::Svg) => bail!("ffmpeg cannot write SVG; use auto or svg"),
            _ => {}
        }
    }
    Ok(())
}

pub fn kind_of(path: &Path) -> Result<Kind> {
    let s = path.to_string_lossy();
    if s.ends_with('/') {
        return Ok(Kind::Frames);
    }
    let lower = s.to_ascii_lowercase();
    if lower.ends_with(".chapters.txt") {
        return Ok(Kind::Chapters);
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
        "svg" => Kind::Svg,
        "cast" => Kind::Cast,
        "txt" | "ascii" => Kind::Text,
        "srt" => Kind::Srt,
        "vtt" => Kind::Vtt,
        "chapters" => Kind::Chapters,
        "" => Kind::Frames,
        _ => bail!(
            "unsupported output `{}` (gif, mp4, webm, png, svg, cast, txt, srt, vtt, chapters, or a directory/)",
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

pub(crate) fn cursor_on(frame: usize, s: &Settings) -> bool {
    !s.cursor_blink || (frame as u64 * 1000 / s.framerate as u64 / 500).is_multiple_of(2)
}

fn ffmpeg(
    kind: Kind,
    path: &Path,
    s: &Settings,
    w: u32,
    h: u32,
    audio_wav: Option<&Path>,
) -> Result<Child> {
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
    let has_audio = matches!(kind, Kind::Mp4 | Kind::Webm) && audio_wav.is_some();
    if let (true, Some(wav)) = (has_audio, audio_wav) {
        cmd.arg("-i").arg(wav);
    }
    match kind {
        Kind::Gif => {
            let fps = if s.optimize {
                s.framerate.min(20)
            } else {
                s.framerate.min(50)
            };
            let filter = if s.optimize {
                format!(
                    "[0:v]fps={fps},split[a][b];[a]palettegen=max_colors=128:stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=3:diff_mode=rectangle"
                )
            } else {
                format!(
                    "[0:v]fps={fps},split[a][b];[a]palettegen=max_colors=256:stats_mode=single[p];[b][p]paletteuse=new=1:dither=sierra2_4a:diff_mode=rectangle"
                )
            };
            cmd.args(["-filter_complex", &filter, "-loop", "0"]);
        }
        Kind::Mp4 => {
            cmd.args([
                "-vf",
                "scale=trunc(iw/2)*2:trunc(ih/2)*2",
                "-c:v",
                &s.video_encoder,
                "-pix_fmt",
                "yuv420p",
            ]);
            if s.video_encoder == "libx264" {
                cmd.arg("-crf")
                    .arg(s.crf.unwrap_or(18).to_string())
                    .args(["-preset", "medium"]);
            } else {
                cmd.args(["-b:v", "6M"]);
            }
            cmd.args(["-movflags", "+faststart", "-r"])
                .arg(s.framerate.to_string());
            if has_audio {
                cmd.args(["-c:a", "aac", "-b:a", "128k", "-shortest"]);
            }
        }
        Kind::Webm => {
            cmd.args([
                "-c:v",
                "libvpx-vp9",
                "-pix_fmt",
                "yuv420p",
                "-crf",
                &s.crf.unwrap_or(30).to_string(),
                "-b:v",
                "0",
            ])
            .args(["-row-mt", "1", "-deadline", "good", "-cpu-used", "4", "-r"])
            .arg(s.framerate.to_string());
            if has_audio {
                cmd.args(["-c:a", "libopus", "-b:a", "96k", "-shortest"]);
            }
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

/// Pure-Rust streaming GIF encoder with duplicate-frame coalescing.
/// Used automatically when `ffmpeg` is not installed (or when `K7_NATIVE_GIF=1`).
struct NativeGif {
    path: PathBuf,
    encoder: gif::Encoder<BufWriter<File>>,
    width: u16,
    height: u16,
    speed: i32,
    frame_cs: f64,
    pending: Option<(Vec<u8>, f64)>,
}

impl NativeGif {
    fn new(path: &Path, w: u32, h: u32, fps: f64, optimize: bool) -> Result<Self> {
        let file = File::create(path).with_context(|| format!("creating {}", path.display()))?;
        let width = u16::try_from(w).context("GIF width exceeds 65535")?;
        let height = u16::try_from(h).context("GIF height exceeds 65535")?;
        let mut encoder = gif::Encoder::new(BufWriter::new(file), width, height, &[])
            .with_context(|| format!("initializing native GIF encoder for {}", path.display()))?;
        encoder.set_repeat(gif::Repeat::Infinite)?;
        Ok(Self {
            path: path.to_path_buf(),
            encoder,
            width,
            height,
            speed: if optimize { 15 } else { 10 },
            frame_cs: (100.0 / fps.max(1.0)).max(1.0),
            pending: None,
        })
    }

    fn push(&mut self, rgba: &[u8], same_as_prev: bool) -> Result<()> {
        if same_as_prev && let Some((_, ref mut delay)) = self.pending {
            *delay += self.frame_cs;
            return Ok(());
        }
        self.flush_pending()?;
        self.pending = Some((rgba.to_vec(), self.frame_cs));
        Ok(())
    }

    fn flush_pending(&mut self) -> Result<()> {
        if let Some((mut buf, delay_cs)) = self.pending.take() {
            let mut frame =
                gif::Frame::from_rgba_speed(self.width, self.height, &mut buf, self.speed);
            frame.delay = delay_cs.round().clamp(1.0, u16::MAX as f64) as u16;
            self.encoder
                .write_frame(&frame)
                .with_context(|| format!("writing native GIF frame to {}", self.path.display()))?;
        }
        Ok(())
    }

    fn finish(mut self) -> Result<PathBuf> {
        self.flush_pending()?;
        Ok(self.path)
    }
}

pub fn write_outputs(
    rec: &Recording,
    renderer: &mut Renderer,
    outputs: &[PathBuf],
    s: &Settings,
    base_dir: &Path,
    log: &dyn Fn(&str),
) -> Result<()> {
    validate_outputs(outputs, s.engine)?;
    if let Some(limit) = s.max_bytes {
        let [out] = outputs else {
            bail!("MaxBytes expects a single GIF, MP4 or WebM output")
        };
        let mut trial = s.clone();
        trial.max_bytes = None;
        let qualities: &[Option<u8>] = match kind_of(out)? {
            Kind::Gif => {
                trial.optimize = true;
                &[None]
            }
            Kind::Mp4 if s.video_encoder == "libx264" => &[None, Some(26), Some(34), Some(42)],
            Kind::Mp4 => &[None],
            Kind::Webm => &[None, Some(38), Some(46), Some(54)],
            _ => bail!("MaxBytes expects a single GIF, MP4 or WebM output"),
        };
        ensure_parent(out)?;
        // Stage beside the destination so a failed budget never replaces an existing file.
        let dir = out.with_file_name(format!(
            ".k7-budget-{}-{}",
            std::process::id(),
            out.file_name().unwrap().to_string_lossy()
        ));
        std::fs::create_dir(&dir)?;
        let tmp = dir.join(out.file_name().unwrap());
        let result = (|| -> Result<()> {
            let mut bytes = 0;
            for &quality in qualities {
                trial.crf = quality;
                write_outputs(
                    rec,
                    renderer,
                    std::slice::from_ref(&tmp),
                    &trial,
                    base_dir,
                    &|_| {},
                )?;
                bytes = std::fs::metadata(&tmp)?.len();
                if bytes <= limit.get() {
                    std::fs::rename(&tmp, out)?;
                    log(&format!("wrote {} ({bytes} bytes)", out.display()));
                    return Ok(());
                }
                log(&format!("{bytes} bytes exceeds budget of {limit}"));
            }
            bail!(
                "last encode was {bytes} bytes, over MaxBytes={limit}; reduce resolution or duration"
            )
        })();
        let _ = std::fs::remove_file(tmp);
        let _ = std::fs::remove_dir(dir);
        return result;
    }
    let order = frame_order(rec, s);
    let (w, h) = (renderer.layout.width, renderer.layout.height);

    // Synthesize typing audio once if Sound is enabled and MP4/WebM is requested.
    let needs_audio = s.sound.is_some()
        && outputs
            .iter()
            .filter_map(|p| kind_of(p).ok())
            .any(|k| matches!(k, Kind::Mp4 | Kind::Webm));
    let temp_wav = if let (true, Some(spec)) = (needs_audio, s.sound.as_deref()) {
        let wav = std::env::temp_dir().join(format!("k7-sound-{}.wav", std::process::id()));
        crate::audio::render_wav(
            spec,
            base_dir,
            &rec.keystroke_frames,
            rec.frames.len(),
            s.framerate,
            s.playback_speed,
            &wav,
        )?;
        Some(wav)
    } else {
        None
    };

    let use_ffmpeg_for_gif = match s.engine {
        Engine::Auto => {
            std::env::var_os("K7_NATIVE_GIF").is_none() && which::which("ffmpeg").is_ok()
        }
        Engine::Ffmpeg => true,
        Engine::Native | Engine::Svg => false,
    };

    let mut procs: Vec<(PathBuf, Kind, Child)> = Vec::new();
    let mut native_gifs: Vec<NativeGif> = Vec::new();
    let mut frame_dirs = Vec::new();
    for out in outputs {
        match kind_of(out)? {
            Kind::Gif if !use_ffmpeg_for_gif => {
                ensure_parent(out)?;
                let eff_fps = (s.framerate as f64 * s.playback_speed as f64).max(1.0);
                native_gifs.push(NativeGif::new(out, w, h, eff_fps, s.optimize)?);
            }
            k @ (Kind::Gif | Kind::Mp4 | Kind::Webm) => {
                ensure_parent(out)?;
                procs.push((
                    out.clone(),
                    k,
                    ffmpeg(k, out, s, w, h, temp_wav.as_deref())?,
                ));
            }
            Kind::Frames => {
                std::fs::create_dir_all(out)?;
                frame_dirs.push(out.clone());
            }
            Kind::Png
            | Kind::Svg
            | Kind::Cast
            | Kind::Text
            | Kind::Srt
            | Kind::Vtt
            | Kind::Chapters => {}
        }
    }

    if !procs.is_empty() || !native_gifs.is_empty() || !frame_dirs.is_empty() {
        type FrameKey = (u32, bool, EffectsCacheKey);
        let need_rgba = !procs.is_empty() || !native_gifs.is_empty();
        let need_png = !frame_dirs.is_empty();
        let mut prev_key: Option<FrameKey> = None;

        // Render in bounded chunks of 64 frames so memory stays capped while
        // all unique frames in each chunk render in parallel across CPU cores.
        for (chunk_idx, chunk) in order.chunks(64).enumerate() {
            let mut unique: Vec<(FrameKey, usize)> = Vec::new();
            let mut seen: HashMap<FrameKey, usize> = HashMap::new();
            let mut chunk_keys: Vec<FrameKey> = Vec::with_capacity(chunk.len());

            for &fi in chunk {
                let fx = rec.timeline.evaluate(fi);
                let key = (rec.frames[fi], cursor_on(fi, s), fx.cache_key());
                chunk_keys.push(key.clone());
                if !seen.contains_key(&key) {
                    let idx = unique.len();
                    seen.insert(key.clone(), idx);
                    unique.push((key, fi));
                }
            }

            let rendered = unique
                .par_iter()
                .map_init(
                    || renderer.clone(),
                    |r, (key, fi)| {
                        let fx = rec.timeline.evaluate(*fi);
                        let pm = r.render_with_effects(&rec.snapshots[key.0 as usize], key.1, &fx);
                        // Compress once per distinct frame, not once per file or playback tick.
                        let png = need_png.then(|| pm.encode_png()).transpose()?;
                        let raw = if need_rgba {
                            pm.take_demultiplied()
                        } else {
                            Vec::new()
                        };
                        Ok((raw, png))
                    },
                )
                .collect::<Result<Vec<_>>>()?;

            for (offset, key) in chunk_keys.into_iter().enumerate() {
                let n = chunk_idx * 64 + offset;
                let same_as_prev = prev_key.as_ref() == Some(&key);
                let (raw, png) = &rendered[seen[&key]];
                prev_key = Some(key);
                for (path, _, child) in &mut procs {
                    let stdin = child.stdin.as_mut().expect("piped stdin");
                    if let Err(e) = stdin.write_all(raw) {
                        return Err(anyhow!(
                            "ffmpeg stopped while writing {}: {e}",
                            path.display()
                        ));
                    }
                }
                for ng in &mut native_gifs {
                    ng.push(raw, same_as_prev)?;
                }
                if let Some(png) = png {
                    for dir in &frame_dirs {
                        std::fs::write(dir.join(format!("frame-{:05}.png", n + 1)), png)?;
                    }
                }
            }
        }
    }
    for ng in native_gifs {
        let path = ng.finish()?;
        if s.optimize {
            optimize_gif_with_gifsicle(&path);
        }
        log(&format!("wrote {} (native GIF)", path.display()));
    }
    for (path, kind, mut child) in procs {
        drop(child.stdin.take());
        let out = child.wait_with_output()?;
        if !out.status.success() {
            if let Some(wav) = &temp_wav {
                let _ = std::fs::remove_file(wav);
            }
            bail!(
                "ffmpeg failed for {}: {}",
                path.display(),
                String::from_utf8_lossy(&out.stderr).trim()
            );
        }
        if kind == Kind::Gif && s.optimize {
            optimize_gif_with_gifsicle(&path);
        }
        log(&format!("wrote {}", path.display()));
    }
    if let Some(wav) = &temp_wav {
        let _ = std::fs::remove_file(wav);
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
            Kind::Svg => {
                ensure_parent(out)?;
                let svg = crate::svg::render_svg(rec, renderer, s);
                std::fs::write(out, svg)?;
                log(&format!("wrote {}", out.display()));
            }
            Kind::Cast => {
                ensure_parent(out)?;
                let cast = crate::cast::format_cast(rec, renderer, s);
                std::fs::write(out, cast)?;
                log(&format!("wrote {}", out.display()));
            }
            Kind::Text => {
                ensure_parent(out)?;
                std::fs::write(out, transcript(rec))?;
                log(&format!("wrote {}", out.display()));
            }
            Kind::Srt => {
                ensure_parent(out)?;
                let spans = rec
                    .timeline
                    .caption_spans(rec.frames.len(), s.playback_speed);
                std::fs::write(out, format_srt(&spans))?;
                log(&format!("wrote {}", out.display()));
            }
            Kind::Vtt => {
                ensure_parent(out)?;
                let spans = rec
                    .timeline
                    .caption_spans(rec.frames.len(), s.playback_speed);
                std::fs::write(out, format_vtt(&spans))?;
                log(&format!("wrote {}", out.display()));
            }
            Kind::Chapters => {
                ensure_parent(out)?;
                let spans = rec
                    .timeline
                    .caption_spans(rec.frames.len(), s.playback_speed);
                std::fs::write(out, format_chapters(&spans))?;
                log(&format!("wrote {}", out.display()));
            }
            _ => {}
        }
    }
    Ok(())
}

fn optimize_gif_with_gifsicle(path: &Path) {
    if let Ok(bin) = which::which("gifsicle") {
        let _ = Command::new(bin)
            .args(["-b", "-O3", "--lossy=30"])
            .arg(path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

fn format_timestamp(secs: f64, sep: char) -> String {
    let total_ms = (secs.max(0.0) * 1000.0).round() as u64;
    let ms = total_ms % 1000;
    let total_s = total_ms / 1000;
    let s = total_s % 60;
    let m = (total_s / 60) % 60;
    let h = total_s / 3600;
    format!("{h:02}:{m:02}:{s:02}{sep}{ms:03}")
}

pub fn format_srt(spans: &[(f64, f64, String)]) -> String {
    let mut out = String::new();
    for (i, (start, end, text)) in spans.iter().enumerate() {
        out.push_str(&format!(
            "{}\n{} --> {}\n{}\n\n",
            i + 1,
            format_timestamp(*start, ','),
            format_timestamp(*end, ','),
            text
        ));
    }
    out
}

pub fn format_vtt(spans: &[(f64, f64, String)]) -> String {
    let mut out = String::from("WEBVTT\n\n");
    for (start, end, text) in spans {
        out.push_str(&format!(
            "{} --> {}\n{}\n\n",
            format_timestamp(*start, '.'),
            format_timestamp(*end, '.'),
            text
        ));
    }
    out
}

pub fn format_chapters(spans: &[(f64, f64, String)]) -> String {
    let mut out = String::new();
    for (start, _, text) in spans {
        let total_s = start.max(0.0).floor() as u64;
        let s = total_s % 60;
        let m = total_s / 60;
        out.push_str(&format!("{m:02}:{s:02} {text}\n"));
    }
    out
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
                crate::effects::HighlightSpec::None,
            ),
            keystroke_frames: Vec::new(),
        };
        let mut s = Settings::default();
        s.apply("LoopOffset", "30%").unwrap();
        assert_eq!(frame_order(&rec, &s)[0], 3);
        s.apply("LoopOffset", "4").unwrap();
        assert_eq!(frame_order(&rec, &s)[0], 4);
    }
}
