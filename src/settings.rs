use crate::effects::{
    CaptionPosition, CornerPosition, Easing, HighlightSpec, TiltAngles, ZoomSpec,
};
use crate::tape::parse_duration;
use crate::theme::{Rgba, Theme};
use anyhow::{Context, Result, anyhow, bail};
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Device {
    None,
    Macbook,
    Iphone,
    Ipad,
    Browser,
}

impl Device {
    pub const ALL: &'static [&'static str] = &["none", "macbook", "iphone", "ipad", "browser"];

    pub fn name(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Macbook => "macbook",
            Self::Iphone => "iphone",
            Self::Ipad => "ipad",
            Self::Browser => "browser",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Engine {
    Auto,
    Svg,
    Native,
    Ffmpeg,
}

impl Engine {
    pub fn default_extension(self) -> &'static str {
        if self == Self::Svg { "svg" } else { "gif" }
    }
}

#[derive(Debug, Clone)]
pub struct Settings {
    pub engine: Engine,
    pub shell: String,
    pub font_family: String,
    pub font_size: f32,
    pub framerate: u32,
    pub playback_speed: f32,
    pub width: u32,
    pub height: u32,
    pub width_set: bool,
    pub height_set: bool,
    pub columns: Option<u16>,
    pub rows: Option<u16>,
    pub letter_spacing: f32,
    pub line_height: f32,
    pub typing_speed: Duration,
    pub padding: u32,
    pub theme: Theme,
    /// Frames, or percent of the recording when `loop_offset_percent`.
    pub loop_offset: f32,
    pub loop_offset_percent: bool,
    pub border_radius: Option<f32>,
    pub margin: Option<u32>,
    pub background: Option<String>,
    pub frame: String,
    pub window_bar_size: Option<u32>,
    pub title: String,
    pub device: Device,
    pub backdrop: Rgba,
    pub cursor_blink: bool,
    pub wait_timeout: Duration,
    pub wait_pattern: String,
    pub easing: Easing,
    pub transition: Duration,
    pub zoom: ZoomSpec,
    pub tilt: TiltAngles,
    pub caption: Option<String>,
    pub caption_position: CaptionPosition,
    pub caption_size: f32,
    pub caption_color: Rgba,
    pub caption_background: Rgba,
    pub highlight: HighlightSpec,
    pub keystrokes: bool,
    pub keystrokes_position: CornerPosition,
    pub watermark: Option<String>,
    pub watermark_position: CornerPosition,
    pub watermark_opacity: f32,
    pub sound: Option<String>,
    pub optimize: bool,
    pub max_bytes: Option<std::num::NonZeroU64>,
    pub video_encoder: String,
    pub crf: Option<u8>,
    pub window_opacity: f32,
    pub backdrop_blur: f32,
    pub animated_background: bool,
    pub space_crawl: Option<Duration>,
    pub human_typing: bool,
    pub smooth_cursor: bool,
    pub auto_zoom: bool,
    pub ligatures: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            shell: "bash".into(),
            font_family: "JetBrains Mono".into(),
            font_size: 22.0,
            framerate: 50,
            playback_speed: 1.0,
            engine: Engine::Auto,
            width: 1200,
            height: 600,
            width_set: false,
            height_set: false,
            columns: None,
            rows: None,
            letter_spacing: 0.0,
            line_height: 1.2,
            typing_speed: Duration::from_millis(50),
            padding: 40,
            theme: Theme::default(),
            loop_offset: 0.0,
            loop_offset_percent: false,
            border_radius: None,
            margin: None,
            background: None,
            frame: "none".into(),
            window_bar_size: None,
            title: String::new(),
            device: Device::None,
            backdrop: Rgba(0xf2, 0xf2, 0xf7, 255),
            cursor_blink: true,
            wait_timeout: Duration::from_secs(15),
            wait_pattern: ">$".into(),
            easing: Easing::EaseOut,
            transition: Duration::from_millis(350),
            zoom: ZoomSpec::default(),
            tilt: TiltAngles::default(),
            caption: None,
            caption_position: CaptionPosition::Bottom,
            caption_size: 22.0,
            caption_color: Rgba(0xff, 0xff, 0xff, 255),
            caption_background: Rgba(0x11, 0x11, 0x18, 210),
            highlight: HighlightSpec::None,
            keystrokes: false,
            keystrokes_position: CornerPosition::BottomRight,
            watermark: None,
            watermark_position: CornerPosition::BottomRight,
            watermark_opacity: 0.65,
            sound: None,
            optimize: false,
            max_bytes: None,
            video_encoder: "libx264".into(),
            crf: None,
            window_opacity: 1.0,
            backdrop_blur: 0.0,
            animated_background: false,
            space_crawl: None,
            human_typing: false,
            smooth_cursor: false,
            auto_zoom: false,
            ligatures: true,
        }
    }
}

pub const PRESETS: &[(&str, &str, &str, &str, u32)] = &[
    ("cinematic", "Midnight", "macos-seamless", "midnight", 64),
    ("minimal", "GitHub Light", "minimal", "paper", 36),
    ("apple", "Catppuccin Mocha", "macos", "sequoia", 52),
    ("hacker", "matrix", "rings", "obsidian", 40),
    ("product-hunt", "Dracula+", "macos-seamless", "ventura", 60),
];

pub const KEYS: &[(&str, &str)] = &[
    ("Preset", "apply a visual style (see k7 presets)"),
    (
        "Shell",
        "bash | zsh | fish | sh | any command (default bash)",
    ),
    (
        "FontFamily",
        "font family name or path to .ttf/.otf (default JetBrains Mono, falls back to system monospace)",
    ),
    ("FontSize", "px (default 22)"),
    ("LineHeight", "multiplier (default 1.2)"),
    ("LetterSpacing", "extra px between cells (default 0)"),
    (
        "Engine",
        "animation engine: auto (default), svg, native or ffmpeg",
    ),
    ("Width", "output width in px (default 1200)"),
    ("Height", "output height in px (default 600)"),
    (
        "Columns",
        "terminal width in character cells (alternative to Width)",
    ),
    (
        "Rows",
        "terminal height in character cells (alternative to Height)",
    ),
    ("Padding", "px between window edge and text (default 40)"),
    (
        "Margin",
        "px around the window (default 0, or auto when Background/Device is set)",
    ),
    (
        "Theme",
        "built-in name (see \"k7 themes\"), \"auto\" (live terminal colors), or JSON object (default Midnight)",
    ),
    (
        "Frame",
        "built-in frame name or path to a frame .toml (default none)",
    ),
    ("Title", "window title text"),
    (
        "SpaceCrawl",
        "SVG: project final terminal rows into space over a loop duration (e.g. 24s)",
    ),
    (
        "Background",
        "preset name, #hex, \"#a #b\" gradient, or image path",
    ),
    ("MarginFill", "alias of Background (VHS compatibility)"),
    ("Device", "none | macbook | iphone | ipad | browser"),
    (
        "Backdrop",
        "color around the device, or transparent (PNG only) (default #f2f2f7)",
    ),
    ("BorderRadius", "override the frame's corner radius"),
    (
        "WindowBar",
        "VHS compatibility: Colorful | ColorfulRight | Rings | RingsRight",
    ),
    ("WindowBarSize", "override the frame's bar height"),
    ("TypingSpeed", "delay per typed character (default 50ms)"),
    ("Framerate", "frames per second (default 50)"),
    (
        "PlaybackSpeed",
        "speed multiplier for the output (default 1.0)",
    ),
    ("LoopOffset", "start the GIF loop N frames or N% in"),
    ("CursorBlink", "true | false (default true)"),
    ("WaitTimeout", "default timeout for Wait (default 15s)"),
    ("WaitPattern", "default regex for Wait (default >$)"),
    (
        "Easing",
        "animation curve: linear | ease-in | ease-out | ease-in-out | spring (default ease-out)",
    ),
    (
        "Transition",
        "default duration for Zoom, Tilt, and Resize (default 350ms)",
    ),
    (
        "Zoom",
        "initial zoom, e.g. \"1.5\", \"1.6 cursor\", \"1.5 30% 40%\", \"1.5 row 10\"",
    ),
    ("Tilt", "initial 3D tilt in degrees: \"pitch yaw [roll]\""),
    ("Caption", "initial on-screen caption text"),
    ("CaptionPosition", "bottom | top (default bottom)"),
    ("CaptionSize", "caption font size in px (default 22)"),
    ("CaptionColor", "caption text color (default #ffffff)"),
    (
        "CaptionBackground",
        "caption pill background color (default #111118d2)",
    ),
    (
        "Highlight",
        "initial spotlight row range, e.g. \"row 4..8\" or \"reset\"",
    ),
    (
        "Keystrokes",
        "show floating keycap HUD on keypresses: true | false (default false)",
    ),
    (
        "KeystrokesPosition",
        "bottom-right | bottom-left | top-right | top-left (default bottom-right)",
    ),
    ("Watermark", "subtle corner text or PNG logo path"),
    (
        "WatermarkPosition",
        "bottom-right | bottom-left | top-right | top-left (default bottom-right)",
    ),
    ("WatermarkOpacity", "0.0..=1.0 (default 0.65)"),
    (
        "Sound",
        "typing audio for MP4/WebM: mechanical | thock | soft | /path/to/click.wav",
    ),
    (
        "MaxBytes",
        "maximum encoded file size in bytes (one GIF, MP4 or WebM)",
    ),
    (
        "VideoEncoder",
        "MP4: libx264 (default), h264_nvenc, h264_videotoolbox or h264_qsv",
    ),
    (
        "Optimize",
        "aggressive GIF compression (diff palette + mpdecimate): true | false",
    ),
    (
        "WindowOpacity",
        "terminal window opacity for glassmorphism: 0.0..1.0 (default 1.0)",
    ),
    (
        "BackdropBlur",
        "frosted-glass blur radius behind translucent window in px (default 0)",
    ),
    (
        "AnimatedBackground",
        "gently animate wallpaper waves/gradients across frames: true | false",
    ),
    (
        "HumanTyping",
        "natural typing cadence jitter and punctuation pauses: true | false",
    ),
    (
        "SmoothCursor",
        "smoothly glide cursor between cells: true | false",
    ),
    (
        "AutoZoom",
        "follow typing, hold on Enter and ease out during Sleep >= 1s: true | false",
    ),
    (
        "Ligatures",
        "OpenType coding ligatures (->, =>, !=, ::): true | false (default true)",
    ),
];

fn parse_bool(key: &str, v: &str) -> Result<bool> {
    match v.trim().to_ascii_lowercase().as_str() {
        "true" | "on" | "yes" | "1" => Ok(true),
        "false" | "off" | "no" | "0" => Ok(false),
        _ => bail!("{key} expects true|false|on|off, got `{v}`"),
    }
}

fn num<T: std::str::FromStr>(key: &str, v: &str) -> Result<T> {
    v.trim()
        .parse()
        .map_err(|_| anyhow!("{key} expects a number, got `{v}`"))
}

impl Settings {
    pub fn apply(&mut self, key: &str, value: &str) -> Result<()> {
        let v = value.trim();
        match key {
            "Preset" => {
                let (_, theme, frame, background, margin) = PRESETS
                    .iter()
                    .find(|p| p.0 == v)
                    .ok_or_else(|| anyhow!("unknown preset {v}; see k7 presets"))?;
                self.theme = Theme::parse(theme)?;
                self.frame = (*frame).into();
                self.background = Some((*background).into());
                self.margin = Some(*margin);
            }
            "Engine" => {
                self.engine = <Engine as clap::ValueEnum>::from_str(v, true)
                    .map_err(|_| anyhow!("Engine expects auto, svg, native or ffmpeg, got `{v}`"))?
            }
            "Shell" => self.shell = v.into(),
            "FontFamily" => self.font_family = v.into(),
            "FontSize" => self.font_size = num(key, v)?,
            "LineHeight" => self.line_height = num(key, v)?,
            "LetterSpacing" => self.letter_spacing = num(key, v)?,
            "Width" => {
                if self.columns.is_some() {
                    bail!("cannot combine Set Width and Set Columns");
                }
                self.width = num(key, v)?;
                self.width_set = true;
            }
            "Height" => {
                if self.rows.is_some() {
                    bail!("cannot combine Set Height and Set Rows");
                }
                self.height = num(key, v)?;
                self.height_set = true;
            }
            "Columns" => {
                if self.width_set {
                    bail!("cannot combine Set Columns and Set Width");
                }
                let c: u16 = num(key, v)?;
                if c < 10 {
                    bail!("Columns must be at least 10");
                }
                self.columns = Some(c);
            }
            "Rows" => {
                if self.height_set {
                    bail!("cannot combine Set Rows and Set Height");
                }
                let r: u16 = num(key, v)?;
                if r < 2 {
                    bail!("Rows must be at least 2");
                }
                self.rows = Some(r);
            }
            "Padding" => self.padding = num(key, v)?,
            "Margin" => self.margin = Some(num(key, v)?),
            "Theme" => self.theme = Theme::parse(v)?,
            "Frame" => self.frame = v.into(),
            "Title" => self.title = v.into(),
            "Background" | "MarginFill" => self.background = Some(v.into()),
            "Device" => {
                self.device = match v.to_ascii_lowercase().as_str() {
                    "none" => Device::None,
                    "macbook" | "laptop" => Device::Macbook,
                    "iphone" | "phone" => Device::Iphone,
                    "ipad" | "tablet" => Device::Ipad,
                    "browser" | "web" => Device::Browser,
                    _ => bail!("unknown Device `{v}` (none | macbook | iphone | ipad | browser)"),
                }
            }
            "Backdrop" => self.backdrop = Rgba::parse(v)?,
            "BorderRadius" => self.border_radius = Some(num(key, v)?),
            "WindowBar" => {
                self.frame = match v {
                    "Colorful" => "macos",
                    "ColorfulRight" => "colorfulright",
                    "Rings" => "rings",
                    "RingsRight" => "ringsright",
                    _ => bail!("unknown WindowBar `{v}` (prefer `Set Frame`)"),
                }
                .into()
            }
            "WindowBarSize" => self.window_bar_size = Some(num(key, v)?),
            "TypingSpeed" => self.typing_speed = parse_duration(v)?,
            "Framerate" => {
                self.framerate = num(key, v)?;
                if !(1..=120).contains(&self.framerate) {
                    bail!("Framerate must be between 1 and 120");
                }
            }
            "PlaybackSpeed" => {
                self.playback_speed = num(key, v)?;
                if self.playback_speed <= 0.0 {
                    bail!("PlaybackSpeed must be positive");
                }
            }
            "LoopOffset" => {
                self.loop_offset_percent = v.ends_with('%');
                self.loop_offset = num(key, v.trim_end_matches('%'))?;
            }
            "CursorBlink" => self.cursor_blink = num(key, v)?,
            "WaitTimeout" => self.wait_timeout = parse_duration(v)?,
            "WaitPattern" => {
                regex::Regex::new(v)?;
                self.wait_pattern = v.into()
            }
            "Easing" => self.easing = Easing::parse(v)?,
            "Transition" => self.transition = parse_duration(v)?,
            "Zoom" => self.zoom = ZoomSpec::parse(v)?,
            "Tilt" => self.tilt = TiltAngles::parse(v)?,
            "SpaceCrawl" => {
                let duration = parse_duration(v)?;
                if duration.is_zero() {
                    bail!("SpaceCrawl needs a positive loop duration");
                }
                self.space_crawl = Some(duration);
            }
            "Caption" => {
                self.caption = if v.is_empty() { None } else { Some(v.into()) };
            }
            "CaptionPosition" => self.caption_position = CaptionPosition::parse(v)?,
            "CaptionSize" => {
                let sz: f32 = num(key, v)?;
                if !(8.0..=120.0).contains(&sz) {
                    bail!("CaptionSize must be between 8 and 120");
                }
                self.caption_size = sz;
            }
            "CaptionColor" => self.caption_color = Rgba::parse(v)?,
            "CaptionBackground" => self.caption_background = Rgba::parse(v)?,
            "Highlight" => self.highlight = HighlightSpec::parse(v)?,
            "Keystrokes" => self.keystrokes = parse_bool(key, v)?,
            "KeystrokesPosition" => self.keystrokes_position = CornerPosition::parse(v)?,
            "Watermark" => {
                self.watermark = if v.is_empty() { None } else { Some(v.into()) };
            }
            "WatermarkPosition" => self.watermark_position = CornerPosition::parse(v)?,
            "WatermarkOpacity" => {
                let op: f32 = num(key, v)?;
                if !(0.0..=1.0).contains(&op) {
                    bail!("WatermarkOpacity must be between 0.0 and 1.0");
                }
                self.watermark_opacity = op;
            }
            "Sound" => {
                self.sound = if v.is_empty()
                    || v.eq_ignore_ascii_case("none")
                    || v.eq_ignore_ascii_case("off")
                {
                    None
                } else {
                    Some(v.into())
                };
            }
            "MaxBytes" => {
                self.max_bytes = Some(v.parse().context("MaxBytes expects a positive integer")?)
            }
            "VideoEncoder" => match v {
                "libx264" | "h264_nvenc" | "h264_videotoolbox" | "h264_qsv" => {
                    self.video_encoder = v.to_owned()
                }
                _ => bail!("unsupported VideoEncoder: {v}"),
            },
            "Optimize" => self.optimize = parse_bool(key, v)?,
            "WindowOpacity" => {
                let op: f32 = num(key, v)?;
                if !(0.0..=1.0).contains(&op) {
                    bail!("WindowOpacity must be between 0.0 and 1.0");
                }
                self.window_opacity = op;
            }
            "BackdropBlur" => {
                let r: f32 = num(key, v)?;
                if !(0.0..=100.0).contains(&r) {
                    bail!("BackdropBlur must be between 0 and 100");
                }
                self.backdrop_blur = r;
            }
            "AnimatedBackground" => self.animated_background = parse_bool(key, v)?,
            "HumanTyping" => self.human_typing = parse_bool(key, v)?,
            "SmoothCursor" => self.smooth_cursor = parse_bool(key, v)?,
            "AutoZoom" => self.auto_zoom = parse_bool(key, v)?,
            "Ligatures" => self.ligatures = parse_bool(key, v)?,
            _ => bail!("unknown setting `{key}` (run `k7 settings`)"),
        }
        Ok(())
    }
}

/// Parse-time check used by the tape parser.
pub fn validate(key: &str, value: &str) -> Result<()> {
    Settings::default().apply(key, value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_and_rejects() {
        let mut s = Settings::default();
        s.apply("FontSize", "30").unwrap();
        s.apply("LoopOffset", "40%").unwrap();
        s.apply("WindowBar", "Colorful").unwrap();
        assert_eq!(s.font_size, 30.0);
        assert!(s.loop_offset_percent);
        assert_eq!(s.frame, "macos");
        assert!(s.apply("Nope", "1").is_err());
        assert!(s.apply("Device", "toaster").is_err());
    }

    #[test]
    fn columns_and_rows_conflict_with_width_and_height() {
        let mut s = Settings::default();
        s.apply("Columns", "80").unwrap();
        s.apply("Rows", "24").unwrap();
        assert_eq!(s.columns, Some(80));
        assert_eq!(s.rows, Some(24));
        assert!(s.apply("Width", "800").is_err());
        assert!(s.apply("Height", "400").is_err());

        let mut s2 = Settings::default();
        s2.apply("Width", "800").unwrap();
        assert!(s2.apply("Columns", "80").is_err());
        s2.apply("Rows", "24").unwrap(); // Width + Rows is allowed
    }
}
