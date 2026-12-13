use anyhow::{Result, anyhow, bail};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgba(pub u8, pub u8, pub u8, pub u8);

impl Rgba {
    pub fn parse(s: &str) -> Result<Self> {
        let s = s.trim();
        if s.eq_ignore_ascii_case("transparent") {
            return Ok(Self(0, 0, 0, 0));
        }
        let h = s
            .strip_prefix('#')
            .ok_or_else(|| anyhow!("expected a #hex color, got `{s}`"))?;
        let byte = |i: usize| {
            u8::from_str_radix(&h[i..i + 2], 16).map_err(|_| anyhow!("invalid color `{s}`"))
        };
        let nib = |i: usize| {
            u8::from_str_radix(&h[i..i + 1], 16)
                .map(|v| v * 17)
                .map_err(|_| anyhow!("invalid color `{s}`"))
        };
        match h.len() {
            3 => Ok(Self(nib(0)?, nib(1)?, nib(2)?, 255)),
            6 => Ok(Self(byte(0)?, byte(2)?, byte(4)?, 255)),
            8 => Ok(Self(byte(0)?, byte(2)?, byte(4)?, byte(6)?)),
            _ => bail!("invalid color `{s}`"),
        }
    }

    pub fn mix(self, other: Self, t: f32) -> Self {
        let l = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
        Self(
            l(self.0, other.0),
            l(self.1, other.1),
            l(self.2, other.2),
            l(self.3, other.3),
        )
    }

    pub fn with_alpha(self, a: u8) -> Self {
        Self(self.0, self.1, self.2, a)
    }

    pub fn skia(self) -> tiny_skia::Color {
        tiny_skia::Color::from_rgba8(self.0, self.1, self.2, self.3)
    }

    pub fn to_hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.0, self.1, self.2)
    }
}

#[derive(Debug, Clone)]
pub struct Theme {
    pub name: String,
    pub ansi: [Rgba; 16],
    pub fg: Rgba,
    pub bg: Rgba,
    pub cursor: Rgba,
}

// name, bg, fg, cursor, 16 ansi colors
type Def = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    [&'static str; 16],
);

const K7_THEMES: &[Def] = &[
    (
        "Midnight",
        "#15161e",
        "#d4d4dc",
        "#f5a97f",
        [
            "#23252f", "#f7768e", "#9ece6a", "#e0af68", "#7aa2f7", "#bb9af7", "#7dcfff", "#a9b1d6",
            "#565f89", "#ff8da1", "#b9f27c", "#ffc777", "#8db0ff", "#c7a9ff", "#a4daff", "#d4d4dc",
        ],
    ),
    (
        "Charm",
        "#171717",
        "#dddddd",
        "#ff5fd2",
        [
            "#282a2e", "#d74e6f", "#31bb71", "#d3e561", "#8056ff", "#ed61d7", "#04d7d7", "#bfbfbf",
            "#4d4d4d", "#fe5f86", "#00d787", "#ebff71", "#9b79ff", "#ff7af2", "#00fefe", "#e6e6e6",
        ],
    ),
    (
        "Tokyo Night",
        "#1a1b26",
        "#c0caf5",
        "#c0caf5",
        [
            "#15161e", "#f7768e", "#9ece6a", "#e0af68", "#7aa2f7", "#bb9af7", "#7dcfff", "#a9b1d6",
            "#414868", "#f7768e", "#9ece6a", "#e0af68", "#7aa2f7", "#bb9af7", "#7dcfff", "#c0caf5",
        ],
    ),
    (
        "Nord",
        "#2e3440",
        "#d8dee9",
        "#eceff4",
        [
            "#3b4252", "#bf616a", "#a3be8c", "#ebcb8b", "#81a1c1", "#b48ead", "#88c0d0", "#e5e9f0",
            "#4c566a", "#bf616a", "#a3be8c", "#ebcb8b", "#81a1c1", "#b48ead", "#8fbcbb", "#eceff4",
        ],
    ),
    (
        "Gruvbox Dark",
        "#282828",
        "#ebdbb2",
        "#ebdbb2",
        [
            "#282828", "#cc241d", "#98971a", "#d79921", "#458588", "#b16286", "#689d6a", "#a89984",
            "#928374", "#fb4934", "#b8bb26", "#fabd2f", "#83a598", "#d3869b", "#8ec07c", "#ebdbb2",
        ],
    ),
    (
        "One Dark",
        "#282c34",
        "#abb2bf",
        "#528bff",
        [
            "#282c34", "#e06c75", "#98c379", "#e5c07b", "#61afef", "#c678dd", "#56b6c2", "#abb2bf",
            "#5c6370", "#e06c75", "#98c379", "#e5c07b", "#61afef", "#c678dd", "#56b6c2", "#ffffff",
        ],
    ),
    (
        "Solarized Dark",
        "#002b36",
        "#839496",
        "#93a1a1",
        [
            "#073642", "#dc322f", "#859900", "#b58900", "#268bd2", "#d33682", "#2aa198", "#eee8d5",
            "#586e75", "#cb4b16", "#859900", "#b58900", "#268bd2", "#6c71c4", "#2aa198", "#fdf6e3",
        ],
    ),
    (
        "Solarized Light",
        "#fdf6e3",
        "#657b83",
        "#586e75",
        [
            "#073642", "#dc322f", "#859900", "#b58900", "#268bd2", "#d33682", "#2aa198", "#eee8d5",
            "#586e75", "#cb4b16", "#859900", "#b58900", "#268bd2", "#6c71c4", "#2aa198", "#fdf6e3",
        ],
    ),
    (
        "GitHub Light",
        "#ffffff",
        "#24292f",
        "#0969da",
        [
            "#24292f", "#cf222e", "#116329", "#4d2d00", "#0969da", "#8250df", "#1b7c83", "#6e7781",
            "#57606a", "#a40e26", "#1a7f37", "#633c01", "#218bff", "#a475f9", "#3192aa", "#8c959f",
        ],
    ),
    (
        "Monokai",
        "#272822",
        "#f8f8f2",
        "#f8f8f0",
        [
            "#272822", "#f92672", "#a6e22e", "#f4bf75", "#66d9ef", "#ae81ff", "#a1efe4", "#f8f8f2",
            "#75715e", "#f92672", "#a6e22e", "#f4bf75", "#66d9ef", "#ae81ff", "#a1efe4", "#f9f8f5",
        ],
    ),
];

// Unmodified VHS catalog, including the original palette credits (see vhs/LICENSE).
static THEMES: std::sync::LazyLock<Vec<Theme>> = std::sync::LazyLock::new(|| {
    let catalog: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("vhs/themes.json")).expect("valid VHS catalog");
    let mut themes: Vec<_> = K7_THEMES.iter().map(Theme::from_def).collect();
    for value in catalog {
        let mut theme = Theme::from_json(&value).expect("valid VHS theme");
        // VHS uses white when a built-in palette omits the cursor.
        if value.get("cursor").is_none() {
            theme.cursor = Rgba(255, 255, 255, 255);
        }
        themes.push(theme);
    }
    themes
});

pub fn names() -> impl Iterator<Item = &'static str> {
    THEMES.iter().map(|t| t.name.as_str())
}

/// Format a theme as a 24-bit ANSI color swatch line showing its own background,
/// foreground, and 6 signature ANSI accent colors.
pub fn format_swatch_line(t: &Theme, name_width: usize) -> String {
    let Rgba(br, bg, bb, _) = t.bg;
    let Rgba(fr, fg, fb, _) = t.fg;
    let mut s = format!(
        "\x1b[48;2;{br};{bg};{bb};38;2;{fr};{fg};{fb}m {:<name_width$} ",
        t.name
    );
    for c in &t.ansi[1..=6] {
        s.push_str(&format!("\x1b[38;2;{};{};{}m● ", c.0, c.1, c.2));
    }
    s.push_str("\x1b[0m");
    s
}

fn norm(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect::<String>()
        .to_ascii_lowercase()
}

impl Default for Theme {
    fn default() -> Self {
        // JSON palettes inherit Midnight, including during catalog initialization.
        Self::from_def(&K7_THEMES[0])
    }
}

impl Theme {
    pub fn builtin(name: &str) -> Option<Self> {
        // Normalization collapses distinct VHS names, e.g. Dracula and Dracula+.
        THEMES
            .iter()
            .find(|t| t.name == name)
            .or_else(|| {
                let key = norm(name);
                THEMES.iter().find(|t| norm(&t.name) == key)
            })
            .cloned()
    }

    fn from_def(def: &Def) -> Self {
        let c = |s: &str| Rgba::parse(s).expect("builtin colors are valid");
        Self {
            name: def.0.to_string(),
            bg: c(def.1),
            fg: c(def.2),
            cursor: c(def.3),
            ansi: def.4.map(c),
        }
    }

    /// Name of a built-in theme, `"auto"`/`"terminal"` for live terminal colors,
    /// or a VHS/xterm.js style JSON object.
    pub fn parse(value: &str) -> Result<Self> {
        let value = value.trim();
        if value.eq_ignore_ascii_case("auto") || value.eq_ignore_ascii_case("terminal") {
            return Ok(Self::detect_terminal().unwrap_or_default());
        }
        if !value.starts_with('{') {
            return Self::builtin(value).ok_or_else(|| {
                anyhow!(
                    "unknown theme `{value}` (run `k7 themes`; or pass `auto` or a JSON object)"
                )
            });
        }
        let v: serde_json::Value =
            serde_json::from_str(value).map_err(|e| anyhow!("invalid theme JSON: {e}"))?;
        Self::from_json(&v)
    }

    fn from_json(v: &serde_json::Value) -> Result<Self> {
        let mut t = Self {
            name: "custom".into(),
            ..Self::default()
        };
        let get = |k: &str| {
            v.get(k)
                .and_then(|x| x.as_str())
                .map(Rgba::parse)
                .transpose()
        };
        const KEYS: [&str; 16] = [
            "black",
            "red",
            "green",
            "yellow",
            "blue",
            "magenta",
            "cyan",
            "white",
            "brightBlack",
            "brightRed",
            "brightGreen",
            "brightYellow",
            "brightBlue",
            "brightMagenta",
            "brightCyan",
            "brightWhite",
        ];
        for (i, k) in KEYS.iter().enumerate() {
            let alt = k.replace("magenta", "purple").replace("Magenta", "Purple");
            if let Some(c) = get(k)?.or(get(&alt)?) {
                t.ansi[i] = c;
            }
        }
        if let Some(c) = get("background")? {
            t.bg = c;
        }
        if let Some(c) = get("foreground")? {
            t.fg = c;
        }
        t.cursor = get("cursor")?.or(get("cursorAccent")?).unwrap_or(t.fg);
        if let Some(n) = v.get("name").and_then(|x| x.as_str()) {
            t.name = n.into();
        }
        Ok(t)
    }

    /// Serialize as a single-line VHS-compatible JSON object usable with `Set Theme`.
    pub fn to_json(&self) -> String {
        serde_json::json!({
            "name": self.name,
            "background": self.bg.to_hex(),
            "foreground": self.fg.to_hex(),
            "cursor": self.cursor.to_hex(),
            "black": self.ansi[0].to_hex(),
            "red": self.ansi[1].to_hex(),
            "green": self.ansi[2].to_hex(),
            "yellow": self.ansi[3].to_hex(),
            "blue": self.ansi[4].to_hex(),
            "magenta": self.ansi[5].to_hex(),
            "cyan": self.ansi[6].to_hex(),
            "white": self.ansi[7].to_hex(),
            "brightBlack": self.ansi[8].to_hex(),
            "brightRed": self.ansi[9].to_hex(),
            "brightGreen": self.ansi[10].to_hex(),
            "brightYellow": self.ansi[11].to_hex(),
            "brightBlue": self.ansi[12].to_hex(),
            "brightMagenta": self.ansi[13].to_hex(),
            "brightCyan": self.ansi[14].to_hex(),
            "brightWhite": self.ansi[15].to_hex(),
        })
        .to_string()
    }

    /// Probe the host terminal's active palette via OSC 10/11/12 and OSC 4;0..15.
    #[cfg(unix)]
    pub fn detect_terminal() -> Result<Self> {
        use std::fs::OpenOptions;
        use std::io::{Read, Write};
        use std::os::unix::io::AsRawFd;
        use std::time::{Duration, Instant};

        let mut tty = OpenOptions::new()
            .read(true)
            .write(true)
            .open("/dev/tty")
            .map_err(|e| anyhow!("no controlling terminal (/dev/tty): {e}"))?;
        let fd = tty.as_raw_fd();

        let mut orig: libc::termios = unsafe { std::mem::zeroed() };
        if unsafe { libc::tcgetattr(fd, &mut orig) } != 0 {
            bail!("failed to read terminal attributes");
        }
        struct RawGuard {
            fd: i32,
            orig: libc::termios,
        }
        impl Drop for RawGuard {
            fn drop(&mut self) {
                unsafe {
                    libc::tcsetattr(self.fd, libc::TCSANOW, &self.orig);
                }
            }
        }
        let _guard = RawGuard { fd, orig };

        let mut raw = orig;
        raw.c_lflag &= !(libc::ICANON | libc::ECHO);
        raw.c_cc[libc::VMIN] = 0;
        raw.c_cc[libc::VTIME] = 0;
        if unsafe { libc::tcsetattr(fd, libc::TCSANOW, &raw) } != 0 {
            bail!("failed to enable raw mode on /dev/tty");
        }

        // Query fg (10), bg (11), cursor (12), ANSI 0..15 (4;i), then DA1 (`ESC [ c`)
        // as an end-of-response sentinel so we return as soon as the terminal finishes.
        let mut query = String::from("\x1b]10;?\x1b\\\x1b]11;?\x1b\\\x1b]12;?\x1b\\");
        for i in 0..16 {
            query.push_str(&format!("\x1b]4;{i};?\x1b\\"));
        }
        query.push_str("\x1b[c");
        tty.write_all(query.as_bytes())?;
        tty.flush()?;

        let mut buf = Vec::with_capacity(1024);
        let mut chunk = [0u8; 512];
        let deadline = Instant::now() + Duration::from_millis(250);
        while Instant::now() < deadline {
            let remaining = deadline
                .saturating_duration_since(Instant::now())
                .as_millis()
                .clamp(1, 50) as i32;
            let mut pfd = libc::pollfd {
                fd,
                events: libc::POLLIN,
                revents: 0,
            };
            let ready = unsafe { libc::poll(&mut pfd, 1, remaining) };
            if ready > 0 && (pfd.revents & libc::POLLIN) != 0 {
                match tty.read(&mut chunk) {
                    Ok(0) => break,
                    Ok(n) => {
                        buf.extend_from_slice(&chunk[..n]);
                        if has_da1_reply(&buf) {
                            break;
                        }
                    }
                    Err(_) => break,
                }
            } else if ready == 0 && !buf.is_empty() {
                break;
            }
        }
        drop(_guard);

        parse_osc_palette(&buf)
            .ok_or_else(|| anyhow!("terminal did not reply to OSC color queries"))
    }

    #[cfg(not(unix))]
    pub fn detect_terminal() -> Result<Self> {
        bail!("terminal color detection is only supported on Unix terminals")
    }

    pub fn color(&self, c: vt100::Color, fg: bool) -> Rgba {
        match c {
            vt100::Color::Default => {
                if fg {
                    self.fg
                } else {
                    self.bg
                }
            }
            vt100::Color::Rgb(r, g, b) => Rgba(r, g, b, 255),
            vt100::Color::Idx(i) => self.indexed(i),
        }
    }

    pub fn indexed(&self, i: u8) -> Rgba {
        match i {
            0..=15 => self.ansi[i as usize],
            16..=231 => {
                const L: [u8; 6] = [0, 95, 135, 175, 215, 255];
                let i = i - 16;
                Rgba(
                    L[(i / 36) as usize],
                    L[((i / 6) % 6) as usize],
                    L[(i % 6) as usize],
                    255,
                )
            }
            _ => {
                let g = 8 + 10 * (i - 232);
                Rgba(g, g, g, 255)
            }
        }
    }
}

/// Detect a DA1 reply (`ESC [ ? ... c`), which marks the end of queued OSC replies.
fn has_da1_reply(buf: &[u8]) -> bool {
    let mut i = 0;
    while i + 3 < buf.len() {
        if buf[i] == 0x1b && buf[i + 1] == b'[' && buf[i + 2] == b'?' {
            let mut j = i + 3;
            while j < buf.len() && (buf[j].is_ascii_digit() || buf[j] == b';') {
                j += 1;
            }
            if j < buf.len() && buf[j] == b'c' {
                return true;
            }
        }
        i += 1;
    }
    false
}

/// Parse OSC 4 / 10 / 11 / 12 color responses into a `Theme`.
fn parse_osc_palette(buf: &[u8]) -> Option<Theme> {
    let mut t = Theme {
        name: "terminal".into(),
        ..Theme::default()
    };
    let mut found = 0usize;
    let mut cursor_set = false;
    let mut i = 0;
    while i + 2 < buf.len() {
        if buf[i] == 0x1b && buf[i + 1] == b']' {
            let start = i + 2;
            let mut end = start;
            while end < buf.len() {
                if buf[end] == 0x07 {
                    break;
                }
                if buf[end] == 0x1b && end + 1 < buf.len() && buf[end + 1] == b'\\' {
                    break;
                }
                end += 1;
            }
            if end < buf.len()
                && let Ok(body) = std::str::from_utf8(&buf[start..end])
            {
                if let Some(rest) = body.strip_prefix("10;")
                    && let Some(c) = parse_osc_color(rest)
                {
                    t.fg = c;
                    found += 1;
                } else if let Some(rest) = body.strip_prefix("11;")
                    && let Some(c) = parse_osc_color(rest)
                {
                    t.bg = c;
                    found += 1;
                } else if let Some(rest) = body.strip_prefix("12;")
                    && let Some(c) = parse_osc_color(rest)
                {
                    t.cursor = c;
                    cursor_set = true;
                    found += 1;
                } else if let Some(rest) = body.strip_prefix("4;")
                    && let Some((idx_s, col_s)) = rest.split_once(';')
                    && let Ok(idx) = idx_s.parse::<usize>()
                    && idx < 16
                    && let Some(c) = parse_osc_color(col_s)
                {
                    t.ansi[idx] = c;
                    found += 1;
                }
            }
            i = if end < buf.len() && buf[end] == 0x1b {
                end + 2
            } else {
                end + 1
            };
        } else {
            i += 1;
        }
    }
    if found == 0 {
        return None;
    }
    if !cursor_set {
        t.cursor = t.fg;
    }
    Some(t)
}

/// Parse XParseColor `rgb:r/g/b` (1..=4 hex digits per channel) or `#rrggbb`.
fn parse_osc_color(s: &str) -> Option<Rgba> {
    let s = s.trim();
    if let Some(rest) = s.strip_prefix("rgb:") {
        let mut parts = rest.split('/');
        let r = parse_x_channel(parts.next()?)?;
        let g = parse_x_channel(parts.next()?)?;
        let b = parse_x_channel(parts.next()?)?;
        if parts.next().is_some() {
            return None;
        }
        return Some(Rgba(r, g, b, 255));
    }
    Rgba::parse(s).ok()
}

fn parse_x_channel(hex: &str) -> Option<u8> {
    if hex.is_empty() || hex.len() > 4 {
        return None;
    }
    let v = u16::from_str_radix(hex, 16).ok()?;
    Some(match hex.len() {
        1 => (v as u8) * 17,
        2 => v as u8,
        3 => (v >> 4) as u8,
        4 => (v >> 8) as u8,
        _ => unreachable!(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_parse() {
        assert_eq!(Rgba::parse("#fff").unwrap(), Rgba(255, 255, 255, 255));
        assert_eq!(
            Rgba::parse("#10203040").unwrap(),
            Rgba(0x10, 0x20, 0x30, 0x40)
        );
        assert!(Rgba::parse("red").is_err());
    }

    #[test]
    fn builtin_lookup_is_forgiving() {
        assert_eq!(
            Theme::parse("CATPPUCCIN-MOCHA").unwrap().name,
            "Catppuccin Mocha"
        );
        assert!(Theme::parse("nope").is_err());
    }

    #[test]
    fn vhs_names_and_colors_roundtrip() {
        let catalog: Vec<serde_json::Value> =
            serde_json::from_str(include_str!("vhs/themes.json")).unwrap();
        assert_eq!(catalog.len(), 348);
        let listed: std::collections::HashSet<_> = names().collect();
        assert_eq!(listed.len(), catalog.len() + K7_THEMES.len());
        for palette in catalog {
            let name = palette["name"].as_str().unwrap();
            assert!(listed.contains(name));
            let theme = Theme::parse(name).unwrap();
            assert_eq!(theme.name, name);
            let exported: serde_json::Value = serde_json::from_str(&theme.to_json()).unwrap();
            for (key, color) in exported.as_object().unwrap() {
                if key != "name" {
                    let expected = palette[key].as_str().unwrap_or("#ffffff");
                    assert_eq!(color, &expected.to_ascii_lowercase(), "{name}: {key}");
                }
            }
        }
    }

    #[test]
    fn json_theme_accepts_vhs_keys() {
        let t =
            Theme::parse(r##"{"background":"#000000","foreground":"#ffffff","purple":"#ff00ff"}"##)
                .unwrap();
        assert_eq!(t.bg, Rgba(0, 0, 0, 255));
        assert_eq!(t.ansi[5], Rgba(255, 0, 255, 255));
    }

    #[test]
    fn xterm_256() {
        let t = Theme::default();
        assert_eq!(t.indexed(16), Rgba(0, 0, 0, 255));
        assert_eq!(t.indexed(231), Rgba(255, 255, 255, 255));
        assert_eq!(t.indexed(232), Rgba(8, 8, 8, 255));
    }

    #[test]
    fn osc_palette_parses_and_roundtrips_json() {
        let raw = concat!(
            "\x1b]10;rgb:e6e6/eded/f3f3\x1b\\",
            "\x1b]11;rgb:0d0d/1111/1717\x07",
            "\x1b]12;rgb:58/a6/ff\x1b\\",
            "\x1b]4;1;rgb:ffff/5555/5555\x1b\\",
            "\x1b]4;10;rgb:5050/fafa/7b7b\x07",
            "\x1b[?62;22c"
        );
        assert!(has_da1_reply(raw.as_bytes()));
        let t = parse_osc_palette(raw.as_bytes()).expect("palette");
        assert_eq!(t.name, "terminal");
        assert_eq!(t.fg, Rgba(0xe6, 0xed, 0xf3, 255));
        assert_eq!(t.bg, Rgba(0x0d, 0x11, 0x17, 255));
        assert_eq!(t.cursor, Rgba(0x58, 0xa6, 0xff, 255));
        assert_eq!(t.ansi[1], Rgba(0xff, 0x55, 0x55, 255));
        assert_eq!(t.ansi[10], Rgba(0x50, 0xfa, 0x7b, 255));

        let json = t.to_json();
        let parsed = Theme::parse(&json).expect("roundtrip json");
        assert_eq!(parsed.bg, t.bg);
        assert_eq!(parsed.fg, t.fg);
        assert_eq!(parsed.cursor, t.cursor);
        assert_eq!(parsed.ansi, t.ansi);
    }

    #[test]
    fn auto_theme_falls_back_cleanly_without_tty() {
        let t = Theme::parse("auto").expect("auto theme");
        assert!(!t.name.is_empty());
    }

    #[test]
    fn swatch_line_includes_theme_bg_fg_and_accents() {
        let t = Theme::parse("Catppuccin Mocha").unwrap();
        let line = format_swatch_line(&t, 18);
        assert!(line.contains("Catppuccin Mocha"));
        assert!(line.contains(&format!("48;2;{};{};{}", t.bg.0, t.bg.1, t.bg.2)));
        assert!(line.contains(&format!("38;2;{};{};{}", t.fg.0, t.fg.1, t.fg.2)));
        assert!(line.ends_with("\x1b[0m"));
    }
}
