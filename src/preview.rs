//! Live terminal preview using the Kitty Graphics Protocol (Ghostty, Kitty,
//! WezTerm, Konsole, Rio, etc.).

use crate::effects::EffectsCacheKey;
use crate::encode::frame_order;
use crate::render::Renderer;
use crate::runner::Recording;
use crate::settings::Settings;
use anyhow::{Context, Result, bail};
use std::io::{IsTerminal, Write};
use std::time::{Duration, Instant};

const CHUNK_SIZE: usize = 4096;
const IMAGE_ID: u32 = 1;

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
fn base64_encode(input: &[u8]) -> String {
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
}
