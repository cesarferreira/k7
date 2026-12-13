//! Live terminal preview using the Kitty Graphics Protocol (Ghostty, Kitty,
//! WezTerm, Konsole, Rio, etc.).

use crate::background;
use crate::effects::{EffectsCacheKey, FrameEffects};
use crate::encode::frame_order;
use crate::frame;
use crate::render::Renderer;
use crate::runner::Recording;
use crate::settings::{Device, Settings};
use crate::theme;
use anyhow::{Context, Result, bail};
use std::io::{IsTerminal, Write};
use std::path::Path;
use std::time::{Duration, Instant};

const CHUNK_SIZE: usize = 4096;
const IMAGE_ID: u32 = 1;

/// Interactive live studio (`k7 preview --interactive` / `k7 studio`).
/// Cycle themes, frames, backgrounds, devices, tilt, and zoom live via Kitty
/// Graphics Protocol; press `w` to print the `Set ...` block and exit.
pub fn interactive(mut settings: Settings, base_dir: &Path, sample: &str) -> Result<()> {
    let mut out = std::io::stdout().lock();
    if !out.is_terminal() {
        bail!("interactive preview requires an interactive terminal (stdout is not a TTY)");
    }

    let themes: Vec<&'static str> = theme::names().collect();
    let frames: Vec<&'static str> = frame::BUILTIN.iter().map(|(n, _)| *n).collect();
    let mut bgs: Vec<Option<&'static str>> = vec![None];
    bgs.extend(background::PRESETS.iter().map(|p| Some(p.name)));
    let devices = Device::ALL;

    let mut theme_idx = 0usize;
    let mut frame_idx = frames
        .iter()
        .position(|f| f.eq_ignore_ascii_case(&settings.frame))
        .unwrap_or(0);
    let mut bg_idx = settings
        .background
        .as_deref()
        .and_then(|b| {
            bgs.iter()
                .position(|x| x.is_some_and(|n| n.eq_ignore_ascii_case(b)))
        })
        .unwrap_or(0);
    let mut dev_idx = devices
        .iter()
        .position(|d| *d == settings.device.name())
        .unwrap_or(0);

    let _guard = TerminalGuard::enter(&mut out)?;
    let mut dirty = true;
    let mut export_settings = false;
    let mut last_term = terminal_size();

    loop {
        let term = terminal_size();
        if term != last_term {
            last_term = term;
            dirty = true;
        }
        if dirty {
            if let Ok(mut renderer) = Renderer::new(&settings, base_dir) {
                let l = &renderer.layout;
                let mut p = vt100::Parser::new(
                    std::num::NonZeroU16::new(l.rows).expect("rows"),
                    std::num::NonZeroU16::new(l.cols).expect("cols"),
                    0,
                );
                p.process(sample.as_bytes());
                let fx = FrameEffects {
                    zoom_scale: settings.zoom.scale,
                    zoom_focus_from: settings.zoom.focus,
                    zoom_focus_to: settings.zoom.focus,
                    zoom_focus_t: 1.0,
                    tilt: settings.tilt,
                    window_size: None,
                    caption: settings.caption.clone().map(|t| (t, 1.0)),
                    highlight: match settings.highlight {
                        crate::effects::HighlightSpec::None => None,
                        crate::effects::HighlightSpec::Rows { start, end } => {
                            Some((start as f32, end as f32, 1.0))
                        }
                    },
                    keystrokes: Vec::new(),
                    ..Default::default()
                };
                let pix = renderer.render_with_effects(p.screen(), true, &fx);
                let png = pix.encode_png()?;
                let (cols, rows) = fit_cells(renderer.layout.width, renderer.layout.height, term);
                write!(out, "\x1b[2J\x1b[H")?;
                write_kitty_png(&mut out, &png, IMAGE_ID, cols, rows, true)?;
                let status_row = term.rows.max(1);
                let bg_label = bgs[bg_idx].unwrap_or("none");
                write!(
                    out,
                    "\x1b[{status_row};1H\x1b[2K\x1b[2m [t] theme:{}  [f] frame:{}  [b] bg:{}  [d] device:{}  [p/y] tilt:{:.0},{:.0}  [z] zoom:{:.2}x  [r] reset  [w] export  [q] quit\x1b[0m",
                    themes[theme_idx],
                    frames[frame_idx],
                    bg_label,
                    devices[dev_idx],
                    settings.tilt.pitch,
                    settings.tilt.yaw,
                    settings.zoom.scale,
                )?;
                out.flush()?;
            }
            dirty = false;
        }

        if let Some(byte) = poll_raw_byte(Duration::from_millis(40)) {
            match byte {
                b'q' | b'Q' | 0x03 | 0x1b => break,
                b'w' | b'W' => {
                    export_settings = true;
                    break;
                }
                b't' => {
                    theme_idx = (theme_idx + 1) % themes.len();
                    let _ = settings.apply("Theme", themes[theme_idx]);
                    dirty = true;
                }
                b'T' => {
                    theme_idx = (theme_idx + themes.len() - 1) % themes.len();
                    let _ = settings.apply("Theme", themes[theme_idx]);
                    dirty = true;
                }
                b'f' => {
                    frame_idx = (frame_idx + 1) % frames.len();
                    settings.frame = frames[frame_idx].into();
                    dirty = true;
                }
                b'F' => {
                    frame_idx = (frame_idx + frames.len() - 1) % frames.len();
                    settings.frame = frames[frame_idx].into();
                    dirty = true;
                }
                b'b' => {
                    bg_idx = (bg_idx + 1) % bgs.len();
                    settings.background = bgs[bg_idx].map(String::from);
                    dirty = true;
                }
                b'B' => {
                    bg_idx = (bg_idx + bgs.len() - 1) % bgs.len();
                    settings.background = bgs[bg_idx].map(String::from);
                    dirty = true;
                }
                b'd' => {
                    dev_idx = (dev_idx + 1) % devices.len();
                    let _ = settings.apply("Device", devices[dev_idx]);
                    dirty = true;
                }
                b'D' => {
                    dev_idx = (dev_idx + devices.len() - 1) % devices.len();
                    let _ = settings.apply("Device", devices[dev_idx]);
                    dirty = true;
                }
                b'p' => {
                    settings.tilt.pitch = (settings.tilt.pitch + 2.0).min(16.0);
                    dirty = true;
                }
                b'P' => {
                    settings.tilt.pitch = (settings.tilt.pitch - 2.0).max(-16.0);
                    dirty = true;
                }
                b'y' => {
                    settings.tilt.yaw = (settings.tilt.yaw + 3.0).min(21.0);
                    dirty = true;
                }
                b'Y' => {
                    settings.tilt.yaw = (settings.tilt.yaw - 3.0).max(-21.0);
                    dirty = true;
                }
                b'z' => {
                    settings.zoom.scale = (settings.zoom.scale + 0.15).min(2.2);
                    dirty = true;
                }
                b'Z' => {
                    settings.zoom.scale = (settings.zoom.scale - 0.15).max(1.0);
                    dirty = true;
                }
                b'g' | b'G' => {
                    if settings.window_opacity < 0.99 {
                        settings.window_opacity = 1.0;
                        settings.backdrop_blur = 0.0;
                    } else {
                        settings.window_opacity = 0.85;
                        settings.backdrop_blur = 16.0;
                    }
                    dirty = true;
                }
                b'r' | b'R' => {
                    settings.tilt = crate::effects::TiltAngles::default();
                    settings.zoom = crate::effects::ZoomSpec::default();
                    settings.window_opacity = 1.0;
                    settings.backdrop_blur = 0.0;
                    dirty = true;
                }
                _ => {}
            }
        }
    }

    drop(_guard);
    drop(out);

    if export_settings {
        println!("Set Theme \"{}\"", themes[theme_idx]);
        if frames[frame_idx] != "none" {
            println!("Set Frame \"{}\"", frames[frame_idx]);
        }
        if let Some(bg) = bgs[bg_idx] {
            println!("Set Background \"{bg}\"");
        }
        if devices[dev_idx] != "none" {
            println!("Set Device \"{}\"", devices[dev_idx]);
        }
        if settings.window_opacity < 0.99 {
            println!("Set WindowOpacity {:.2}", settings.window_opacity);
            if settings.backdrop_blur > 0.0 {
                println!("Set BackdropBlur {:.0}", settings.backdrop_blur);
            }
        }
        if !settings.tilt.is_zero() {
            println!(
                "Set Tilt \"{:.0} {:.0}\"",
                settings.tilt.pitch, settings.tilt.yaw
            );
        }
        if (settings.zoom.scale - 1.0).abs() > 0.01 {
            println!("Set Zoom \"{:.2}\"", settings.zoom.scale);
        }
    }
    Ok(())
}

/// A user-placed keyframe inside `k7 studio <tape|cast>`.
#[derive(Debug, Clone, PartialEq)]
pub enum StudioKeyframe {
    Zoom {
        frame: usize,
        scale: f32,
        focus: crate::effects::ZoomFocus,
    },
    Tilt {
        frame: usize,
        angles: crate::effects::TiltAngles,
    },
    Highlight {
        frame: usize,
        spec: crate::effects::HighlightSpec,
    },
    Caption {
        frame: usize,
        text: String,
    },
}

impl StudioKeyframe {
    pub fn frame(&self) -> usize {
        match self {
            Self::Zoom { frame, .. }
            | Self::Tilt { frame, .. }
            | Self::Highlight { frame, .. }
            | Self::Caption { frame, .. } => *frame,
        }
    }

    pub fn to_tape_command(&self) -> String {
        match self {
            Self::Zoom { scale, focus, .. } => {
                if (*scale - 1.0).abs() < 0.01 {
                    "Zoom@400ms 1.0".into()
                } else {
                    let f = match focus {
                        crate::effects::ZoomFocus::Cursor => " cursor",
                        crate::effects::ZoomFocus::Center => "",
                        _ => "",
                    };
                    format!("Zoom@400ms {scale:.2}{f}")
                }
            }
            Self::Tilt { angles, .. } => {
                if angles.is_zero() {
                    "Tilt@400ms 0 0".into()
                } else {
                    format!("Tilt@400ms {:.0} {:.0}", angles.pitch, angles.yaw)
                }
            }
            Self::Highlight { spec, .. } => match spec {
                crate::effects::HighlightSpec::None => "Highlight@300ms none".into(),
                crate::effects::HighlightSpec::Rows { start, end } => {
                    format!("Highlight@300ms {}-{}", start + 1, end + 1)
                }
            },
            Self::Caption { text, .. } => format!("Caption@2s \"{text}\""),
        }
    }
}

/// Format a visual ASCII/Unicode scrubber bar with playhead `●` and keyframe markers `◆`.
pub fn build_scrubber_bar(
    width: usize,
    frame: usize,
    total: usize,
    keyframes: &[StudioKeyframe],
) -> String {
    let w = width.max(8);
    let max_idx = total.saturating_sub(1).max(1);
    let pos = (frame * (w - 1)) / max_idx;
    let mut marks = vec![false; w];
    for kf in keyframes {
        let m = (kf.frame().min(max_idx) * (w - 1)) / max_idx;
        marks[m] = true;
    }
    let mut bar = String::with_capacity(w + 2);
    bar.push('[');
    for (i, &has_mark) in marks.iter().enumerate() {
        if i == pos {
            bar.push('●');
        } else if has_mark {
            bar.push('◆');
        } else if i < pos {
            bar.push('━');
        } else {
            bar.push('─');
        }
    }
    bar.push(']');
    bar
}

/// Rebuild a `Timeline` by layering user-dropped `StudioKeyframe`s onto the base timeline.
fn rebuild_timeline(
    base: &crate::effects::Timeline,
    keyframes: &[StudioKeyframe],
    fps: u32,
) -> crate::effects::Timeline {
    let mut tl = base.clone();
    let mut sorted = keyframes.to_vec();
    sorted.sort_by_key(StudioKeyframe::frame);
    let dur = ((fps as f32) * 0.4).round().max(1.0) as usize;
    let cap_dur = (fps as usize) * 2;
    for kf in sorted {
        match kf {
            StudioKeyframe::Zoom {
                frame,
                scale,
                focus,
            } => tl.push_zoom(
                frame,
                dur,
                crate::effects::ZoomSpec { scale, focus },
                crate::effects::Easing::EaseInOut,
            ),
            StudioKeyframe::Tilt { frame, angles } => {
                tl.push_tilt(frame, dur, angles, crate::effects::Easing::EaseInOut)
            }
            StudioKeyframe::Highlight { frame, spec } => {
                tl.push_highlight(frame, dur, spec, crate::effects::Easing::EaseInOut)
            }
            StudioKeyframe::Caption { frame, text } => tl.push_caption(frame, text, Some(cap_dur)),
        }
    }
    tl
}

/// Interactive timeline scrubber & keyframe editor (`k7 studio <tape|cast>`).
pub fn studio_timeline(
    recording: Recording,
    mut settings: Settings,
    base_dir: &Path,
) -> Result<()> {
    let mut out = std::io::stdout().lock();
    if !out.is_terminal() {
        bail!("studio timeline requires an interactive terminal (stdout is not a TTY)");
    }
    if recording.frames.is_empty() {
        bail!("recording has no frames");
    }

    let themes: Vec<&'static str> = theme::names().collect();
    let frames_list: Vec<&'static str> = frame::BUILTIN.iter().map(|(n, _)| *n).collect();
    let mut bgs: Vec<Option<&'static str>> = vec![None];
    bgs.extend(background::PRESETS.iter().map(|p| Some(p.name)));
    let devices = Device::ALL;

    let mut theme_idx = 0usize;
    let mut frame_idx = frames_list
        .iter()
        .position(|f| f.eq_ignore_ascii_case(&settings.frame))
        .unwrap_or(0);
    let mut bg_idx = settings
        .background
        .as_deref()
        .and_then(|b| {
            bgs.iter()
                .position(|x| x.is_some_and(|n| n.eq_ignore_ascii_case(b)))
        })
        .unwrap_or(0);
    let mut dev_idx = devices
        .iter()
        .position(|d| *d == settings.device.name())
        .unwrap_or(0);

    let total = recording.frames.len();
    let fps = settings.framerate.max(1);
    let blink_half = (fps as usize / 2).max(1);
    let frame_period = Duration::from_secs_f64(1.0 / (fps as f64 * settings.playback_speed as f64));

    let mut cur_frame = 0usize;
    let mut playing = false;
    let mut last_tick = Instant::now();
    let mut keyframes: Vec<StudioKeyframe> = Vec::new();
    let mut zoom_preset = 0usize;
    let mut tilt_preset = 0usize;
    let mut renderer = Renderer::new(&settings, base_dir)?;
    let mut timeline = recording.timeline.clone();
    let mut dirty = true;
    let mut export_tape = false;
    let mut last_term = terminal_size();

    let _guard = TerminalGuard::enter(&mut out)?;

    loop {
        let term = terminal_size();
        if term != last_term {
            last_term = term;
            dirty = true;
        }
        if playing && last_tick.elapsed() >= frame_period {
            cur_frame = (cur_frame + 1) % total;
            last_tick = Instant::now();
            dirty = true;
        }

        if dirty {
            let snap_idx = recording.frames[cur_frame] as usize;
            let cursor_on = !settings.cursor_blink || (cur_frame / blink_half).is_multiple_of(2);
            let fx = timeline.evaluate(cur_frame);
            let pix = renderer.render_with_effects(&recording.snapshots[snap_idx], cursor_on, &fx);
            let png = pix.encode_png()?;
            let (cols, rows) = fit_cells(renderer.layout.width, renderer.layout.height, term);
            write!(out, "\x1b[2J\x1b[H")?;
            write_kitty_png(&mut out, &png, IMAGE_ID, cols, rows, true)?;

            let status_row = term.rows.max(2);
            let bar_row = status_row.saturating_sub(1).max(1);
            let cur_s = cur_frame as f64 / fps as f64;
            let tot_s = total as f64 / fps as f64;
            let bar_w = (term.cols as usize).saturating_sub(36).clamp(12, 64);
            let bar = build_scrubber_bar(bar_w, cur_frame, total, &keyframes);
            let state_icon = if playing { "▶" } else { "⏸" };
            write!(
                out,
                "\x1b[{bar_row};1H\x1b[2K {state_icon} {bar} {cur_s:05.2}s/{tot_s:05.2}s  kf:{}",
                keyframes.len()
            )?;
            write!(
                out,
                "\x1b[{status_row};1H\x1b[2K\x1b[2m [space] play  [h/l] scrub  [z] zoom  [p] tilt  [m] highlight  [c] caption  [u] undo  [t/f/b/d/g] style  [w] export  [q] quit\x1b[0m",
            )?;
            out.flush()?;
            dirty = false;
        }

        if let Some(byte) = poll_raw_byte(Duration::from_millis(20)) {
            match byte {
                b'q' | b'Q' | 0x03 | 0x1b => break,
                b'w' | b'W' => {
                    export_tape = true;
                    break;
                }
                b' ' => {
                    playing = !playing;
                    last_tick = Instant::now();
                    dirty = true;
                }
                b'h' | b'[' => {
                    playing = false;
                    cur_frame = cur_frame.saturating_sub(1);
                    dirty = true;
                }
                b'l' | b']' => {
                    playing = false;
                    cur_frame = (cur_frame + 1).min(total - 1);
                    dirty = true;
                }
                b'H' => {
                    playing = false;
                    cur_frame = cur_frame.saturating_sub(fps as usize);
                    dirty = true;
                }
                b'L' => {
                    playing = false;
                    cur_frame = (cur_frame + fps as usize).min(total - 1);
                    dirty = true;
                }
                b'0' => {
                    playing = false;
                    cur_frame = 0;
                    dirty = true;
                }
                b'$' => {
                    playing = false;
                    cur_frame = total - 1;
                    dirty = true;
                }
                b'z' => {
                    zoom_preset = (zoom_preset + 1) % 3;
                    let (scale, focus) = match zoom_preset {
                        1 => (1.35, crate::effects::ZoomFocus::Cursor),
                        2 => (1.70, crate::effects::ZoomFocus::Cursor),
                        _ => (1.0, crate::effects::ZoomFocus::Center),
                    };
                    keyframes.push(StudioKeyframe::Zoom {
                        frame: cur_frame,
                        scale,
                        focus,
                    });
                    timeline = rebuild_timeline(&recording.timeline, &keyframes, fps);
                    dirty = true;
                }
                b'p' => {
                    tilt_preset = (tilt_preset + 1) % 3;
                    let angles = match tilt_preset {
                        1 => crate::effects::TiltAngles {
                            pitch: 6.0,
                            yaw: -12.0,
                            roll: 0.0,
                        },
                        2 => crate::effects::TiltAngles {
                            pitch: 6.0,
                            yaw: 12.0,
                            roll: 0.0,
                        },
                        _ => crate::effects::TiltAngles::default(),
                    };
                    keyframes.push(StudioKeyframe::Tilt {
                        frame: cur_frame,
                        angles,
                    });
                    timeline = rebuild_timeline(&recording.timeline, &keyframes, fps);
                    dirty = true;
                }
                b'm' => {
                    let snap_idx = recording.frames[cur_frame] as usize;
                    let (crow, _) = recording.snapshots[snap_idx].cursor_position();
                    let start = crow.saturating_sub(1);
                    let end = crow.saturating_add(1);
                    keyframes.push(StudioKeyframe::Highlight {
                        frame: cur_frame,
                        spec: crate::effects::HighlightSpec::Rows { start, end },
                    });
                    timeline = rebuild_timeline(&recording.timeline, &keyframes, fps);
                    dirty = true;
                }
                b'c' => {
                    let sec = cur_frame as f64 / fps as f64;
                    keyframes.push(StudioKeyframe::Caption {
                        frame: cur_frame,
                        text: format!("Step at {sec:.1}s"),
                    });
                    timeline = rebuild_timeline(&recording.timeline, &keyframes, fps);
                    dirty = true;
                }
                b'u' | b'U' => {
                    if keyframes.pop().is_some() {
                        timeline = rebuild_timeline(&recording.timeline, &keyframes, fps);
                        dirty = true;
                    }
                }
                b't' => {
                    theme_idx = (theme_idx + 1) % themes.len();
                    let _ = settings.apply("Theme", themes[theme_idx]);
                    if let Ok(r) = Renderer::new(&settings, base_dir) {
                        renderer = r;
                    }
                    dirty = true;
                }
                b'f' => {
                    frame_idx = (frame_idx + 1) % frames_list.len();
                    settings.frame = frames_list[frame_idx].into();
                    if let Ok(r) = Renderer::new(&settings, base_dir) {
                        renderer = r;
                    }
                    dirty = true;
                }
                b'b' => {
                    bg_idx = (bg_idx + 1) % bgs.len();
                    settings.background = bgs[bg_idx].map(String::from);
                    if let Ok(r) = Renderer::new(&settings, base_dir) {
                        renderer = r;
                    }
                    dirty = true;
                }
                b'd' => {
                    dev_idx = (dev_idx + 1) % devices.len();
                    let _ = settings.apply("Device", devices[dev_idx]);
                    if let Ok(r) = Renderer::new(&settings, base_dir) {
                        renderer = r;
                    }
                    dirty = true;
                }
                b'g' => {
                    if settings.window_opacity < 0.99 {
                        settings.window_opacity = 1.0;
                        settings.backdrop_blur = 0.0;
                    } else {
                        settings.window_opacity = 0.85;
                        settings.backdrop_blur = 16.0;
                    }
                    if let Ok(r) = Renderer::new(&settings, base_dir) {
                        renderer = r;
                    }
                    dirty = true;
                }
                _ => {}
            }
        }
    }

    drop(_guard);
    drop(out);

    if export_tape {
        println!("Set Theme \"{}\"", themes[theme_idx]);
        if frames_list[frame_idx] != "none" {
            println!("Set Frame \"{}\"", frames_list[frame_idx]);
        }
        if let Some(bg) = bgs[bg_idx] {
            println!("Set Background \"{bg}\"");
        }
        if devices[dev_idx] != "none" {
            println!("Set Device \"{}\"", devices[dev_idx]);
        }
        if settings.window_opacity < 0.99 {
            println!("Set WindowOpacity {:.2}", settings.window_opacity);
            if settings.backdrop_blur > 0.0 {
                println!("Set BackdropBlur {:.0}", settings.backdrop_blur);
            }
        }
        if !keyframes.is_empty() {
            println!("\n# Keyframes dropped in k7 studio:");
            let mut sorted = keyframes;
            sorted.sort_by_key(StudioKeyframe::frame);
            for kf in &sorted {
                let sec = kf.frame() as f64 / fps as f64;
                println!("# @ {sec:.2}s");
                println!("{}", kf.to_tape_command());
            }
        }
    }
    Ok(())
}

#[cfg(unix)]
fn poll_raw_byte(timeout: Duration) -> Option<u8> {
    let mut pfd = libc::pollfd {
        fd: libc::STDIN_FILENO,
        events: libc::POLLIN,
        revents: 0,
    };
    let ms = timeout.as_millis().min(i32::MAX as u128) as libc::c_int;
    let ready = unsafe { libc::poll(&mut pfd, 1, ms) };
    if ready <= 0 || (pfd.revents & libc::POLLIN) == 0 {
        return None;
    }
    let mut b = 0u8;
    let n = unsafe { libc::read(libc::STDIN_FILENO, (&mut b as *mut u8).cast(), 1) };
    if n == 1 { Some(b) } else { None }
}

#[cfg(not(unix))]
fn poll_raw_byte(timeout: Duration) -> Option<u8> {
    std::thread::sleep(timeout);
    None
}

/// Render a single static PNG frame inline in a Kitty-compatible terminal.
pub fn show_still(png: &[u8], img_w: u32, img_h: u32) -> Result<()> {
    let mut out = std::io::stdout().lock();
    if !out.is_terminal() {
        bail!("--preview requires an interactive terminal (stdout is not a TTY)");
    }
    let term = terminal_size();
    let (cols, rows) = fit_cells(img_w, img_h, term);
    write_kitty_png(&mut out, png, IMAGE_ID, cols, rows, false)?;
    // Move past the image placement so the next shell prompt lands below it.
    write!(out, "\r\n")?;
    out.flush()?;
    Ok(())
}

/// Play a recorded tape in the alternate screen using the Kitty Graphics Protocol.
/// Supports `Space` (pause/resume), `←`/`→` or `h`/`l` (step frames), `r` (restart),
/// and `q` / `Esc` / `Ctrl-C` (quit).
pub fn play_recording(rec: &Recording, renderer: &mut Renderer, s: &Settings) -> Result<()> {
    let mut out = std::io::stdout().lock();
    if !out.is_terminal() {
        bail!("--preview requires an interactive terminal (stdout is not a TTY)");
    }
    if rec.frames.is_empty() {
        bail!("recording has no frames to preview");
    }

    let order = frame_order(rec, s);
    let total = order.len();
    let frame_period =
        Duration::from_secs_f64(1.0 / (s.framerate as f64 * s.playback_speed as f64));

    // Render and PNG-encode frames lazily, keyed by (snapshot, cursor, effects)
    // so static holds—even while zoomed/tilted—cost zero extra work or bandwidth.
    let mut encoded: Vec<Vec<u8>> = Vec::new();
    let mut cache: std::collections::HashMap<(u32, bool, EffectsCacheKey), usize> =
        std::collections::HashMap::new();

    let _guard = TerminalGuard::enter(&mut out)?;

    let mut pos: usize = 0;
    let mut paused = false;
    let mut last_sent: Option<usize> = None;
    let mut term = terminal_size();
    let mut last_tick = Instant::now();
    let total_secs = total as f32 / (s.framerate as f32 * s.playback_speed);

    loop {
        let size = terminal_size();
        if size != term {
            term = size;
            write!(out, "\x1b[2J")?;
            last_sent = None;
        }
        let (cols, rows) = fit_cells(renderer.layout.width, renderer.layout.height, term);
        let i = order[pos];
        let snap_idx = rec.frames[i];
        let blink =
            !s.cursor_blink || (i as u64 * 1000 / s.framerate as u64 / 500).is_multiple_of(2);
        let fx = rec.timeline.evaluate(i);
        let key = (snap_idx, blink, fx.cache_key());
        let src_idx = if let Some(&idx) = cache.get(&key) {
            idx
        } else {
            let png = renderer
                .render_with_effects(&rec.snapshots[snap_idx as usize], blink, &fx)
                .encode_png()
                .context("encoding preview frame")?;
            let idx = encoded.len();
            encoded.push(png);
            cache.insert(key, idx);
            idx
        };

        if last_sent != Some(src_idx) {
            let png = &encoded[src_idx];
            // Home cursor before placing the image at row 1, col 1.
            write!(out, "\x1b[H")?;
            write_kitty_png(&mut out, png, IMAGE_ID, cols, rows, true)?;
            last_sent = Some(src_idx);
        }

        if rows < term.rows {
            let status_row = rows + 1;
            let width = usize::from(term.cols.saturating_sub(1));
            let cur_secs = (pos + 1) as f32 / (s.framerate as f32 * s.playback_speed);
            let state = if paused { "PAUSED " } else { "PLAYING" };
            let status = format!(
                "k7 preview | {state} | {cur_secs:>4.1}s / {total_secs:.1}s ({}/{total}) | [Space] pause [h/l] step [r] restart [q] quit",
                pos + 1
            );
            write!(
                out,
                "\x1b[{status_row};1H\x1b[2K\x1b[2m{status:.width$}\x1b[0m"
            )?;
        }
        out.flush()?;

        // Wait until next frame or user keypress.
        let wait = if paused {
            Duration::from_millis(50)
        } else {
            frame_period.saturating_sub(last_tick.elapsed())
        };
        if let Some(key) = poll_key(wait) {
            match key {
                Key::Quit => break,
                Key::TogglePause => {
                    paused = !paused;
                    last_tick = Instant::now();
                }
                Key::Restart => {
                    pos = 0;
                    last_tick = Instant::now();
                }
                Key::Next => {
                    paused = true;
                    pos = (pos + 1) % total;
                }
                Key::Prev => {
                    paused = true;
                    pos = if pos == 0 { total - 1 } else { pos - 1 };
                }
            }
            continue;
        }

        if !paused && last_tick.elapsed() >= frame_period {
            pos = (pos + 1) % total;
            last_tick = Instant::now();
        }
    }

    Ok(())
}

/// Emit a PNG payload using the Kitty Graphics Protocol (`a=T,f=100,t=d,q=2`).
pub fn write_kitty_png<W: Write>(
    w: &mut W,
    png: &[u8],
    id: u32,
    cols: u16,
    rows: u16,
    no_cursor_move: bool,
) -> std::io::Result<()> {
    let b64 = base64_encode(png);
    let bytes = b64.as_bytes();
    let c_flag = if no_cursor_move { ",C=1" } else { "" };

    if bytes.len() <= CHUNK_SIZE {
        write!(
            w,
            "\x1b_Ga=T,f=100,t=d,q=2,i={id},p=1,c={cols},r={rows}{c_flag},m=0;"
        )?;
        w.write_all(bytes)?;
        write!(w, "\x1b\\")?;
        return Ok(());
    }

    let mut chunks = bytes.chunks(CHUNK_SIZE).peekable();
    let mut first = true;
    while let Some(chunk) = chunks.next() {
        let more = u8::from(chunks.peek().is_some());
        if first {
            write!(
                w,
                "\x1b_Ga=T,f=100,t=d,q=2,i={id},p=1,c={cols},r={rows}{c_flag},m={more};"
            )?;
            first = false;
        } else {
            write!(w, "\x1b_Gm={more};")?;
        }
        w.write_all(chunk)?;
        write!(w, "\x1b\\")?;
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TermSize {
    cols: u16,
    rows: u16,
    xpixel: u16,
    ypixel: u16,
}

fn fit_cells(img_w: u32, img_h: u32, term: TermSize) -> (u16, u16) {
    let max_cols = term.cols.max(1) as f64;
    let max_rows = term.rows.saturating_sub(1).max(1) as f64;

    // Derive cell pixel dimensions when reported, otherwise assume 1:2 cell aspect.
    let (cell_w, cell_h) = if term.xpixel > 0 && term.ypixel > 0 && term.cols > 0 && term.rows > 0 {
        (
            term.xpixel as f64 / term.cols as f64,
            term.ypixel as f64 / term.rows as f64,
        )
    } else {
        (8.0, 16.0)
    };

    let avail_w = max_cols * cell_w;
    let avail_h = max_rows * cell_h;
    let scale = (avail_w / img_w.max(1) as f64).min(avail_h / img_h.max(1) as f64);
    let cols = ((img_w as f64 * scale) / cell_w)
        .round()
        .clamp(1.0, max_cols) as u16;
    let rows = ((img_h as f64 * scale) / cell_h)
        .round()
        .clamp(1.0, max_rows) as u16;
    (cols, rows)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Key {
    Quit,
    TogglePause,
    Restart,
    Next,
    Prev,
}

#[cfg(unix)]
fn terminal_size() -> TermSize {
    let mut ws = libc::winsize {
        ws_row: 0,
        ws_col: 0,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    let ok = unsafe { libc::ioctl(libc::STDOUT_FILENO, libc::TIOCGWINSZ, &mut ws) == 0 };
    if ok && ws.ws_col > 0 && ws.ws_row > 0 {
        TermSize {
            cols: ws.ws_col,
            rows: ws.ws_row,
            xpixel: ws.ws_xpixel,
            ypixel: ws.ws_ypixel,
        }
    } else {
        TermSize {
            cols: 80,
            rows: 24,
            xpixel: 0,
            ypixel: 0,
        }
    }
}

#[cfg(not(unix))]
fn terminal_size() -> TermSize {
    TermSize {
        cols: 80,
        rows: 24,
        xpixel: 0,
        ypixel: 0,
    }
}

#[cfg(unix)]
struct TerminalGuard {
    orig: Option<libc::termios>,
}

#[cfg(unix)]
impl TerminalGuard {
    fn enter<W: Write>(out: &mut W) -> Result<Self> {
        let mut orig: libc::termios = unsafe { std::mem::zeroed() };
        let saved = if unsafe { libc::tcgetattr(libc::STDIN_FILENO, &mut orig) == 0 } {
            let mut raw = orig;
            raw.c_lflag &= !(libc::ICANON | libc::ECHO);
            raw.c_cc[libc::VMIN] = 0;
            raw.c_cc[libc::VTIME] = 0;
            unsafe { libc::tcsetattr(libc::STDIN_FILENO, libc::TCSANOW, &raw) };
            Some(orig)
        } else {
            None
        };
        // Alternate screen, hide cursor, clear screen.
        write!(out, "\x1b[?1049h\x1b[?25l\x1b[2J\x1b[H")?;
        out.flush()?;
        Ok(Self { orig: saved })
    }
}

#[cfg(unix)]
impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let mut out = std::io::stdout();
        let _ = write!(
            out,
            "\x1b_Ga=d,d=I,i={IMAGE_ID},q=2\x1b\\\x1b[?25h\x1b[?1049l"
        );
        let _ = out.flush();
        if let Some(orig) = &self.orig {
            unsafe { libc::tcsetattr(libc::STDIN_FILENO, libc::TCSANOW, orig) };
        }
    }
}

#[cfg(not(unix))]
struct TerminalGuard;

#[cfg(not(unix))]
impl TerminalGuard {
    fn enter<W: Write>(out: &mut W) -> Result<Self> {
        write!(out, "\x1b[?1049h\x1b[?25l\x1b[2J\x1b[H")?;
        out.flush()?;
        Ok(Self)
    }
}

#[cfg(not(unix))]
impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let mut out = std::io::stdout();
        let _ = write!(
            out,
            "\x1b_Ga=d,d=I,i={IMAGE_ID},q=2\x1b\\\x1b[?25h\x1b[?1049l"
        );
        let _ = out.flush();
    }
}

#[cfg(unix)]
fn poll_key(timeout: Duration) -> Option<Key> {
    let mut pfd = libc::pollfd {
        fd: libc::STDIN_FILENO,
        events: libc::POLLIN,
        revents: 0,
    };
    let ms = timeout.as_millis().min(i32::MAX as u128) as libc::c_int;
    let ready = unsafe { libc::poll(&mut pfd, 1, ms) };
    if ready <= 0 || (pfd.revents & libc::POLLIN) == 0 {
        return None;
    }
    let mut buf = [0u8; 8];
    let n = unsafe { libc::read(libc::STDIN_FILENO, buf.as_mut_ptr().cast(), buf.len()) };
    if n <= 0 {
        return None;
    }
    parse_key(&buf[..n as usize])
}

#[cfg(not(unix))]
fn poll_key(timeout: Duration) -> Option<Key> {
    std::thread::sleep(timeout);
    None
}

fn parse_key(bytes: &[u8]) -> Option<Key> {
    match bytes {
        [b'q' | b'Q' | 0x03, ..] => Some(Key::Quit),
        [0x1b] => Some(Key::Quit),
        [0x1b, b'[', b'C', ..] | [b'l' | b'L', ..] => Some(Key::Next),
        [0x1b, b'[', b'D', ..] | [b'h' | b'H', ..] => Some(Key::Prev),
        [b' ', ..] => Some(Key::TogglePause),
        [b'r' | b'R', ..] => Some(Key::Restart),
        _ => None,
    }
}

/// Standard RFC 4648 base64 encoder (avoids adding an extra crate dependency).
pub(crate) fn base64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 0x3f) as usize] as char);
        out.push(TABLE[((n >> 12) & 0x3f) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((n >> 6) & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(n & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_encodes_rfc4648_vectors() {
        assert_eq!(base64_encode(b""), "");
        assert_eq!(base64_encode(b"f"), "Zg==");
        assert_eq!(base64_encode(b"fo"), "Zm8=");
        assert_eq!(base64_encode(b"foo"), "Zm9v");
        assert_eq!(base64_encode(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn kitty_png_single_and_multi_chunk() {
        let mut small = Vec::new();
        write_kitty_png(&mut small, b"hello", 1, 80, 20, true).unwrap();
        let s = String::from_utf8(small).unwrap();
        assert_eq!(
            s,
            "\x1b_Ga=T,f=100,t=d,q=2,i=1,p=1,c=80,r=20,C=1,m=0;aGVsbG8=\x1b\\"
        );

        // Payload large enough to require 2 chunks (> 4096 base64 chars = > 3072 raw bytes)
        let big = vec![0xABu8; 4000];
        let mut out = Vec::new();
        write_kitty_png(&mut out, &big, 1, 60, 18, false).unwrap();
        let s = String::from_utf8(out).unwrap();
        assert!(s.starts_with("\x1b_Ga=T,f=100,t=d,q=2,i=1,p=1,c=60,r=18,m=1;"));
        assert!(s.contains("\x1b\\\x1b_Gm=0;"));
        assert!(s.ends_with("\x1b\\"));
    }

    #[test]
    fn fit_cells_fills_the_available_area_at_any_source_size() {
        let term = TermSize {
            cols: 120,
            rows: 40,
            xpixel: 1200,
            ypixel: 800,
        };
        assert_eq!(fit_cells(400, 200, term), (120, 30));
        assert_eq!(fit_cells(2400, 1200, term), (120, 30));
        assert_eq!(fit_cells(200, 400, term), (39, 39));
    }

    #[test]
    fn key_parsing_handles_controls() {
        assert_eq!(parse_key(b"q"), Some(Key::Quit));
        assert_eq!(parse_key(&[0x03]), Some(Key::Quit));
        assert_eq!(parse_key(&[0x1b]), Some(Key::Quit));
        assert_eq!(parse_key(b" "), Some(Key::TogglePause));
        assert_eq!(parse_key(b"r"), Some(Key::Restart));
        assert_eq!(parse_key(b"\x1b[C"), Some(Key::Next));
        assert_eq!(parse_key(b"\x1b[D"), Some(Key::Prev));
    }

    #[test]
    fn studio_scrubber_and_keyframe_export() {
        let kfs = vec![
            StudioKeyframe::Zoom {
                frame: 5,
                scale: 1.35,
                focus: crate::effects::ZoomFocus::Cursor,
            },
            StudioKeyframe::Tilt {
                frame: 10,
                angles: crate::effects::TiltAngles {
                    pitch: 6.0,
                    yaw: -12.0,
                    roll: 0.0,
                },
            },
            StudioKeyframe::Caption {
                frame: 15,
                text: "Demo".into(),
            },
        ];
        let bar = build_scrubber_bar(20, 0, 20, &kfs);
        assert!(bar.starts_with("[●"));
        assert!(bar.contains('◆'));
        assert_eq!(kfs[0].to_tape_command(), "Zoom@400ms 1.35 cursor");
        assert_eq!(kfs[1].to_tape_command(), "Tilt@400ms 6 -12");
        assert_eq!(kfs[2].to_tape_command(), "Caption@2s \"Demo\"");
    }
}
