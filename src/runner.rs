//! Runs a tape against a real shell in a PTY and samples the screen at the
//! configured framerate.

use crate::effects::{Easing, ResizeTarget, Timeline, ZoomFocus, ZoomSpec};
use crate::render::Renderer;
use crate::settings::Settings;
use crate::tape::{Command, Tape, WaitScope};
use crate::theme::Theme;
use anyhow::{Context, Result, anyhow, bail};
use portable_pty::{CommandBuilder, PtySize, native_pty_system};
use std::io::{Read, Write};
use std::num::NonZeroU16;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

pub struct Recording {
    /// Distinct screen states, in order of appearance.
    pub snapshots: Vec<vt100::Screen>,
    /// For every output frame, the index into `snapshots`.
    pub frames: Vec<u32>,
    /// Keyframed visual effects (Zoom, Tilt, Resize, Caption, Highlight, Keystrokes).
    pub timeline: Timeline,
    /// Keystroke events `(frame_index, is_heavy_key)` captured while visible (for typing audio).
    pub keystroke_frames: Vec<(usize, bool)>,
}

type Writer = Arc<Mutex<Box<dyn Write + Send>>>;

struct Session {
    parser: Arc<Mutex<vt100::Parser>>,
    writer: Writer,
    child: Box<dyn portable_pty::Child + Send + Sync>,
    master: Mutex<Box<dyn portable_pty::MasterPty + Send>>,
    tmp: PathBuf,
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = std::fs::remove_dir_all(&self.tmp);
    }
}

fn shell_command(shell: &str, tmp: &Path) -> Result<CommandBuilder> {
    const PROMPT_BASH: &str = "\\[\\e[1;34m\\]>\\[\\e[0m\\] ";
    let mut cmd;
    match shell {
        "bash" => {
            cmd = CommandBuilder::new("bash");
            cmd.args(["--noprofile", "--norc"]);
            cmd.env("PS1", PROMPT_BASH);
            cmd.env("HISTFILE", "/dev/null");
        }
        "zsh" => {
            std::fs::write(
                tmp.join(".zshrc"),
                "PROMPT='%B%F{blue}>%f%b '\nRPROMPT=''\nPROMPT_EOL_MARK=''\nunsetopt PROMPT_SP\nHISTFILE=/dev/null\n",
            )?;
            cmd = CommandBuilder::new("zsh");
            cmd.env("ZDOTDIR", tmp);
        }
        "fish" => {
            cmd = CommandBuilder::new("fish");
            cmd.args([
                "--no-config",
                "--private",
                "-C",
                "function fish_greeting; end; function fish_prompt; set_color -o blue; echo -n '> '; set_color normal; end",
            ]);
        }
        "sh" | "dash" => {
            cmd = CommandBuilder::new(shell);
            cmd.env("PS1", "> ");
        }
        other => {
            let mut parts = other.split_whitespace();
            let prog = parts.next().ok_or_else(|| anyhow!("empty Shell"))?;
            cmd = CommandBuilder::new(prog);
            cmd.args(parts);
        }
    }
    Ok(cmd)
}

/// Answer common terminal queries so shells and TUIs don't stall waiting.
fn replies(chunk: &[u8], screen: &vt100::Screen, theme: &Theme) -> Vec<u8> {
    let has = |pat: &[u8]| chunk.windows(pat.len()).any(|w| w == pat);
    let mut out = Vec::new();
    if has(b"\x1b[6n") {
        let (r, c) = screen.cursor_position();
        out.extend(format!("\x1b[{};{}R", r + 1, c + 1).into_bytes());
    }
    if has(b"\x1b[5n") {
        out.extend(b"\x1b[0n");
    }
    if has(b"\x1b[c") || has(b"\x1b[0c") {
        out.extend(b"\x1b[?62;22c");
    }
    if has(b"\x1b[>c") || has(b"\x1b[>0c") {
        out.extend(b"\x1b[>0;10;1c");
    }
    let osc = |n: u8, c: crate::theme::Rgba| {
        format!(
            "\x1b]{n};rgb:{:02x}{:02x}/{:02x}{:02x}/{:02x}{:02x}\x1b\\",
            c.0, c.0, c.1, c.1, c.2, c.2
        )
        .into_bytes()
    };
    if has(b"\x1b]10;?") {
        out.extend(osc(10, theme.fg));
    }
    if has(b"\x1b]11;?") {
        out.extend(osc(11, theme.bg));
    }
    if has(b"\x1b]12;?") {
        out.extend(osc(12, theme.cursor));
    }
    for (idx, &c) in theme.ansi.iter().enumerate() {
        let needle = format!("\x1b]4;{idx};?");
        if has(needle.as_bytes()) {
            out.extend(
                format!(
                    "\x1b]4;{idx};rgb:{:02x}{:02x}/{:02x}{:02x}/{:02x}{:02x}\x1b\\",
                    c.0, c.0, c.1, c.1, c.2, c.2
                )
                .into_bytes(),
            );
        }
    }
    out
}

impl Session {
    fn spawn(s: &Settings, envs: &[(String, String)], cols: u16, rows: u16) -> Result<Self> {
        let pty = native_pty_system();
        let pair = pty
            .openpty(PtySize {
                rows,
                cols,
                pixel_width: s.width as u16,
                pixel_height: s.height as u16,
            })
            .map_err(|e| anyhow!("opening pty: {e}"))?;
        let tmp = std::env::temp_dir().join(format!("k7-{}", std::process::id()));
        std::fs::create_dir_all(&tmp)?;
        let mut cmd = shell_command(&s.shell, &tmp)?;
        cmd.env("TERM", "xterm-256color");
        cmd.env("COLORTERM", "truecolor");
        cmd.env("CLICOLOR", "1");
        cmd.env("VHS_RECORD", "true");
        for (k, v) in envs {
            cmd.env(k, v);
        }
        cmd.cwd(std::env::current_dir()?);
        let child = pair
            .slave
            .spawn_command(cmd)
            .map_err(|e| anyhow!("starting shell `{}`: {e}", s.shell))?;
        drop(pair.slave);

        let parser = Arc::new(Mutex::new(vt100::Parser::new(
            NonZeroU16::new(rows).expect("rows > 0"),
            NonZeroU16::new(cols).expect("cols > 0"),
            10_000,
        )));
        let writer: Writer = Arc::new(Mutex::new(
            pair.master.take_writer().map_err(|e| anyhow!("{e}"))?,
        ));
        let mut reader = pair.master.try_clone_reader().map_err(|e| anyhow!("{e}"))?;
        {
            let parser = parser.clone();
            let writer = writer.clone();
            let theme = s.theme.clone();
            thread::spawn(move || {
                let mut buf = [0u8; 8192];
                while let Ok(n) = reader.read(&mut buf) {
                    if n == 0 {
                        break;
                    }
                    let reply = {
                        let mut p = parser.lock().expect("parser lock");
                        p.process(&buf[..n]);
                        replies(&buf[..n], p.screen(), &theme)
                    };
                    if !reply.is_empty() {
                        let mut w = writer.lock().expect("writer lock");
                        let _ = w.write_all(&reply);
                        let _ = w.flush();
                    }
                }
            });
        }
        Ok(Self {
            parser,
            writer,
            child,
            master: Mutex::new(pair.master),
            tmp,
        })
    }

    fn scroll_by(&self, delta: isize) {
        let mut p = self.parser.lock().expect("parser lock");
        let cur = p.screen().scrollback();
        let next = if delta >= 0 {
            cur.saturating_add(delta as usize)
        } else {
            cur.saturating_sub(delta.unsigned_abs())
        };
        p.screen_mut().set_scrollback(next);
    }

    fn resize(&self, cols: u16, rows: u16, pixel_width: u16, pixel_height: u16) -> Result<()> {
        self.master
            .lock()
            .expect("master lock")
            .resize(PtySize {
                rows,
                cols,
                pixel_width,
                pixel_height,
            })
            .map_err(|e| anyhow!("resizing pty: {e}"))?;
        self.parser
            .lock()
            .expect("parser lock")
            .screen_mut()
            .set_size(
                NonZeroU16::new(rows).expect("rows > 0"),
                NonZeroU16::new(cols).expect("cols > 0"),
            );
        Ok(())
    }

    fn send(&self, bytes: &[u8]) -> Result<()> {
        let mut w = self.writer.lock().expect("writer lock");
        w.write_all(bytes)?;
        w.flush()?;
        Ok(())
    }

    fn contents(&self) -> String {
        self.parser.lock().expect("parser lock").screen().contents()
    }

    fn cursor_line(&self) -> String {
        let p = self.parser.lock().expect("parser lock");
        let s = p.screen();
        let (row, _) = s.cursor_position();
        let cols = s.size().1.get();
        s.rows(0, cols).nth(row as usize).unwrap_or_default()
    }

    fn app_cursor(&self) -> bool {
        self.parser
            .lock()
            .expect("parser lock")
            .screen()
            .application_cursor()
    }

    /// Wait until the shell has drawn something and gone quiet.
    fn wait_ready(&self) {
        let start = Instant::now();
        let mut last = String::new();
        let mut stable_since = Instant::now();
        while start.elapsed() < Duration::from_secs(5) {
            let now = self.contents();
            if now != last {
                last = now;
                stable_since = Instant::now();
            } else if !last.trim().is_empty() && stable_since.elapsed() > Duration::from_millis(250)
            {
                return;
            }
            thread::sleep(Duration::from_millis(20));
        }
    }
}

struct Capture {
    hidden: AtomicBool,
    stop: AtomicBool,
    frames: AtomicUsize,
}

fn capture_loop(
    parser: Arc<Mutex<vt100::Parser>>,
    state: Arc<Capture>,
    fps: u32,
) -> (Vec<vt100::Screen>, Vec<u32>) {
    let dt = Duration::from_secs_f64(1.0 / fps as f64);
    let start = Instant::now();
    let mut snapshots = Vec::new();
    let mut frames = Vec::new();
    #[derive(PartialEq, Eq)]
    struct SnapKey {
        contents: String,
        cursor: (u16, u16),
        hide_cursor: bool,
        size: (u16, u16),
        scrollback: usize,
    }
    let mut last_key: Option<SnapKey> = None;
    let mut tick: u32 = 0;
    while !state.stop.load(Ordering::SeqCst) {
        let target = start + dt * tick;
        let now = Instant::now();
        if target > now {
            thread::sleep(target - now);
        }
        tick += 1;
        if state.hidden.load(Ordering::SeqCst) {
            continue;
        }
        let p = parser.lock().expect("parser lock");
        let s = p.screen();
        let (rows, cols) = s.size();
        let key = SnapKey {
            contents: s.contents_formatted(),
            cursor: s.cursor_position(),
            hide_cursor: s.hide_cursor(),
            size: (rows.get(), cols.get()),
            scrollback: s.scrollback(),
        };
        if last_key.as_ref() != Some(&key) || snapshots.is_empty() {
            snapshots.push(s.clone());
            last_key = Some(key);
        }
        frames.push((snapshots.len() - 1) as u32);
        state.frames.store(frames.len(), Ordering::SeqCst);
    }
    (snapshots, frames)
}

pub fn run(
    tape: &Tape,
    settings: &Settings,
    renderer: &mut Renderer,
    log: &dyn Fn(&str),
) -> Result<Recording> {
    let mut envs = Vec::new();
    for (line, cmd) in &tape.commands {
        match cmd {
            Command::Require(prog) => {
                which::which(prog).map_err(|_| {
                    anyhow!("line {line}: required program `{prog}` not found in PATH")
                })?;
            }
            Command::Env(k, v) => envs.push((k.clone(), v.clone())),
            _ => {}
        }
    }
    let (cols, rows) = (renderer.layout.cols, renderer.layout.rows);
    let session = Session::spawn(settings, &envs, cols, rows)?;
    session.wait_ready();

    let first_runtime = tape.commands.iter().map(|(_, c)| c).find(|c| {
        !matches!(
            c,
            Command::Output(_) | Command::Set(..) | Command::Env(..) | Command::Require(_)
        )
    });
    let state = Arc::new(Capture {
        hidden: AtomicBool::new(matches!(first_runtime, Some(Command::Hide))),
        stop: AtomicBool::new(false),
        frames: AtomicUsize::new(0),
    });
    let capture = {
        let parser = session.parser.clone();
        let state = state.clone();
        let fps = settings.framerate;
        thread::spawn(move || capture_loop(parser, state, fps))
    };

    let mut timeline = Timeline::new(
        settings.framerate,
        settings.zoom,
        settings.tilt,
        (renderer.layout.window.w, renderer.layout.window.h),
        settings.caption.clone(),
        settings.highlight,
    );
    timeline.set_animated_background(settings.animated_background);
    let mut keystroke_frames: Vec<(usize, bool)> = Vec::new();
    let result = execute(
        tape,
        settings,
        &session,
        &state,
        renderer,
        &mut timeline,
        &mut keystroke_frames,
        log,
    );
    // Let the last state land in at least one frame.
    thread::sleep(Duration::from_millis(1000 / settings.framerate as u64 + 5));
    state.stop.store(true, Ordering::SeqCst);
    let (snapshots, frames) = capture
        .join()
        .map_err(|_| anyhow!("capture thread panicked"))?;
    let typing_spans = result?;
    if frames.is_empty() {
        bail!("nothing was recorded (is everything inside Hide?)");
    }
    if !typing_spans.is_empty() {
        timeline.set_auto_pan(typing_camera(
            &snapshots,
            &frames,
            &typing_spans,
            settings.framerate,
        ));
    }
    if settings.smooth_cursor {
        timeline.set_cursor_positions(compute_smooth_cursor(
            &snapshots,
            &frames,
            settings.framerate,
        ));
    }
    Ok(Recording {
        snapshots,
        frames,
        timeline,
        keystroke_frames,
    })
}

fn duration_frames(d: Duration, fps: u32) -> usize {
    (d.as_secs_f64() * fps as f64).round() as usize
}

#[allow(clippy::too_many_arguments)]
fn execute(
    tape: &Tape,
    settings: &Settings,
    session: &Session,
    state: &Capture,
    renderer: &mut Renderer,
    timeline: &mut Timeline,
    keystroke_frames: &mut Vec<(usize, bool)>,
    log: &dyn Fn(&str),
) -> Result<Vec<Range<usize>>> {
    let mut typing_spans = Vec::new();
    // Runtime settings take effect where they appear in the tape.
    let defaults = Settings::default();
    let mut typing = defaults.typing_speed;
    let mut wait_timeout = defaults.wait_timeout;
    let mut wait_pattern = defaults.wait_pattern;
    let mut easing = settings.easing;
    let mut transition = settings.transition;
    let mut clipboard = String::new();
    let fps = settings.framerate;
    let default_win = (renderer.layout.window.w, renderer.layout.window.h);
    let mut human_rng: u64 = 0x5EED_CAFE_1234_5678;
    let mut auto_zoomed = false;
    for (line, cmd) in &tape.commands {
        let at = |e: anyhow::Error| e.context(format!("line {line}"));
        match cmd {
            Command::Output(_) | Command::Require(_) | Command::Env(..) => {}
            Command::Set(k, v) => match k.as_str() {
                "TypingSpeed" => typing = crate::tape::parse_duration(v)?,
                "WaitTimeout" => wait_timeout = crate::tape::parse_duration(v)?,
                "WaitPattern" => wait_pattern = v.clone(),
                "Easing" => easing = Easing::parse(v)?,
                "Transition" => transition = crate::tape::parse_duration(v)?,
                _ => {}
            },
            Command::Type { text, speed } => {
                let follow = settings.auto_zoom && !state.hidden.load(Ordering::SeqCst);
                let frame = state.frames.load(Ordering::SeqCst);
                if follow && !auto_zoomed {
                    let df = duration_frames(Duration::from_millis(700), fps);
                    timeline.push_zoom(
                        frame,
                        df,
                        ZoomSpec {
                            scale: 1.22,
                            focus: ZoomFocus::Auto,
                        },
                        Easing::Linear,
                    );
                    auto_zoomed = true;
                }
                type_text(
                    session,
                    state,
                    text,
                    speed.unwrap_or(typing),
                    settings.human_typing,
                    &mut human_rng,
                    keystroke_frames,
                )?;
                if follow {
                    typing_spans.push(frame..state.frames.load(Ordering::SeqCst));
                }
            }
            Command::Paste => type_text(
                session,
                state,
                &clipboard,
                typing,
                settings.human_typing,
                &mut human_rng,
                keystroke_frames,
            )?,
            Command::Copy(s) => clipboard = s.clone(),
            Command::Key { key, speed, count } => {
                let is_heavy = matches!(
                    key.name,
                    crate::tape::KeyName::Enter | crate::tape::KeyName::Space
                );
                for _ in 0..*count {
                    if !state.hidden.load(Ordering::SeqCst) {
                        let frame = state.frames.load(Ordering::SeqCst);
                        keystroke_frames.push((frame, is_heavy));
                        if settings.keystrokes {
                            timeline.push_keystroke(frame, key.hud_label());
                        }
                    }
                    session.send(&key.bytes(session.app_cursor()))?;
                    thread::sleep(speed.unwrap_or(Duration::from_millis(100)));
                }
            }
            Command::ScrollUp { speed, count } => {
                for _ in 0..*count {
                    session.scroll_by(1);
                    thread::sleep(speed.unwrap_or(Duration::from_millis(100)));
                }
            }
            Command::ScrollDown { speed, count } => {
                for _ in 0..*count {
                    session.scroll_by(-1);
                    thread::sleep(speed.unwrap_or(Duration::from_millis(100)));
                }
            }
            Command::Sleep(d) => {
                if settings.auto_zoom && auto_zoomed && *d >= Duration::from_secs(1) {
                    let frame = state.frames.load(Ordering::SeqCst);
                    let hold = duration_frames(Duration::from_millis(200), fps);
                    let df = duration_frames(Duration::from_millis(750), fps);
                    timeline.push_zoom(
                        frame + hold,
                        df,
                        ZoomSpec {
                            scale: 1.,
                            focus: ZoomFocus::Auto,
                        },
                        Easing::Linear,
                    );
                    auto_zoomed = false;
                }
                thread::sleep(*d);
            }
            Command::Hide => state.hidden.store(true, Ordering::SeqCst),
            Command::Show => state.hidden.store(false, Ordering::SeqCst),
            Command::Zoom { spec, duration } => {
                let frame = state.frames.load(Ordering::SeqCst);
                let df = duration_frames(duration.unwrap_or(transition), fps);
                timeline.push_zoom(frame, df, *spec, easing);
                auto_zoomed = false;
            }
            Command::Tilt { angles, duration } => {
                let frame = state.frames.load(Ordering::SeqCst);
                let df = duration_frames(duration.unwrap_or(transition), fps);
                timeline.push_tilt(frame, df, *angles, easing);
            }
            Command::Caption { text, duration } => {
                let frame = state.frames.load(Ordering::SeqCst);
                let df = duration.map(|d| duration_frames(d, fps));
                timeline.push_caption(frame, text.clone(), df);
            }
            Command::Resize { target, duration } => {
                let frame = state.frames.load(Ordering::SeqCst);
                let (tw, th) = match target {
                    ResizeTarget::Reset => default_win,
                    ResizeTarget::Size { width, height } => {
                        renderer.clamp_window_size(*width as f32, *height as f32)
                    }
                };
                let (cols, rows) = renderer.cells_for_window(tw, th).map_err(&at)?;
                session
                    .resize(cols, rows, tw.round() as u16, th.round() as u16)
                    .map_err(&at)?;
                let df = duration_frames(duration.unwrap_or(transition), fps);
                timeline.push_resize(frame, df, (tw, th), easing);
            }
            Command::Assert { pattern, negate } => {
                if regex::Regex::new(pattern)?.is_match(&session.contents()) == *negate {
                    bail!("line {line}: screen assertion failed for /{pattern}/");
                }
            }
            Command::Target {
                pattern,
                zoom,
                duration,
            } => {
                let re = regex::Regex::new(pattern)?;
                let row = {
                    let p = session.parser.lock().expect("parser lock");
                    let screen = p.screen();
                    screen
                        .rows(0, screen.size().1.get())
                        .enumerate()
                        .filter(|(_, s)| re.is_match(s))
                        .map(|(i, _)| i as u16)
                        .last()
                }
                .ok_or_else(|| anyhow!("line {line}: no visible row matches /{pattern}/"))?;
                let frame = state.frames.load(Ordering::SeqCst);
                let df = duration_frames(duration.unwrap_or(transition), fps);
                if *zoom {
                    timeline.push_zoom(
                        frame,
                        df,
                        ZoomSpec {
                            scale: 1.5,
                            focus: ZoomFocus::Row(row),
                        },
                        easing,
                    );
                } else {
                    timeline.push_highlight(
                        frame,
                        df,
                        crate::effects::HighlightSpec::Rows {
                            start: row,
                            end: row,
                        },
                        easing,
                    );
                }
            }
            Command::Highlight { spec, duration } => {
                let frame = state.frames.load(Ordering::SeqCst);
                let df = duration_frames(duration.unwrap_or(transition), fps);
                timeline.push_highlight(frame, df, *spec, easing);
            }
            Command::Background { target, duration } => {
                let frame = state.frames.load(Ordering::SeqCst);
                let df = duration_frames(duration.unwrap_or(transition), fps);
                timeline.push_background(frame, df, target.clone(), easing);
            }
            Command::Card {
                title,
                subtitle,
                duration,
            } => {
                let frame = state.frames.load(Ordering::SeqCst);
                let df = duration_frames(*duration, fps);
                timeline.push_card(frame, df, title.clone(), subtitle.clone());
                thread::sleep(*duration);
            }
            Command::Wait {
                scope,
                timeout,
                pattern,
            } => {
                let pat = pattern.as_deref().unwrap_or(&wait_pattern);
                let re = regex::Regex::new(pat).map_err(|e| at(e.into()))?;
                let timeout = timeout.unwrap_or(wait_timeout);
                let start = Instant::now();
                loop {
                    let text = match scope {
                        WaitScope::Screen => session.contents(),
                        WaitScope::Line => session.cursor_line().trim_end().to_string(),
                    };
                    if re.is_match(&text) {
                        break;
                    }
                    if start.elapsed() > timeout {
                        return Err(at(anyhow!(
                            "Wait timed out after {:?} waiting for /{pat}/; last {}:\n{}",
                            timeout,
                            if *scope == WaitScope::Screen {
                                "screen"
                            } else {
                                "line"
                            },
                            text.trim_end()
                        )));
                    }
                    thread::sleep(Duration::from_millis(15));
                }
            }
            Command::Screenshot(path) => {
                let frame = state.frames.load(Ordering::SeqCst);
                let fx = timeline.evaluate(frame);
                let screen = session.parser.lock().expect("parser lock").screen().clone();
                let pm = renderer.render_with_effects(&screen, true, &fx);
                crate::encode::ensure_parent(path)?;
                pm.save_png(path)
                    .with_context(|| format!("writing {}", path.display()))?;
                log(&format!("screenshot {}", path.display()));
            }
        }
    }
    Ok(typing_spans)
}

/// Track only visible typing. Output and carriage returns must not yank the
/// camera back to the prompt. Pan is a fraction of the available crop.
fn typing_camera(
    snapshots: &[vt100::Screen],
    frames: &[u32],
    spans: &[Range<usize>],
    fps: u32,
) -> Vec<(f32, f32)> {
    let mut pan = Vec::with_capacity(frames.len());
    let mut target = (0., 0.);
    for span in spans {
        pan.resize(span.start.min(frames.len()), target);
        for &idx in &frames[span.start.min(frames.len())..span.end.min(frames.len())] {
            let screen = &snapshots[idx as usize];
            let (row, col) = screen.cursor_position();
            let (rows, cols) = screen.size();
            let x = (col as f32 + 0.5) / cols.get() as f32;
            let y = (row as f32 + 0.5) / rows.get() as f32;
            // Keep the prompt in view until typing reaches the right third.
            target = (
                ((x - 0.60) / 0.40).clamp(0., 1.).powi(2),
                ((y - 0.28) / 0.44).clamp(0., 1.),
            );
            pan.push(target);
        }
    }
    pan.resize(frames.len(), target);
    // Filtering in both directions gives a little look-ahead with no
    // phase lag. Use seconds so 24 and 60 fps follow the same trajectory.
    let gain = 1. - (-1. / (0.16 * fps as f32)).exp();
    for _ in 0..2 {
        for i in 1..pan.len() {
            let (x, y) = pan[i - 1];
            pan[i] = (x + gain * (pan[i].0 - x), y + gain * (pan[i].1 - y));
        }
        pan.reverse();
    }
    pan
}

fn type_text(
    session: &Session,
    state: &Capture,
    text: &str,
    speed: Duration,
    human: bool,
    rng: &mut u64,
    keystroke_frames: &mut Vec<(usize, bool)>,
) -> Result<()> {
    let mut prev: Option<char> = None;
    for ch in text.chars() {
        if !state.hidden.load(Ordering::SeqCst) {
            let frame = state.frames.load(Ordering::SeqCst);
            keystroke_frames.push((frame, ch == ' ' || ch == '\n' || ch == '\r'));
        }
        let send_ch = if ch == '\n' { '\r' } else { ch };
        let mut b = [0u8; 4];
        session.send(send_ch.encode_utf8(&mut b).as_bytes())?;
        if !speed.is_zero() {
            let delay = if human {
                // Deterministic xorshift64 jitter (±35%) + natural punctuation pauses.
                *rng ^= *rng << 13;
                *rng ^= *rng >> 7;
                *rng ^= *rng << 17;
                let u = ((*rng & 0xffff) as f64) / 65535.0; // 0.0..=1.0
                let mut mult = 0.65 + u * 0.70;
                if matches!(ch, ' ' | '.' | ',' | ';' | '|' | '/') {
                    mult *= 1.45;
                } else if prev == Some(ch) {
                    mult *= 0.75;
                }
                Duration::from_secs_f64((speed.as_secs_f64() * mult).max(0.004))
            } else {
                speed
            };
            thread::sleep(delay);
        }
        prev = Some(ch);
    }
    Ok(())
}

/// Compute smoothly interpolated `(row, col)` cursor coordinates across frames.
fn compute_smooth_cursor(snapshots: &[vt100::Screen], frames: &[u32], fps: u32) -> Vec<(f32, f32)> {
    // Frame-rate-independent exponential smoothing (tau = 22ms):
    // ~0.53/frame at 60fps, ~0.85/frame at 24fps, ~0.90/frame at 20fps.
    let dt = 1.0 / fps.max(1) as f32;
    let alpha = 1.0 - (-dt / 0.022).exp();
    let fast_alpha = 1.0 - (-dt / 0.012).exp();

    let mut out = Vec::with_capacity(frames.len());
    let mut cur: Option<(f32, f32)> = None;
    for &snap_idx in frames {
        let (tr, tc) = snapshots[snap_idx as usize].cursor_position();
        let target = (tr as f32, tc as f32);
        let next = match cur {
            None => target,
            Some((r, c)) => {
                let dr = target.0 - r;
                let dc = target.1 - c;
                if dr.abs() < 0.02 && dc.abs() < 0.02 {
                    target
                } else if dc < -4. && (dr.abs() >= 0.5 || tc < 5) {
                    // Do not streak backwards through the output on Enter.
                    target
                } else {
                    let a = if dr.abs() > 12.0 || dc.abs() > 30.0 {
                        fast_alpha
                    } else {
                        alpha
                    };
                    let nr = r + dr * a;
                    let mut nc = c + dc * a;
                    // Never trail behind already-typed text on the same row.
                    if dr.abs() < 0.5 && dc > 0.0 {
                        nc = nc.max(target.1 - 0.5);
                    }
                    (nr, nc)
                }
            }
        };
        cur = Some(next);
        out.push(next);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typing_camera_ignores_output_and_eases_into_the_next_line() {
        let mut p = vt100::Parser::new(
            NonZeroU16::new(12).unwrap(),
            NonZeroU16::new(80).unwrap(),
            0,
        );
        let screens = ["\x1b[1;5H", "\x1b[1;77H", "\x1b[12;2H"].map(|pos| {
            p.process(pos.as_bytes());
            p.screen().clone()
        });
        for fps in [24, 60] {
            let n = fps as usize;
            let frames = [vec![0; n], vec![1; n], vec![2; 2 * n]].concat();
            let track = typing_camera(&screens, &frames, &[0..2 * n, 3 * n..4 * n], fps);
            assert_eq!(track.len(), frames.len());
            assert!(track[0].0 < 0.01 && track[2 * n].0 > 0.7);
            // Enter at 2s: the cursor moves immediately, but the camera holds.
            assert!(track[2 * n].1 < 0.01 && track[4 * n - 1].1 > 0.98);
            assert!(track.windows(2).all(|p| (p[1].0-p[0].0).abs().max((p[1].1-p[0].1).abs())<4./fps as f32));
            assert_eq!(
                compute_smooth_cursor(&screens, &frames, fps)[2 * n],
                (11., 1.)
            );
        }
    }

    #[test]
    fn smooth_cursor_never_lags_behind_typed_text() {
        let mut p = vt100::Parser::new(
            NonZeroU16::new(12).unwrap(),
            NonZeroU16::new(80).unwrap(),
            0,
        );
        p.process(b"> ");
        let mut screens = vec![p.screen().clone()];
        for ch in "k7 backgrounds".bytes() {
            p.process(&[ch]);
            screens.push(p.screen().clone());
        }

        // Fast typing at 20fps (advancing 1-2 chars per frame) and normal typing at 60fps.
        for fps in [20, 24, 60] {
            let frames: Vec<u32> = (0..screens.len() as u32).collect();
            let positions = compute_smooth_cursor(&screens, &frames, fps);
            for (&snap_idx, &(r, c)) in frames.iter().zip(&positions) {
                let (tr, tc) = screens[snap_idx as usize].cursor_position();
                assert_eq!(r, tr as f32);
                assert!(
                    tc as f32 - c <= 0.5 + 1e-4,
                    "fps={fps} snap={snap_idx}: cursor col {c} lagged behind target {tc}"
                );
            }
            // Still glides (not hard-snapped) on single-char steps.
            assert!(positions[1].1 < screens[1].cursor_position().1 as f32);
        }

        // Multi-char burst on the same row must also stay at the leading edge.
        let burst_frames = vec![0, (screens.len() - 1) as u32];
        let burst_pos = compute_smooth_cursor(&screens, &burst_frames, 20);
        let target_col = screens.last().unwrap().cursor_position().1 as f32;
        assert!(target_col - burst_pos[1].1 <= 0.5 + 1e-4);
    }
}
