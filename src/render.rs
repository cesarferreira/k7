//! Turns a terminal screen into pixels: background, device, window chrome,
//! then cells. Everything static is drawn once into `base`.

use crate::background::{Background, PRESETS};
use crate::font::{Fonts, Variant};
use crate::frame::{Align, Buttons, Frame, Side};
use crate::settings::{Device, Settings};
use crate::theme::{Rgba, Theme};
use anyhow::{Result, anyhow, bail};
use std::path::Path;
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

pub struct Renderer {
    pub layout: Layout,
    base: Pixmap,
    fonts: Fonts,
    theme: Theme,
    gamma: [u8; 256],
}

struct Device_ {
    screen: Bounds,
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
            (None, Device::Macbook) => Some(Background::Preset(&PRESETS[0])),
            (None, Device::None) => None,
        };
        let fonts = Fonts::new(&s.font_family, s.font_size)?;
        let (w, h) = (s.width, s.height);
        if w < 100 || h < 60 {
            bail!("output too small ({w}x{h})");
        }

        let mut base = Pixmap::new(w, h).ok_or_else(|| anyhow!("invalid size {w}x{h}"))?;
        let device = match s.device {
            Device::Macbook => {
                base.fill(s.backdrop.skia());
                Some(draw_macbook(&mut base))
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
            .map(|_| path_mask(w, h, &rrect(screen, 6.0)));
        base.draw_pixmap(
            screen.x.round() as i32,
            screen.y.round() as i32,
            bg_pm.as_ref(),
            &PixmapPaint::default(),
            Transform::identity(),
            screen_mask.as_ref(),
        );

        let decorated =
            background.is_some() || device.is_some() || frame.radius > 0.0 || frame.shadow;
        let margin = s.margin.map(|m| m as f32).unwrap_or(if decorated {
            (screen.w.min(screen.h) * 0.08).round().max(24.0)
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
        let bar_h = frame.bar_height as f32;
        let radius = frame.radius;
        let pad = s.padding as f32;
        let cell_w = (fonts.advance + s.letter_spacing).max(1.0);
        let text_h = fonts.ascent - fonts.descent;
        let cell_h = (text_h * s.line_height).round().max(1.0);
        let term_w = window.w - 2.0 * pad;
        let term_h = window.h - bar_h - 2.0 * pad;
        let cols = (term_w / cell_w).floor();
        let rows = (term_h / cell_h).floor();
        if cols < 10.0 || rows < 2.0 {
            bail!(
                "terminal area is only {cols}x{rows} cells; increase Width/Height or reduce FontSize/Padding/Margin"
            );
        }
        // Center the grid inside the padded area.
        let term_x = (window.x + pad + (term_w - cols * cell_w) / 2.0).round();
        let term_y = (window.y + bar_h + pad + (term_h - rows * cell_h) / 2.0).round();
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
        let mut r = Self {
            layout,
            base,
            fonts,
            theme: s.theme.clone(),
            gamma,
        };
        let mut base = std::mem::replace(&mut r.base, Pixmap::new(1, 1).expect("1x1"));
        r.draw_window(&mut base, &frame, &s.title, margin > 0.0)?;
        if let Some(notch) = device.and_then(|d| d.notch) {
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
            fill(
                &mut base,
                &p.finish().expect("notch"),
                Rgba(5, 5, 6, 255),
                None,
            );
        }
        r.base = base;
        Ok(r)
    }

    pub fn font_name(&self) -> String {
        self.fonts.family_name()
    }

    fn draw_window(
        &mut self,
        pm: &mut Pixmap,
        f: &Frame,
        title: &str,
        has_margin: bool,
    ) -> Result<()> {
        let l = self.layout.clone();
        let win = l.window;
        let body = rrect(win, l.radius);
        let col = |s: &Option<String>| s.as_deref().map(Rgba::parse).transpose();

        if f.shadow && has_margin {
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

        fill(pm, &body, self.theme.bg, None);
        if l.bar_height > 0.0
            && let Some(bc) = col(&f.bar_color)?
        {
            let mask = path_mask(pm.width(), pm.height(), &body);
            fill_bounds(
                pm,
                Bounds {
                    h: l.bar_height,
                    ..win
                },
                bc,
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

    /// Render one terminal frame.
    pub fn render(&mut self, screen: &vt100::Screen, cursor_on: bool) -> Pixmap {
        let mut pm = self.base.clone();
        let l = self.layout.clone();
        let (rows, cols) = screen.size();
        let rows = rows.get().min(l.rows);
        let cols = cols.get().min(l.cols);
        let (crow, ccol) = screen.cursor_position();
        let show_cursor = cursor_on && !screen.hide_cursor();
        let x_at = |c: u16| (l.term_x + c as f32 * l.cell_w).round() as i32;

        for row in 0..rows {
            let y0 = (l.term_y + row as f32 * l.cell_h).round() as i32;
            let y1 = (l.term_y + (row + 1) as f32 * l.cell_h).round() as i32;
            for col in 0..cols {
                let Some(cell) = screen.cell(row, col) else {
                    continue;
                };
                if cell.is_wide_continuation() {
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
                let is_cursor = show_cursor && row == crow && col == ccol;
                let style = screen.cursor_style();
                use vt100::CursorStyle as CS;
                let block =
                    is_cursor && matches!(style, CS::Default | CS::BlinkBlock | CS::SteadyBlock);
                if block {
                    bg = self.theme.cursor;
                    fg = self.theme.bg;
                }
                if bg != self.theme.bg {
                    fill_px(&mut pm, x0, y0, x1, y1, bg);
                }
                if cell.has_contents() {
                    let text = cell.contents();
                    let variant = Variant {
                        bold: cell.bold(),
                        italic: cell.italic(),
                    };
                    for ch in text.chars() {
                        if !self.draw_special(&mut pm, ch, x0, y0, x1, y1, fg) {
                            self.draw_char(&mut pm, ch, variant, x0, y0, fg);
                        }
                    }
                }
                if cell.underline() {
                    let t = (self.fonts.size / 14.0).round().max(1.0) as i32;
                    let uy = y0 + l.baseline as i32 + t + 1;
                    fill_px(&mut pm, x0, uy, x1, uy + t, fg);
                }
                if is_cursor && !block {
                    let t = (self.fonts.size / 11.0).round().max(2.0) as i32;
                    match style {
                        CS::BlinkUnderline | CS::SteadyUnderline => {
                            fill_px(&mut pm, x0, y1 - t, x1, y1, self.theme.cursor)
                        }
                        _ => fill_px(&mut pm, x0, y0, x0 + t, y1, self.theme.cursor),
                    }
                }
            }
        }
        pm
    }

    fn draw_char(&mut self, pm: &mut Pixmap, ch: char, v: Variant, x0: i32, y0: i32, fg: Rgba) {
        let g = self.fonts.glyph(ch, v);
        if g.width == 0 {
            return;
        }
        let gx = x0 + g.left;
        let gy = y0 + self.layout.baseline as i32 + g.top;
        self.blit(pm, gx, gy, g.width, g.height, &g.coverage, fg);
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
        notch: Some(notch),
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
}
