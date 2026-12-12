//! Asciinema v2 `.cast` import and export.
//! - Import: `k7 demo.cast -o demo.mp4 --set Frame=macos --set Device=macbook`
//! - Export: `Output demo.cast`

use crate::effects::Timeline;
use crate::render::Renderer;
use crate::runner::Recording;
use crate::settings::Settings;
use anyhow::{Context, Result, anyhow, bail};
use serde::Deserialize;
use std::fmt::Write as _;
use std::num::NonZeroU16;
use std::path::Path;

#[derive(Debug, Deserialize)]
pub struct CastHeader {
    pub version: u32,
    pub width: u16,
    pub height: u16,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub idle_time_limit: Option<f64>,
}

/// Read only the header of an asciinema v2 `.cast` file.
pub fn read_header(path: &Path) -> Result<CastHeader> {
    let text =
        std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    let first = text
        .lines()
        .find(|l| !l.trim().is_empty())
        .ok_or_else(|| anyhow!("{} is empty", path.display()))?;
    let header: CastHeader = serde_json::from_str(first)
        .with_context(|| format!("parsing asciinema header in {}", path.display()))?;
    if header.version != 2 {
        bail!(
            "unsupported asciinema version {} in {} (only v2 is supported)",
            header.version,
            path.display()
        );
    }
    Ok(header)
}

/// Load an asciinema v2 `.cast` file and sample it into a `Recording` at `s.framerate`.
pub fn load_cast(path: &Path, s: &Settings, renderer: &Renderer) -> Result<Recording> {
    let text =
        std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    parse_cast(&text, s, renderer)
}

pub fn parse_cast(text: &str, s: &Settings, renderer: &Renderer) -> Result<Recording> {
    let mut lines = text.lines().filter(|l| !l.trim().is_empty());
    let first = lines.next().ok_or_else(|| anyhow!("empty .cast input"))?;
    let header: CastHeader = serde_json::from_str(first).context("parsing asciinema v2 header")?;
    if header.version != 2 {
        bail!(
            "unsupported asciinema version {} (only v2 is supported)",
            header.version
        );
    }

    let cols = NonZeroU16::new(renderer.layout.cols.max(1)).expect("non-zero");
    let rows = NonZeroU16::new(renderer.layout.rows.max(1)).expect("non-zero");
    let mut parser = vt100::Parser::new(rows, cols, 1000);

    let mut events: Vec<(f64, String, String)> = Vec::new();
    let mut last_raw_t = 0.0_f64;
    let mut adjusted_t = 0.0_f64;
    for (idx, line) in lines.enumerate() {
        let val: serde_json::Value = serde_json::from_str(line)
            .with_context(|| format!("parsing .cast event on line {}", idx + 2))?;
        let Some(arr) = val.as_array() else {
            continue;
        };
        if arr.len() < 3 {
            continue;
        }
        let raw_t = arr[0].as_f64().unwrap_or(last_raw_t);
        let mut dt = (raw_t - last_raw_t).max(0.0);
        if let Some(limit) = header.idle_time_limit {
            dt = dt.min(limit.max(0.05));
        }
        adjusted_t += dt;
        last_raw_t = raw_t;
        let kind = arr[1].as_str().unwrap_or("").to_string();
        let data = arr[2].as_str().unwrap_or("").to_string();
        events.push((adjusted_t, kind, data));
    }

    let fps = s.framerate.max(1) as f64;
    let total_secs = events.last().map(|e| e.0).unwrap_or(0.0) + 0.5;
    let total_frames = ((total_secs * fps).ceil() as usize).max(1);

    let mut snapshots: Vec<vt100::Screen> = Vec::new();
    let mut frames: Vec<u32> = Vec::with_capacity(total_frames);
    let mut keystroke_frames: Vec<(usize, bool)> = Vec::new();
    let mut ev_idx = 0usize;
    let mut dirty = true;

    for fi in 0..total_frames {
        let t = fi as f64 / fps;
        while ev_idx < events.len() && events[ev_idx].0 <= t {
            let (_, ref kind, ref data) = events[ev_idx];
            match kind.as_str() {
                "o" => {
                    parser.process(data.as_bytes());
                    dirty = true;
                }
                "i" => {
                    let heavy = data.contains('\r') || data.contains('\n') || data == " ";
                    keystroke_frames.push((fi, heavy));
                }
                "r" => {
                    if let Some((c, r)) = data.split_once('x')
                        && let (Ok(c), Ok(r)) = (c.parse::<u16>(), r.parse::<u16>())
                        && let (Some(c), Some(r)) = (NonZeroU16::new(c), NonZeroU16::new(r))
                    {
                        parser.screen_mut().set_size(r, c);
                        dirty = true;
                    }
                }
                _ => {}
            }
            ev_idx += 1;
        }
        if dirty || snapshots.is_empty() {
            snapshots.push(parser.screen().clone());
            dirty = false;
        }
        frames.push((snapshots.len() - 1) as u32);
    }

    let timeline = Timeline::new(
        s.framerate,
        s.zoom,
        s.tilt,
        (renderer.layout.window.w, renderer.layout.window.h),
        s.caption.clone(),
        s.highlight,
    );

    Ok(Recording {
        snapshots,
        frames,
        timeline,
        keystroke_frames,
    })
}

/// Export a `Recording` to an asciinema v2 `.cast` string.
pub fn format_cast(rec: &Recording, renderer: &Renderer, s: &Settings) -> String {
    let fps = (s.framerate as f64 * s.playback_speed as f64).max(1.0);
    let cols = renderer.layout.cols;
    let rows = renderer.layout.rows;
    let theme = renderer.theme();

    let palette: Vec<String> = theme
        .ansi
        .iter()
        .map(|c| format!("#{:02x}{:02x}{:02x}", c.0, c.1, c.2))
        .collect();
    let header = serde_json::json!({
        "version": 2,
        "width": cols,
        "height": rows,
        "title": if renderer.title().is_empty() { None } else { Some(renderer.title()) },
        "theme": {
            "fg": format!("#{:02x}{:02x}{:02x}", theme.fg.0, theme.fg.1, theme.fg.2),
            "bg": format!("#{:02x}{:02x}{:02x}", theme.bg.0, theme.bg.1, theme.bg.2),
            "palette": palette.join(":"),
        }
    });

    let mut out = String::with_capacity(16 * 1024);
    let _ = writeln!(out, "{header}");

    let mut prev_snap: Option<u32> = None;
    for (fi, &snap_idx) in rec.frames.iter().enumerate() {
        if prev_snap == Some(snap_idx) {
            continue;
        }
        prev_snap = Some(snap_idx);
        let Some(screen) = rec.snapshots.get(snap_idx as usize) else {
            continue;
        };
        let t = fi as f64 / fps;
        let mut seq = Vec::new();
        seq.extend_from_slice(b"\x1b[2J\x1b[H");
        seq.extend_from_slice(screen.contents_formatted().as_bytes());
        let (cr, cc) = screen.cursor_position();
        seq.extend_from_slice(format!("\x1b[{};{}H", cr + 1, cc + 1).as_bytes());
        let text = String::from_utf8_lossy(&seq);
        let event = serde_json::json!([(t * 1000.0).round() / 1000.0, "o", text,]);
        let _ = writeln!(out, "{event}");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_cast_parse_and_format() {
        let s = Settings::default();
        let renderer = Renderer::new(&s, Path::new(".")).unwrap();
        let cast_src = concat!(
            r#"{"version": 2, "width": 80, "height": 24, "title": "demo"}"#,
            "\n",
            r#"[0.0, "o", "hello world\r\n"]"#,
            "\n",
            r#"[0.2, "i", "\r"]"#,
            "\n",
            r#"[0.4, "o", "second line"]"#,
            "\n"
        );
        let rec = parse_cast(cast_src, &s, &renderer).unwrap();
        assert!(!rec.snapshots.is_empty());
        assert!(!rec.frames.is_empty());
        assert_eq!(rec.keystroke_frames.len(), 1);
        let last = rec.snapshots.last().unwrap().contents();
        assert!(last.contains("hello world"));
        assert!(last.contains("second line"));

        let exported = format_cast(&rec, &renderer, &s);
        let mut lines = exported.lines();
        let hdr: serde_json::Value = serde_json::from_str(lines.next().unwrap()).unwrap();
        assert_eq!(hdr["version"], 2);
        assert!(lines.next().is_some());
    }
}
