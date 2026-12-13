//! Shell-free replay. Store visible VT state, never tape source, environment or input bytes.
use crate::{effects::Timeline, runner::Recording, settings::Settings};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    fs::File,
    io::{BufReader, BufWriter, Write},
    num::NonZeroU16,
    path::Path,
};

#[derive(Serialize, Deserialize)]
struct Screen {
    rows: NonZeroU16,
    cols: NonZeroU16,
    contents: String,
}

#[derive(Serialize, Deserialize)]
struct Archive {
    version: u8,
    fps: u32,
    speed: f32,
    screens: Vec<Screen>,
    frames: Vec<u32>,
    timeline: Timeline,
    keys: Vec<(usize, bool)>,
}

/// Limit unchanged screen holds while retaining motion, transitions and key events.
pub fn pace(rec: &mut Recording, max_idle: usize) {
    let mut boundaries = vec![0];
    let mut previous = None;
    let mut repeats = 0;
    let mut frame = 0;
    rec.frames.retain(|&idx| {
        let mut fx = rec.timeline.evaluate(frame);
        fx.bg_phase = 0.;
        let key = (idx, fx.cache_key());
        if previous.as_ref() == Some(&key) {
            repeats += 1;
        } else {
            repeats = 0;
        }
        previous = Some(key);
        let keep = repeats < max_idle.max(1)
            || rec
                .keystroke_frames
                .binary_search_by_key(&frame, |k| k.0)
                .is_ok();
        boundaries.push(boundaries[frame] + usize::from(keep));
        frame += 1;
        keep
    });
    rec.timeline.retime(&boundaries);
    for (i, _) in &mut rec.keystroke_frames {
        *i = boundaries[(*i).min(frame)];
    }
}

/// Highlight newly visible result lines, without repeatedly stopping as they scroll.
pub fn smart(rec: &mut Recording, fps: u32) -> Result<()> {
    pace(rec, fps as usize);
    let status = regex::Regex::new(
        r"(?i)^\s*(?:error|failed|failure|panic|success|passed|finished|test result)\b",
    )?;
    let mut frames = Vec::new();
    let mut boundaries = vec![0];
    let mut cues = Vec::new();
    let mut previous = None;
    let mut last_status = String::new();
    let mut burst = 0usize;
    let mut next_cue = 0;
    let hold = fps as usize;
    for (i, &idx) in rec.frames.iter().enumerate() {
        let mut copies = 1;
        let typing = rec
            .keystroke_frames
            .binary_search_by_key(&i, |k| k.0)
            .is_ok();
        if previous != Some(idx) && !typing {
            burst += 1;
            let screen = &rec.snapshots[idx as usize];
            let result = screen
                .rows(0, screen.size().1.get())
                .enumerate()
                .filter(|(_, line)| status.is_match(line))
                .last();
            if let Some((row, line)) = result
                && line != last_status
                && frames.len() >= next_cue
            {
                cues.push((frames.len(), row as u16));
                last_status = line;
                copies = hold;
                next_cue = frames.len() + 2 * hold;
            } else if burst > 4
                && !burst.is_multiple_of(3)
                && rec.frames.get(i + 1).is_some_and(|&next| next != idx)
            {
                copies = 0;
            }
        } else {
            burst = 0;
        }
        previous = Some(idx);
        frames.extend(std::iter::repeat_n(idx, copies));
        boundaries.push(frames.len());
    }
    rec.frames = frames;
    rec.timeline.retime(&boundaries);
    for (i, _) in &mut rec.keystroke_frames {
        *i = boundaries[(*i).min(boundaries.len() - 1)];
    }
    for (start, row) in cues {
        rec.timeline.insert_focus(start, hold, row);
    }
    Ok(())
}

pub fn sensitive(custom: &[String]) -> Result<regex::Regex> {
    let mut patterns = vec![
        r"(?ix:
        [\w.+-]+@[\w.-]+\.[a-z]{2,}
        |/(?:home|Users)/[^/\s]+
        |(?:10\.\d{1,3}|192\.168|172\.(?:1[6-9]|2\d|3[01]))(?:\.\d{1,3}){2}
        |(?:gh[pousr]_|github_pat_|sk-|AKIA)[\w-]+
        |(?:password|token|secret|api[_-]?key)\s*[:=]\s*\S+
    )"
        .to_owned(),
    ];
    patterns.extend(custom.iter().map(|p| format!("(?:{p})")));
    Ok(regex::Regex::new(&patterns.join("|"))?)
}

/// Rebuild affected screens from plain text so ANSI sequences cannot split a match.
pub fn redact(rec: &mut Recording, pattern: &regex::Regex) {
    for screen in &mut rec.snapshots {
        let text = screen.contents();
        if pattern.is_match(&text) {
            let (rows, cols) = screen.size();
            let mut parser = vt100::Parser::new(rows, cols, 0);
            let masked = pattern.replace_all(&text, "*").replace('\n', "\r\n");
            parser.process(masked.as_bytes());
            *screen = parser.screen().clone();
        }
    }
    rec.timeline.mask_text(pattern);
}

pub fn save(path: &Path, rec: Recording, s: &Settings) -> Result<()> {
    let screens = rec
        .snapshots
        .into_iter()
        .map(|screen| {
            let (rows, cols) = screen.size();
            Screen {
                rows,
                cols,
                contents: screen.contents_formatted(),
            }
        })
        .collect();
    let data = Archive {
        version: 1,
        fps: s.framerate,
        speed: s.playback_speed,
        screens,
        frames: rec.frames,
        timeline: rec.timeline,
        keys: rec.keystroke_frames,
    };
    crate::encode::ensure_parent(path)?;
    let mut out = BufWriter::new(File::create(path)?);
    serde_json::to_writer(&mut out, &data)?;
    out.flush()?;
    Ok(())
}

pub fn load(path: &Path) -> Result<(Recording, Settings)> {
    let data: Archive = serde_json::from_reader(BufReader::new(File::open(path)?))?;
    ensure!(data.version == 1, "unsupported k7 recording version");
    ensure!(
        !data.frames.is_empty()
            && data
                .frames
                .iter()
                .all(|&i| (i as usize) < data.screens.len()),
        "invalid recording frames"
    );
    ensure!(data.fps > 0 && data.speed > 0., "invalid recording rate");
    let first = &data.screens[0];
    let settings = Settings {
        columns: Some(first.cols.get()),
        rows: Some(first.rows.get()),
        framerate: data.fps,
        playback_speed: data.speed,
        ..Settings::default()
    };
    let mut snapshots = Vec::new();
    for screen in data.screens {
        ensure!(
            usize::from(screen.rows.get()) * usize::from(screen.cols.get()) <= 1_000_000,
            "recording grid too large"
        );
        let mut parser = vt100::Parser::new(screen.rows, screen.cols, 0);
        parser.process(screen.contents.as_bytes());
        snapshots.push(parser.screen().clone());
    }
    Ok((
        Recording {
            snapshots,
            frames: data.frames,
            timeline: data.timeline,
            keystroke_frames: data.keys,
        },
        settings,
    ))
}
