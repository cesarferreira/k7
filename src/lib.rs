//! `k7` — Record terminal GIFs, videos, animated SVGs, and asciinema `.cast`
//! files from `.tape` scripts (or re-render `.cast` files with frames,
//! wallpapers, device mockups, 3D tilt, zoom, spotlight, and typing audio).

pub mod archive;
pub mod audio;
pub mod background;
pub mod cast;
pub mod compare;
pub mod effects;
pub mod encode;
pub mod font;
pub mod frame;
pub mod preview;
pub mod record;
pub mod render;
pub mod runner;
pub mod settings;
pub mod svg;
pub mod tape;
pub mod theme;

use anyhow::{Context, Result, anyhow};
use std::path::Path;

/// Build validated `Settings` from a parsed `Tape` and optional `KEY=VALUE` overrides.
pub fn build_settings(
    tape: &tape::Tape,
    overrides: &[String],
    base: &Path,
) -> Result<settings::Settings> {
    let mut s = settings::Settings::default();
    for (line, cmd) in &tape.commands {
        if let tape::Command::Set(k, v) = cmd {
            s.apply(k, v).with_context(|| format!("line {line}"))?;
        }
    }
    for o in overrides {
        let (k, v) = o
            .split_once('=')
            .ok_or_else(|| anyhow!("--set expects KEY=VALUE, got `{o}`"))?;
        s.apply(k.trim(), v).with_context(|| format!("--set {o}"))?;
    }
    frame::Frame::load(&s.frame, base)?;
    if let Some(b) = &s.background {
        background::Background::parse(b, base)?;
    }
    for (line, cmd) in &tape.commands {
        if let tape::Command::Background {
            target: Some(b), ..
        } = cmd
        {
            background::Background::parse(b, base).with_context(|| format!("line {line}"))?;
        }
    }
    Ok(s)
}
