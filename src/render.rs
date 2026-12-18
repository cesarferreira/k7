//! Turns a terminal screen into pixels: background, device, window chrome,
//! then cells. Everything static is drawn once into `base`.

use crate::background::{Background, PRESETS};
use crate::effects::{CaptionPosition, CornerPosition, FrameEffects, TiltAngles, ZoomFocus};
use crate::font::{Fonts, Variant};
use crate::frame::{Align, Buttons, Frame, Side};
use crate::settings::{Device, Settings};
use crate::theme::{Rgba, Theme};
use anyhow::{Context, Result, anyhow, bail};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};
use tiny_skia::{FillRule, Mask, Paint, PathBuilder, Pixmap, PixmapPaint, Rect, Stroke, Transform};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Bounds {
    fn inset(self, d: f32) -> Self {
        Self {
            x: self.x + d,
            y: self.y + d,
            w: self.w - 2.0 * d,
            h: self.h - 2.0 * d,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Layout {
    pub width: u32,
    pub height: u32,
    /// Device screen area (whole canvas without a device).
    #[allow(dead_code)]
    pub screen: Bounds,
    pub window: Bounds,
    pub bar_height: f32,
    pub radius: f32,
    pub term_x: f32,
    pub term_y: f32,
    pub cell_w: f32,
    pub cell_h: f32,
    pub baseline: f32,
    pub cols: u16,
    pub rows: u16,
}

#[derive(Clone)]
pub(crate) enum Watermark {
    Text(String),
    Image(Pixmap),
}

#[derive(Clone)]
pub struct Renderer {
    pub layout: Layout,
    base: Pixmap,
    bg_layer: Pixmap,
    background_spec: Option<Background>,
    base_dir: PathBuf,
    bg_cache: Arc<RwLock<HashMap<String, Pixmap>>>,
    screen_mask: Option<Mask>,
    notch: Option<Bounds>,
    frame: Frame,
    title: String,
    padding: f32,
    has_margin: bool,
    window_opacity: f32,
    backdrop_blur: f32,
    ligatures: bool,
    caption_position: CaptionPosition,
    caption_size: f32,
    caption_color: Rgba,
    caption_bg: Rgba,
    keystrokes_position: CornerPosition,
    watermark: Option<Watermark>,
    watermark_position: CornerPosition,
    watermark_opacity: f32,
    fonts: Fonts,
    theme: Theme,
    gamma: [u8; 256],
}

struct Device_ {
    screen: Bounds,
    screen_radius: f32,
    notch: Option<Bounds>,
}

fn rrect(b: Bounds, r: f32) -> tiny_skia::Path {
    let r = r.min(b.w / 2.0).min(b.h / 2.0).max(0.0);
    let (x, y, w, h) = (b.x, b.y, b.w, b.h);
    let k = 0.4477 * r; // cubic approximation of a quarter circle
    let mut p = PathBuilder::new();
    p.move_to(x + r, y);
    p.line_to(x + w - r, y);
    p.cubic_to(x + w - k, y, x + w, y + k, x + w, y + r);
    p.line_to(x + w, y + h - r);
    p.cubic_to(x + w, y + h - k, x + w - k, y + h, x + w - r, y + h);
    p.line_to(x + r, y + h);
    p.cubic_to(x + k, y + h, x, y + h - k, x, y + h - r);
    p.line_to(x, y + r);
    p.cubic_to(x, y + k, x + k, y, x + r, y);
    p.close();
    p.finish().expect("non-empty path")
}

fn paint(c: Rgba) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color(c.skia());
    p.anti_alias = true;
    p
}

fn fill(pm: &mut Pixmap, path: &tiny_skia::Path, c: Rgba, mask: Option<&Mask>) {
    pm.fill_path(
        path,
        &paint(c),
        FillRule::Winding,
        Transform::identity(),
        mask,
    );
}

fn stroke(pm: &mut Pixmap, path: &tiny_skia::Path, c: Rgba, width: f32) {
    let s = Stroke {
        width,
        ..Default::default()
    };
    pm.stroke_path(path, &paint(c), &s, Transform::identity(), None);
}

fn fill_bounds(pm: &mut Pixmap, b: Bounds, c: Rgba, mask: Option<&Mask>) {
    if let Some(r) = Rect::from_xywh(b.x, b.y, b.w, b.h) {
        pm.fill_rect(r, &paint(c), Transform::identity(), mask);
    }
}

fn path_mask(w: u32, h: u32, path: &tiny_skia::Path) -> Mask {
    let mut m = Mask::new(w, h).expect("valid size");
    m.fill_path(path, FillRule::Winding, true, Transform::identity());
    m
}

/// Blend a straight-alpha color into a premultiplied pixel.
#[inline]
fn blend(px: &mut [u8], c: Rgba, a: u32) {
    let a = a * c.3 as u32 / 255;
    if a == 0 {
        return;
    }
    let ia = 255 - a;
    px[0] = ((c.0 as u32 * a + px[0] as u32 * ia) / 255) as u8;
    px[1] = ((c.1 as u32 * a + px[1] as u32 * ia) / 255) as u8;
    px[2] = ((c.2 as u32 * a + px[2] as u32 * ia) / 255) as u8;
    px[3] = ((255 * a + px[3] as u32 * ia) / 255) as u8;
}

fn fill_px(pm: &mut Pixmap, x0: i32, y0: i32, x1: i32, y1: i32, c: Rgba) {
    let (w, h) = (pm.width() as i32, pm.height() as i32);
    let (x0, x1, y0, y1) = (
        x0.clamp(0, w),
        x1.clamp(0, w),
        y0.clamp(0, h),
        y1.clamp(0, h),
    );
    let data = pm.data_mut();
    for y in y0..y1 {
        for x in x0..x1 {
            let i = ((y * w + x) * 4) as usize;
            blend(&mut data[i..i + 4], c, 255);
        }
    }
}

/// Three-pass box blur (≈ gaussian) on a single-channel buffer.
fn blur(buf: &mut [f32], w: usize, h: usize, radius: f32) {
    let r = ((radius / 3.0).round() as usize).max(1);
    let mut tmp = vec![0f32; buf.len()];
    for _ in 0..3 {
        for y in 0..h {
            box_line(&buf[y * w..(y + 1) * w], &mut tmp[y * w..(y + 1) * w], r);
        }
        let mut col = vec![0f32; h];
        let mut out = vec![0f32; h];
        for x in 0..w {
            for y in 0..h {
                col[y] = tmp[y * w + x];
            }
            box_line(&col, &mut out, r);
            for y in 0..h {
                buf[y * w + x] = out[y];
            }
        }
    }
}

fn box_line(src: &[f32], dst: &mut [f32], r: usize) {
    let n = src.len();
    let win = (2 * r + 1) as f32;
    let at = |i: isize| {
        if i < 0 || i as usize >= n {
            0.0
        } else {
            src[i as usize]
        }
    };
    let mut sum: f32 = (-(r as isize)..=r as isize).map(at).sum();
    for (i, d) in dst.iter_mut().enumerate().take(n) {
        *d = sum / win;
        sum += at(i as isize + r as isize + 1) - at(i as isize - r as isize);
    }
}

impl Renderer {
    pub fn new(s: &Settings, base_dir: &Path) -> Result<Self> {
        let mut frame = Frame::load(&s.frame, base_dir)?;
        if let Some(r) = s.border_radius {
            frame.radius = r;
        }
        if let Some(b) = s.window_bar_size {
            frame.bar_height = b;
        }
        let background = match (&s.background, s.device) {
            (Some(b), _) => Some(Background::parse(b, base_dir)?),
            (None, Device::Macbook | Device::Iphone | Device::Ipad | Device::Browser) => {
                Some(Background::Preset(&PRESETS[0]))
            }
            (None, Device::None) => None,
        };
        let mut fonts = Fonts::new(&s.font_family, s.font_size)?;
        let cell_w = (fonts.advance + s.letter_spacing).max(1.0);
        let text_h = fonts.ascent - fonts.descent;
        let cell_h = (text_h * s.line_height).round().max(1.0);
        let bar_h = frame.bar_height as f32;
        let pad = s.padding as f32;
        let decorated =
            background.is_some() || s.device != Device::None || frame.radius > 0.0 || frame.shadow;

        // When Columns or Rows are specified, derive the pixel dimensions from
        // the font metrics, padding, window bar, and margin.
        let est_margin = s
            .margin
            .map(|m| m as f32)
            .unwrap_or(if decorated { 48.0 } else { 0.0 });
        let even = |px: f32| {
            let v = px.ceil() as u32;
            v + (v % 2)
        };
        let w = match s.columns {
            Some(c) => even(c as f32 * cell_w + 2.0 * pad + 2.0 * est_margin),
            None => s.width,
        };
        let h = match s.rows {
            Some(r) => even(r as f32 * cell_h + bar_h + 2.0 * pad + 2.0 * est_margin),
            None => s.height,
        };
        if w < 100 || h < 60 {
            bail!("output too small ({w}x{h})");
        }

        let mut base = Pixmap::new(w, h).ok_or_else(|| anyhow!("invalid size {w}x{h}"))?;
        let device = match s.device {
            Device::Macbook => {
                base.fill(s.backdrop.skia());
                Some(draw_macbook(&mut base))
            }
            Device::Iphone => {
                base.fill(s.backdrop.skia());
                Some(draw_iphone(&mut base))
            }
            Device::Ipad => {
                base.fill(s.backdrop.skia());
                Some(draw_ipad(&mut base))
            }
            Device::Browser => {
                base.fill(s.backdrop.skia());
                Some(draw_browser(&mut base, &mut fonts, &s.title))
            }
            Device::None => None,
        };
        let screen = device.as_ref().map(|d| d.screen).unwrap_or(Bounds {
            x: 0.0,
            y: 0.0,
            w: w as f32,
            h: h as f32,
        });

        // Background (or backdrop) fills the screen area.
        let bg_pm = match &background {
            Some(b) => b.render(screen.w.round() as u32, screen.h.round() as u32)?,
            None => {
                let mut p =
                    Pixmap::new(screen.w.round() as u32, screen.h.round() as u32).expect("size");
                p.fill(
                    if frame.radius > 0.0 || frame.shadow {
                        s.backdrop
                    } else {
                        s.theme.bg
                    }
                    .skia(),
                );
                p
            }
        };
        let screen_mask = device
            .as_ref()
            .map(|d| path_mask(w, h, &rrect(screen, d.screen_radius)));
        base.draw_pixmap(
            screen.x.round() as i32,
            screen.y.round() as i32,
            bg_pm.as_ref(),
            &PixmapPaint::default(),
            Transform::identity(),
            screen_mask.as_ref(),
        );

        let margin = s.margin.map(|m| m as f32).unwrap_or(if decorated {
            if s.columns.is_some() || s.rows.is_some() {
                est_margin
            } else {
                (screen.w.min(screen.h) * 0.08).round().max(24.0)
            }
        } else {
            0.0
        });
        let mut window = screen.inset(margin);
        if let Some(notch) = device.as_ref().and_then(|d| d.notch) {
            // Keep the window clear of the notch.
            let min_y = notch.y + notch.h + 8.0;
            if window.y < min_y {
                window.h -= min_y - window.y;
                window.y = min_y;
            }
        }
        let radius = frame.radius;
        let term_w = window.w - 2.0 * pad;
        let term_h = window.h - bar_h - 2.0 * pad;
        let cols = (term_w / cell_w).floor();
        let rows = (term_h / cell_h).floor();
        if cols < 10.0 || rows < 2.0 {
            bail!(
                "terminal area is only {cols}x{rows} cells; increase Width/Height or reduce FontSize/Padding/Margin"
            );
        }
        // Anchor the grid to the window's inner top-left padding so text stays
        // rigidly attached to the window during live resizes.
        let term_x = (window.x + pad).round();
        let term_y = (window.y + bar_h + pad).round();
        let layout = Layout {
            width: w,
            height: h,
            screen,
            window,
            bar_height: bar_h,
            radius,
            term_x,
            term_y,
            cell_w,
            cell_h,
            baseline: ((cell_h - text_h) / 2.0 + fonts.ascent).round(),
            cols: cols as u16,
            rows: rows as u16,
        };

        let gamma = std::array::from_fn(|i| ((i as f32 / 255.0).powf(0.8) * 255.0).round() as u8);
        let bg_layer = base.clone();
        let notch = device.and_then(|d| d.notch);
        let has_margin = margin > 0.0;
        let watermark = match &s.watermark {
            None => None,
            Some(wm) => {
                let candidate = base_dir.join(wm);
                if candidate.is_file() {
                    let img = image::open(&candidate)
                        .with_context(|| format!("loading watermark {}", candidate.display()))?
                        .into_rgba8();
                    let (iw, ih) = img.dimensions();
                    let max_dim = (w.min(h) as f32 * 0.14).max(24.0);
                    let scale = (max_dim / iw.max(ih) as f32).min(1.0);
                    let tw = (iw as f32 * scale).round().max(1.0) as u32;
                    let th = (ih as f32 * scale).round().max(1.0) as u32;
                    let resized = image::imageops::resize(
                        &img,
                        tw,
                        th,
                        image::imageops::FilterType::Lanczos3,
                    );
                    let mut pm = Pixmap::new(tw, th).ok_or_else(|| anyhow!("watermark size"))?;
                    for (dst, src) in pm
                        .data_mut()
                        .as_chunks_mut::<4>()
                        .0
                        .iter_mut()
                        .zip(resized.pixels())
                    {
                        let a = (src[3] as f32 * s.watermark_opacity).round() as u8;
                        let af = a as f32 / 255.0;
                        dst[0] = (src[0] as f32 * af).round() as u8;
                        dst[1] = (src[1] as f32 * af).round() as u8;
                        dst[2] = (src[2] as f32 * af).round() as u8;
                        dst[3] = a;
                    }
                    Some(Watermark::Image(pm))
                } else {
                    Some(Watermark::Text(wm.clone()))
                }
            }
        };

        let mut r = Self {
            layout: layout.clone(),
            base,
            bg_layer,
            background_spec: background,
            base_dir: base_dir.to_path_buf(),
            bg_cache: Arc::new(RwLock::new(HashMap::new())),
            screen_mask,
            notch,
            frame,
            title: s.title.clone(),
            padding: pad,
            has_margin,
            window_opacity: s.window_opacity,
            backdrop_blur: s.backdrop_blur,
            ligatures: s.ligatures,
            caption_position: s.caption_position,
            caption_size: s.caption_size,
            caption_color: s.caption_color,
            caption_bg: s.caption_background,
            keystrokes_position: s.keystrokes_position,
            watermark,
            watermark_position: s.watermark_position,
            watermark_opacity: s.watermark_opacity,
            fonts,
            theme: s.theme.clone(),
            gamma,
        };
        let mut base = std::mem::replace(&mut r.base, Pixmap::new(1, 1).expect("1x1"));
        r.draw_window(&mut base, &layout, has_margin)?;
        if let Some(notch) = r.notch {
            draw_notch(&mut base, notch);
        }
        r.base = base;
        Ok(r)
    }

    pub fn font_name(&self) -> &str {
        self.fonts.family_name()
    }

    pub fn theme(&self) -> &Theme {
        &self.theme
    }

    pub fn frame(&self) -> &Frame {
        &self.frame
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    /// Clamp a requested Resize window size to fit within the screen area.
    pub fn clamp_window_size(&self, w: f32, h: f32) -> (f32, f32) {
        let s = self.layout.screen;
        let max_h = if let Some(n) = self.notch {
            let min_y = n.y + n.h + 8.0;
            (s.y + s.h - min_y).max(100.0)
        } else {
            s.h
        };
        (w.clamp(160.0, s.w), h.clamp(100.0, max_h))
    }

    /// Compute terminal `(cols, rows)` for a given window pixel size.
    pub fn cells_for_window(&self, win_w: f32, win_h: f32) -> Result<(u16, u16)> {
        let term_w = win_w - 2.0 * self.padding;
        let term_h = win_h - self.layout.bar_height - 2.0 * self.padding;
        let cols = (term_w / self.layout.cell_w).floor();
        let rows = (term_h / self.layout.cell_h).floor();
        if cols < 10.0 || rows < 2.0 {
            bail!(
                "resized terminal area is only {cols}x{rows} cells (minimum 10x2); increase Resize dimensions or reduce FontSize/Padding"
            );
        }
        Ok((cols as u16, rows as u16))
    }

    pub(crate) fn watermark(&self) -> Option<&Watermark> {
        self.watermark.as_ref()
    }
    pub(crate) fn notch(&self) -> Option<Bounds> {
        self.notch
    }
    pub(crate) fn background(&self) -> Option<&Background> {
        self.background_spec.as_ref()
    }
    pub(crate) fn image_background(&self) -> Option<&Pixmap> {
        matches!(self.background_spec, Some(Background::Image(_))).then_some(&self.bg_layer)
    }

    pub(crate) fn layout_for_window(&self, win_w: f32, win_h: f32) -> Layout {
        let (w, h) = self.clamp_window_size(win_w, win_h);
        let s = self.layout.screen;
        let top_y = self
            .notch
            .map(|n| (n.y + n.h + 8.0).max(s.y))
            .unwrap_or(s.y);
        let avail_h = (s.y + s.h - top_y).max(h);
        let x = (s.x + (s.w - w) / 2.0).round();
        let y = (top_y + (avail_h - h) / 2.0).round();
        let window = Bounds { x, y, w, h };
        let term_w = (w - 2.0 * self.padding).max(self.layout.cell_w);
        let term_h = (h - self.layout.bar_height - 2.0 * self.padding).max(self.layout.cell_h);
        let cols = (term_w / self.layout.cell_w).floor().max(1.0);
        let rows = (term_h / self.layout.cell_h).floor().max(1.0);
        let term_x = (window.x + self.padding).round();
        let term_y = (window.y + self.layout.bar_height + self.padding).round();
        Layout {
            window,
            term_x,
            term_y,
            cols: cols as u16,
            rows: rows as u16,
            ..self.layout.clone()
        }
    }

    fn draw_window(&mut self, pm: &mut Pixmap, l: &Layout, draw_shadow: bool) -> Result<()> {
        let f = self.frame.clone();
        let title = self.title.clone();
        let win = l.window;
        let body = rrect(win, l.radius);
        let col = |s: &Option<String>| s.as_deref().map(Rgba::parse).transpose();

        if f.shadow && draw_shadow {
            let (w, h) = (pm.width() as usize, pm.height() as usize);
            let shifted = Bounds {
                y: win.y + f.shadow_offset_y,
                ..win
            };
            let mask = path_mask(w as u32, h as u32, &rrect(shifted, l.radius));
            let mut buf: Vec<f32> = mask.data().iter().map(|&v| v as f32 / 255.0).collect();
            blur(&mut buf, w, h, f.shadow_blur);
            let sc = Rgba::parse(&f.shadow_color)?;
            let data = pm.data_mut();
            for (i, a) in buf.iter().enumerate() {
                blend(&mut data[i * 4..i * 4 + 4], sc, (a * 255.0) as u32);
            }
        }

        let win_alpha = (self.window_opacity.clamp(0.0, 1.0) * 255.0).round() as u8;
        if self.backdrop_blur > 0.0 && win_alpha < 255 {
            blur_backdrop_in_region(pm, win, l.radius, self.backdrop_blur);
        }
        fill(pm, &body, self.theme.bg.with_alpha(win_alpha), None);
        if l.bar_height > 0.0
            && let Some(bc) = col(&f.bar_color)?
        {
            let mask = path_mask(pm.width(), pm.height(), &body);
            let bar_a = ((bc.3 as f32) * self.window_opacity.clamp(0.0, 1.0)).round() as u8;
            fill_bounds(
                pm,
                Bounds {
                    h: l.bar_height,
                    ..win
                },
                bc.with_alpha(bar_a),
                Some(&mask),
            );
        }
        if l.bar_height > 0.0
            && let Some(sep) = col(&f.bar_separator)?
        {
            fill_bounds(
                pm,
                Bounds {
                    y: win.y + l.bar_height - 1.0,
                    h: 1.0,
                    ..win
                },
                sep,
                None,
            );
        }
        if f.border_width > 0.0 {
            if let Some(bc) = col(&f.border_color)? {
                let bw = f.border_width;
                stroke(
                    pm,
                    &rrect(win.inset(bw / 2.0), (l.radius - bw / 2.0).max(0.0)),
                    bc,
                    bw,
                );
            }
            if let Some(hc) = col(&f.highlight_color)? {
                let d = f.border_width + 0.5;
                stroke(pm, &rrect(win.inset(d), (l.radius - d).max(0.0)), hc, 1.0);
            }
        }
        if l.bar_height <= 0.0 {
            return Ok(());
        }

        let title_color =
            col(&f.title_color)?.unwrap_or_else(|| self.theme.fg.mix(self.theme.bg, 0.15));
        let cy = win.y + l.bar_height / 2.0;
        let d = f.button_size;
        let edge = (l.bar_height - d) / 2.0;
        let edge = edge.clamp(12.0, 20.0);
        let n_buttons = 3.0;
        let (buttons_w, slot) = match f.buttons {
            Buttons::None => (0.0, 0.0),
            Buttons::Windows => (l.bar_height * 1.3 * n_buttons, l.bar_height * 1.3),
            _ => (
                d * n_buttons + f.button_gap * (n_buttons - 1.0),
                d + f.button_gap,
            ),
        };
        let bx = match f.buttons_side {
            Side::Left => win.x + edge,
            Side::Right => {
                if f.buttons == Buttons::Windows {
                    win.x + win.w - buttons_w
                } else {
                    win.x + win.w - edge - buttons_w
                }
            }
        };
        let glyph_c = title_color;
        match f.buttons {
            Buttons::None => {}
            Buttons::Traffic | Buttons::Rings => {
                let colors = [
                    Rgba(0xff, 0x5f, 0x57, 255),
                    Rgba(0xfe, 0xbc, 0x2e, 255),
                    Rgba(0x28, 0xc8, 0x40, 255),
                ];
                for (i, c) in colors.iter().enumerate() {
                    let x = bx + i as f32 * slot + d / 2.0;
                    if f.buttons == Buttons::Traffic {
                        let circle = PathBuilder::from_circle(x, cy, d / 2.0).expect("circle");
                        fill(pm, &circle, *c, None);
                        let ring = PathBuilder::from_circle(x, cy, d / 2.0 - 0.5).expect("circle");
                        stroke(
                            pm,
                            &ring,
                            c.mix(Rgba(0, 0, 0, 255), 0.18).with_alpha(160),
                            1.0,
                        );
                    } else {
                        let ring = PathBuilder::from_circle(x, cy, d / 2.0 - 0.75).expect("circle");
                        stroke(pm, &ring, *c, 1.5);
                    }
                }
            }
            Buttons::Gnome => {
                for i in 0..3 {
                    let x = bx + i as f32 * slot + d / 2.0;
                    let circle = PathBuilder::from_circle(x, cy, d / 2.0).expect("circle");
                    fill(pm, &circle, Rgba(255, 255, 255, 30), None);
                    draw_control(pm, i, x, cy, d * 0.22, glyph_c, 1.3);
                }
            }
            Buttons::Windows => {
                for i in 0..3 {
                    let x = bx + i as f32 * slot + slot / 2.0;
                    draw_control(pm, i, x, cy, d / 2.0, glyph_c, 1.0);
                }
            }
        }

        if !title.is_empty() {
            let font = self.fonts.ui_font(f.title_bold);
            let size = f.title_size;
            let tw: f32 = title
                .chars()
                .map(|c| font.metrics(c, size).advance_width)
                .sum();
            let x = match (f.title_align, f.buttons_side) {
                (Align::Center, _) => win.x + (win.w - tw) / 2.0,
                (Align::Left, Side::Left) if f.buttons != Buttons::None => bx + buttons_w + 18.0,
                (Align::Left, _) => win.x + edge,
            };
            let lm = font
                .horizontal_line_metrics(size)
                .ok_or_else(|| anyhow!("ui font metrics"))?;
            let baseline = cy + (lm.ascent + lm.descent) / 2.0;
            let mut pen = x;
            for c in title.chars() {
                let (m, cov) = font.rasterize(c, size);
                let gx = (pen + m.xmin as f32).round() as i32;
                let gy = (baseline - (m.ymin + m.height as i32) as f32).round() as i32;
                self.blit(pm, gx, gy, m.width, m.height, &cov, title_color);
                pen += m.advance_width;
            }
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn blit(&self, pm: &mut Pixmap, x: i32, y: i32, w: usize, h: usize, cov: &[u8], c: Rgba) {
        let (pw, ph) = (pm.width() as i32, pm.height() as i32);
        let data = pm.data_mut();
        for gy in 0..h as i32 {
            let py = y + gy;
            if py < 0 || py >= ph {
                continue;
            }
            for gx in 0..w as i32 {
                let px = x + gx;
                if px < 0 || px >= pw {
                    continue;
                }
                let a = cov[(gy as usize) * w + gx as usize];
                if a == 0 {
                    continue;
                }
                let i = ((py * pw + px) * 4) as usize;
                blend(&mut data[i..i + 4], c, self.gamma[a as usize] as u32);
            }
        }
    }

    fn bg_layer_for(&self, spec: Option<&str>) -> Pixmap {
        let Some(name) = spec else {
            return self.bg_layer.clone();
        };
        if let Ok(cache) = self.bg_cache.read()
            && let Some(pm) = cache.get(name)
        {
            return pm.clone();
        }
        let s = self.layout.screen;
        let rendered = Background::parse(name, &self.base_dir)
            .and_then(|bg| bg.render(s.w.round() as u32, s.h.round() as u32))
            .map(|bg_pm| {
                let mut canvas = self.bg_layer.clone();
                canvas.draw_pixmap(
                    s.x.round() as i32,
                    s.y.round() as i32,
                    bg_pm.as_ref(),
                    &PixmapPaint::default(),
                    Transform::identity(),
                    self.screen_mask.as_ref(),
                );
                canvas
            })
            .unwrap_or_else(|_| self.bg_layer.clone());
        if let Ok(mut cache) = self.bg_cache.write() {
            cache.insert(name.to_string(), rendered.clone());
        }
        rendered
    }

    fn resolve_background(&self, fx: &FrameEffects) -> Option<Pixmap> {
        if let Some(tr) = &fx.background {
            let p = tr.progress.clamp(0.0, 1.0);
            if p <= 1e-3 {
                return Some(self.bg_layer_for(tr.from.as_deref()));
            }
            if p >= 1.0 - 1e-3 {
                return Some(self.bg_layer_for(tr.to.as_deref()));
            }
            let mut canvas = self.bg_layer_for(tr.from.as_deref());
            let target = self.bg_layer_for(tr.to.as_deref());
            canvas.draw_pixmap(
                0,
                0,
                target.as_ref(),
                &PixmapPaint {
                    opacity: p,
                    ..Default::default()
                },
                Transform::identity(),
                None,
            );
            return Some(canvas);
        }
        if fx.bg_phase.abs() >= 1e-3
            && let Some(bg) = &self.background_spec
        {
            let s = self.layout.screen;
            return bg
                .render_animated(s.w.round() as u32, s.h.round() as u32, fx.bg_phase)
                .ok()
                .map(|bg_pm| {
                    let mut canvas = self.bg_layer.clone();
                    canvas.draw_pixmap(
                        s.x.round() as i32,
                        s.y.round() as i32,
                        bg_pm.as_ref(),
                        &PixmapPaint::default(),
                        Transform::identity(),
                        self.screen_mask.as_ref(),
                    );
                    canvas
                });
        }
        None
    }

    /// Render one terminal frame without visual effects.
    #[cfg(test)]
    pub fn render(&mut self, screen: &vt100::Screen, cursor_on: bool) -> Pixmap {
        self.render_with_effects(screen, cursor_on, &FrameEffects::default())
    }

    /// Render one terminal frame with Zoom, 3D Tilt, Resize, Caption, Card,
    /// AnimatedBackground, and SmoothCursor effects.
    pub fn render_with_effects(
        &mut self,
        screen: &vt100::Screen,
        cursor_on: bool,
        fx: &FrameEffects,
    ) -> Pixmap {
        if fx.is_identity() {
            let mut pm = self.base.clone();
            let l = self.layout.clone();
            self.draw_cells(&mut pm, &l, screen, cursor_on, None);
            self.draw_watermark(&mut pm);
            return pm;
        }

        let active_layout = match fx.window_size {
            Some((w, h)) => self.layout_for_window(w, h),
            None => self.layout.clone(),
        };

        let dynamic_bg = self.resolve_background(fx);

        let mut pm = if !fx.tilt.is_zero() {
            let win = active_layout.window;
            let ow = win.w.ceil().max(1.0) as u32;
            let oh = win.h.ceil().max(1.0) as u32;
            let mut win_pm = Pixmap::new(ow, oh).expect("offscreen window");
            let local = Layout {
                width: ow,
                height: oh,
                screen: Bounds {
                    x: 0.0,
                    y: 0.0,
                    w: win.w,
                    h: win.h,
                },
                window: Bounds {
                    x: 0.0,
                    y: 0.0,
                    w: win.w,
                    h: win.h,
                },
                term_x: active_layout.term_x - win.x,
                term_y: active_layout.term_y - win.y,
                ..active_layout.clone()
            };
            let _ = self.draw_window(&mut win_pm, &local, false);
            self.draw_cells(&mut win_pm, &local, screen, cursor_on, fx.cursor_pos);
            if let Some((sr, er, alpha)) = fx.highlight {
                self.draw_highlight(&mut win_pm, &local, sr, er, alpha);
            }
            let mut canvas = dynamic_bg.unwrap_or_else(|| self.bg_layer.clone());
            self.composite_tilted(&mut canvas, &win_pm, win, fx.tilt);
            if let Some(notch) = self.notch {
                draw_notch(&mut canvas, notch);
            }
            canvas
        } else if fx.window_size.is_some() || dynamic_bg.is_some() {
            let mut canvas = dynamic_bg.unwrap_or_else(|| self.bg_layer.clone());
            let has_room = self.has_margin
                || active_layout.window.w < active_layout.screen.w - 1.0
                || active_layout.window.h < active_layout.screen.h - 1.0;
            let _ = self.draw_window(&mut canvas, &active_layout, has_room);
            self.draw_cells(
                &mut canvas,
                &active_layout,
                screen,
                cursor_on,
                fx.cursor_pos,
            );
            if let Some((sr, er, alpha)) = fx.highlight {
                self.draw_highlight(&mut canvas, &active_layout, sr, er, alpha);
            }
            if let Some(notch) = self.notch {
                draw_notch(&mut canvas, notch);
            }
            canvas
        } else {
            let mut canvas = self.base.clone();
            self.draw_cells(
                &mut canvas,
                &active_layout,
                screen,
                cursor_on,
                fx.cursor_pos,
            );
            if let Some((sr, er, alpha)) = fx.highlight {
                self.draw_highlight(&mut canvas, &active_layout, sr, er, alpha);
            }
            canvas
        };

        if (fx.zoom_scale - 1.0).abs() >= 1e-3 {
            let p0 = resolve_focus(fx.zoom_focus_from, &active_layout, screen);
            let p1 = resolve_focus(fx.zoom_focus_to, &active_layout, screen);
            let t = fx.zoom_focus_t.clamp(0.0, 1.0);
            let cx = p0.0 + (p1.0 - p0.0) * t;
            let cy = p0.1 + (p1.1 - p0.1) * t;
            pm = apply_zoom(&pm, fx.zoom_scale, cx, cy);
        }

        if let Some((text, alpha)) = &fx.caption
            && !text.is_empty()
            && *alpha > 0.005
        {
            self.draw_caption(&mut pm, text, *alpha);
        }

        if !fx.keystrokes.is_empty() {
            self.draw_keystrokes(&mut pm, &fx.keystrokes);
        }

        self.draw_watermark(&mut pm);

        if let Some(card) = &fx.card
            && card.alpha > 0.005
        {
            self.draw_card(&mut pm, card);
        }

        pm
    }

    fn draw_cells(
        &mut self,
        pm: &mut Pixmap,
        l: &Layout,
        screen: &vt100::Screen,
        cursor_on: bool,
        smooth_cursor: Option<(f32, f32)>,
    ) {
        let (rows, cols) = screen.size();
        let rows = rows.get().min(l.rows);
        let cols = cols.get().min(l.cols);
        let (crow, ccol) = screen.cursor_position();
        let show_cursor = cursor_on && !screen.hide_cursor();
        let use_smooth = show_cursor && smooth_cursor.is_some();
        let x_at = |c: u16| (l.term_x + c as f32 * l.cell_w).round() as i32;

        for row in 0..rows {
            let y0 = (l.term_y + row as f32 * l.cell_h).round() as i32;
            let y1 = (l.term_y + (row + 1) as f32 * l.cell_h).round() as i32;
            let mut col = 0u16;
            while col < cols {
                let Some(cell) = screen.cell(row, col) else {
                    col += 1;
                    continue;
                };
                if cell.is_wide_continuation() {
                    col += 1;
                    continue;
                }
                let span = if cell.is_wide() { 2 } else { 1 };
                let (x0, x1) = (x_at(col), x_at(col + span));
                let mut fgc = cell.fgcolor();
                if cell.bold()
                    && let vt100::Color::Idx(i @ 0..=7) = fgc
                {
                    fgc = vt100::Color::Idx(i + 8);
                }
                let mut fg = self.theme.color(fgc, true);
                let mut bg = self.theme.color(cell.bgcolor(), false);
                if cell.inverse() {
                    std::mem::swap(&mut fg, &mut bg);
                }
                if cell.dim() {
                    fg = fg.mix(bg, 0.45);
                }
                let is_cursor = show_cursor && !use_smooth && row == crow && col == ccol;
                let style = screen.cursor_style();
                use vt100::CursorStyle as CS;
                let block =
                    is_cursor && matches!(style, CS::Default | CS::BlinkBlock | CS::SteadyBlock);
                if block {
                    bg = self.theme.cursor;
                    fg = self.theme.bg;
                }
                if bg != self.theme.bg {
                    fill_px(pm, x0, y0, x1, y1, bg);
                }

                // Try 3-char or 2-char OpenType coding ligatures (e.g. ->, =>, !=, ===)
                if self.ligatures
                    && !is_cursor
                    && span == 1
                    && cell.has_contents()
                    && let Some(ch0) = cell.contents().chars().next()
                    && cell.contents().len() == 1
                    && is_ligature_starter(ch0)
                {
                    let variant = Variant {
                        bold: cell.bold(),
                        italic: cell.italic(),
                    };
                    let mut matched = 0u16;
                    for len in [3u16, 2u16] {
                        if col + len > cols {
                            continue;
                        }
                        let mut seq = String::with_capacity(len as usize);
                        let mut same_style = true;
                        for k in 0..len {
                            let Some(nc) = screen.cell(row, col + k) else {
                                same_style = false;
                                break;
                            };
                            if !nc.has_contents()
                                || nc.is_wide()
                                || nc.is_wide_continuation()
                                || nc.contents().len() != 1
                                || nc.fgcolor() != cell.fgcolor()
                                || nc.bgcolor() != cell.bgcolor()
                                || nc.bold() != cell.bold()
                                || nc.italic() != cell.italic()
                                || nc.inverse() != cell.inverse()
                                || (show_cursor && !use_smooth && row == crow && col + k == ccol)
                            {
                                same_style = false;
                                break;
                            }
                            seq.push_str(nc.contents());
                        }
                        if same_style
                            && is_common_ligature(&seq)
                            && let Some(g) = self.fonts.ligature(&seq, variant)
                        {
                            let gx = x0 + g.left;
                            let gy = y0 + l.baseline as i32 + g.top;
                            self.blit(pm, gx, gy, g.width, g.height, &g.coverage, fg);
                            matched = len;
                            break;
                        }
                    }
                    if matched > 0 {
                        col += matched;
                        continue;
                    }
                }

                if cell.has_contents() {
                    let text = cell.contents();
                    let variant = Variant {
                        bold: cell.bold(),
                        italic: cell.italic(),
                    };
                    for ch in text.chars() {
                        if !self.draw_special(pm, ch, x0, y0, x1, y1, fg) {
                            self.draw_char(pm, ch, variant, x0, y0, fg);
                        }
                    }
                }
                if cell.underline() {
                    let t = (self.fonts.size / 14.0).round().max(1.0) as i32;
                    let uy = y0 + l.baseline as i32 + t + 1;
                    fill_px(pm, x0, uy, x1, uy + t, fg);
                }
                if is_cursor && !block {
                    let t = (self.fonts.size / 11.0).round().max(2.0) as i32;
                    match style {
                        CS::BlinkUnderline | CS::SteadyUnderline => {
                            fill_px(pm, x0, y1 - t, x1, y1, self.theme.cursor)
                        }
                        _ => fill_px(pm, x0, y0, x0 + t, y1, self.theme.cursor),
                    }
                }
                col += span;
            }
        }

        // Smoothly interpolated cursor overlay
        if let Some((sr, sc)) = smooth_cursor
            && show_cursor
        {
            let cx = l.term_x + sc * l.cell_w;
            let cy = l.term_y + sr * l.cell_h;
            let style = screen.cursor_style();
            use vt100::CursorStyle as CS;
            let t = (self.fonts.size / 11.0).round().max(2.0);
            match style {
                CS::Default | CS::BlinkBlock | CS::SteadyBlock => {
                    let b = Bounds {
                        x: cx,
                        y: cy,
                        w: l.cell_w,
                        h: l.cell_h,
                    };
                    fill(pm, &rrect(b, 2.0), self.theme.cursor.with_alpha(180), None);
                }
                CS::BlinkUnderline | CS::SteadyUnderline => {
                    let b = Bounds {
                        x: cx,
                        y: cy + l.cell_h - t,
                        w: l.cell_w,
                        h: t,
                    };
                    fill(pm, &rrect(b, 1.0), self.theme.cursor, None);
                }
                _ => {
                    let b = Bounds {
                        x: cx,
                        y: cy,
                        w: t,
                        h: l.cell_h,
                    };
                    fill(pm, &rrect(b, 1.0), self.theme.cursor, None);
                }
            }
        }
    }

    fn composite_tilted(&self, dst: &mut Pixmap, src: &Pixmap, win: Bounds, tilt: TiltAngles) {
        let (dw, dh) = (dst.width() as i32, dst.height() as i32);
        let (sw, sh) = (src.width() as f32, src.height() as f32);
        let project = projector(win, tilt, dst.width().max(dst.height()));
        let dst_quad = [
            project(win.x, win.y),
            project(win.x + win.w, win.y),
            project(win.x + win.w, win.y + win.h),
            project(win.x, win.y + win.h),
        ];
        let src_quad = [(0.0, 0.0), (win.w, 0.0), (win.w, win.h), (0.0, win.h)];

        // Draw soft perspective drop shadow at half resolution for speed.
        if self.frame.shadow
            && let Ok(sc) = Rgba::parse(&self.frame.shadow_color)
        {
            let sw2 = (dw as u32 / 2).max(1);
            let sh2 = (dh as u32 / 2).max(1);
            let oy = self.frame.shadow_offset_y;
            let ox = -tilt.yaw * 0.6;
            let mut pb = PathBuilder::new();
            pb.move_to((dst_quad[0].0 + ox) * 0.5, (dst_quad[0].1 + oy) * 0.5);
            for &(px, py) in &dst_quad[1..] {
                pb.line_to((px + ox) * 0.5, (py + oy) * 0.5);
            }
            pb.close();
            if let Some(path) = pb.finish() {
                let mask = path_mask(sw2, sh2, &path);
                let mut buf: Vec<f32> = mask.data().iter().map(|&v| v as f32 / 255.0).collect();
                blur(
                    &mut buf,
                    sw2 as usize,
                    sh2 as usize,
                    (self.frame.shadow_blur * 0.5).max(1.0),
                );
                let data = dst.data_mut();
                let sm = self.screen_mask.as_ref().map(|m| m.data());
                for y in 0..dh {
                    let sy_f = (y as f32 * 0.5).clamp(0.0, (sh2 - 1) as f32);
                    let y0 = sy_f.floor() as usize;
                    let y1 = (y0 + 1).min(sh2 as usize - 1);
                    let fy = sy_f - y0 as f32;
                    for x in 0..dw {
                        let sx_f = (x as f32 * 0.5).clamp(0.0, (sw2 - 1) as f32);
                        let x0 = sx_f.floor() as usize;
                        let x1 = (x0 + 1).min(sw2 as usize - 1);
                        let fx = sx_f - x0 as f32;
                        let a00 = buf[y0 * sw2 as usize + x0];
                        let a10 = buf[y0 * sw2 as usize + x1];
                        let a01 = buf[y1 * sw2 as usize + x0];
                        let a11 = buf[y1 * sw2 as usize + x1];
                        let a = (a00 * (1.0 - fx) + a10 * fx) * (1.0 - fy)
                            + (a01 * (1.0 - fx) + a11 * fx) * fy;
                        if a <= 0.002 {
                            continue;
                        }
                        let pi = (y * dw + x) as usize;
                        let mask_a = sm.map(|m| m[pi] as u32).unwrap_or(255);
                        if mask_a == 0 {
                            continue;
                        }
                        let alpha = ((a * 255.0) as u32 * mask_a) / 255;
                        blend(&mut data[pi * 4..pi * 4 + 4], sc, alpha);
                    }
                }
            }
        }

        let Some(h_inv) = solve_homography(dst_quad, src_quad) else {
            return;
        };

        let min_x = dst_quad
            .iter()
            .map(|p| p.0)
            .fold(f32::INFINITY, f32::min)
            .floor()
            .max(0.0) as i32;
        let max_x = dst_quad
            .iter()
            .map(|p| p.0)
            .fold(f32::NEG_INFINITY, f32::max)
            .ceil()
            .min(dw as f32) as i32;
        let min_y = dst_quad
            .iter()
            .map(|p| p.1)
            .fold(f32::INFINITY, f32::min)
            .floor()
            .max(0.0) as i32;
        let max_y = dst_quad
            .iter()
            .map(|p| p.1)
            .fold(f32::NEG_INFINITY, f32::max)
            .ceil()
            .min(dh as f32) as i32;

        let src_data = src.data();
        let src_w = src.width() as i32;
        let src_h = src.height() as i32;
        let dst_data = dst.data_mut();
        let sm = self.screen_mask.as_ref().map(|m| m.data());

        for py in min_y..max_y {
            let y = py as f32 + 0.5;
            for px in min_x..max_x {
                let x = px as f32 + 0.5;
                let denom = h_inv[6] * x + h_inv[7] * y + h_inv[8];
                if denom.abs() < 1e-6 {
                    continue;
                }
                let u = (h_inv[0] * x + h_inv[1] * y + h_inv[2]) / denom - 0.5;
                let v = (h_inv[3] * x + h_inv[4] * y + h_inv[5]) / denom - 0.5;
                if u < -1.0 || u > sw || v < -1.0 || v > sh {
                    continue;
                }
                let mut sp = sample_bilinear_premul(src_data, src_w, src_h, u, v);
                if sp[3] <= 0.5 {
                    continue;
                }
                let pi = (py * dw + px) as usize;
                if let Some(m) = sm {
                    let ma = m[pi] as f32 / 255.0;
                    if ma <= 0.0 {
                        continue;
                    }
                    sp[0] *= ma;
                    sp[1] *= ma;
                    sp[2] *= ma;
                    sp[3] *= ma;
                }
                let di = pi * 4;
                let inv = (255.0 - sp[3]) / 255.0;
                dst_data[di] = (sp[0] + dst_data[di] as f32 * inv).clamp(0.0, 255.0) as u8;
                dst_data[di + 1] = (sp[1] + dst_data[di + 1] as f32 * inv).clamp(0.0, 255.0) as u8;
                dst_data[di + 2] = (sp[2] + dst_data[di + 2] as f32 * inv).clamp(0.0, 255.0) as u8;
                dst_data[di + 3] = (sp[3] + dst_data[di + 3] as f32 * inv).clamp(0.0, 255.0) as u8;
            }
        }
    }

    fn draw_caption(&mut self, pm: &mut Pixmap, text: &str, alpha: f32) {
        let alpha = alpha.clamp(0.0, 1.0);
        let font = self.fonts.ui_font(true);
        let size = self.caption_size;
        let tw: f32 = text
            .chars()
            .map(|c| font.metrics(c, size).advance_width)
            .sum();
        let Some(lm) = font.horizontal_line_metrics(size) else {
            return;
        };
        let text_h = lm.ascent - lm.descent;
        let pad_x = (size * 0.95).round();
        let pad_y = (size * 0.45).round();
        let pill_w = (tw + 2.0 * pad_x).min(pm.width() as f32 - 32.0);
        let pill_h = (text_h + 2.0 * pad_y).round();
        let x = ((pm.width() as f32 - pill_w) / 2.0).round();
        let edge_margin = (pm.height() as f32 * 0.045).clamp(18.0, 44.0).round();
        let y = match self.caption_position {
            CaptionPosition::Bottom => pm.height() as f32 - edge_margin - pill_h,
            CaptionPosition::Top => edge_margin,
        };
        let bounds = Bounds {
            x,
            y,
            w: pill_w,
            h: pill_h,
        };
        let radius = (pill_h / 2.0).min(14.0);
        let pill = rrect(bounds, radius);

        let bg = self
            .caption_bg
            .with_alpha((self.caption_bg.3 as f32 * alpha).round() as u8);
        fill(pm, &pill, bg, None);

        let border = Rgba(255, 255, 255, (48.0 * alpha).round() as u8);
        stroke(
            pm,
            &rrect(bounds.inset(0.5), (radius - 0.5).max(0.0)),
            border,
            1.0,
        );

        let fg = self
            .caption_color
            .with_alpha((self.caption_color.3 as f32 * alpha).round() as u8);
        let baseline = y + pad_y + lm.ascent;
        let mut pen = x + (pill_w - tw) / 2.0;
        let glyphs: Vec<_> = text
            .chars()
            .map(|c| {
                let (m, cov) = font.rasterize(c, size);
                let gx = (pen + m.xmin as f32).round() as i32;
                let gy = (baseline - (m.ymin + m.height as i32) as f32).round() as i32;
                pen += m.advance_width;
                (gx, gy, m.width, m.height, cov)
            })
            .collect();
        for (gx, gy, mw, mh, cov) in glyphs {
            self.blit(pm, gx, gy, mw, mh, &cov, fg);
        }
    }

    /// Dim rows outside `[start_row..=end_row]` and add a crisp left accent bar.
    fn draw_highlight(
        &self,
        pm: &mut Pixmap,
        l: &Layout,
        start_row: f32,
        end_row: f32,
        alpha: f32,
    ) {
        let alpha = alpha.clamp(0.0, 1.0);
        if alpha <= 0.005 {
            return;
        }
        let body_x = l.window.x;
        let body_y = l.window.y + l.bar_height;
        let body_w = l.window.w;
        let body_h = (l.window.h - l.bar_height).max(0.0);
        let focus_y0 = (l.term_y + start_row * l.cell_h - 3.0).max(body_y);
        let focus_y1 = (l.term_y + (end_row + 1.0) * l.cell_h + 3.0).min(body_y + body_h);
        let dim = Rgba(0, 0, 0, (145.0 * alpha).round() as u8);
        let mask = (l.radius > 0.0)
            .then(|| path_mask(pm.width(), pm.height(), &rrect(l.window, l.radius)));

        if focus_y0 > body_y {
            let top = Bounds {
                x: body_x,
                y: body_y,
                w: body_w,
                h: focus_y0 - body_y,
            };
            fill(pm, &rrect(top, 0.0), dim, mask.as_ref());
        }
        if focus_y1 < body_y + body_h {
            let bot = Bounds {
                x: body_x,
                y: focus_y1,
                w: body_w,
                h: (body_y + body_h) - focus_y1,
            };
            fill(pm, &rrect(bot, 0.0), dim, mask.as_ref());
        }
        if focus_y1 > focus_y0 {
            let accent = self.theme.cursor.with_alpha((220.0 * alpha).round() as u8);
            let bar = Bounds {
                x: (l.term_x - 10.0).max(body_x + 4.0),
                y: focus_y0 + 2.0,
                w: 3.5,
                h: (focus_y1 - focus_y0 - 4.0).max(2.0),
            };
            fill(pm, &rrect(bar, 1.75), accent, mask.as_ref());
        }
    }

    /// Draw floating keycap badges for recent keypresses.
    fn draw_keystrokes(&mut self, pm: &mut Pixmap, keys: &[(String, f32)]) {
        let font = self.fonts.ui_font(true);
        let size = 16.0_f32;
        let Some(lm) = font.horizontal_line_metrics(size) else {
            return;
        };
        let text_h = lm.ascent - lm.descent;
        let pad_x = 12.0_f32;
        let pad_y = 7.0_f32;
        let gap = 8.0_f32;
        let pill_h = (text_h + 2.0 * pad_y).round();

        let widths: Vec<f32> = keys
            .iter()
            .map(|(label, _)| {
                let tw: f32 = label
                    .chars()
                    .map(|c| font.metrics(c, size).advance_width)
                    .sum();
                (tw + 2.0 * pad_x).max(pill_h).round()
            })
            .collect();
        let total_w: f32 = widths.iter().sum::<f32>() + gap * (keys.len().saturating_sub(1) as f32);
        let margin = 20.0_f32;
        let mut x = match self.keystrokes_position {
            CornerPosition::BottomRight | CornerPosition::TopRight => {
                (pm.width() as f32 - margin - total_w).max(margin)
            }
            CornerPosition::BottomLeft | CornerPosition::TopLeft => margin,
        };
        let y = match self.keystrokes_position {
            CornerPosition::BottomRight | CornerPosition::BottomLeft => {
                (pm.height() as f32 - margin - pill_h).max(margin)
            }
            CornerPosition::TopRight | CornerPosition::TopLeft => margin,
        };

        for ((label, alpha), pw) in keys.iter().zip(widths) {
            let alpha = alpha.clamp(0.0, 1.0);
            if alpha <= 0.005 {
                x += pw + gap;
                continue;
            }
            let b = Bounds {
                x,
                y,
                w: pw,
                h: pill_h,
            };
            let shadow = Bounds { y: y + 2.0, ..b };
            fill(
                pm,
                &rrect(shadow, 8.0),
                Rgba(0, 0, 0, (90.0 * alpha).round() as u8),
                None,
            );
            fill(
                pm,
                &rrect(b, 8.0),
                Rgba(0x18, 0x1a, 0x24, (225.0 * alpha).round() as u8),
                None,
            );
            stroke(
                pm,
                &rrect(b.inset(0.5), 7.5),
                Rgba(255, 255, 255, (75.0 * alpha).round() as u8),
                1.0,
            );
            let tw: f32 = label
                .chars()
                .map(|c| font.metrics(c, size).advance_width)
                .sum();
            let baseline = y + pad_y + lm.ascent;
            let mut pen = x + (pw - tw) / 2.0;
            let fg = Rgba(0xf4, 0xf6, 0xfc, (255.0 * alpha).round() as u8);
            let glyphs: Vec<_> = label
                .chars()
                .map(|c| {
                    let (m, cov) = font.rasterize(c, size);
                    let gx = (pen + m.xmin as f32).round() as i32;
                    let gy = (baseline - (m.ymin + m.height as i32) as f32).round() as i32;
                    pen += m.advance_width;
                    (gx, gy, m.width, m.height, cov)
                })
                .collect();
            for (gx, gy, mw, mh, cov) in glyphs {
                self.blit(pm, gx, gy, mw, mh, &cov, fg);
            }
            x += pw + gap;
        }
    }

    /// Draw a subtle corner watermark (text or PNG image).
    fn draw_watermark(&mut self, pm: &mut Pixmap) {
        let Some(wm) = &self.watermark else {
            return;
        };
        let margin = 18.0_f32;
        match wm {
            Watermark::Image(img) => {
                let (iw, ih) = (img.width() as f32, img.height() as f32);
                let x = match self.watermark_position {
                    CornerPosition::BottomRight | CornerPosition::TopRight => {
                        pm.width() as f32 - margin - iw
                    }
                    CornerPosition::BottomLeft | CornerPosition::TopLeft => margin,
                };
                let y = match self.watermark_position {
                    CornerPosition::BottomRight | CornerPosition::BottomLeft => {
                        pm.height() as f32 - margin - ih
                    }
                    CornerPosition::TopRight | CornerPosition::TopLeft => margin,
                };
                pm.draw_pixmap(
                    x.round() as i32,
                    y.round() as i32,
                    img.as_ref(),
                    &PixmapPaint::default(),
                    Transform::identity(),
                    None,
                );
            }
            Watermark::Text(text) => {
                let text = text.clone();
                let font = self.fonts.ui_font(true);
                let size = 14.0_f32;
                let Some(lm) = font.horizontal_line_metrics(size) else {
                    return;
                };
                let tw: f32 = text
                    .chars()
                    .map(|c| font.metrics(c, size).advance_width)
                    .sum();
                let th = lm.ascent - lm.descent;
                let x = match self.watermark_position {
                    CornerPosition::BottomRight | CornerPosition::TopRight => {
                        pm.width() as f32 - margin - tw
                    }
                    CornerPosition::BottomLeft | CornerPosition::TopLeft => margin,
                };
                let y = match self.watermark_position {
                    CornerPosition::BottomRight | CornerPosition::BottomLeft => {
                        pm.height() as f32 - margin - th
                    }
                    CornerPosition::TopRight | CornerPosition::TopLeft => margin,
                };
                let alpha = (255.0 * self.watermark_opacity).round() as u8;
                let shadow = Rgba(0, 0, 0, (alpha as f32 * 0.55).round() as u8);
                let fg = Rgba(255, 255, 255, alpha);
                let baseline = y + lm.ascent;
                let mut pen = x;
                let glyphs: Vec<_> = text
                    .chars()
                    .map(|c| {
                        let (m, cov) = font.rasterize(c, size);
                        let gx = (pen + m.xmin as f32).round() as i32;
                        let gy = (baseline - (m.ymin + m.height as i32) as f32).round() as i32;
                        pen += m.advance_width;
                        (gx, gy, m.width, m.height, cov)
                    })
                    .collect();
                for (gx, gy, mw, mh, cov) in glyphs {
                    self.blit(pm, gx + 1, gy + 1, mw, mh, &cov, shadow);
                    self.blit(pm, gx, gy, mw, mh, &cov, fg);
                }
            }
        }
    }

    fn draw_card(&mut self, pm: &mut Pixmap, card: &crate::effects::CardState) {
        let alpha = card.alpha.clamp(0.0, 1.0);
        let (pw, ph) = (pm.width() as f32, pm.height() as f32);
        let bg = self.theme.bg.with_alpha((235.0 * alpha).round() as u8);
        fill(
            pm,
            &rrect(
                Bounds {
                    x: 0.0,
                    y: 0.0,
                    w: pw,
                    h: ph,
                },
                0.0,
            ),
            bg,
            None,
        );
        let title_size = (ph * 0.075).clamp(24.0, 56.0);
        let sub_size = (title_size * 0.52).clamp(14.0, 28.0);
        let font_bold = self.fonts.ui_font(true);
        let font_reg = self.fonts.ui_font(false);
        let title_w: f32 = card
            .title
            .chars()
            .map(|c| font_bold.metrics(c, title_size).advance_width)
            .sum();
        let lm_t = font_bold.horizontal_line_metrics(title_size);
        let title_h = lm_t.map(|m| m.ascent - m.descent).unwrap_or(title_size);
        let has_sub = card.subtitle.as_deref().is_some_and(|s| !s.is_empty());
        let cy = if has_sub { ph * 0.45 } else { ph * 0.5 };
        let fg = self.theme.fg.with_alpha((255.0 * alpha).round() as u8);
        let accent = self.theme.cursor.with_alpha((230.0 * alpha).round() as u8);

        // Centered title
        let mut pen = (pw - title_w) / 2.0;
        let baseline = cy + title_h * 0.3;
        for c in card.title.chars() {
            let (m, cov) = font_bold.rasterize(c, title_size);
            let gx = (pen + m.xmin as f32).round() as i32;
            let gy = (baseline - (m.ymin + m.height as i32) as f32).round() as i32;
            self.blit(pm, gx, gy, m.width, m.height, &cov, fg);
            pen += m.advance_width;
        }

        // Subtle accent rule
        let rule_w = (title_w * 0.45).clamp(60.0, 220.0);
        let rule_y = baseline + title_size * 0.35;
        fill(
            pm,
            &rrect(
                Bounds {
                    x: (pw - rule_w) / 2.0,
                    y: rule_y,
                    w: rule_w,
                    h: 3.0,
                },
                1.5,
            ),
            accent,
            None,
        );

        // Optional subtitle
        if let Some(sub) = &card.subtitle
            && !sub.is_empty()
        {
            let sub_w: f32 = sub
                .chars()
                .map(|c| font_reg.metrics(c, sub_size).advance_width)
                .sum();
            let sub_fg = self
                .theme
                .fg
                .mix(self.theme.bg, 0.3)
                .with_alpha((230.0 * alpha).round() as u8);
            let mut spen = (pw - sub_w) / 2.0;
            let sbase = rule_y + sub_size * 1.55;
            for c in sub.chars() {
                let (m, cov) = font_reg.rasterize(c, sub_size);
                let gx = (spen + m.xmin as f32).round() as i32;
                let gy = (sbase - (m.ymin + m.height as i32) as f32).round() as i32;
                self.blit(pm, gx, gy, m.width, m.height, &cov, sub_fg);
                spen += m.advance_width;
            }
        }
    }

    fn blit_rgba(&self, pm: &mut Pixmap, x: i32, y: i32, w: usize, h: usize, rgba: &[u8]) {
        let (pw, ph) = (pm.width() as i32, pm.height() as i32);
        let data = pm.data_mut();
        for gy in 0..h as i32 {
            let py = y + gy;
            if py < 0 || py >= ph {
                continue;
            }
            for gx in 0..w as i32 {
                let px = x + gx;
                if px < 0 || px >= pw {
                    continue;
                }
                let si = ((gy as usize) * w + gx as usize) * 4;
                if si + 3 >= rgba.len() {
                    continue;
                }
                let a = rgba[si + 3] as u32;
                if a == 0 {
                    continue;
                }
                let c = Rgba(rgba[si], rgba[si + 1], rgba[si + 2], 255);
                let di = ((py * pw + px) * 4) as usize;
                blend(&mut data[di..di + 4], c, a);
            }
        }
    }

    fn draw_char(&mut self, pm: &mut Pixmap, ch: char, v: Variant, x0: i32, y0: i32, fg: Rgba) {
        let g = self.fonts.glyph(ch, v);
        if g.width == 0 {
            return;
        }
        let gx = x0 + g.left;
        let gy = y0 + self.layout.baseline as i32 + g.top;
        if let Some(rgba) = &g.color_rgba {
            self.blit_rgba(pm, gx, gy, g.width, g.height, rgba);
        } else {
            self.blit(pm, gx, gy, g.width, g.height, &g.coverage, fg);
        }
    }

    /// Pixel-perfect box drawing and block elements so TUIs connect cleanly
    /// regardless of line height. Returns false if `ch` isn't handled.
    #[allow(clippy::too_many_arguments)]
    fn draw_special(
        &self,
        pm: &mut Pixmap,
        ch: char,
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
        fg: Rgba,
    ) -> bool {
        let t = (self.fonts.size / 16.0).round().max(1.0) as i32;
        let (w, h) = (x1 - x0, y1 - y0);
        let cx = x0 + (w - t) / 2;
        let cy = y0 + (h - t) / 2;
        // up, right, down, left: 0 none, 1 light, 2 heavy
        let arms: Option<[u8; 4]> = match ch {
            '─' => Some([0, 1, 0, 1]),
            '━' => Some([0, 2, 0, 2]),
            '│' => Some([1, 0, 1, 0]),
            '┃' => Some([2, 0, 2, 0]),
            '┌' => Some([0, 1, 1, 0]),
            '┐' => Some([0, 0, 1, 1]),
            '└' => Some([1, 1, 0, 0]),
            '┘' => Some([1, 0, 0, 1]),
            '┏' => Some([0, 2, 2, 0]),
            '┓' => Some([0, 0, 2, 2]),
            '┗' => Some([2, 2, 0, 0]),
            '┛' => Some([2, 0, 0, 2]),
            '├' => Some([1, 1, 1, 0]),
            '┤' => Some([1, 0, 1, 1]),
            '┬' => Some([0, 1, 1, 1]),
            '┴' => Some([1, 1, 0, 1]),
            '┼' => Some([1, 1, 1, 1]),
            '┣' => Some([2, 2, 2, 0]),
            '┫' => Some([2, 0, 2, 2]),
            '┳' => Some([0, 2, 2, 2]),
            '┻' => Some([2, 2, 0, 2]),
            '╋' => Some([2, 2, 2, 2]),
            '╴' => Some([0, 0, 0, 1]),
            '╵' => Some([1, 0, 0, 0]),
            '╶' => Some([0, 1, 0, 0]),
            '╷' => Some([0, 0, 1, 0]),
            _ => None,
        };
        if let Some([u, r, d, lft]) = arms {
            let th = |k: u8| if k == 2 { t * 2 } else { t };
            let hy = |k: u8| y0 + (h - th(k)) / 2;
            let vx = |k: u8| x0 + (w - th(k)) / 2;
            let ext = |k: u8| th(k.max(1)) / 2 + t;
            if u > 0 {
                fill_px(pm, vx(u), y0, vx(u) + th(u), cy + ext(r.max(lft)), fg);
            }
            if d > 0 {
                fill_px(pm, vx(d), cy - ext(r.max(lft)) + t, vx(d) + th(d), y1, fg);
            }
            if lft > 0 {
                fill_px(pm, x0, hy(lft), cx + ext(u.max(d)), hy(lft) + th(lft), fg);
            }
            if r > 0 {
                fill_px(pm, cx - ext(u.max(d)) + t, hy(r), x1, hy(r) + th(r), fg);
            }
            return true;
        }
        // Rounded corners.
        if let Some((dx, dy)) = match ch {
            '╭' => Some((1, 1)),
            '╮' => Some((-1, 1)),
            '╰' => Some((1, -1)),
            '╯' => Some((-1, -1)),
            _ => None,
        } {
            let fx = cx as f32 + t as f32 / 2.0;
            let fy = cy as f32 + t as f32 / 2.0;
            let ex = if dx > 0 { x1 as f32 } else { x0 as f32 };
            let ey = if dy > 0 { y1 as f32 } else { y0 as f32 };
            let r = (w.min(h) as f32 / 2.0)
                .min((ex - fx).abs())
                .min((ey - fy).abs());
            let mut p = PathBuilder::new();
            p.move_to(ex, fy);
            p.line_to(fx + dx as f32 * r, fy);
            p.quad_to(fx, fy, fx, fy + dy as f32 * r);
            p.line_to(fx, ey);
            if let Some(path) = p.finish() {
                let s = Stroke {
                    width: t as f32,
                    ..Default::default()
                };
                pm.stroke_path(&path, &paint(fg), &s, Transform::identity(), None);
            }
            return true;
        }
        let frac = |n: i32, d: i32, total: i32| (total * n + d / 2) / d;
        match ch {
            '█' => fill_px(pm, x0, y0, x1, y1, fg),
            '▀' => fill_px(pm, x0, y0, x1, y0 + h / 2, fg),
            '▌' => fill_px(pm, x0, y0, x0 + w / 2, y1, fg),
            '▐' => fill_px(pm, x0 + w / 2, y0, x1, y1, fg),
            '▁'..='▇' => {
                let n = ch as i32 - '▀' as i32; // ▁ = 1/8 … ▇ = 7/8
                fill_px(pm, x0, y1 - frac(n, 8, h), x1, y1, fg)
            }
            '▉'..='▏' => {
                let n = '▐' as i32 - ch as i32; // ▉ = 7/8 … ▏ = 1/8
                fill_px(pm, x0, y0, x0 + frac(n, 8, w), y1, fg)
            }
            '░' => fill_px(pm, x0, y0, x1, y1, fg.with_alpha(64)),
            '▒' => fill_px(pm, x0, y0, x1, y1, fg.with_alpha(128)),
            '▓' => fill_px(pm, x0, y0, x1, y1, fg.with_alpha(192)),
            _ => return false,
        }
        true
    }
}

fn draw_notch(pm: &mut Pixmap, notch: Bounds) {
    // Floating pill (iPhone Dynamic Island) vs top-attached MacBook notch.
    if notch.y > 40.0 && notch.w < 140.0 && notch.h >= 12.0 {
        fill(
            pm,
            &rrect(notch, notch.h / 2.0),
            Rgba(0x0b, 0x0b, 0x0d, 255),
            None,
        );
        return;
    }
    let mut p = PathBuilder::new();
    let rr = notch.h * 0.45;
    p.move_to(notch.x, notch.y);
    p.line_to(notch.x + notch.w, notch.y);
    p.line_to(notch.x + notch.w, notch.y + notch.h - rr);
    p.quad_to(
        notch.x + notch.w,
        notch.y + notch.h,
        notch.x + notch.w - rr,
        notch.y + notch.h,
    );
    p.line_to(notch.x + rr, notch.y + notch.h);
    p.quad_to(notch.x, notch.y + notch.h, notch.x, notch.y + notch.h - rr);
    p.close();
    fill(pm, &p.finish().expect("notch"), Rgba(5, 5, 6, 255), None);
}

/// Project absolute window coordinates using the same camera for raster and vector output.
pub(crate) fn projector(
    win: Bounds,
    tilt: TiltAngles,
    canvas_size: u32,
) -> impl Fn(f32, f32) -> (f32, f32) {
    let cx = win.x + win.w / 2.;
    let cy = win.y + win.h / 2.;
    let dist = 1.8 * canvas_size as f32;
    let rx = tilt.pitch.to_radians();
    let ry = tilt.yaw.to_radians();
    let rz = tilt.roll.to_radians();
    let (sx, cxr) = rx.sin_cos();
    let (sy, cyr) = ry.sin_cos();
    let (sz, czr) = rz.sin_cos();

    move |x, y| {
        let (lx, ly) = (x - cx, y - cy);
        // Apply Ry(yaw), then Rx(pitch), then Rz(roll).
        let x1 = lx * cyr;
        let y1 = ly;
        let z1 = -lx * sy;

        let x2 = x1;
        let y2 = y1 * cxr - z1 * sx;
        let z2 = y1 * sx + z1 * cxr;

        let x3 = x2 * czr - y2 * sz;
        let y3 = x2 * sz + y2 * czr;
        let z3 = z2;

        let scale = dist / (dist - z3).max(dist * 0.25);
        (cx + x3 * scale, cy + y3 * scale)
    }
}

pub(crate) fn resolve_focus(focus: ZoomFocus, l: &Layout, screen: &vt100::Screen) -> (f32, f32) {
    match focus {
        ZoomFocus::Center => (l.width as f32 / 2.0, l.height as f32 / 2.0),
        ZoomFocus::Cursor | ZoomFocus::Auto => {
            let (crow, ccol) = screen.cursor_position();
            (
                l.term_x + (ccol as f32 + 0.5) * l.cell_w,
                l.term_y + (crow as f32 + 0.5) * l.cell_h,
            )
        }
        ZoomFocus::Point(px, py) => (px * l.width as f32, py * l.height as f32),
        ZoomFocus::Row(row) => (
            l.width as f32 / 2.0,
            l.term_y + (row as f32 + 0.5) * l.cell_h,
        ),
    }
}

/// Bilinearly resample `src` zoomed by `scale` around `(cx, cy)`.
fn apply_zoom(src: &Pixmap, scale: f32, cx: f32, cy: f32) -> Pixmap {
    let (w, h) = (src.width(), src.height());
    let (wf, hf) = (w as f32, h as f32);
    let vw = wf / scale;
    let vh = hf / scale;
    let mut vx = cx - vw / 2.0;
    let mut vy = cy - vh / 2.0;
    if scale >= 1.0 {
        vx = vx.clamp(0.0, (wf - vw).max(0.0));
        vy = vy.clamp(0.0, (hf - vh).max(0.0));
    }
    let mut out = Pixmap::new(w, h).expect("zoom pixmap");
    let src_data = src.data();
    let dst_data = out.data_mut();
    let (sw, sh) = (w as i32, h as i32);
    let inv_scale = 1.0 / scale;
    for py in 0..sh {
        let sy = vy + (py as f32 + 0.5) * inv_scale - 0.5;
        for px in 0..sw {
            let sx = vx + (px as f32 + 0.5) * inv_scale - 0.5;
            let sp = sample_bilinear_clamped(src_data, sw, sh, sx, sy);
            let di = ((py * sw + px) * 4) as usize;
            dst_data[di] = sp[0];
            dst_data[di + 1] = sp[1];
            dst_data[di + 2] = sp[2];
            dst_data[di + 3] = sp[3];
        }
    }
    out
}

/// Bilinear sample of premultiplied RGBA; out-of-bounds pixels are transparent `(0,0,0,0)`
/// so tilted quad edges anti-alias cleanly.
fn sample_bilinear_premul(data: &[u8], w: i32, h: i32, u: f32, v: f32) -> [f32; 4] {
    let x0 = u.floor() as i32;
    let y0 = v.floor() as i32;
    let fx = u - x0 as f32;
    let fy = v - y0 as f32;
    let at = |x: i32, y: i32| -> [f32; 4] {
        if x < 0 || x >= w || y < 0 || y >= h {
            return [0.0; 4];
        }
        let i = ((y * w + x) * 4) as usize;
        [
            data[i] as f32,
            data[i + 1] as f32,
            data[i + 2] as f32,
            data[i + 3] as f32,
        ]
    };
    let c00 = at(x0, y0);
    let c10 = at(x0 + 1, y0);
    let c01 = at(x0, y0 + 1);
    let c11 = at(x0 + 1, y0 + 1);
    let w00 = (1.0 - fx) * (1.0 - fy);
    let w10 = fx * (1.0 - fy);
    let w01 = (1.0 - fx) * fy;
    let w11 = fx * fy;
    [
        c00[0] * w00 + c10[0] * w10 + c01[0] * w01 + c11[0] * w11,
        c00[1] * w00 + c10[1] * w10 + c01[1] * w01 + c11[1] * w11,
        c00[2] * w00 + c10[2] * w10 + c01[2] * w01 + c11[2] * w11,
        c00[3] * w00 + c10[3] * w10 + c01[3] * w01 + c11[3] * w11,
    ]
}

fn sample_bilinear_clamped(data: &[u8], w: i32, h: i32, u: f32, v: f32) -> [u8; 4] {
    let u = u.clamp(0.0, (w - 1) as f32);
    let v = v.clamp(0.0, (h - 1) as f32);
    let x0 = u.floor() as i32;
    let y0 = v.floor() as i32;
    let x1 = (x0 + 1).min(w - 1);
    let y1 = (y0 + 1).min(h - 1);
    let fx = u - x0 as f32;
    let fy = v - y0 as f32;
    let w00 = (1.0 - fx) * (1.0 - fy);
    let w10 = fx * (1.0 - fy);
    let w01 = (1.0 - fx) * fy;
    let w11 = fx * fy;
    let i00 = ((y0 * w + x0) * 4) as usize;
    let i10 = ((y0 * w + x1) * 4) as usize;
    let i01 = ((y1 * w + x0) * 4) as usize;
    let i11 = ((y1 * w + x1) * 4) as usize;
    let mut out = [0u8; 4];
    for c in 0..4 {
        let val = data[i00 + c] as f32 * w00
            + data[i10 + c] as f32 * w10
            + data[i01 + c] as f32 * w01
            + data[i11 + c] as f32 * w11;
        out[c] = val.round().clamp(0.0, 255.0) as u8;
    }
    out
}

/// Solve the 3×3 perspective homography mapping `from[i] -> to[i]` (with `h[8] = 1`).
fn solve_homography(from: [(f32, f32); 4], to: [(f32, f32); 4]) -> Option<[f32; 9]> {
    let mut a = [[0.0f64; 9]; 8];
    for i in 0..4 {
        let (x, y) = (from[i].0 as f64, from[i].1 as f64);
        let (u, v) = (to[i].0 as f64, to[i].1 as f64);
        a[2 * i] = [x, y, 1.0, 0.0, 0.0, 0.0, -u * x, -u * y, u];
        a[2 * i + 1] = [0.0, 0.0, 0.0, x, y, 1.0, -v * x, -v * y, v];
    }
    // Gaussian elimination with partial pivoting.
    for col in 0..8 {
        let mut pivot = col;
        let mut max_v = a[col][col].abs();
        for (row, r) in a.iter().enumerate().skip(col + 1) {
            if r[col].abs() > max_v {
                max_v = r[col].abs();
                pivot = row;
            }
        }
        if max_v < 1e-12 {
            return None;
        }
        a.swap(col, pivot);
        let div = a[col][col];
        for v in a[col].iter_mut().skip(col) {
            *v /= div;
        }
        for row in 0..8 {
            if row == col {
                continue;
            }
            let factor = a[row][col];
            for c in col..9 {
                a[row][c] -= factor * a[col][c];
            }
        }
    }
    Some([
        a[0][8] as f32,
        a[1][8] as f32,
        a[2][8] as f32,
        a[3][8] as f32,
        a[4][8] as f32,
        a[5][8] as f32,
        a[6][8] as f32,
        a[7][8] as f32,
        1.0,
    ])
}

/// Window control glyph: 0 = minimise, 1 = maximise, 2 = close. GNOME and
/// Windows both order them min/max/close left to right.
fn draw_control(pm: &mut Pixmap, i: usize, x: f32, y: f32, r: f32, c: Rgba, w: f32) {
    let mut p = PathBuilder::new();
    match i {
        0 => {
            p.move_to(x - r, y);
            p.line_to(x + r, y);
        }
        1 => p.push_rect(Rect::from_xywh(x - r, y - r, 2.0 * r, 2.0 * r).expect("rect")),
        _ => {
            p.move_to(x - r, y - r);
            p.line_to(x + r, y + r);
            p.move_to(x + r, y - r);
            p.line_to(x - r, y + r);
        }
    }
    if let Some(path) = p.finish() {
        stroke(pm, &path, c, w);
    }
}

/// Draw a MacBook (lid + base) filling the canvas; returns the screen area.
fn draw_macbook(pm: &mut Pixmap) -> Device_ {
    let (w, h) = (pm.width() as f32, pm.height() as f32);
    let base_h = (h * 0.045).max(10.0);
    let lid = Bounds {
        x: w * 0.075,
        y: h * 0.02,
        w: w * 0.85,
        h: h - base_h - h * 0.02,
    };
    let bezel = (lid.w * 0.018).max(6.0);
    let chin = bezel * 1.15;

    // Lid: thin aluminium rim, then black glass bezel.
    let lid_r = bezel * 1.4;
    fill(pm, &rrect(lid, lid_r), Rgba(0x8e, 0x90, 0x97, 255), None);
    let glass = lid.inset((lid.w * 0.0025).max(1.5));
    fill(
        pm,
        &rrect(glass, lid_r - 1.5),
        Rgba(0x0b, 0x0b, 0x0d, 255),
        None,
    );
    let screen = Bounds {
        x: lid.x + bezel,
        y: lid.y + bezel,
        w: lid.w - 2.0 * bezel,
        h: lid.h - bezel - chin,
    };

    // Base: full-width aluminium slab with rounded bottom and a thumb groove.
    let base = Bounds {
        x: 0.0,
        y: h - base_h,
        w,
        h: base_h,
    };
    let mut p = PathBuilder::new();
    let br = base_h * 0.9;
    p.move_to(base.x + 4.0, base.y);
    p.line_to(base.x + base.w - 4.0, base.y);
    p.quad_to(
        base.x + base.w,
        base.y,
        base.x + base.w,
        base.y + base_h * 0.35,
    );
    p.quad_to(
        base.x + base.w,
        base.y + base.h,
        base.x + base.w - br,
        base.y + base.h,
    );
    p.line_to(base.x + br, base.y + base.h);
    p.quad_to(base.x, base.y + base.h, base.x, base.y + base_h * 0.35);
    p.quad_to(base.x, base.y, base.x + 4.0, base.y);
    p.close();
    let base_path = p.finish().expect("base");
    let grad = tiny_skia::LinearGradient::new(
        tiny_skia::Point::from_xy(0.0, base.y),
        tiny_skia::Point::from_xy(0.0, base.y + base.h),
        vec![
            tiny_skia::GradientStop::new(0.0, Rgba(0xe3, 0xe4, 0xe8, 255).skia()),
            tiny_skia::GradientStop::new(0.45, Rgba(0xc4, 0xc6, 0xcc, 255).skia()),
            tiny_skia::GradientStop::new(1.0, Rgba(0x7d, 0x7f, 0x86, 255).skia()),
        ],
        tiny_skia::SpreadMode::Pad,
        Transform::identity(),
    );
    if let Some(shader) = grad {
        let paint = Paint {
            shader,
            anti_alias: true,
            ..Default::default()
        };
        pm.fill_path(
            &base_path,
            &paint,
            FillRule::Winding,
            Transform::identity(),
            None,
        );
    }
    let groove_w = w * 0.14;
    let groove = Bounds {
        x: (w - groove_w) / 2.0,
        y: base.y,
        w: groove_w,
        h: base_h * 0.32,
    };
    let mut g = PathBuilder::new();
    let gr = groove.h;
    g.move_to(groove.x, groove.y);
    g.line_to(groove.x + groove.w, groove.y);
    g.quad_to(
        groove.x + groove.w,
        groove.y + groove.h,
        groove.x + groove.w - gr,
        groove.y + groove.h,
    );
    g.line_to(groove.x + gr, groove.y + groove.h);
    g.quad_to(groove.x, groove.y + groove.h, groove.x, groove.y);
    g.close();
    fill(
        pm,
        &g.finish().expect("groove"),
        Rgba(0x9c, 0x9e, 0xa5, 255),
        None,
    );
    fill_bounds(
        pm,
        Bounds { h: 1.0, ..base },
        Rgba(0xf6, 0xf6, 0xf8, 200),
        None,
    );

    let notch_w = screen.w * 0.1;
    let notch = Bounds {
        x: screen.x + (screen.w - notch_w) / 2.0,
        y: screen.y - 1.0,
        w: notch_w,
        h: bezel * 1.4,
    };
    Device_ {
        screen,
        screen_radius: 6.0,
        notch: Some(notch),
    }
}

/// Draw an iPhone titanium frame with Dynamic Island; returns the screen area.
fn draw_iphone(pm: &mut Pixmap) -> Device_ {
    let (w, h) = (pm.width() as f32, pm.height() as f32);
    let pad_y = (h * 0.03).max(12.0);
    let body_h = h - 2.0 * pad_y;
    let body_w = (body_h * 0.49).min(w - 24.0);
    let body = Bounds {
        x: ((w - body_w) / 2.0).round(),
        y: pad_y.round(),
        w: body_w.round(),
        h: body_h.round(),
    };
    let outer_r = (body.w * 0.14).clamp(24.0, 56.0);
    // Outer titanium rim
    fill(pm, &rrect(body, outer_r), Rgba(0x7c, 0x7e, 0x85, 255), None);
    let inner = body.inset(3.0);
    fill(
        pm,
        &rrect(inner, (outer_r - 3.0).max(8.0)),
        Rgba(0x0b, 0x0b, 0x0e, 255),
        None,
    );
    let bezel = (body.w * 0.042).clamp(8.0, 18.0);
    let screen = body.inset(bezel);
    let island_w = (screen.w * 0.28).clamp(54.0, 120.0);
    let island_h = (screen.w * 0.065).clamp(14.0, 26.0);
    let notch = Bounds {
        x: screen.x + (screen.w - island_w) / 2.0,
        y: screen.y + 10.0,
        w: island_w,
        h: island_h,
    };
    Device_ {
        screen,
        screen_radius: (outer_r - bezel).max(16.0),
        notch: Some(notch),
    }
}

/// Draw an iPad Pro bezel frame; returns the screen area.
fn draw_ipad(pm: &mut Pixmap) -> Device_ {
    let (w, h) = (pm.width() as f32, pm.height() as f32);
    let pad = (w.min(h) * 0.035).clamp(12.0, 32.0);
    let body = Bounds {
        x: pad.round(),
        y: pad.round(),
        w: (w - 2.0 * pad).round(),
        h: (h - 2.0 * pad).round(),
    };
    let outer_r = (body.w.min(body.h) * 0.045).clamp(16.0, 34.0);
    // Brushed aluminum rim + black bezel
    fill(pm, &rrect(body, outer_r), Rgba(0x9a, 0x9c, 0xa3, 255), None);
    let glass = body.inset(3.0);
    fill(
        pm,
        &rrect(glass, (outer_r - 3.0).max(8.0)),
        Rgba(0x0d, 0x0d, 0x10, 255),
        None,
    );
    let bezel = (body.w.min(body.h) * 0.045).clamp(14.0, 28.0);
    let screen = body.inset(bezel);
    // Subtle front camera dot centered in top bezel
    let cam = PathBuilder::from_circle(
        body.x + body.w / 2.0,
        body.y + bezel / 2.0,
        (bezel * 0.16).clamp(2.5, 4.5),
    )
    .expect("cam");
    fill(pm, &cam, Rgba(0x28, 0x2a, 0x34, 255), None);
    Device_ {
        screen,
        screen_radius: (outer_r - bezel * 0.6).max(10.0),
        notch: None,
    }
}

/// Draw a modern browser window shell (traffic lights + omnibox); returns the viewport area.
fn draw_browser(pm: &mut Pixmap, fonts: &mut Fonts, title: &str) -> Device_ {
    let (w, h) = (pm.width() as f32, pm.height() as f32);
    let pad = (w.min(h) * 0.035).clamp(12.0, 32.0);
    let body = Bounds {
        x: pad.round(),
        y: pad.round(),
        w: (w - 2.0 * pad).round(),
        h: (h - 2.0 * pad).round(),
    };
    let radius = 14.0;
    let bar_h = 44.0_f32;
    // Drop shadow
    let shadow = Bounds {
        x: body.x,
        y: body.y + 8.0,
        w: body.w,
        h: body.h,
    };
    fill(pm, &rrect(shadow, radius), Rgba(0, 0, 0, 55), None);
    // Browser chrome background
    fill(pm, &rrect(body, radius), Rgba(0x1f, 0x22, 0x2c, 255), None);
    stroke(
        pm,
        &rrect(body.inset(0.5), radius - 0.5),
        Rgba(255, 255, 255, 28),
        1.0,
    );

    // Traffic lights
    let cy = body.y + bar_h / 2.0;
    let colors = [
        Rgba(0xff, 0x5f, 0x57, 255),
        Rgba(0xfe, 0xbc, 0x2e, 255),
        Rgba(0x28, 0xc8, 0x40, 255),
    ];
    for (i, c) in colors.iter().enumerate() {
        let cx = body.x + 20.0 + i as f32 * 20.0;
        let circle = PathBuilder::from_circle(cx, cy, 6.0).expect("dot");
        fill(pm, &circle, *c, None);
    }

    // URL omnibox pill
    let omni_w = (body.w * 0.46).clamp(180.0, 480.0);
    let omni_h = 26.0_f32;
    let omni = Bounds {
        x: body.x + (body.w - omni_w) / 2.0,
        y: body.y + (bar_h - omni_h) / 2.0,
        w: omni_w,
        h: omni_h,
    };
    fill(pm, &rrect(omni, 7.0), Rgba(0x14, 0x16, 0x1e, 255), None);
    stroke(
        pm,
        &rrect(omni.inset(0.5), 6.5),
        Rgba(255, 255, 255, 20),
        1.0,
    );

    // URL text inside omnibox
    let url = if title.is_empty() {
        "localhost:3000"
    } else {
        title
    };
    let font = fonts.ui_font(false);
    let size = 12.5_f32;
    if let Some(lm) = font.horizontal_line_metrics(size) {
        let tw: f32 = url
            .chars()
            .map(|c| font.metrics(c, size).advance_width)
            .sum();
        let baseline = cy + (lm.ascent + lm.descent) / 2.0;
        let mut pen = omni.x + ((omni.w - tw) / 2.0).max(10.0);
        let fg = Rgba(0xc2, 0xc8, 0xd8, 220);
        let (pw, ph) = (pm.width() as i32, pm.height() as i32);
        let data = pm.data_mut();
        for c in url.chars() {
            let (m, cov) = font.rasterize(c, size);
            let gx = (pen + m.xmin as f32).round() as i32;
            let gy = (baseline - (m.ymin + m.height as i32) as f32).round() as i32;
            for r in 0..m.height as i32 {
                let py = gy + r;
                if py < 0 || py >= ph {
                    continue;
                }
                for col in 0..m.width as i32 {
                    let px = gx + col;
                    if px < 0 || px >= pw {
                        continue;
                    }
                    let a = (cov[r as usize * m.width + col as usize] as u32 * fg.3 as u32) / 255;
                    if a == 0 {
                        continue;
                    }
                    let idx = (py as usize * pw as usize + px as usize) * 4;
                    let inv = 255 - a;
                    data[idx] = ((fg.0 as u32 * a + data[idx] as u32 * inv) / 255) as u8;
                    data[idx + 1] = ((fg.1 as u32 * a + data[idx + 1] as u32 * inv) / 255) as u8;
                    data[idx + 2] = ((fg.2 as u32 * a + data[idx + 2] as u32 * inv) / 255) as u8;
                    data[idx + 3] = (a + (data[idx + 3] as u32 * inv) / 255).min(255) as u8;
                }
            }
            pen += m.advance_width;
        }
    }

    // Divider line
    fill_bounds(
        pm,
        Bounds {
            x: body.x,
            y: body.y + bar_h,
            w: body.w,
            h: 1.0,
        },
        Rgba(255, 255, 255, 22),
        None,
    );

    let screen = Bounds {
        x: body.x + 1.0,
        y: body.y + bar_h + 1.0,
        w: body.w - 2.0,
        h: body.h - bar_h - 2.0,
    };
    Device_ {
        screen,
        screen_radius: (radius - 2.0).max(6.0),
        notch: None,
    }
}

fn is_ligature_starter(c: char) -> bool {
    matches!(c, '-' | '=' | '!' | '<' | '>' | ':' | '|' | '.')
}

fn is_common_ligature(seq: &str) -> bool {
    matches!(
        seq,
        "->" | "=>" | "!=" | "==" | "<=" | ">=" | "::" | "<-" | "|>" | "===" | "!==" | "..."
    )
}

/// Apply a frosted-glass separable blur to the background pixels inside `win`
/// (clipped to the rounded rect with `radius`).
fn blur_backdrop_in_region(pm: &mut Pixmap, win: Bounds, radius: f32, blur_radius: f32) {
    let (pw, ph) = (pm.width() as usize, pm.height() as usize);
    let x0 = (win.x.floor() as i32).clamp(0, pw as i32) as usize;
    let y0 = (win.y.floor() as i32).clamp(0, ph as i32) as usize;
    let x1 = ((win.x + win.w).ceil() as i32).clamp(0, pw as i32) as usize;
    let y1 = ((win.y + win.h).ceil() as i32).clamp(0, ph as i32) as usize;
    let rw = x1.saturating_sub(x0);
    let rh = y1.saturating_sub(y0);
    if rw == 0 || rh == 0 {
        return;
    }

    let mut ch = [
        vec![0.0f32; rw * rh],
        vec![0.0f32; rw * rh],
        vec![0.0f32; rw * rh],
    ];
    let data = pm.data();
    for y in 0..rh {
        for x in 0..rw {
            let si = ((y0 + y) * pw + (x0 + x)) * 4;
            let di = y * rw + x;
            ch[0][di] = data[si] as f32 / 255.0;
            ch[1][di] = data[si + 1] as f32 / 255.0;
            ch[2][di] = data[si + 2] as f32 / 255.0;
        }
    }
    for c in &mut ch {
        blur(c, rw, rh, blur_radius);
    }

    let mask = path_mask(pm.width(), pm.height(), &rrect(win, radius));
    let mdata = mask.data();
    let dst = pm.data_mut();
    for y in 0..rh {
        for x in 0..rw {
            let pi = (y0 + y) * pw + (x0 + x);
            let ma = mdata[pi] as f32 / 255.0;
            if ma <= 0.0 {
                continue;
            }
            let di = y * rw + x;
            let o = pi * 4;
            dst[o] = ((dst[o] as f32) * (1.0 - ma) + (ch[0][di] * 255.0) * ma).round() as u8;
            dst[o + 1] =
                ((dst[o + 1] as f32) * (1.0 - ma) + (ch[1][di] * 255.0) * ma).round() as u8;
            dst[o + 2] =
                ((dst[o + 2] as f32) * (1.0 - ma) + (ch[2][di] * 255.0) * ma).round() as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn renderer(cfg: &[(&str, &str)]) -> Renderer {
        let mut s = Settings {
            width: 640,
            height: 360,
            ..Default::default()
        };
        for (k, v) in cfg {
            s.apply(k, v).unwrap();
        }
        Renderer::new(&s, Path::new(".")).unwrap()
    }

    #[test]
    fn plain_layout_fills_canvas() {
        let r = renderer(&[]);
        assert_eq!(
            r.layout.window,
            Bounds {
                x: 0.0,
                y: 0.0,
                w: 640.0,
                h: 360.0
            }
        );
        assert!(r.layout.cols >= 20 && r.layout.rows >= 5);
    }

    #[test]
    fn background_adds_margin_and_frame_adds_bar() {
        let r = renderer(&[("Frame", "macos"), ("Background", "sonoma")]);
        assert!(r.layout.window.x > 0.0);
        assert_eq!(r.layout.bar_height, 40.0);
        assert!(r.layout.term_y > r.layout.window.y + 40.0);
    }

    #[test]
    fn renders_text_and_cursor() {
        let mut r = renderer(&[]);
        let mut p = vt100::Parser::new(
            std::num::NonZeroU16::new(r.layout.rows).unwrap(),
            std::num::NonZeroU16::new(r.layout.cols).unwrap(),
            0,
        );
        p.process(b"\x1b[41m  \x1b[0m> hi");
        let pm = r.render(p.screen(), true);
        let l = &r.layout;
        // Red background in the first cell.
        let px = pm.pixel(l.term_x as u32 + 2, l.term_y as u32 + 2).unwrap();
        assert!(px.red() > 150 && px.green() < 120, "{px:?}");
        // Block cursor after "> hi" (col 6).
        let cx = (l.term_x + 6.5 * l.cell_w) as u32;
        let cy = (l.term_y + 0.5 * l.cell_h) as u32;
        let c = pm.pixel(cx, cy).unwrap();
        let want = r.theme.cursor;
        assert_eq!((c.red(), c.green(), c.blue()), (want.0, want.1, want.2));
        // Cursor hidden when blinking off.
        let pm = r.render(p.screen(), false);
        let c = pm.pixel(cx, cy).unwrap();
        assert_eq!(
            (c.red(), c.green(), c.blue()),
            (r.theme.bg.0, r.theme.bg.1, r.theme.bg.2)
        );
    }

    #[test]
    fn macbook_device_renders() {
        let r = renderer(&[("Device", "macbook"), ("Frame", "macos")]);
        assert!(r.layout.screen.x > 0.0);
        assert!(r.layout.window.x > r.layout.screen.x);
    }

    #[test]
    fn effects_render_without_panicking_and_change_pixels() {
        let mut r = renderer(&[("Frame", "macos"), ("Background", "#112233")]);
        let mut p = vt100::Parser::new(
            std::num::NonZeroU16::new(r.layout.rows).unwrap(),
            std::num::NonZeroU16::new(r.layout.cols).unwrap(),
            0,
        );
        p.process(b"> hello effects");

        let plain = r.render(p.screen(), true);

        let tilted = r.render_with_effects(
            p.screen(),
            true,
            &FrameEffects {
                tilt: TiltAngles {
                    pitch: 8.0,
                    yaw: -12.0,
                    roll: 0.0,
                },
                ..Default::default()
            },
        );
        assert_ne!(plain.data(), tilted.data());

        let zoomed = r.render_with_effects(
            p.screen(),
            true,
            &FrameEffects {
                zoom_scale: 1.6,
                zoom_focus_from: ZoomFocus::Cursor,
                zoom_focus_to: ZoomFocus::Cursor,
                zoom_focus_t: 1.0,
                ..Default::default()
            },
        );
        assert_ne!(plain.data(), zoomed.data());

        let resized = r.render_with_effects(
            p.screen(),
            true,
            &FrameEffects {
                window_size: Some((400.0, 240.0)),
                ..Default::default()
            },
        );
        assert_ne!(plain.data(), resized.data());

        let captioned = r.render_with_effects(
            p.screen(),
            true,
            &FrameEffects {
                caption: Some(("Caption text".into(), 1.0)),
                ..Default::default()
            },
        );
        assert_ne!(plain.data(), captioned.data());
    }

    #[test]
    fn resize_keeps_text_anchored_to_window_top_left() {
        let r = renderer(&[("Frame", "macos"), ("Background", "#112233")]);
        let base_dx = r.layout.term_x - r.layout.window.x;
        let base_dy = r.layout.term_y - r.layout.window.y;
        for (w, h) in [
            (500.0, 300.0),
            (503.0, 307.0),
            (620.0, 350.0),
            (777.0, 419.0),
        ] {
            let l = r.layout_for_window(w, h);
            assert_eq!(l.term_x - l.window.x, base_dx);
            assert_eq!(l.term_y - l.window.y, base_dy);
        }
    }

    #[test]
    fn columns_and_rows_derive_exact_grid() {
        let r = renderer(&[
            ("Frame", "macos"),
            ("Background", "#112233"),
            ("Columns", "80"),
            ("Rows", "24"),
        ]);
        assert_eq!(r.layout.cols, 80);
        assert_eq!(r.layout.rows, 24);
        assert_eq!(r.layout.width % 2, 0);
        assert_eq!(r.layout.height % 2, 0);
    }

    #[test]
    fn glassmorphism_card_animated_bg_and_smooth_cursor_render() {
        let mut r = renderer(&[
            ("Frame", "macos"),
            ("Background", "Sonoma"),
            ("WindowOpacity", "0.82"),
            ("BackdropBlur", "12"),
        ]);
        let mut p = vt100::Parser::new(
            std::num::NonZeroU16::new(r.layout.rows).unwrap(),
            std::num::NonZeroU16::new(r.layout.cols).unwrap(),
            0,
        );
        p.process(b"let f = |x| x -> y;\r\n");

        let base = r.render_with_effects(p.screen(), true, &FrameEffects::default());
        let anim = r.render_with_effects(
            p.screen(),
            true,
            &FrameEffects {
                bg_phase: 1.5,
                cursor_pos: Some((0.5, 4.5)),
                ..Default::default()
            },
        );
        assert_ne!(base.data(), anim.data());

        let with_card = r.render_with_effects(
            p.screen(),
            true,
            &FrameEffects {
                card: Some(crate::effects::CardState {
                    title: "k7 v0.4".into(),
                    subtitle: Some("Terminal Recorder".into()),
                    alpha: 1.0,
                }),
                ..Default::default()
            },
        );
        assert_ne!(base.data(), with_card.data());
    }

    #[test]
    fn background_transition_crossfades_margin_pixels() {
        let mut r = renderer(&[("Frame", "macos"), ("Background", "#ff0000")]);
        let p = vt100::Parser::new(
            std::num::NonZeroU16::new(r.layout.rows).unwrap(),
            std::num::NonZeroU16::new(r.layout.cols).unwrap(),
            0,
        );
        let mut at = |progress| {
            let pm = r.render_with_effects(
                p.screen(),
                false,
                &FrameEffects {
                    background: Some(crate::effects::BackgroundTransition {
                        from: None,
                        to: Some("#0000ff".into()),
                        progress,
                    }),
                    ..Default::default()
                },
            );
            let px = pm.pixel(2, 2).unwrap();
            (px.red(), px.green(), px.blue())
        };
        assert_eq!(at(0.0), (255, 0, 0));
        let (mr, mg, mb) = at(0.5);
        assert!((120..=136).contains(&mr) && mg == 0 && (120..=136).contains(&mb));
        assert_eq!(at(1.0), (0, 0, 255));
    }
}
