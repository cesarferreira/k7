//! Tape language: a line-oriented script compatible with charmbracelet/vhs.

use crate::effects::{HighlightSpec, ResizeTarget, TiltAngles, ZoomSpec};
use anyhow::{Context, Result, anyhow, bail};
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Output(PathBuf),
    Require(String),
    Set(String, String),
    Env(String, String),
    Type {
        text: String,
        speed: Option<Duration>,
    },
    Key {
        key: Key,
        speed: Option<Duration>,
        count: usize,
    },
    ScrollUp {
        speed: Option<Duration>,
        count: usize,
    },
    ScrollDown {
        speed: Option<Duration>,
        count: usize,
    },
    Sleep(Duration),
    Assert {
        pattern: String,
        negate: bool,
    },
    Target {
        pattern: String,
        zoom: bool,
        duration: Option<Duration>,
    },
    Hide,
    Show,
    Wait {
        scope: WaitScope,
        timeout: Option<Duration>,
        pattern: Option<String>,
    },
    Screenshot(PathBuf),
    Copy(String),
    Paste,
    Zoom {
        spec: ZoomSpec,
        duration: Option<Duration>,
    },
    Tilt {
        angles: TiltAngles,
        duration: Option<Duration>,
    },
    Caption {
        text: String,
        duration: Option<Duration>,
    },
    Resize {
        target: ResizeTarget,
        duration: Option<Duration>,
    },
    Highlight {
        spec: HighlightSpec,
        duration: Option<Duration>,
    },
    Background {
        target: Option<String>,
        duration: Option<Duration>,
    },
    Card {
        title: String,
        subtitle: Option<String>,
        duration: Duration,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaitScope {
    Line,
    Screen,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Key {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub name: KeyName,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyName {
    Char(char),
    Enter,
    Backspace,
    Tab,
    Space,
    Escape,
    Up,
    Down,
    Left,
    Right,
    PageUp,
    PageDown,
    Home,
    End,
    Delete,
    Insert,
}

impl KeyName {
    fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "Enter" => Self::Enter,
            "Backspace" => Self::Backspace,
            "Tab" => Self::Tab,
            "Space" => Self::Space,
            "Escape" | "Esc" => Self::Escape,
            "Up" => Self::Up,
            "Down" => Self::Down,
            "Left" => Self::Left,
            "Right" => Self::Right,
            "PageUp" => Self::PageUp,
            "PageDown" => Self::PageDown,
            "Home" => Self::Home,
            "End" => Self::End,
            "Delete" => Self::Delete,
            "Insert" => Self::Insert,
            _ => {
                let mut chars = s.chars();
                let c = chars.next()?;
                if chars.next().is_some() {
                    return None;
                }
                Self::Char(c)
            }
        })
    }
}

impl Key {
    /// Human-friendly keycap label for the Keystroke HUD overlay.
    pub fn hud_label(&self) -> String {
        let mut parts = Vec::new();
        if self.ctrl {
            parts.push("Ctrl".to_string());
        }
        if self.alt {
            parts.push("Alt".to_string());
        }
        if self.shift {
            parts.push("Shift".to_string());
        }
        let base = match self.name {
            KeyName::Char(c) => c.to_ascii_uppercase().to_string(),
            KeyName::Enter => "↵ Enter".into(),
            KeyName::Backspace => "⌫".into(),
            KeyName::Tab => "⇥ Tab".into(),
            KeyName::Space => "Space".into(),
            KeyName::Escape => "Esc".into(),
            KeyName::Up => "↑".into(),
            KeyName::Down => "↓".into(),
            KeyName::Left => "←".into(),
            KeyName::Right => "→".into(),
            KeyName::PageUp => "PgUp".into(),
            KeyName::PageDown => "PgDn".into(),
            KeyName::Home => "Home".into(),
            KeyName::End => "End".into(),
            KeyName::Delete => "Del".into(),
            KeyName::Insert => "Ins".into(),
        };
        parts.push(base);
        parts.join("+")
    }

    /// Bytes to send to the PTY. `app_cursor` = DECCKM application cursor mode.
    pub fn bytes(&self, app_cursor: bool) -> Vec<u8> {
        let csi = |c: char| {
            if app_cursor {
                format!("\x1bO{c}")
            } else {
                format!("\x1b[{c}")
            }
            .into_bytes()
        };
        let mut out = match &self.name {
            KeyName::Enter => b"\r".to_vec(),
            KeyName::Backspace => b"\x7f".to_vec(),
            KeyName::Tab if self.shift => b"\x1b[Z".to_vec(),
            KeyName::Tab => b"\t".to_vec(),
            KeyName::Space if self.ctrl => vec![0],
            KeyName::Space => b" ".to_vec(),
            KeyName::Escape => b"\x1b".to_vec(),
            KeyName::Up => csi('A'),
            KeyName::Down => csi('B'),
            KeyName::Right => csi('C'),
            KeyName::Left => csi('D'),
            KeyName::Home => csi('H'),
            KeyName::End => csi('F'),
            KeyName::PageUp => b"\x1b[5~".to_vec(),
            KeyName::PageDown => b"\x1b[6~".to_vec(),
            KeyName::Delete => b"\x1b[3~".to_vec(),
            KeyName::Insert => b"\x1b[2~".to_vec(),
            KeyName::Char(c) => {
                let c = if self.shift {
                    c.to_ascii_uppercase()
                } else {
                    *c
                };
                if self.ctrl {
                    match c.to_ascii_lowercase() {
                        l @ 'a'..='z' => vec![l as u8 & 0x1f],
                        '@' | '2' => vec![0],
                        '[' | '3' => vec![0x1b],
                        '\\' | '4' => vec![0x1c],
                        ']' | '5' => vec![0x1d],
                        '^' | '6' => vec![0x1e],
                        '_' | '7' | '/' => vec![0x1f],
                        '?' | '8' => vec![0x7f],
                        other => other.to_string().into_bytes(),
                    }
                } else {
                    c.to_string().into_bytes()
                }
            }
        };
        if self.alt {
            out.insert(0, 0x1b);
        }
        out
    }
}

#[derive(Debug)]
pub struct Tape {
    pub commands: Vec<(usize, Command)>,
}

impl Tape {
    pub fn load(path: &Path) -> Result<Self> {
        let src =
            std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        let base = path.parent().unwrap_or(Path::new("."));
        Self::parse_with_base(&src, base, 0).with_context(|| format!("in {}", path.display()))
    }

    pub fn parse(src: &str) -> Result<Self> {
        Self::parse_with_base(src, Path::new("."), 0)
    }

    /// In-memory editor diagnostics must never open Source paths.
    pub fn parse_document(src: &str) -> Result<Self> {
        Self::parse_inner(src, Path::new("."), 0, false)
    }

    fn parse_with_base(src: &str, base: &Path, depth: usize) -> Result<Self> {
        Self::parse_inner(src, base, depth, true)
    }

    fn parse_inner(src: &str, base: &Path, depth: usize, follow_sources: bool) -> Result<Self> {
        if depth > 8 {
            bail!("Source nesting too deep");
        }
        let mut p = Parser {
            s: src.chars().collect(),
            pos: 0,
            line: 1,
        };
        let mut commands = Vec::new();
        loop {
            p.skip_blank_lines();
            if p.eof() {
                break;
            }
            let line = p.line;
            let word = p.word();
            let parsed = p
                .command(&word, base, depth, follow_sources)
                .map_err(|e| anyhow!("line {line}: {e}"))?;
            for cmd in parsed {
                commands.push((line, cmd));
            }
            p.skip_ws();
            if !p.at_eol() {
                let rest = p.rest_of_line();
                bail!("line {line}: unexpected trailing input `{}`", rest.trim());
            }
        }
        Ok(Self { commands })
    }
}

struct Parser {
    s: Vec<char>,
    pos: usize,
    line: usize,
}

impl Parser {
    fn eof(&self) -> bool {
        self.pos >= self.s.len()
    }
    fn peek(&self) -> Option<char> {
        self.s.get(self.pos).copied()
    }
    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += 1;
        if c == '\n' {
            self.line += 1;
        }
        Some(c)
    }
    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(' ' | '\t' | '\r')) {
            self.bump();
        }
    }
    fn skip_comment(&mut self) {
        if self.peek() == Some('#') {
            while !matches!(self.peek(), None | Some('\n')) {
                self.bump();
            }
        }
    }
    fn skip_blank_lines(&mut self) {
        loop {
            self.skip_ws();
            self.skip_comment();
            if self.peek() == Some('\n') {
                self.bump();
            } else {
                break;
            }
        }
    }
    fn at_eol(&mut self) -> bool {
        self.skip_ws();
        self.skip_comment();
        matches!(self.peek(), None | Some('\n'))
    }
    fn word(&mut self) -> String {
        self.skip_ws();
        let mut w = String::new();
        while let Some(c) = self.peek() {
            if c.is_whitespace() {
                break;
            }
            w.push(c);
            self.bump();
        }
        w
    }
    fn rest_of_line(&mut self) -> String {
        let mut w = String::new();
        while let Some(c) = self.peek() {
            if c == '\n' {
                break;
            }
            w.push(c);
            self.bump();
        }
        w
    }
    fn string(&mut self) -> Result<String> {
        self.skip_ws();
        let q = match self.peek() {
            Some(q @ ('"' | '\'' | '`')) => q,
            _ => bail!("expected a quoted string"),
        };
        self.bump();
        let mut out = String::new();
        loop {
            match self.bump() {
                None => bail!("unterminated string"),
                // Like VHS, strings are raw: `\e` and `\n` are typed literally.
                // Pick another quote style to include a quote character.
                Some(c) if c == q => break,
                Some(c) => out.push(c),
            }
        }
        Ok(out)
    }
    /// Quoted string, or the rest of the line as-is.
    fn value(&mut self) -> Result<String> {
        self.skip_ws();
        match self.peek() {
            Some('"' | '\'' | '`') => self.string(),
            Some('{') => self.json(),
            _ => {
                let v = self.rest_of_line();
                let v = match v.find(" #") {
                    Some(i) => &v[..i],
                    None => &v,
                };
                Ok(v.trim().to_string())
            }
        }
    }
    fn json(&mut self) -> Result<String> {
        let mut depth = 0i32;
        let mut out = String::new();
        let mut in_str = false;
        while let Some(c) = self.bump() {
            out.push(c);
            match c {
                '"' if !out.ends_with("\\\"") => in_str = !in_str,
                '{' if !in_str => depth += 1,
                '}' if !in_str => {
                    depth -= 1;
                    if depth == 0 {
                        return Ok(out);
                    }
                }
                _ => {}
            }
        }
        bail!("unterminated JSON object")
    }
    fn regex(&mut self) -> Result<String> {
        self.skip_ws();
        if self.peek() != Some('/') {
            bail!("expected /regex/");
        }
        self.bump();
        let mut out = String::new();
        loop {
            match self.bump() {
                None | Some('\n') => bail!("unterminated regex"),
                Some('/') => break,
                Some('\\') if self.peek() == Some('/') => {
                    self.bump();
                    out.push('/');
                }
                Some(c) => out.push(c),
            }
        }
        regex::Regex::new(&out).with_context(|| format!("invalid regex /{out}/"))?;
        Ok(out)
    }

    fn command(
        &mut self,
        word: &str,
        base: &Path,
        depth: usize,
        follow_sources: bool,
    ) -> Result<Vec<Command>> {
        let (head, speed) = match word.split_once('@') {
            Some((h, s)) => (h, Some(parse_duration(s)?)),
            None => (word, None),
        };
        let one = |c| Ok(vec![c]);
        match head {
            "Output" => one(Command::Output(PathBuf::from(self.value()?))),
            "Require" => one(Command::Require(self.value()?)),
            "Set" => {
                let key = self.word();
                if key.is_empty() {
                    bail!("Set needs a setting name");
                }
                let value = self.value()?;
                crate::settings::validate(&key, &value)?;
                one(Command::Set(key, value))
            }
            "Env" => {
                let key = self.word();
                let value = self.value()?;
                one(Command::Env(key, value))
            }
            "Type" => {
                let mut text = self.string()?;
                while !self.at_eol() {
                    text.push_str(&self.string()?);
                }
                one(Command::Type { text, speed })
            }
            "Assert" | "AssertNot" => one(Command::Assert {
                pattern: self.regex()?,
                negate: head == "AssertNot",
            }),
            "Sleep" | "Hold" => {
                let d = self.word();
                one(Command::Sleep(parse_duration(&d)?))
            }
            "ScrollUp" | "ScrollDown" => {
                let count = if self.at_eol() {
                    1
                } else {
                    let w = self.word();
                    w.parse::<usize>()
                        .map_err(|_| anyhow!("expected repeat count, got `{w}`"))?
                };
                if head == "ScrollUp" {
                    one(Command::ScrollUp { speed, count })
                } else {
                    one(Command::ScrollDown { speed, count })
                }
            }
            "Hide" => one(Command::Hide),
            "Show" => one(Command::Show),
            "Paste" => one(Command::Paste),
            "Copy" => one(Command::Copy(self.string()?)),
            "Screenshot" => one(Command::Screenshot(PathBuf::from(self.value()?))),
            "Zoom" => {
                let raw = self.value()?;
                let spec = ZoomSpec::parse(&raw)?;
                one(Command::Zoom {
                    spec,
                    duration: speed,
                })
            }
            "Tilt" => {
                let raw = self.value()?;
                let angles = TiltAngles::parse(&raw)?;
                one(Command::Tilt {
                    angles,
                    duration: speed,
                })
            }
            "Caption" => {
                let text = if self.at_eol() {
                    String::new()
                } else {
                    let mut t = self.string()?;
                    while !self.at_eol() {
                        t.push_str(&self.string()?);
                    }
                    t
                };
                one(Command::Caption {
                    text,
                    duration: speed,
                })
            }
            "Resize" => {
                let raw = self.value()?;
                let target = ResizeTarget::parse(&raw)?;
                one(Command::Resize {
                    target,
                    duration: speed,
                })
            }
            "Highlight" | "Spotlight" | "Focus" => {
                self.skip_ws();
                if head == "Focus" || self.peek() == Some('/') {
                    return one(Command::Target {
                        pattern: self.regex()?,
                        zoom: head == "Focus",
                        duration: speed,
                    });
                }
                let raw = self.value()?;
                let spec = HighlightSpec::parse(&raw)?;
                one(Command::Highlight {
                    spec,
                    duration: speed,
                })
            }
            "Background" => {
                let raw = self.value()?;
                let target = if raw.trim().eq_ignore_ascii_case("reset") {
                    None
                } else {
                    Some(raw)
                };
                one(Command::Background {
                    target,
                    duration: speed,
                })
            }
            "TitleCard" | "OutroCard" => {
                let title = self.string()?;
                let subtitle = if self.at_eol() {
                    None
                } else {
                    Some(self.string()?)
                };
                one(Command::Card {
                    title,
                    subtitle,
                    duration: speed.unwrap_or(Duration::from_secs(2)),
                })
            }
            "Source" => {
                let path = base.join(self.value()?);
                if !follow_sources {
                    return Ok(Vec::new());
                }
                let src = std::fs::read_to_string(&path)
                    .with_context(|| format!("reading {}", path.display()))?;
                let tape = Tape::parse_with_base(&src, path.parent().unwrap_or(base), depth + 1)?;
                Ok(tape
                    .commands
                    .into_iter()
                    .map(|(_, c)| c)
                    .filter(|c| !matches!(c, Command::Output(_)))
                    .collect())
            }
            w if w == "Wait" || w.starts_with("Wait+") => {
                let scope = match w.strip_prefix("Wait+") {
                    None | Some("Line") => WaitScope::Line,
                    Some("Screen") => WaitScope::Screen,
                    Some(o) => bail!("unknown Wait scope `{o}` (use Wait+Line or Wait+Screen)"),
                };
                self.skip_ws();
                let pattern = if self.peek() == Some('/') {
                    Some(self.regex()?)
                } else {
                    None
                };
                one(Command::Wait {
                    scope,
                    timeout: speed,
                    pattern,
                })
            }
            _ => {
                let key = parse_key(head).ok_or_else(|| anyhow!("unknown command `{head}`"))?;
                self.skip_ws();
                let count = if matches!(self.peek(), Some('0'..='9')) {
                    let n = self.word();
                    n.parse()
                        .map_err(|_| anyhow!("invalid repeat count `{n}`"))?
                } else {
                    1
                };
                one(Command::Key { key, speed, count })
            }
        }
    }
}

fn parse_key(s: &str) -> Option<Key> {
    let mut key = Key {
        ctrl: false,
        alt: false,
        shift: false,
        name: KeyName::Enter,
    };
    let parts: Vec<&str> = s.split('+').collect();
    let (last, mods) = parts.split_last()?;
    // `Ctrl++` style: trailing empty segment means the `+` key itself.
    let last = if last.is_empty() && s.ends_with("++") {
        "+"
    } else {
        last
    };
    for m in mods.iter().filter(|m| !m.is_empty()) {
        match *m {
            "Ctrl" => key.ctrl = true,
            "Alt" => key.alt = true,
            "Shift" => key.shift = true,
            _ => return None,
        }
    }
    key.name = KeyName::parse(last)?;
    // A bare single char is not a command (`x` alone is a typo, not a key).
    if mods.is_empty() && matches!(key.name, KeyName::Char(_)) {
        return None;
    }
    Some(key)
}

/// `500ms`, `2s`, `1.5`, `1m` (bare numbers are seconds).
pub fn parse_duration(s: &str) -> Result<Duration> {
    let s = s.trim();
    let (num, mul) = if let Some(n) = s.strip_suffix("ms") {
        (n, 0.001)
    } else if let Some(n) = s.strip_suffix('s') {
        (n, 1.0)
    } else if let Some(n) = s.strip_suffix('m') {
        (n, 60.0)
    } else {
        (s, 1.0)
    };
    let v: f64 = num
        .parse()
        .map_err(|_| anyhow!("invalid duration `{s}` (try 500ms or 2s)"))?;
    if v < 0.0 {
        bail!("negative duration `{s}`");
    }
    Duration::try_from_secs_f64(v * mul).map_err(|_| anyhow!("invalid duration `{s}`"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cmds(src: &str) -> Vec<Command> {
        Tape::parse(src)
            .unwrap()
            .commands
            .into_iter()
            .map(|(_, c)| c)
            .collect()
    }

    #[test]
    fn parses_basic_tape() {
        let c = cmds(
            r#"
# comment
Output demo.gif
Set FontSize 32
Set Theme "Dracula"
Type@100ms "echo 'hi'" " there"
Enter
Backspace@50ms 3
Ctrl+C
Alt+.
Sleep 500ms
Wait+Screen@5s /done$/
Hide
Show
"#,
        );
        assert_eq!(c[0], Command::Output("demo.gif".into()));
        assert_eq!(c[1], Command::Set("FontSize".into(), "32".into()));
        assert_eq!(c[2], Command::Set("Theme".into(), "Dracula".into()));
        assert_eq!(
            c[3],
            Command::Type {
                text: "echo 'hi' there".into(),
                speed: Some(Duration::from_millis(100))
            }
        );
        assert!(matches!(c[5], Command::Key { count: 3, .. }));
        match &c[6] {
            Command::Key { key, .. } => assert_eq!(key.bytes(false), vec![3]),
            o => panic!("{o:?}"),
        }
        match &c[7] {
            Command::Key { key, .. } => assert_eq!(key.bytes(false), b"\x1b.".to_vec()),
            o => panic!("{o:?}"),
        }
        assert_eq!(c[8], Command::Sleep(Duration::from_millis(500)));
        assert_eq!(
            c[9],
            Command::Wait {
                scope: WaitScope::Screen,
                timeout: Some(Duration::from_secs(5)),
                pattern: Some("done$".into())
            }
        );
    }

    #[test]
    fn output_paths_can_be_absolute() {
        assert_eq!(
            cmds("Output /tmp/x.gif"),
            vec![Command::Output("/tmp/x.gif".into())]
        );
    }

    #[test]
    fn json_theme_value() {
        let c = cmds("Set Theme { \"background\": \"#000000\", \"foreground\": \"#ffffff\" }\n");
        match &c[0] {
            Command::Set(k, v) => {
                assert_eq!(k, "Theme");
                assert!(v.starts_with('{') && v.ends_with('}'));
            }
            o => panic!("{o:?}"),
        }
    }

    #[test]
    fn errors_have_line_numbers() {
        let err = Tape::parse("Type \"ok\"\nBogus\n").unwrap_err().to_string();
        assert!(err.contains("line 2"), "{err}");
        let err = Tape::parse("Set FontSize big\n").unwrap_err().to_string();
        assert!(err.contains("line 1"), "{err}");
    }

    #[test]
    fn durations() {
        assert_eq!(parse_duration("2").unwrap(), Duration::from_secs(2));
        assert_eq!(parse_duration("0.5s").unwrap(), Duration::from_millis(500));
        assert_eq!(parse_duration("250ms").unwrap(), Duration::from_millis(250));
        assert!(parse_duration("abc").is_err());
    }

    #[test]
    fn arrows_respect_application_cursor_mode() {
        let k = parse_key("Up").unwrap();
        assert_eq!(k.bytes(false), b"\x1b[A");
        assert_eq!(k.bytes(true), b"\x1bOA");
        assert_eq!(parse_key("Shift+Tab").unwrap().bytes(false), b"\x1b[Z");
    }

    #[test]
    fn parses_effect_commands() {
        let c = cmds(
            r#"
Zoom@400ms 1.6 cursor
Zoom reset
Tilt@500ms 8 -12
Tilt 0 0
Caption "Hello world"
Caption@2s "Temporary"
Caption ""
Caption
Resize@300ms 800 500
Resize 900x600
Resize reset
"#,
        );
        assert_eq!(
            c[0],
            Command::Zoom {
                spec: ZoomSpec {
                    scale: 1.6,
                    focus: crate::effects::ZoomFocus::Cursor,
                },
                duration: Some(Duration::from_millis(400)),
            }
        );
        assert_eq!(
            c[1],
            Command::Zoom {
                spec: ZoomSpec::default(),
                duration: None,
            }
        );
        assert_eq!(
            c[2],
            Command::Tilt {
                angles: TiltAngles {
                    pitch: 8.0,
                    yaw: -12.0,
                    roll: 0.0,
                },
                duration: Some(Duration::from_millis(500)),
            }
        );
        assert_eq!(
            c[4],
            Command::Caption {
                text: "Hello world".into(),
                duration: None,
            }
        );
        assert_eq!(
            c[5],
            Command::Caption {
                text: "Temporary".into(),
                duration: Some(Duration::from_secs(2)),
            }
        );
        assert_eq!(
            c[6],
            Command::Caption {
                text: String::new(),
                duration: None,
            }
        );
        assert_eq!(
            c[7],
            Command::Caption {
                text: String::new(),
                duration: None,
            }
        );
        assert_eq!(
            c[8],
            Command::Resize {
                target: ResizeTarget::Size {
                    width: 800,
                    height: 500
                },
                duration: Some(Duration::from_millis(300)),
            }
        );
        assert_eq!(
            c[9],
            Command::Resize {
                target: ResizeTarget::Size {
                    width: 900,
                    height: 600
                },
                duration: None,
            }
        );
        assert_eq!(
            c[10],
            Command::Resize {
                target: ResizeTarget::Reset,
                duration: None,
            }
        );
    }

    #[test]
    fn parses_scroll_commands() {
        let t = Tape::parse("ScrollUp\nScrollUp 10\nScrollDown@50ms 4\n").unwrap();
        let c: Vec<_> = t.commands.into_iter().map(|(_, c)| c).collect();
        assert_eq!(
            c[0],
            Command::ScrollUp {
                speed: None,
                count: 1
            }
        );
        assert_eq!(
            c[1],
            Command::ScrollUp {
                speed: None,
                count: 10
            }
        );
        assert_eq!(
            c[2],
            Command::ScrollDown {
                speed: Some(Duration::from_millis(50)),
                count: 4
            }
        );
    }

    #[test]
    fn parses_cards_and_v04_settings() {
        let src = r#"
Set WindowOpacity 0.85
Set BackdropBlur 16
Set AnimatedBackground on
Set HumanTyping on
Set SmoothCursor on
Set AutoZoom on
Set Ligatures off
TitleCard@1500ms "Hello k7" "v0.4 release"
OutroCard "Thanks!"
"#;
        let t = Tape::parse(src).unwrap();
        let c: Vec<_> = t.commands.into_iter().map(|(_, c)| c).collect();
        assert_eq!(
            c[7],
            Command::Card {
                title: "Hello k7".into(),
                subtitle: Some("v0.4 release".into()),
                duration: Duration::from_millis(1500),
            }
        );
        assert_eq!(
            c[8],
            Command::Card {
                title: "Thanks!".into(),
                subtitle: None,
                duration: Duration::from_secs(2),
            }
        );
    }

    #[test]
    fn parses_background_transitions() {
        let src = r#"
Background "sunset"
Background@600ms "big-sur"
Background@400ms reset
"#;
        let t = Tape::parse(src).unwrap();
        let c: Vec<_> = t.commands.into_iter().map(|(_, c)| c).collect();
        assert_eq!(
            c[0],
            Command::Background {
                target: Some("sunset".into()),
                duration: None,
            }
        );
        assert_eq!(
            c[1],
            Command::Background {
                target: Some("big-sur".into()),
                duration: Some(Duration::from_millis(600)),
            }
        );
        assert_eq!(
            c[2],
            Command::Background {
                target: None,
                duration: Some(Duration::from_millis(400)),
            }
        );
    }
}
