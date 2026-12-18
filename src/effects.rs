//! Visual effect types, easing curves, and keyframe timelines for
//! Zoom, 3D Tilt, Resize, and Caption.

use anyhow::{Result, anyhow, bail};

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Easing {
    Linear,
    EaseIn,
    #[default]
    EaseOut,
    EaseInOut,
    Spring,
}

impl Easing {
    pub fn parse(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "linear" => Ok(Self::Linear),
            "ease-in" | "easein" | "in" => Ok(Self::EaseIn),
            "ease-out" | "easeout" | "out" => Ok(Self::EaseOut),
            "ease-in-out" | "easeinout" | "in-out" => Ok(Self::EaseInOut),
            "spring" | "bounce" => Ok(Self::Spring),
            other => bail!(
                "unknown Easing `{other}` (linear | ease-in | ease-out | ease-in-out | spring)"
            ),
        }
    }

    pub fn apply(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Self::Linear => t,
            Self::EaseIn => t * t * t,
            Self::EaseOut => {
                let u = 1.0 - t;
                1.0 - u * u * u
            }
            Self::EaseInOut => {
                if t < 0.5 {
                    4.0 * t * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
                }
            }
            Self::Spring => {
                // Critically-slightly-underdamped spring with gentle overshoot.
                if t <= 0.0 {
                    0.0
                } else if t >= 1.0 {
                    1.0
                } else {
                    1.0 - (-7.0 * t).exp() * (t * 10.5).cos()
                }
            }
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Copy, PartialEq, Default)]
pub enum ZoomFocus {
    #[default]
    Center,
    Cursor,
    /// Automatic typing camera. Resolved to a viewport center after capture.
    Auto,
    /// Normalized canvas coordinates (0.0..=1.0).
    Point(f32, f32),
    /// Terminal row index (0-based), horizontally centered.
    Row(u16),
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Copy, PartialEq)]
pub struct ZoomSpec {
    pub scale: f32,
    pub focus: ZoomFocus,
}

impl Default for ZoomSpec {
    fn default() -> Self {
        Self {
            scale: 1.0,
            focus: ZoomFocus::Center,
        }
    }
}

impl ZoomSpec {
    /// Parse `"1.5"`, `"1.6 cursor"`, `"1.5 30% 40%"`, `"1.5 row 10"`, `"reset"`.
    pub fn parse(s: &str) -> Result<Self> {
        let tokens: Vec<&str> = s.split_whitespace().collect();
        if tokens.is_empty() {
            bail!("Zoom expects a scale (e.g. `Zoom 1.5`, `Zoom 1.6 cursor`, `Zoom reset`)");
        }
        if tokens[0].eq_ignore_ascii_case("reset") {
            if tokens.len() > 1 {
                bail!("unexpected arguments after `Zoom reset`");
            }
            return Ok(Self::default());
        }
        let scale: f32 = tokens[0].parse().map_err(|_| {
            anyhow!(
                "invalid Zoom scale `{}` (expected number like 1.5)",
                tokens[0]
            )
        })?;
        if !(0.25..=8.0).contains(&scale) {
            bail!("Zoom scale must be between 0.25 and 8.0, got {scale}");
        }
        let focus = match &tokens[1..] {
            [] => ZoomFocus::Center,
            [w] if w.eq_ignore_ascii_case("center") => ZoomFocus::Center,
            [w] if w.eq_ignore_ascii_case("cursor") => ZoomFocus::Cursor,
            [kw, n] if kw.eq_ignore_ascii_case("row") || kw.eq_ignore_ascii_case("line") => {
                let row: u16 = n.parse().map_err(|_| anyhow!("invalid Zoom row `{n}`"))?;
                ZoomFocus::Row(row)
            }
            [x, y] => {
                let px = parse_percent_or_unit(x)?;
                let py = parse_percent_or_unit(y)?;
                ZoomFocus::Point(px, py)
            }
            rest => bail!(
                "invalid Zoom target `{}` (use center | cursor | X% Y% | row N)",
                rest.join(" ")
            ),
        };
        Ok(Self { scale, focus })
    }
}

fn parse_percent_or_unit(s: &str) -> Result<f32> {
    let v = if let Some(p) = s.strip_suffix('%') {
        p.parse::<f32>()
            .map_err(|_| anyhow!("invalid percentage `{s}`"))?
            / 100.0
    } else {
        s.parse::<f32>()
            .map_err(|_| anyhow!("invalid coordinate `{s}` (use e.g. 50% or 0.5)"))?
    };
    if !(0.0..=1.0).contains(&v) {
        bail!("Zoom coordinate `{s}` must be between 0% and 100%");
    }
    Ok(v)
}

/// 3D perspective tilt angles in degrees.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Copy, PartialEq, Default)]
pub struct TiltAngles {
    /// Rotation around X axis (positive tilts top back / bottom forward).
    pub pitch: f32,
    /// Rotation around Y axis (positive tilts right side back / left forward).
    pub yaw: f32,
    /// Rotation around Z axis (in-plane roll).
    pub roll: f32,
}

impl TiltAngles {
    pub fn is_zero(self) -> bool {
        self.pitch.abs() < 1e-3 && self.yaw.abs() < 1e-3 && self.roll.abs() < 1e-3
    }

    /// Parse `"8 -12"`, `"8 -12 2"`, `"0"`, or `"reset"`.
    pub fn parse(s: &str) -> Result<Self> {
        let tokens: Vec<&str> = s.split_whitespace().collect();
        if tokens.is_empty() {
            bail!("Tilt expects pitch and yaw in degrees (e.g. `Tilt 8 -12` or `Tilt reset`)");
        }
        if tokens[0].eq_ignore_ascii_case("reset") {
            if tokens.len() > 1 {
                bail!("unexpected arguments after `Tilt reset`");
            }
            return Ok(Self::default());
        }
        let parse_deg = |t: &str, name: &str| -> Result<f32> {
            let v: f32 = t
                .trim_end_matches("deg")
                .trim_end_matches('°')
                .parse()
                .map_err(|_| anyhow!("invalid Tilt {name} `{t}`"))?;
            if !(-60.0..=60.0).contains(&v) {
                bail!("Tilt {name} must be between -60 and 60 degrees, got {v}");
            }
            Ok(v)
        };
        let (pitch, yaw, roll) = match tokens.as_slice() {
            [p] => (parse_deg(p, "pitch")?, 0.0, 0.0),
            [p, y] => (parse_deg(p, "pitch")?, parse_deg(y, "yaw")?, 0.0),
            [p, y, r] => (
                parse_deg(p, "pitch")?,
                parse_deg(y, "yaw")?,
                parse_deg(r, "roll")?,
            ),
            _ => bail!("Tilt accepts 1 to 3 angles: `Tilt pitch [yaw] [roll]`"),
        };
        Ok(Self { pitch, yaw, roll })
    }

    pub fn lerp(self, other: Self, t: f32) -> Self {
        Self {
            pitch: lerp(self.pitch, other.pitch, t),
            yaw: lerp(self.yaw, other.yaw, t),
            roll: lerp(self.roll, other.roll, t),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CaptionPosition {
    #[default]
    Bottom,
    Top,
}

impl CaptionPosition {
    pub fn parse(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "bottom" => Ok(Self::Bottom),
            "top" => Ok(Self::Top),
            other => bail!("unknown CaptionPosition `{other}` (bottom | top)"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ResizeTarget {
    Reset,
    Size { width: u32, height: u32 },
}

impl ResizeTarget {
    /// Parse `"800 500"`, `"800x500"`, or `"reset"`.
    pub fn parse(s: &str) -> Result<Self> {
        let trimmed = s.trim();
        if trimmed.eq_ignore_ascii_case("reset") {
            return Ok(Self::Reset);
        }
        let (w_str, h_str) = if let Some((a, b)) = trimmed.split_once(['x', 'X']) {
            (a.trim(), b.trim())
        } else {
            let parts: Vec<&str> = trimmed.split_whitespace().collect();
            if parts.len() != 2 {
                bail!("Resize expects `WIDTH HEIGHT`, `WIDTHxHEIGHT`, or `reset`");
            }
            (parts[0], parts[1])
        };
        let width: u32 = w_str
            .parse()
            .map_err(|_| anyhow!("invalid Resize width `{w_str}`"))?;
        let height: u32 = h_str
            .parse()
            .map_err(|_| anyhow!("invalid Resize height `{h_str}`"))?;
        if width < 160 || height < 100 {
            bail!("Resize target too small ({width}x{height}; minimum 160x100)");
        }
        Ok(Self::Size { width, height })
    }
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
struct Tween<T> {
    start_frame: usize,
    end_frame: usize,
    from: T,
    to: T,
    easing: Easing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CornerPosition {
    #[default]
    BottomRight,
    BottomLeft,
    TopRight,
    TopLeft,
}

impl CornerPosition {
    pub fn parse(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "bottom-right" | "bottomright" | "br" => Ok(Self::BottomRight),
            "bottom-left" | "bottomleft" | "bl" => Ok(Self::BottomLeft),
            "top-right" | "topright" | "tr" => Ok(Self::TopRight),
            "top-left" | "topleft" | "tl" => Ok(Self::TopLeft),
            other => bail!(
                "unknown corner position `{other}` (bottom-right | bottom-left | top-right | top-left)"
            ),
        }
    }
}

/// Spotlight/highlight target rows (0-based inclusive range).
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HighlightSpec {
    #[default]
    None,
    Rows {
        start: u16,
        end: u16,
    },
}

impl HighlightSpec {
    /// Parse `"row 4..8"`, `"rows 4..=8"`, `"row 3"`, `"4..8"`, `"4-8"`, or `"reset"`.
    pub fn parse(s: &str) -> Result<Self> {
        let trimmed = s.trim();
        if trimmed.is_empty()
            || trimmed.eq_ignore_ascii_case("reset")
            || trimmed.eq_ignore_ascii_case("none")
            || trimmed.eq_ignore_ascii_case("off")
        {
            return Ok(Self::None);
        }
        let body = trimmed
            .strip_prefix("rows ")
            .or_else(|| trimmed.strip_prefix("row "))
            .or_else(|| trimmed.strip_prefix("lines "))
            .or_else(|| trimmed.strip_prefix("line "))
            .unwrap_or(trimmed)
            .trim();
        let (a, b) = if let Some((l, r)) = body.split_once("..=") {
            (l.trim(), r.trim())
        } else if let Some((l, r)) = body.split_once("..") {
            (l.trim(), r.trim())
        } else if let Some((l, r)) = body.split_once('-') {
            (l.trim(), r.trim())
        } else {
            (body, body)
        };
        let start: u16 = a
            .parse()
            .map_err(|_| anyhow!("invalid Highlight row `{a}`"))?;
        let end: u16 = b
            .parse()
            .map_err(|_| anyhow!("invalid Highlight row `{b}`"))?;
        let (lo, hi) = if start <= end {
            (start, end)
        } else {
            (end, start)
        };
        Ok(Self::Rows { start: lo, end: hi })
    }
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
struct KeystrokeEntry {
    start_frame: usize,
    end_frame: usize,
    label: String,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
struct CaptionEntry {
    start_frame: usize,
    /// Frame where fade-out begins (inclusive), if cleared or timed out.
    end_frame: Option<usize>,
    text: String,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
struct CardEntry {
    start_frame: usize,
    end_frame: usize,
    title: String,
    subtitle: Option<String>,
}

/// Active full-canvas title/outro card overlay.
#[derive(Debug, Clone, PartialEq)]
pub struct CardState {
    pub title: String,
    pub subtitle: Option<String>,
    pub alpha: f32,
}

/// Active background crossfade between two background specs (`None` = initial background).
#[derive(Debug, Clone, PartialEq)]
pub struct BackgroundTransition {
    pub from: Option<String>,
    pub to: Option<String>,
    pub progress: f32,
}

/// Complete animation timeline recorded alongside terminal frames.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
pub struct Timeline {
    fps: u32,
    zoom_initial: ZoomSpec,
    zoom_tweens: Vec<Tween<ZoomSpec>>,
    tilt_initial: TiltAngles,
    tilt_tweens: Vec<Tween<TiltAngles>>,
    size_initial: (f32, f32),
    size_tweens: Vec<Tween<(f32, f32)>>,
    highlight_initial: HighlightSpec,
    highlight_tweens: Vec<Tween<HighlightSpec>>,
    #[serde(default)]
    background_tweens: Vec<Tween<Option<String>>>,
    captions: Vec<CaptionEntry>,
    keystrokes: Vec<KeystrokeEntry>,
    cards: Vec<CardEntry>,
    animated_background: bool,
    cursor_positions: Vec<(f32, f32)>,
    auto_pan: Vec<(f32, f32)>,
}

/// Resolved effect parameters for a single output frame.
#[derive(Debug, Clone, PartialEq)]
pub struct FrameEffects {
    pub zoom_scale: f32,
    pub zoom_focus_from: ZoomFocus,
    pub zoom_focus_to: ZoomFocus,
    pub zoom_focus_t: f32,
    pub tilt: TiltAngles,
    /// Target window pixel size `(w, h)` if different from default layout.
    pub window_size: Option<(f32, f32)>,
    /// Active caption text and opacity `0.0..=1.0`.
    pub caption: Option<(String, f32)>,
    /// Active row spotlight: `(start_row, end_row, dim_alpha)`.
    pub highlight: Option<(f32, f32, f32)>,
    /// Recent keycap badges `(label, opacity)` to show in the keystroke HUD.
    pub keystrokes: Vec<(String, f32)>,
    /// Active full-canvas title/outro card overlay.
    pub card: Option<CardState>,
    /// Animated background phase in radians (0.0 when static).
    pub bg_phase: f32,
    /// Active background crossfade transition, if any.
    pub background: Option<BackgroundTransition>,
    /// Smoothly interpolated cursor position `(row, col)` in cell coordinates.
    pub cursor_pos: Option<(f32, f32)>,
}

impl Default for FrameEffects {
    fn default() -> Self {
        Self {
            zoom_scale: 1.0,
            zoom_focus_from: ZoomFocus::Center,
            zoom_focus_to: ZoomFocus::Center,
            zoom_focus_t: 1.0,
            tilt: TiltAngles::default(),
            window_size: None,
            caption: None,
            highlight: None,
            keystrokes: Vec::new(),
            card: None,
            bg_phase: 0.0,
            background: None,
            cursor_pos: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EffectsCacheKey {
    zoom: i32,
    focus_t: i32,
    focus_point: Option<(u32, u32)>,
    pitch: i32,
    yaw: i32,
    roll: i32,
    window_size: Option<(i32, i32)>,
    caption: Option<(String, u8)>,
    highlight: Option<(i32, i32, u8)>,
    keystrokes: Vec<(String, u8)>,
    card: Option<(String, Option<String>, u8)>,
    bg_phase: i32,
    background: Option<(Option<String>, Option<String>, u8)>,
    cursor_pos: Option<(i32, i32)>,
}

impl FrameEffects {
    pub fn is_identity(&self) -> bool {
        (self.zoom_scale - 1.0).abs() < 1e-3
            && self.tilt.is_zero()
            && self.window_size.is_none()
            && self.caption.is_none()
            && self.highlight.is_none()
            && self.keystrokes.is_empty()
            && self.card.is_none()
            && self.bg_phase.abs() < 1e-3
            && self.background.is_none()
            && self.cursor_pos.is_none()
    }

    /// Quantized cache key for frame deduplication in the encoder.
    pub fn cache_key(&self) -> EffectsCacheKey {
        let q = |v: f32| (v * 1000.0).round() as i32;
        EffectsCacheKey {
            zoom: q(self.zoom_scale),
            focus_t: q(self.zoom_focus_t),
            focus_point: match self.zoom_focus_to {
                ZoomFocus::Point(x, y) => Some((x.to_bits(), y.to_bits())),
                _ => None,
            },
            pitch: q(self.tilt.pitch),
            yaw: q(self.tilt.yaw),
            roll: q(self.tilt.roll),
            window_size: self
                .window_size
                .map(|(w, h)| (w.round() as i32, h.round() as i32)),
            caption: self
                .caption
                .as_ref()
                .map(|(t, a)| (t.clone(), (a * 255.0).round() as u8)),
            highlight: self
                .highlight
                .map(|(s, e, a)| (q(s), q(e), (a * 255.0).round() as u8)),
            keystrokes: self
                .keystrokes
                .iter()
                .map(|(l, a)| (l.clone(), (a * 255.0).round() as u8))
                .collect(),
            card: self.card.as_ref().map(|c| {
                (
                    c.title.clone(),
                    c.subtitle.clone(),
                    (c.alpha * 255.0).round() as u8,
                )
            }),
            bg_phase: (self.bg_phase * 200.0).round() as i32,
            background: self.background.as_ref().map(|b| {
                (
                    b.from.clone(),
                    b.to.clone(),
                    (b.progress.clamp(0.0, 1.0) * 255.0).round() as u8,
                )
            }),
            cursor_pos: self.cursor_pos.map(|(r, c)| (q(r), q(c))),
        }
    }
}

impl Timeline {
    pub fn new(
        fps: u32,
        zoom_initial: ZoomSpec,
        tilt_initial: TiltAngles,
        size_initial: (f32, f32),
        caption_initial: Option<String>,
        highlight_initial: HighlightSpec,
    ) -> Self {
        let mut captions = Vec::new();
        if let Some(text) = caption_initial
            && !text.is_empty()
        {
            captions.push(CaptionEntry {
                start_frame: 0,
                end_frame: None,
                text,
            });
        }
        Self {
            fps: fps.max(1),
            zoom_initial,
            zoom_tweens: Vec::new(),
            tilt_initial,
            tilt_tweens: Vec::new(),
            size_initial,
            size_tweens: Vec::new(),
            highlight_initial,
            highlight_tweens: Vec::new(),
            background_tweens: Vec::new(),
            captions,
            keystrokes: Vec::new(),
            cards: Vec::new(),
            animated_background: false,
            cursor_positions: Vec::new(),
            auto_pan: Vec::new(),
        }
    }

    /// Map old frame boundaries to retained frame counts, including the end boundary.
    pub fn retime(&mut self, boundaries: &[usize]) {
        let map = |i: usize| boundaries[i.min(boundaries.len() - 1)];
        for c in &mut self.captions {
            c.start_frame = map(c.start_frame);
            c.end_frame = c.end_frame.map(map);
        }
        macro_rules! spans {
            ($($field:ident),*) => { $(for item in &mut self.$field {
                item.start_frame = map(item.start_frame);
                item.end_frame = map(item.end_frame);
            })* };
        }
        spans!(
            zoom_tweens,
            tilt_tweens,
            size_tweens,
            highlight_tweens,
            background_tweens,
            keystrokes,
            cards
        );
        for track in [&mut self.cursor_positions, &mut self.auto_pan] {
            *track = track
                .iter()
                .enumerate()
                .flat_map(|(i, &p)| std::iter::repeat_n(p, map(i + 1) - map(i)))
                .collect();
        }
    }

    pub(crate) fn mask_text(&mut self, pattern: &regex::Regex) {
        let mask = |s: &mut String| *s = pattern.replace_all(s, "[redacted]").into_owned();
        for c in &mut self.captions {
            mask(&mut c.text);
        }
        for c in &mut self.cards {
            mask(&mut c.title);
            if let Some(s) = &mut c.subtitle {
                mask(s);
            }
        }
        // Individual key labels could reconstruct a masked command.
        self.keystrokes.clear();
    }

    /// An edited track replaces the corresponding captured cues.
    pub fn replace_tracks(&mut self, camera: bool, captions: bool) {
        if camera {
            self.zoom_initial = ZoomSpec::default();
            self.zoom_tweens.clear();
            self.auto_pan.clear();
        }
        if captions {
            self.captions.clear();
        }
    }

    pub fn set_animated_background(&mut self, enabled: bool) {
        self.animated_background = enabled;
    }

    pub(crate) fn set_auto_pan(&mut self, pan: Vec<(f32, f32)>) {
        self.auto_pan = pan;
    }

    pub fn set_cursor_positions(&mut self, positions: Vec<(f32, f32)>) {
        self.cursor_positions = positions;
    }

    pub fn push_card(
        &mut self,
        start_frame: usize,
        duration_frames: usize,
        title: String,
        subtitle: Option<String>,
    ) {
        self.cards.push(CardEntry {
            start_frame,
            end_frame: start_frame + duration_frames.max(1),
            title,
            subtitle,
        });
    }

    pub fn push_background(
        &mut self,
        start_frame: usize,
        duration_frames: usize,
        target: Option<String>,
        easing: Easing,
    ) {
        let from = self.background_tweens.last().and_then(|tw| tw.to.clone());
        self.background_tweens.push(Tween {
            start_frame,
            end_frame: start_frame + duration_frames,
            from,
            to: target,
            easing,
        });
    }

    fn current_zoom(&self, frame: usize) -> ZoomSpec {
        let Some(last) = self.zoom_tweens.last() else {
            return self.zoom_initial;
        };
        let t = zoom_progress(last, frame);
        ZoomSpec {
            scale: lerp(last.from.scale, last.to.scale, t),
            focus: if t >= 0.5 {
                last.to.focus
            } else {
                last.from.focus
            },
        }
    }

    fn current_tilt(&self, frame: usize) -> TiltAngles {
        let Some(last) = self.tilt_tweens.last() else {
            return self.tilt_initial;
        };
        let t = tween_progress(frame, last.start_frame, last.end_frame, last.easing);
        last.from.lerp(last.to, t)
    }

    fn current_size(&self, frame: usize) -> (f32, f32) {
        let Some(last) = self.size_tweens.last() else {
            return self.size_initial;
        };
        let t = tween_progress(frame, last.start_frame, last.end_frame, last.easing);
        (
            lerp(last.from.0, last.to.0, t),
            lerp(last.from.1, last.to.1, t),
        )
    }

    pub(crate) fn insert_focus(&mut self, start: usize, hold: usize, row: u16) {
        let end = start + hold;
        let original = self
            .zoom_tweens
            .iter()
            .rev()
            .find(|tw| tw.start_frame <= start)
            .map_or(self.zoom_initial, |tw| tw.to);
        let target = ZoomSpec {
            scale: 1.45,
            focus: ZoomFocus::Row(row),
        };
        let duration = hold / 5;
        self.zoom_tweens
            .retain(|tw| tw.start_frame < start || tw.start_frame >= end);
        for (frame, from, to) in [
            (start, original, target),
            (end - duration, target, original),
        ] {
            self.zoom_tweens.push(Tween {
                start_frame: frame,
                end_frame: frame + duration,
                from,
                to,
                easing: Easing::Linear,
            });
        }
        self.zoom_tweens.sort_by_key(|tw| tw.start_frame);
    }

    pub fn push_zoom(
        &mut self,
        frame: usize,
        duration_frames: usize,
        to: ZoomSpec,
        easing: Easing,
    ) {
        let from = self.current_zoom(frame);
        self.zoom_tweens.push(Tween {
            start_frame: frame,
            end_frame: frame + duration_frames,
            from,
            to,
            easing,
        });
    }

    pub fn push_tilt(
        &mut self,
        frame: usize,
        duration_frames: usize,
        to: TiltAngles,
        easing: Easing,
    ) {
        let from = self.current_tilt(frame);
        self.tilt_tweens.push(Tween {
            start_frame: frame,
            end_frame: frame + duration_frames,
            from,
            to,
            easing,
        });
    }

    pub fn push_resize(
        &mut self,
        frame: usize,
        duration_frames: usize,
        to: (f32, f32),
        easing: Easing,
    ) {
        let from = self.current_size(frame);
        self.size_tweens.push(Tween {
            start_frame: frame,
            end_frame: frame + duration_frames,
            from,
            to,
            easing,
        });
    }

    pub fn push_highlight(
        &mut self,
        frame: usize,
        duration_frames: usize,
        to: HighlightSpec,
        easing: Easing,
    ) {
        let from = self
            .highlight_tweens
            .last()
            .map(|tw| tw.to)
            .unwrap_or(self.highlight_initial);
        self.highlight_tweens.push(Tween {
            start_frame: frame,
            end_frame: frame + duration_frames,
            from,
            to,
            easing,
        });
    }

    pub fn push_keystroke(&mut self, frame: usize, label: String) {
        let hold = ((self.fps as f32) * 1.1).round().max(1.0) as usize;
        self.keystrokes.push(KeystrokeEntry {
            start_frame: frame,
            end_frame: frame + hold,
            label,
        });
    }

    /// Return `(start_secs, end_secs, text)` spans for all captions (used for SRT/VTT/chapters).
    pub fn caption_spans(
        &self,
        total_frames: usize,
        playback_speed: f32,
    ) -> Vec<(f64, f64, String)> {
        let rate = (self.fps as f64) * (playback_speed.max(0.01) as f64);
        self.captions
            .iter()
            .filter_map(|c| {
                let end_f = c.end_frame.unwrap_or(total_frames).min(total_frames);
                if end_f <= c.start_frame {
                    return None;
                }
                Some((
                    c.start_frame as f64 / rate,
                    end_f as f64 / rate,
                    c.text.clone(),
                ))
            })
            .collect()
    }

    pub fn push_caption(&mut self, frame: usize, text: String, duration_frames: Option<usize>) {
        // Close any still-open previous caption at `frame`.
        if let Some(prev) = self.captions.last_mut()
            && prev.end_frame.is_none_or(|e| e > frame)
        {
            prev.end_frame = Some(frame);
        }
        if !text.is_empty() {
            self.captions.push(CaptionEntry {
                start_frame: frame,
                end_frame: duration_frames.map(|d| frame + d),
                text,
            });
        }
    }

    pub fn evaluate(&self, frame: usize) -> FrameEffects {
        // Zoom
        let (zoom_scale, zoom_focus_from, zoom_focus_to, zoom_focus_t) =
            if let Some(tw) = active_tween(&self.zoom_tweens, frame) {
                let t = zoom_progress(tw, frame);
                if tw.to.focus == ZoomFocus::Auto
                    && let Some(&(x, y)) = self.auto_pan.get(frame)
                {
                    // Ease the zoom about a stable anchor. Both renderers take a
                    // viewport center, so map the anchor through the current crop.
                    let scale = lerp(tw.from.scale, tw.to.scale, t);
                    let center = |pan: f32| (0.5 + pan * (scale - 1.)) / scale;
                    let focus = ZoomFocus::Point(center(x), center(y));
                    (scale, focus, focus, 1.)
                } else {
                    (
                        lerp(tw.from.scale, tw.to.scale, t),
                        tw.from.focus,
                        tw.to.focus,
                        t.clamp(0., 1.),
                    )
                }
            } else {
                (
                    self.zoom_initial.scale,
                    self.zoom_initial.focus,
                    self.zoom_initial.focus,
                    1.0,
                )
            };

        // Tilt
        let tilt = if let Some(tw) = active_tween(&self.tilt_tweens, frame) {
            let t = tween_progress(frame, tw.start_frame, tw.end_frame, tw.easing);
            tw.from.lerp(tw.to, t)
        } else {
            self.tilt_initial
        };

        // Window size
        let size = if let Some(tw) = active_tween(&self.size_tweens, frame) {
            let t = tween_progress(frame, tw.start_frame, tw.end_frame, tw.easing);
            (lerp(tw.from.0, tw.to.0, t), lerp(tw.from.1, tw.to.1, t))
        } else {
            self.size_initial
        };
        let window_size = if (size.0 - self.size_initial.0).abs() > 0.5
            || (size.1 - self.size_initial.1).abs() > 0.5
        {
            Some(size)
        } else {
            None
        };

        // Caption (with ~180ms fade in / fade out)
        let fade = ((self.fps as f32) * 0.18).round().max(1.0) as usize;
        let mut caption: Option<(String, f32)> = None;
        for entry in self.captions.iter().rev() {
            if frame < entry.start_frame {
                continue;
            }
            let alpha_in = if entry.start_frame == 0 {
                1.0
            } else {
                ((frame - entry.start_frame) as f32 / fade as f32).clamp(0.0, 1.0)
            };
            let alpha_out = match entry.end_frame {
                None => 1.0,
                Some(end) if frame < end => 1.0,
                Some(end) => {
                    let elapsed = frame - end;
                    if elapsed >= fade {
                        0.0
                    } else {
                        1.0 - (elapsed as f32 / fade as f32)
                    }
                }
            };
            let alpha = alpha_in.min(alpha_out);
            if alpha > 0.005 {
                caption = Some((entry.text.clone(), Easing::EaseOut.apply(alpha)));
                break;
            }
        }

        // Row spotlight / highlight
        let highlight = if let Some(tw) = active_tween(&self.highlight_tweens, frame) {
            let t = tween_progress(frame, tw.start_frame, tw.end_frame, tw.easing);
            match (tw.from, tw.to) {
                (HighlightSpec::None, HighlightSpec::None) => None,
                (HighlightSpec::None, HighlightSpec::Rows { start, end }) => {
                    if t > 0.005 {
                        Some((start as f32, end as f32, t))
                    } else {
                        None
                    }
                }
                (HighlightSpec::Rows { start, end }, HighlightSpec::None) => {
                    let a = 1.0 - t;
                    if a > 0.005 {
                        Some((start as f32, end as f32, a))
                    } else {
                        None
                    }
                }
                (
                    HighlightSpec::Rows { start: s0, end: e0 },
                    HighlightSpec::Rows { start: s1, end: e1 },
                ) => Some((
                    lerp(s0 as f32, s1 as f32, t),
                    lerp(e0 as f32, e1 as f32, t),
                    1.0,
                )),
            }
        } else {
            match self.highlight_initial {
                HighlightSpec::None => None,
                HighlightSpec::Rows { start, end } => Some((start as f32, end as f32, 1.0)),
            }
        };

        // Keystroke HUD badges (keep up to 4 most recent active keycaps)
        let key_fade = ((self.fps as f32) * 0.25).round().max(1.0) as usize;
        let mut keystrokes: Vec<(String, f32)> = self
            .keystrokes
            .iter()
            .filter(|k| frame >= k.start_frame && frame < k.end_frame + key_fade)
            .map(|k| {
                let alpha = if frame < k.end_frame {
                    1.0
                } else {
                    1.0 - ((frame - k.end_frame) as f32 / key_fade as f32)
                };
                (
                    k.label.clone(),
                    Easing::EaseOut.apply(alpha.clamp(0.0, 1.0)),
                )
            })
            .collect();
        if keystrokes.len() > 4 {
            keystrokes.drain(0..(keystrokes.len() - 4));
        }

        // Full-canvas title/outro card overlay (with ~250ms fade in/out)
        let card_fade = ((self.fps as f32) * 0.25).round().max(1.0) as usize;
        let mut card: Option<CardState> = None;
        for c in self.cards.iter().rev() {
            if frame < c.start_frame || frame >= c.end_frame {
                continue;
            }
            let a_in = if c.start_frame == 0 {
                1.0
            } else {
                ((frame - c.start_frame) as f32 / card_fade as f32).clamp(0.0, 1.0)
            };
            let a_out = ((c.end_frame - frame) as f32 / card_fade as f32).clamp(0.0, 1.0);
            let alpha = Easing::EaseInOut.apply(a_in.min(a_out));
            if alpha > 0.005 {
                card = Some(CardState {
                    title: c.title.clone(),
                    subtitle: c.subtitle.clone(),
                    alpha,
                });
                break;
            }
        }

        let bg_phase = if self.animated_background {
            (frame as f32 / self.fps.max(1) as f32) * 0.9
        } else {
            0.0
        };

        let background = active_tween(&self.background_tweens, frame).and_then(|tw| {
            let progress =
                tween_progress(frame, tw.start_frame, tw.end_frame, tw.easing).clamp(0.0, 1.0);
            if tw.to.is_none() && progress >= 0.999 {
                None
            } else {
                Some(BackgroundTransition {
                    from: tw.from.clone(),
                    to: tw.to.clone(),
                    progress,
                })
            }
        });

        let cursor_pos = self.cursor_positions.get(frame).copied();

        FrameEffects {
            zoom_scale,
            zoom_focus_from,
            zoom_focus_to,
            zoom_focus_t,
            tilt,
            window_size,
            caption,
            highlight,
            keystrokes,
            card,
            bg_phase,
            background,
            cursor_pos,
        }
    }
}

fn zoom_progress(tw: &Tween<ZoomSpec>, frame: usize) -> f32 {
    let t = tween_progress(frame, tw.start_frame, tw.end_frame, tw.easing);
    if tw.to.focus == ZoomFocus::Auto {
        (1. - (std::f32::consts::PI * t).cos()) / 2.
    } else {
        t
    }
}

fn active_tween<T>(tweens: &[Tween<T>], frame: usize) -> Option<&Tween<T>> {
    tweens.iter().rev().find(|tw| frame >= tw.start_frame)
}

fn tween_progress(frame: usize, start: usize, end: usize, easing: Easing) -> f32 {
    if end <= start || frame >= end {
        return 1.0;
    }
    if frame <= start {
        return 0.0;
    }
    let t = (frame - start) as f32 / (end - start) as f32;
    easing.apply(t)
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_zoom_specs() {
        assert_eq!(
            ZoomSpec::parse("1.5").unwrap(),
            ZoomSpec {
                scale: 1.5,
                focus: ZoomFocus::Center
            }
        );
        assert_eq!(
            ZoomSpec::parse("1.8 cursor").unwrap(),
            ZoomSpec {
                scale: 1.8,
                focus: ZoomFocus::Cursor
            }
        );
        assert_eq!(
            ZoomSpec::parse("2 25% 75%").unwrap(),
            ZoomSpec {
                scale: 2.0,
                focus: ZoomFocus::Point(0.25, 0.75)
            }
        );
        assert_eq!(
            ZoomSpec::parse("1.4 row 12").unwrap(),
            ZoomSpec {
                scale: 1.4,
                focus: ZoomFocus::Row(12)
            }
        );
        assert_eq!(ZoomSpec::parse("reset").unwrap(), ZoomSpec::default());
        assert!(ZoomSpec::parse("0.1").is_err());
        assert!(ZoomSpec::parse("9.0").is_err());
    }

    #[test]
    fn parses_tilt_and_resize() {
        assert_eq!(
            TiltAngles::parse("8 -12 2").unwrap(),
            TiltAngles {
                pitch: 8.0,
                yaw: -12.0,
                roll: 2.0
            }
        );
        assert_eq!(TiltAngles::parse("reset").unwrap(), TiltAngles::default());
        assert!(TiltAngles::parse("80 0").is_err());

        assert_eq!(
            ResizeTarget::parse("800x500").unwrap(),
            ResizeTarget::Size {
                width: 800,
                height: 500
            }
        );
        assert_eq!(
            ResizeTarget::parse("800 500").unwrap(),
            ResizeTarget::Size {
                width: 800,
                height: 500
            }
        );
        assert_eq!(ResizeTarget::parse("reset").unwrap(), ResizeTarget::Reset);
        assert!(ResizeTarget::parse("50 50").is_err());
    }

    #[test]
    fn timeline_interpolates_smoothly() {
        let mut tl = Timeline::new(
            50,
            ZoomSpec::default(),
            TiltAngles::default(),
            (1000.0, 600.0),
            None,
            HighlightSpec::None,
        );
        tl.push_zoom(
            10,
            20,
            ZoomSpec {
                scale: 2.0,
                focus: ZoomFocus::Cursor,
            },
            Easing::Linear,
        );
        tl.push_tilt(
            10,
            20,
            TiltAngles {
                pitch: 10.0,
                yaw: -20.0,
                roll: 0.0,
            },
            Easing::Linear,
        );
        tl.push_caption(10, "Hello".into(), Some(30));

        assert!(tl.evaluate(0).is_identity());
        let mid = tl.evaluate(20);
        assert!((mid.zoom_scale - 1.5).abs() < 1e-3);
        assert!((mid.tilt.pitch - 5.0).abs() < 1e-3);
        assert!((mid.tilt.yaw - (-10.0)).abs() < 1e-3);
        assert_eq!(mid.caption.as_ref().unwrap().0, "Hello");
        assert!(mid.caption.as_ref().unwrap().1 > 0.9);

        let end = tl.evaluate(30);
        assert!((end.zoom_scale - 2.0).abs() < 1e-3);
        assert!((end.tilt.pitch - 10.0).abs() < 1e-3);
        // After caption expires + fade out
        assert!(tl.evaluate(60).caption.is_none());

        // Caption spans export
        let spans = tl.caption_spans(100, 1.0);
        assert_eq!(spans.len(), 1);
        assert!((spans[0].0 - 0.2).abs() < 1e-3);
        assert!((spans[0].1 - 0.8).abs() < 1e-3);
    }

    #[test]
    fn parses_highlight_and_keystrokes() {
        assert_eq!(
            HighlightSpec::parse("row 4..8").unwrap(),
            HighlightSpec::Rows { start: 4, end: 8 }
        );
        assert_eq!(
            HighlightSpec::parse("row 3").unwrap(),
            HighlightSpec::Rows { start: 3, end: 3 }
        );
        assert_eq!(HighlightSpec::parse("reset").unwrap(), HighlightSpec::None);

        let mut tl = Timeline::new(
            20,
            ZoomSpec::default(),
            TiltAngles::default(),
            (800.0, 400.0),
            None,
            HighlightSpec::None,
        );
        tl.push_highlight(
            5,
            10,
            HighlightSpec::Rows { start: 2, end: 5 },
            Easing::Linear,
        );
        tl.push_keystroke(5, "Ctrl+R".into());
        let fx = tl.evaluate(10);
        assert!(fx.highlight.is_some());
        assert_eq!(fx.keystrokes.len(), 1);
        assert_eq!(fx.keystrokes[0].0, "Ctrl+R");
    }

    #[test]
    fn background_transitions_interpolate_and_reset() {
        let mut tl = Timeline::new(
            50,
            ZoomSpec::default(),
            TiltAngles::default(),
            (1000.0, 600.0),
            None,
            HighlightSpec::None,
        );
        tl.push_background(10, 20, Some("sunset".into()), Easing::Linear);
        tl.push_background(40, 10, Some("aurora".into()), Easing::Linear);
        tl.push_background(60, 10, None, Easing::Linear);

        assert!(tl.evaluate(0).is_identity());
        let mid1 = tl.evaluate(20);
        assert!(!mid1.is_identity());
        assert_eq!(
            mid1.background,
            Some(BackgroundTransition {
                from: None,
                to: Some("sunset".into()),
                progress: 0.5,
            })
        );
        let mid2 = tl.evaluate(45);
        assert_eq!(
            mid2.background,
            Some(BackgroundTransition {
                from: Some("sunset".into()),
                to: Some("aurora".into()),
                progress: 0.5,
            })
        );
        let mid_reset = tl.evaluate(65);
        assert_eq!(
            mid_reset.background,
            Some(BackgroundTransition {
                from: Some("aurora".into()),
                to: None,
                progress: 0.5,
            })
        );
        assert!(tl.evaluate(70).is_identity());
        assert_ne!(mid1.cache_key(), mid2.cache_key());
    }
}
