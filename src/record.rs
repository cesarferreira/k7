//! Interactive terminal session recorder (`k7 record > demo.tape`).
//!
//! Spawns a real shell in a PTY connected to `/dev/tty` (so stdout can be
//! redirected to a `.tape` file), observes all keystrokes and pauses, and emits
//! a clean, editable `.tape` script when the shell exits.

use anyhow::{Context, Result, anyhow, bail};
use portable_pty::{CommandBuilder, PtySize, native_pty_system};
use std::io::{Read, Write};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Sleep(Duration),
    Char(char),
    Key(&'static str),
    Ctrl(char),
}

/// Run an interactive shell session and write the recorded `.tape` script to `out_path`
/// (or stdout when `out_path` is `None`).
pub fn run(shell: Option<&str>, out_path: Option<&Path>, log: &dyn Fn(&str)) -> Result<()> {
    #[cfg(not(unix))]
    {
        let _ = (shell, out_path, log);
        bail!("`k7 record` is currently supported on Unix terminals only");
    }

    #[cfg(unix)]
    run_unix(shell, out_path, log)
}

#[cfg(unix)]
fn run_unix(shell: Option<&str>, out_path: Option<&Path>, log: &dyn Fn(&str)) -> Result<()> {
    use std::fs::OpenOptions;
    use std::os::fd::AsRawFd;

    let tty_in = OpenOptions::new()
        .read(true)
        .open("/dev/tty")
        .context("`k7 record` requires an interactive terminal (/dev/tty)")?;
    let mut tty_out = OpenOptions::new()
        .write(true)
        .open("/dev/tty")
        .context("opening /dev/tty for writing")?;

    let (cols, rows) = tty_size(tty_in.as_raw_fd());
    let shell_bin = shell
        .map(str::to_string)
        .or_else(|| std::env::var("SHELL").ok().filter(|s| !s.is_empty()))
        .unwrap_or_else(|| "bash".into());
    let shell_name = Path::new(&shell_bin)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("bash")
        .to_string();

    let pty = native_pty_system();
    let pair = pty
        .openpty(PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        })
        .map_err(|e| anyhow!("opening pty: {e}"))?;

    let mut cmd = CommandBuilder::new(&shell_bin);
    cmd.cwd(std::env::current_dir()?);
    let mut child = pair
        .slave
        .spawn_command(cmd)
        .map_err(|e| anyhow!("starting shell `{shell_bin}`: {e}"))?;
    drop(pair.slave);

    let mut pty_writer = pair.master.take_writer().map_err(|e| anyhow!("{e}"))?;
    let mut pty_reader = pair.master.try_clone_reader().map_err(|e| anyhow!("{e}"))?;

    log(&format!(
        "recording {shell_name} session ({cols}x{rows}) — type `exit` or press Ctrl-D to finish"
    ));

    let _raw = RawGuard::enter(tty_in.as_raw_fd())?;

    // Forward PTY output -> /dev/tty on a background thread.
    let reader_handle = thread::spawn(move || {
        let mut buf = [0u8; 4096];
        while let Ok(n) = pty_reader.read(&mut buf) {
            if n == 0 {
                break;
            }
            if tty_out.write_all(&buf[..n]).is_err() {
                break;
            }
            let _ = tty_out.flush();
        }
    });

    // Forward /dev/tty input -> PTY master while recording events.
    let events: Arc<Mutex<Vec<Event>>> = Arc::new(Mutex::new(Vec::new()));
    let mut last_input: Option<Instant> = None;
    let tty_fd = tty_in.as_raw_fd();
    let mut buf = [0u8; 64];

    loop {
        if child.try_wait()?.is_some() {
            break;
        }
        let mut pfd = libc::pollfd {
            fd: tty_fd,
            events: libc::POLLIN,
            revents: 0,
        };
        let ready = unsafe { libc::poll(&mut pfd, 1, 50) };
        if ready <= 0 || (pfd.revents & libc::POLLIN) == 0 {
            continue;
        }
        let n = unsafe { libc::read(tty_fd, buf.as_mut_ptr().cast(), buf.len()) };
        if n <= 0 {
            break;
        }
        let slice = &buf[..n as usize];
        if pty_writer.write_all(slice).is_err() {
            break;
        }
        let _ = pty_writer.flush();

        let now = Instant::now();
        let mut evs = events.lock().expect("events lock");
        if let Some(prev) = last_input {
            let dt = now.duration_since(prev);
            if dt >= Duration::from_millis(500) {
                evs.push(Event::Sleep(dt));
            }
        }
        last_input = Some(now);
        decode_input(slice, &mut evs);
    }

    drop(pty_writer);
    let _ = child.wait();
    let _ = reader_handle.join();
    drop(_raw);

    let recorded = events.lock().expect("events lock");
    let stem = out_path
        .and_then(|p| p.file_stem())
        .and_then(|s| s.to_str())
        .unwrap_or("demo");
    let tape = render_tape(&recorded, &shell_name, stem);

    if let Some(path) = out_path {
        std::fs::write(path, tape)?;
        log(&format!("wrote {}", path.display()));
    } else {
        let mut out = std::io::stdout().lock();
        out.write_all(tape.as_bytes())?;
        out.flush()?;
    }
    Ok(())
}

/// Decode raw terminal input bytes into tape events.
pub fn decode_input(mut bytes: &[u8], out: &mut Vec<Event>) {
    while !bytes.is_empty() {
        // CSI escape sequences
        if bytes.starts_with(b"\x1b[") && bytes.len() >= 3 {
            match bytes[2] {
                b'A' => {
                    out.push(Event::Key("Up"));
                    bytes = &bytes[3..];
                    continue;
                }
                b'B' => {
                    out.push(Event::Key("Down"));
                    bytes = &bytes[3..];
                    continue;
                }
                b'C' => {
                    out.push(Event::Key("Right"));
                    bytes = &bytes[3..];
                    continue;
                }
                b'D' => {
                    out.push(Event::Key("Left"));
                    bytes = &bytes[3..];
                    continue;
                }
                b'H' => {
                    out.push(Event::Key("Home"));
                    bytes = &bytes[3..];
                    continue;
                }
                b'F' => {
                    out.push(Event::Key("End"));
                    bytes = &bytes[3..];
                    continue;
                }
                b'3' if bytes.get(3) == Some(&b'~') => {
                    out.push(Event::Key("Delete"));
                    bytes = &bytes[4..];
                    continue;
                }
                b'5' if bytes.get(3) == Some(&b'~') => {
                    out.push(Event::Key("PageUp"));
                    bytes = &bytes[4..];
                    continue;
                }
                b'6' if bytes.get(3) == Some(&b'~') => {
                    out.push(Event::Key("PageDown"));
                    bytes = &bytes[4..];
                    continue;
                }
                _ => {}
            }
        }

        match bytes[0] {
            b'\r' | b'\n' => {
                out.push(Event::Key("Enter"));
                bytes = &bytes[1..];
            }
            0x7f | 0x08 => {
                out.push(Event::Key("Backspace"));
                bytes = &bytes[1..];
            }
            b'\t' => {
                out.push(Event::Key("Tab"));
                bytes = &bytes[1..];
            }
            0x1b => {
                out.push(Event::Key("Escape"));
                bytes = &bytes[1..];
            }
            c @ 0x01..=0x1a => {
                let letter = (b'A' + c - 1) as char;
                out.push(Event::Ctrl(letter));
                bytes = &bytes[1..];
            }
            _ => {
                if let Ok(s) = std::str::from_utf8(bytes)
                    && let Some(ch) = s.chars().next()
                {
                    if !ch.is_control() {
                        out.push(Event::Char(ch));
                    }
                    bytes = &bytes[ch.len_utf8()..];
                    continue;
                }
                bytes = &bytes[1..];
            }
        }
    }
}

/// Convert a stream of recorded events into a clean, editable `.tape` script.
pub fn render_tape(events: &[Event], shell: &str, stem: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    let mut i = 0;
    while i < events.len() {
        match &events[i] {
            Event::Char(_) => {
                let mut text = String::new();
                while let Some(Event::Char(c)) = events.get(i) {
                    text.push(*c);
                    i += 1;
                }
                lines.push(format_type(&text));
            }
            Event::Key(name) => {
                let mut count = 1usize;
                while events.get(i + count) == Some(&Event::Key(name)) {
                    count += 1;
                }
                if count == 1 {
                    lines.push((*name).to_string());
                } else {
                    lines.push(format!("{name} {count}"));
                }
                i += count;
            }
            Event::Ctrl(c) => {
                lines.push(format!("Ctrl+{c}"));
                i += 1;
            }
            Event::Sleep(d) => {
                lines.push(format!("Sleep {}", format_duration(*d)));
                i += 1;
            }
        }
    }

    // Trim trailing session-exit command (`exit` + `Enter`, or `Ctrl+D`) and any trailing sleep.
    trim_trailing_exit(&mut lines);

    let mut out = String::new();
    out.push_str(&format!("Output {stem}.gif\n\n"));
    out.push_str(&format!("Set Shell \"{shell}\"\n"));
    out.push_str("Set FontSize 18\n");
    out.push_str("Set Width 1200\n");
    out.push_str("Set Height 600\n\n");
    for line in lines {
        out.push_str(&line);
        out.push('\n');
    }
    out
}

fn format_type(text: &str) -> String {
    if !text.contains('"') {
        format!("Type \"{text}\"")
    } else if !text.contains('`') {
        format!("Type `{text}`")
    } else {
        format!("Type '{}'", text.replace('\'', "'\"'\"'"))
    }
}

fn format_duration(d: Duration) -> String {
    let ms = ((d.as_millis() + 50) / 100) * 100; // round to nearest 100ms
    if ms >= 1000 && ms.is_multiple_of(1000) {
        format!("{}s", ms / 1000)
    } else if ms >= 1000 {
        format!("{:.1}s", ms as f64 / 1000.0)
    } else {
        format!("{}ms", ms.max(100))
    }
}

fn trim_trailing_exit(lines: &mut Vec<String>) {
    while lines.last().is_some_and(|l| l.starts_with("Sleep ")) {
        lines.pop();
    }
    if lines.last().is_some_and(|l| l == "Ctrl+D") {
        lines.pop();
    } else if lines.len() >= 2
        && lines[lines.len() - 1] == "Enter"
        && matches!(
            lines[lines.len() - 2].as_str(),
            "Type \"exit\"" | "Type \"logout\""
        )
    {
        lines.pop();
        lines.pop();
    }
    while lines.last().is_some_and(|l| l.starts_with("Sleep ")) {
        lines.pop();
    }
}

#[cfg(unix)]
fn tty_size(fd: libc::c_int) -> (u16, u16) {
    let mut ws = libc::winsize {
        ws_row: 0,
        ws_col: 0,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    let ok = unsafe { libc::ioctl(fd, libc::TIOCGWINSZ, &mut ws) == 0 };
    if ok && ws.ws_col > 0 && ws.ws_row > 0 {
        (ws.ws_col, ws.ws_row)
    } else {
        (100, 30)
    }
}

#[cfg(unix)]
struct RawGuard {
    fd: libc::c_int,
    orig: libc::termios,
}

#[cfg(unix)]
impl RawGuard {
    fn enter(fd: libc::c_int) -> Result<Self> {
        let mut orig: libc::termios = unsafe { std::mem::zeroed() };
        if unsafe { libc::tcgetattr(fd, &mut orig) != 0 } {
            bail!("failed to read terminal attributes");
        }
        let mut raw = orig;
        unsafe { libc::cfmakeraw(&mut raw) };
        if unsafe { libc::tcsetattr(fd, libc::TCSANOW, &raw) != 0 } {
            bail!("failed to enter raw terminal mode");
        }
        Ok(Self { fd, orig })
    }
}

#[cfg(unix)]
impl Drop for RawGuard {
    fn drop(&mut self) {
        unsafe { libc::tcsetattr(self.fd, libc::TCSANOW, &self.orig) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_text_keys_arrows_and_ctrl() {
        let mut evs = Vec::new();
        decode_input(b"ls -la\r\x1b[A\x1b[A\x7f\x7f\x03", &mut evs);
        assert_eq!(
            evs,
            vec![
                Event::Char('l'),
                Event::Char('s'),
                Event::Char(' '),
                Event::Char('-'),
                Event::Char('l'),
                Event::Char('a'),
                Event::Key("Enter"),
                Event::Key("Up"),
                Event::Key("Up"),
                Event::Key("Backspace"),
                Event::Key("Backspace"),
                Event::Ctrl('C'),
            ]
        );
    }

    #[test]
    fn renders_clean_tape_and_trims_trailing_exit() {
        let mut evs = Vec::new();
        decode_input(b"echo \"hi\"\r", &mut evs);
        evs.push(Event::Sleep(Duration::from_millis(1240)));
        decode_input(b"exit\r", &mut evs);

        let tape = render_tape(&evs, "zsh", "session");
        assert!(tape.contains("Output session.gif\n"));
        assert!(tape.contains("Set Shell \"zsh\"\n"));
        assert!(tape.contains("Type `echo \"hi\"`\nEnter\n"));
        assert!(!tape.contains("exit"), "{tape}");
    }
}
