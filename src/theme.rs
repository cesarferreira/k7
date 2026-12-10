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

const THEMES: &[Def] = &[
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
        "Dracula",
        "#282a36",
        "#f8f8f2",
        "#f8f8f2",
        [
            "#21222c", "#ff5555", "#50fa7b", "#f1fa8c", "#bd93f9", "#ff79c6", "#8be9fd", "#f8f8f2",
            "#6272a4", "#ff6e6e", "#69ff94", "#ffffa5", "#d6acff", "#ff92df", "#a4ffff", "#ffffff",
        ],
    ),
    (
        "Catppuccin Mocha",
        "#1e1e2e",
        "#cdd6f4",
        "#f5e0dc",
        [
            "#45475a", "#f38ba8", "#a6e3a1", "#f9e2af", "#89b4fa", "#f5c2e7", "#94e2d5", "#bac2de",
            "#585b70", "#f38ba8", "#a6e3a1", "#f9e2af", "#89b4fa", "#f5c2e7", "#94e2d5", "#a6adc8",
        ],
    ),
    (
        "Catppuccin Latte",
        "#eff1f5",
        "#4c4f69",
        "#dc8a78",
        [
            "#5c5f77", "#d20f39", "#40a02b", "#df8e1d", "#1e66f5", "#ea76cb", "#179299", "#acb0be",
            "#6c6f85", "#d20f39", "#40a02b", "#df8e1d", "#1e66f5", "#ea76cb", "#179299", "#bcc0cc",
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
        "GitHub Dark",
        "#0d1117",
        "#c9d1d9",
        "#58a6ff",
        [
            "#484f58", "#ff7b72", "#3fb950", "#d29922", "#58a6ff", "#bc8cff", "#39c5cf", "#b1bac4",
            "#6e7681", "#ffa198", "#56d364", "#e3b341", "#79c0ff", "#d2a8ff", "#56d4dd", "#f0f6fc",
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
    (
        "Rose Pine",
        "#191724",
        "#e0def4",
        "#524f67",
        [
            "#26233a", "#eb6f92", "#31748f", "#f6c177", "#9ccfd8", "#c4a7e7", "#ebbcba", "#e0def4",
            "#6e6a86", "#eb6f92", "#31748f", "#f6c177", "#9ccfd8", "#c4a7e7", "#ebbcba", "#e0def4",
        ],
    ),
];

pub fn names() -> impl Iterator<Item = &'static str> {
    THEMES.iter().map(|t| t.0)
}

fn norm(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect::<String>()
        .to_ascii_lowercase()
}

impl Default for Theme {
    fn default() -> Self {
        Self::builtin("Midnight").expect("default theme exists")
    }
}

impl Theme {
    pub fn builtin(name: &str) -> Option<Self> {
        let def = THEMES.iter().find(|t| norm(t.0) == norm(name))?;
        let c = |s: &str| Rgba::parse(s).expect("builtin colors are valid");
        Some(Self {
            name: def.0.to_string(),
            bg: c(def.1),
            fg: c(def.2),
            cursor: c(def.3),
            ansi: def.4.map(c),
        })
    }

    /// Name of a built-in theme, or a VHS/xterm.js style JSON object.
    pub fn parse(value: &str) -> Result<Self> {
        let value = value.trim();
        if !value.starts_with('{') {
            return Self::builtin(value).ok_or_else(|| {
                anyhow!("unknown theme `{value}` (run `vhs-rs themes`; or pass a JSON object)")
            });
        }
        let v: serde_json::Value =
            serde_json::from_str(value).map_err(|e| anyhow!("invalid theme JSON: {e}"))?;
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
            Theme::parse("catppuccin-mocha").unwrap().name,
            "Catppuccin Mocha"
        );
        assert!(Theme::parse("nope").is_err());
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
}
