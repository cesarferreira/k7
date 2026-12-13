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
