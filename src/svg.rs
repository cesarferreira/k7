//! Self-contained animated SVG export (`Output demo.svg`).
//! Produces crisp, Retina-sharp, zero-JavaScript animated SVGs suitable for
//! GitHub READMEs and documentation sites.

mod crawl;
mod plane;
mod wallpaper;
use crate::effects::TiltAngles;
use crate::render::{Bounds, projector};

use crate::background::Background;
use crate::effects::{CardState, CornerPosition, FrameEffects};
use crate::encode::frame_order;
use crate::frame::{Buttons, Side};
use crate::render::{Layout, Renderer, Watermark, resolve_focus};
use crate::runner::Recording;
use crate::settings::Device;
use crate::settings::Settings;
use crate::theme::Rgba;
use std::fmt::Write as _;

struct SvgFrame {
    snapshot_idx: u32,
    cursor_on: bool,
    fx: FrameEffects,
    start_frame: usize,
}

fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

fn hex(c: Rgba) -> String {
    if c.3 == 255 {
        format!("#{:02x}{:02x}{:02x}", c.0, c.1, c.2)
    } else {
        format!("rgba({},{},{},{:.3})", c.0, c.1, c.2, c.3 as f32 / 255.0)
    }
}

/// Render a recording with the same timeline and playback order as video export.
pub fn render_svg(rec: &Recording, renderer: &Renderer, s: &Settings) -> String {
    if let Some(duration) = s.space_crawl
        && let Some(screen) = rec
            .frames
            .last()
            .and_then(|&i| rec.snapshots.get(i as usize))
    {
        return crawl::render(screen, renderer, s, duration);
    }
    let fps = (s.framerate as f64 * s.playback_speed as f64).max(1.0);
    scene(rec, renderer, s, "k7", rec.frames.len().max(1) as f64 / fps)
}

/// Each side has its own namespace, but both hold their last frame until the same loop boundary.
pub(crate) fn comparison(
    left: (&Recording, &Renderer, &Settings),
    right: (&Recording, &Renderer, &Settings),
    gap: u32,
    duration: f64,
) -> String {
    let a = &left.1.layout;
    let b = &right.1.layout;
    let w = (a.width + gap + b.width).next_multiple_of(2);
    let h = a.height.max(b.height).next_multiple_of(2);
    let mut out = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}"><rect width="100%" height="100%" fill="{}"/>"#,
        hex(left.2.theme.bg)
    );
    for ((rec, r, s), id, x) in [(left, "left", 0), (right, "right", a.width + gap)] {
        let _ = write!(
            out,
            r#"<g transform="translate({x} {})">{}</g>"#,
            (h - r.layout.height) / 2,
            scene(rec, r, s, id, duration)
        );
    }
    out.push_str("</svg>");
    out
}

fn scene(rec: &Recording, renderer: &Renderer, s: &Settings, id: &str, duration: f64) -> String {
    let order = frame_order(rec, s);
    // Stretch only the final segment when the other comparison pane runs longer.
    let frames = ((duration * s.framerate as f64 * s.playback_speed as f64).round() as usize)
        .max(order.len());
    let l = &renderer.layout;
    let (w, h) = (l.width, l.height);
    let theme = renderer.theme();
    let mut out = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" id="{id}" viewBox="0 0 {w} {h}" width="{w}" height="{h}" role="img">"#
    );
    let mut segments: Vec<SvgFrame> = Vec::new();
    for (idx, &fi) in order.iter().enumerate() {
        let snapshot_idx = rec.frames[fi];
        let cursor_on = crate::encode::cursor_on(fi, s);
        let fx = rec.timeline.evaluate(fi);
        if let Some(prev) = segments.last()
            && prev.snapshot_idx == snapshot_idx
            && prev.cursor_on == cursor_on
            && prev.fx == fx
        {
            continue;
        }
        segments.push(SvgFrame {
            snapshot_idx,
            cursor_on,
            fx,
            start_frame: idx,
        });
    }
    let mut defs = String::new();
    let mut css = format!(
        r#"#{id}{{white-space:pre}} .b{{font-weight:bold}} .i{{font-style:italic}} .u{{text-decoration:underline}}"#
    );
    let _ = write!(
        out,
        r#"<g font-family="'{}','DejaVu Sans Mono',Menlo,Consolas,monospace" font-size="{}" style="font-variant-ligatures:{}">"#,
        xml_escape(&s.font_family),
        s.font_size,
        if s.ligatures { "normal" } else { "none" }
    );
    backdrop(&mut defs, renderer, s, id);
    let frame = renderer.frame();
    if frame.shadow {
        let _ = writeln!(
            defs,
            r#"<filter id="{id}-sh" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="{:.1}"/></filter>"#,
            (frame.shadow_blur / 3.).max(1.)
        );
    }
    if s.backdrop_blur > 0. {
        let _ = writeln!(
            defs,
            r#"<filter id="{id}-blur"><feGaussianBlur stdDeviation="{}"/></filter>"#,
            s.backdrop_blur
        );
    }
    // A fixed camera only needs one copy of the layered wallpaper in the DOM.
    let zooming = segments
        .iter()
        .any(|seg| (seg.fx.zoom_scale - 1.).abs() >= 1e-3);
    // Animate the camera independently of terminal snapshots. Repeating the
    // layered wallpaper and shadow for every typing frame stalls SVG playback.
    let shared = s.auto_zoom
        && zooming
        && !s.animated_background
        && s.backdrop_blur == 0.
        && segments.iter().all(|seg| {
            let fx = &seg.fx;
            fx.tilt.is_zero() && fx.window_size.is_none()
        });
    if shared {
        let _ = write!(css, "@keyframes {id}cam{{");
        for (i, seg) in segments.iter().enumerate() {
            let screen = &rec.snapshots[seg.snapshot_idx as usize];
            let (x, y, z) = camera_transform(&seg.fx, l, screen);
            let last = segments.get(i + 1).map_or(frames, |next| next.start_frame) - 1;
            let pct = |idx: usize| 100. * idx as f64 / frames as f64;
            if last > seg.start_frame {
                let _ = write!(css, "{:.6}%,", pct(seg.start_frame));
            }
            let _ = writeln!(
                css,
                "{:.6}%{{transform:translate({x:.3}px,{y:.3}px) scale({z:.5})}}",
                pct(last)
            );
        }
        css.push('}');
        let _ = writeln!(
            out,
            r##"<g style="animation:{id}cam {duration:.4}s linear infinite"><use href="#{id}-bg"/><use href="#{id}-w0"/>"##
        );
        segments.dedup_by(|a, b| {
            a.snapshot_idx == b.snapshot_idx
                && a.cursor_on == b.cursor_on
                && a.fx.cursor_pos == b.fx.cursor_pos
                && a.fx.highlight == b.fx.highlight
                && a.fx.caption == b.fx.caption
                && a.fx.card == b.fx.card
                && a.fx.keystrokes == b.fx.keystrokes
        });
    } else if !zooming {
        let _ = writeln!(out, r##"<use href="#{id}-bg"/>"##);
    }
    let split_rows = segments.iter().any(|seg| !seg.fx.tilt.is_zero());
    let mut screens = std::collections::HashMap::new();
    let mut windows = std::collections::HashMap::new();
    let mut fixed = String::new();
    let mut mark = String::new();
    watermark(&mut mark, renderer, s);
    if !mark.is_empty() {
        let _ = write!(defs, r#"<g id="{id}-mark">{mark}</g>"#);
    }
    for (i, seg) in segments.iter().enumerate() {
        let Some(screen) = rec.snapshots.get(seg.snapshot_idx as usize) else {
            continue;
        };
        let fx = &seg.fx;
        let active = fx
            .window_size
            .map(|(w, h)| renderer.layout_for_window(w, h));
        let layout = active.as_ref().unwrap_or(l);
        let win = layout.window;
        // Keep terminal runs independent of camera movement, HUDs and window resizing.
        let cursor = seg.cursor_on && fx.cursor_pos.is_none();
        let key = (seg.snapshot_idx, cursor);
        let sid = screens.len();
        let (sid, rows) = screens.entry(key).or_insert_with(|| {
            let _ = writeln!(defs, r#"<g id="{id}-s{sid}">"#);
            let rows = write_screen_svg(
                &mut defs,
                screen,
                cursor,
                l,
                theme,
                split_rows.then(|| format!("{id}-s{sid}")),
            );
            defs.push_str("</g>\n");
            (sid, rows)
        });
        let wid = windows.len();
        let wid = *windows
            .entry((
                win.x.to_bits(),
                win.y.to_bits(),
                win.w.to_bits(),
                win.h.to_bits(),
                fx.tilt.pitch.to_bits(),
                fx.tilt.yaw.to_bits(),
                fx.tilt.roll.to_bits(),
            ))
            .or_insert_with(|| {
                chrome(&mut defs, renderer, layout, s, id, wid, fx.tilt);
                wid
            });
        if segments.len() > 1 {
            let percent = |idx: usize| 100. * idx as f64 / frames as f64;
            let start = percent(seg.start_frame);
            let end = percent(segments.get(i + 1).map_or(frames, |next| next.start_frame));
            let _ = writeln!(
                css,
                "@keyframes {id}f{i}{{0%{{visibility:hidden}}{start:.6}%{{visibility:visible}}{end:.6}%,100%{{visibility:hidden}}}}"
            );
            let _ = writeln!(
                out,
                r#"<g style="animation:{id}f{i} {duration:.4}s step-end infinite">"#
            );
        }
        let zoomed = !shared && (fx.zoom_scale - 1.).abs() >= 1e-3;
        if zoomed {
            let (x, y, z) = camera_transform(fx, layout, screen);
            let _ = write!(
                out,
                r#"<g transform="translate({x:.3} {y:.3}) scale({z:.5})">"#
            );
        }
        if zooming && !shared {
            let _ = writeln!(out, r##"<use href="#{id}-bg"/>"##);
        }
        if s.animated_background {
            shimmer(&mut out, id, fx.bg_phase);
        }
        let project = projector(win, fx.tilt, w.max(h));
        if s.backdrop_blur > 0. {
            let _ = write!(
                out,
                r##"<g clip-path="url(#{id}-clip{wid})"><g filter="url(#{id}-blur)"><use href="#{id}-bg"/>"##
            );
            if s.animated_background {
                shimmer(&mut out, id, fx.bg_phase);
            }
            out.push_str("</g></g>");
        }
        if !shared {
            let _ = write!(out, r##"<use href="#{id}-w{wid}"/>"##);
        }
        let _ = write!(out, r#"<g clip-path="url(#{id}-clip{wid})">"#);
        let (dx, dy) = (layout.term_x - l.term_x, layout.term_y - l.term_y);
        if fx.tilt.is_zero() {
            let _ = write!(out, r##"<use href="#{id}-s{sid}" x="{dx}" y="{dy}"/>"##);
        } else {
            let shifted = |x, y| project(x + dx, y + dy);
            for &(row, cols) in rows.iter() {
                let y = l.term_y + (row as f32 + 0.5) * l.cell_h;
                let matrix = plane::matrix(&shifted, l.term_x, y, cols as f32 * l.cell_w);
                let _ = write!(
                    out,
                    r##"<use href="#{id}-s{sid}-r{row}" transform="{matrix}"/>"##
                );
            }
        }
        if let Some((row, col)) = fx.cursor_pos
            && seg.cursor_on
            && !screen.hide_cursor()
        {
            let bounds = Bounds {
                x: layout.term_x + col * l.cell_w,
                y: layout.term_y + row * l.cell_h,
                w: l.cell_w,
                h: l.cell_h,
            };
            let _ = write!(
                out,
                r#"<path d="{}" fill="{}" opacity=".71"/>"#,
                plane::outline(&project, bounds, 2.),
                hex(theme.cursor)
            );
        }
        if let Some((first, last, alpha)) = fx.highlight {
            spotlight(&mut out, layout, first, last, alpha, theme.cursor, &project);
        }
        out.push_str("</g>");
        if let Some(n) = renderer.notch() {
            let _ = write!(
                out,
                r#"<rect x="{}" y="{}" width="{}" height="{}" rx="6"/>"#,
                n.x, n.y, n.w, n.h
            );
        }
        if zoomed {
            out.push_str("</g>");
        }
        // Keep overlays in screen coordinates, outside the animated camera.
        let layer = if shared { &mut fixed } else { &mut out };
        let group = shared
            && segments.len() > 1
            && (fx.caption.is_some()
                || fx.card.is_some()
                || !fx.keystrokes.is_empty()
                || !mark.is_empty());
        if group {
            let _ = write!(
                layer,
                r#"<g style="animation:{id}f{i} {duration:.4}s step-end infinite">"#
            );
        }
        overlays(layer, fx, l, s);
        if !mark.is_empty() {
            let _ = write!(layer, r##"<use href="#{id}-mark"/>"##);
        }
        if let Some(card) = &fx.card {
            draw_card(layer, card, l, theme);
        }
        if group {
            layer.push_str("</g>");
        }
        if segments.len() > 1 {
            out.push_str("</g>\n");
        }
    }
    if shared {
        out.push_str("</g>");
        out.push_str(&fixed);
    }
    let _ = writeln!(out, "</g><defs>{defs}</defs><style>{css}</style></svg>");
    out
}

fn camera_transform(fx: &FrameEffects, l: &Layout, screen: &vt100::Screen) -> (f32, f32, f32) {
    let z = fx.zoom_scale;
    let a = resolve_focus(fx.zoom_focus_from, l, screen);
    let b = resolve_focus(fx.zoom_focus_to, l, screen);
    let shift = |a: f32, b: f32, size: u32| {
        let size = size as f32;
        let pos = (a + (b - a) * fx.zoom_focus_t) * z - size / 2.;
        if z >= 1. {
            -pos.clamp(0., size * (z - 1.))
        } else {
            -pos
        }
    };
    (shift(a.0, b.0, l.width), shift(a.1, b.1, l.height), z)
}

fn image(out: &mut String, pm: &tiny_skia::Pixmap, x: f32, y: f32) {
    if let Ok(png) = pm.encode_png() {
        let _ = write!(
            out,
            r#"<image x="{x}" y="{y}" width="{}" height="{}" href="data:image/png;base64,{}"/>"#,
            pm.width(),
            pm.height(),
            crate::preview::base64_encode(&png)
        );
    }
}

fn backdrop(out: &mut String, renderer: &Renderer, s: &Settings, id: &str) {
    let l = &renderer.layout;
    let (w, h) = (l.width as f32, l.height as f32);
    let crate::render::Bounds { x, y, w: sw, h: sh } = l.screen;
    let fill = svg_background_def(out, renderer, id);
    let radius = match s.device {
        Device::Iphone => sw * 0.11,
        Device::Ipad => sw.min(sh) * 0.035,
        Device::Macbook => 8.,
        _ => 0.,
    };
    let _ = write!(
        out,
        r#"<clipPath id="{id}-display"><rect x="{x}" y="{y}" width="{sw}" height="{sh}" rx="{radius}"/></clipPath><g id="{id}-bg">"#
    );
    if let Some(pm) = renderer.image_background() {
        image(out, pm, 0., 0.);
    } else {
        if s.device != Device::None {
            let _ = write!(
                out,
                r#"<rect width="{w}" height="{h}" fill="{}"/>"#,
                hex(s.backdrop)
            );
            match s.device {
                Device::Macbook => {
                    let base = h - (h * 0.045).max(10.);
                    let _ = write!(
                        out,
                        r##"<rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="#0b0b0d" stroke="#94969e" stroke-width="2"/><linearGradient id="{id}-metal" x2="0" y2="1"><stop stop-color="#eee"/><stop offset=".45" stop-color="#aaabb1"/><stop offset="1" stop-color="#46474c"/></linearGradient><path fill="url(#{id}-metal)" d="M0 {base}H{w}Q{w} {h} {} {h}H36Q0 {h} 0 {base}"/><rect x="{}" y="{base}" width="{}" height="{}" rx="5" fill="#777980"/>"##,
                        w * 0.075,
                        h * 0.02,
                        w * 0.85,
                        base - h * 0.02,
                        w * 0.021,
                        w - 36.,
                        w * 0.425,
                        w * 0.15,
                        (h - base) * 0.3
                    );
                }
                Device::Browser => {
                    let _ = write!(
                        out,
                        r##"<rect x="{x}" y="{}" width="{sw}" height="{}" rx="14" fill="#1f222c"/><text x="{}" y="{}" text-anchor="middle" fill="white" font-size="14">{}</text>"##,
                        y - 44.,
                        sh + 44.,
                        w / 2.,
                        y - 17.,
                        xml_escape(renderer.title())
                    );
                    for (i, c) in ["#ff5f56", "#ffbd2e", "#27c93f"].iter().enumerate() {
                        let _ = write!(
                            out,
                            r#"<circle cx="{}" cy="{}" r="6" fill="{c}"/>"#,
                            x + 20. + i as f32 * 20.,
                            y - 22.
                        );
                    }
                }
                Device::Iphone | Device::Ipad => {
                    let bezel = (sw * 0.04).min(x).min(y);
                    let _ = write!(
                        out,
                        r##"<rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="#111114" stroke="#91929a" stroke-width="3"/>"##,
                        x - bezel,
                        y - bezel,
                        sw + 2. * bezel,
                        sh + 2. * bezel,
                        radius + bezel
                    );
                }
                Device::None => {}
            }
        }
        let _ = write!(
            out,
            r#"<rect x="{x}" y="{y}" width="{sw}" height="{sh}" rx="{radius}" fill="{fill}"/>"#
        );
        if let Some(Background::Preset(preset)) = renderer.background() {
            wallpaper::layers(out, preset, id, l.screen);
        }
    }
    out.push_str("</g>");
    if s.animated_background {
        let _ = write!(
            out,
            r##"<radialGradient id="{id}-light"><stop stop-color="#81fff8" stop-opacity=".8"/><stop offset="1" stop-color="#9874ff" stop-opacity="0"/></radialGradient><g id="{id}-glow"><ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="url(#{id}-light)"/><path d="M0 0 Q{} {} {w} 0 V{h} Q{} {} 0 {h}Z" fill="white" opacity=".12"/></g>"##,
            w * 0.22,
            h * 0.36,
            w * 0.5,
            h * 0.85,
            w * 0.5,
            h * 1.4,
            w * 0.5,
            -h * 0.4
        );
    }
}

fn shimmer(out: &mut String, id: &str, phase: f32) {
    let _ = write!(
        out,
        r##"<g clip-path="url(#{id}-display)"><use href="#{id}-glow" style="transform-origin:50% 50%;transform:rotate({:.2}deg)"/></g>"##,
        phase.to_degrees()
    );
}

fn spotlight(
    out: &mut String,
    l: &Layout,
    first: f32,
    last: f32,
    alpha: f32,
    color: Rgba,
    project: plane::Project,
) {
    let win = l.window;
    let top = win.y + l.bar_height;
    let bottom = win.y + win.h;
    let y0 = (l.term_y + first * l.cell_h - 3.).clamp(top, bottom);
    let y1 = (l.term_y + (last + 1.) * l.cell_h + 3.).clamp(y0, bottom);
    let above = plane::outline(
        project,
        Bounds {
            y: top,
            h: y0 - top,
            ..win
        },
        0.,
    );
    let below = plane::outline(
        project,
        Bounds {
            y: y1,
            h: bottom - y1,
            ..win
        },
        0.,
    );
    let accent = plane::outline(
        project,
        Bounds {
            x: (l.term_x - 10.).max(win.x + 4.),
            y: y0,
            w: 3.5,
            h: y1 - y0,
        },
        1.75,
    );
    let _ = write!(
        out,
        r#"<g opacity="{alpha:.3}"><path opacity=".57" d="{above}{below}"/><path d="{accent}" fill="{}"/></g>"#,
        hex(color)
    );
}

fn corner(pos: CornerPosition, l: &Layout, w: f32, h: f32) -> (f32, f32) {
    let x = match pos {
        CornerPosition::TopRight | CornerPosition::BottomRight => {
            (l.width as f32 - 20. - w).max(20.)
        }
        _ => 20.,
    };
    let y = match pos {
        CornerPosition::BottomLeft | CornerPosition::BottomRight => {
            (l.height as f32 - 20. - h).max(20.)
        }
        _ => 20.,
    };
    (x, y)
}

fn watermark(out: &mut String, r: &Renderer, s: &Settings) {
    match r.watermark() {
        Some(Watermark::Image(pm)) => {
            let (x, y) = corner(
                s.watermark_position,
                &r.layout,
                pm.width() as f32,
                pm.height() as f32,
            );
            image(out, pm, x, y);
        }
        Some(Watermark::Text(text)) => {
            let (x, y) = corner(
                s.watermark_position,
                &r.layout,
                text.chars().count() as f32 * 9.,
                16.,
            );
            let _ = write!(
                out,
                r#"<text x="{x}" y="{}" font-size="14" font-weight="bold" fill="white" opacity="{}">{}</text>"#,
                y + 14.,
                s.watermark_opacity,
                xml_escape(text)
            );
        }
        None => {}
    }
}

fn draw_card(out: &mut String, card: &CardState, l: &Layout, theme: &crate::theme::Theme) {
    let size = (l.height as f32 * 0.075).clamp(24., 56.);
    let y = if card.subtitle.is_some() { 45 } else { 50 };
    let _ = write!(
        out,
        r#"<g opacity="{:.3}" text-anchor="middle"><rect width="100%" height="100%" fill="{}" opacity=".92"/><text x="50%" y="{y}%" dy=".3em" font-weight="bold" font-size="{size}" fill="{}">{}</text><rect x="46%" y="{}%" width="8%" height="3" rx="1.5" fill="{}"/>"#,
        card.alpha,
        hex(theme.bg),
        hex(theme.fg),
        xml_escape(&card.title),
        y + 7,
        hex(theme.cursor)
    );
    if let Some(sub) = &card.subtitle {
        let _ = write!(
            out,
            r#"<text x="50%" y="61%" font-size="{}" fill="{}">{}</text>"#,
            (size * 0.52).clamp(14., 28.),
            hex(theme.fg),
            xml_escape(sub)
        );
    }
    out.push_str("</g>");
}

fn chrome(
    out: &mut String,
    renderer: &Renderer,
    l: &Layout,
    s: &Settings,
    id: &str,
    wid: usize,
    tilt: TiltAngles,
) {
    let win = l.window;
    let frame = renderer.frame();
    let theme = renderer.theme();
    let project = projector(win, tilt, l.width.max(l.height));
    let shape = plane::outline(&project, win, l.radius);
    let _ = writeln!(
        out,
        r##"<path id="{id}-body{wid}" d="{shape}"/><clipPath id="{id}-clip{wid}"><use href="#{id}-body{wid}"/></clipPath><g id="{id}-w{wid}">"##
    );
    if frame.shadow {
        let _ = writeln!(
            out,
            r##"<use href="#{id}-body{wid}" transform="translate({} {})" fill="{}" filter="url(#{id}-sh)"/>"##,
            -tilt.yaw * 0.6,
            frame.shadow_offset_y,
            hex(Rgba::parse(&frame.shadow_color).expect("validated frame color"))
        );
    }
    let _ = write!(
        out,
        r##"<use href="#{id}-body{wid}" fill="{}" fill-opacity="{}"/><g clip-path="url(#{id}-clip{wid})">"##,
        hex(theme.bg),
        s.window_opacity
    );
    if l.bar_height > 0. {
        if let Some(color) = &frame.bar_color {
            let bar = plane::outline(
                &project,
                Bounds {
                    h: l.bar_height,
                    ..win
                },
                0.,
            );
            let _ = write!(
                out,
                r#"<path d="{bar}" fill="{color}" fill-opacity="{}"/>"#,
                s.window_opacity
            );
        }
        if let Some(color) = &frame.bar_separator {
            let line = plane::outline(
                &project,
                Bounds {
                    y: win.y + l.bar_height - 1.,
                    h: 1.,
                    ..win
                },
                0.,
            );
            let _ = write!(out, r#"<path d="{line}" fill="{color}"/>"#);
        }
        let cy = win.y + l.bar_height / 2.;
        let colors = ["#ff5f57", "#febc2e", "#28c840"];
        let radius = frame.button_size / 2.;
        let edge = ((l.bar_height - frame.button_size) / 2.).clamp(12., 20.);
        let step = frame.button_size + frame.button_gap;
        let bx = match frame.buttons_side {
            Side::Left => win.x + edge + radius,
            Side::Right => win.x + win.w - edge - radius - 2. * step,
        };
        let controls_x = if frame.buttons == Buttons::Windows {
            win.x + win.w - 96.
        } else {
            bx - radius
        };
        let _ = write!(
            out,
            r#"<g transform="{}">"#,
            plane::matrix(
                &project,
                controls_x,
                cy,
                if frame.buttons == Buttons::Windows {
                    96.
                } else {
                    2. * step + frame.button_size
                }
            )
        );
        match frame.buttons {
            Buttons::Traffic | Buttons::Rings | Buttons::Gnome => {
                let stroke_only = matches!(frame.buttons, Buttons::Rings);
                let gnome = matches!(frame.buttons, Buttons::Gnome);
                for (i, col) in colors.iter().enumerate() {
                    let cx = bx + i as f32 * step;
                    let fill_col = if gnome { "#555555" } else { *col };
                    if stroke_only {
                        let _ = writeln!(
                            out,
                            r#"  <circle cx="{cx:.1}" cy="{cy:.1}" r="{radius}" fill="none" stroke="{fill_col}" stroke-width="1.5"/>"#
                        );
                    } else {
                        let _ = writeln!(
                            out,
                            r#"  <circle cx="{cx:.1}" cy="{cy:.1}" r="{radius}" fill="{fill_col}"/>"#
                        );
                    }
                }
            }
            Buttons::Windows => {
                let tc = frame.title_color.as_deref().unwrap_or("#cccccc");
                let x = win.x + win.w - 92.0;
                let _ = writeln!(
                    out,
                    r#"  <line x1="{:.1}" y1="{cy:.1}" x2="{:.1}" y2="{cy:.1}" stroke="{tc}" stroke-width="1.3"/>"#,
                    x,
                    x + 10.0
                );
                let _ = writeln!(
                    out,
                    r#"  <rect x="{:.1}" y="{:.1}" width="10" height="10" fill="none" stroke="{tc}" stroke-width="1.3"/>"#,
                    x + 28.0,
                    cy - 5.0
                );
                let _ = writeln!(
                    out,
                    r#"  <path d="M{:.1},{:.1} l10,10 M{:.1},{:.1} l-10,10" stroke="{tc}" stroke-width="1.3"/>"#,
                    x + 56.0,
                    cy - 5.0,
                    x + 66.0,
                    cy - 5.0
                );
            }
            Buttons::None => {}
        }
        out.push_str("</g>");
        if !renderer.title().is_empty() {
            let tc = frame.title_color.as_deref().unwrap_or("#cccccc");
            let tx = win.x + win.w * 0.5;
            let _ = writeln!(
                out,
                r#"  <text transform="{}" x="{tx:.1}" y="{:.1}" text-anchor="middle" fill="{tc}" font-size="13">{}</text>"#,
                plane::matrix(&project, tx - 1., cy, 2.),
                cy + 4.5,
                xml_escape(renderer.title())
            );
        }
    }
    if frame.border_width > 0.
        && let Some(color) = &frame.border_color
    {
        let _ = write!(
            out,
            r##"<use href="#{id}-body{wid}" fill="none" stroke="{color}" stroke-width="{}"/>"##,
            2. * frame.border_width
        );
    }
    out.push_str("</g></g>");
}

fn overlays(out: &mut String, fx: &FrameEffects, l: &Layout, s: &Settings) {
    let (w, h) = (l.width, l.height);
    if let Some((cap, alpha)) = &fx.caption {
        let _ = write!(out, r#"<g opacity="{alpha:.3}">"#);
        let cy = match s.caption_position {
            crate::effects::CaptionPosition::Top => 36.0,
            crate::effects::CaptionPosition::Bottom => h as f32 - 28.0,
        };
        let pill_w =
            ((cap.chars().count() as f32 * s.caption_size * 0.6) + 36.0).min(w as f32 - 40.0);
        let px = (w as f32 - pill_w) * 0.5;
        let py = cy - s.caption_size * 0.85;
        let ph = s.caption_size * 1.6;
        let _ = writeln!(
            out,
            r#"  <rect x="{px:.1}" y="{py:.1}" width="{pill_w:.1}" height="{ph:.1}" rx="10" fill="{}"/>"#,
            hex(s.caption_background)
        );
        let _ = writeln!(
            out,
            r#"  <text x="{:.1}" y="{:.1}" text-anchor="middle" fill="{}" font-size="{:.1}">{}</text>"#,
            w as f32 * 0.5,
            cy + s.caption_size * 0.2,
            hex(s.caption_color),
            s.caption_size,
            xml_escape(cap)
        );
        out.push_str("</g>");
    }
    let width = |label: &str| 24. + label.chars().count() as f32 * 10.;
    let total = fx
        .keystrokes
        .iter()
        .map(|(label, _)| width(label) + 8.)
        .sum::<f32>()
        - 8.;
    let (mut x, y) = corner(s.keystrokes_position, l, total, 34.);
    for (label, alpha) in &fx.keystrokes {
        let w = width(label);
        let _ = write!(
            out,
            r##"<g opacity="{alpha:.3}"><rect x="{x}" y="{y}" width="{w}" height="34" rx="8" fill="#12121c" stroke="#858593"/><text x="{}" y="{}" font-size="16" text-anchor="middle" fill="white">{}</text></g>"##,
            x + w / 2.,
            y + 22.,
            xml_escape(label)
        );
        x += w + 8.;
    }
}

fn svg_background_def(out: &mut String, renderer: &Renderer, id: &str) -> String {
    match renderer.background() {
        Some(Background::Preset(preset)) => {
            let [a, b] = preset.base_colors();
            let _ = writeln!(
                out,
                r#"<linearGradient id="{id}-gradient" x2="0%" y2="100%"><stop stop-color="{a}"/><stop offset="1" stop-color="{b}"/></linearGradient>"#
            );
        }
        Some(Background::Gradient(colors)) => {
            let _ = write!(
                out,
                r#"<linearGradient id="{id}-gradient" x2="100%" y2="100%">"#
            );
            for (i, &color) in colors.iter().enumerate() {
                let _ = write!(
                    out,
                    r#"<stop offset="{}" stop-color="{}"/>"#,
                    i as f32 / (colors.len() - 1) as f32,
                    hex(color)
                );
            }
            out.push_str("</linearGradient>");
        }
        Some(Background::Solid(c)) => return hex(*c),
        _ => return hex(renderer.theme().bg),
    }
    format!("url(#{id}-gradient)")
}

// Use identical absolute edges for adjacent cells and both layers of block art.
// Rounding widths separately or padding backgrounds lets a seam show through at zoom.
fn cell_rect(out: &mut String, x: f32, y: f32, right: f32, bottom: f32, color: Rgba) {
    let _ = writeln!(
        out,
        r#"<path d="M{x:.3} {y:.3}H{right:.3}V{bottom:.3}H{x:.3}Z" fill="{}" shape-rendering="crispEdges"/>"#,
        hex(color)
    );
}

fn write_screen_svg(
    out: &mut String,
    screen: &vt100::Screen,
    cursor_on: bool,
    l: &crate::render::Layout,
    theme: &crate::theme::Theme,
    prefix: Option<String>,
) -> Vec<(u16, u16)> {
    let mut spans = Vec::new();
    let (rows, cols) = (screen.size().0.get(), screen.size().1.get());
    let (crow, ccol) = screen.cursor_position();
    let show_cursor = cursor_on && !screen.hide_cursor();

    for row in 0..rows {
        if let Some(prefix) = &prefix {
            let last = (0..cols).rev().find(|&col| {
                (show_cursor && row == crow && col == ccol)
                    || screen.cell(row, col).is_some_and(|c| {
                        !c.contents().trim().is_empty()
                            || c.is_wide_continuation()
                            || c.inverse()
                            || c.bgcolor() != vt100::Color::Default
                    })
            });
            let Some(last) = last else { continue };
            spans.push((row, last + 1));
            let _ = write!(out, r#"<g id="{prefix}-r{row}">"#);
        }
        let y = l.term_y + row as f32 * l.cell_h;
        let baseline = y + l.baseline;

        // 1. Cell background runs.
        let mut run_start: Option<u16> = None;
        let mut run_bg = theme.bg;
        for col in 0..=cols {
            let cell_bg = if col < cols {
                screen.cell(row, col).map(|cell| {
                    let is_cur = show_cursor && row == crow && col == ccol;
                    if is_cur {
                        theme.cursor
                    } else if cell.inverse() {
                        theme.color(cell.fgcolor(), true)
                    } else {
                        theme.color(cell.bgcolor(), false)
                    }
                })
            } else {
                None
            };
            let non_default = cell_bg.filter(|&c| c != theme.bg);
            match (run_start, non_default) {
                (Some(s), Some(c)) if c == run_bg => {
                    let _ = s;
                }
                (Some(s), other) => {
                    let x = l.term_x + s as f32 * l.cell_w;
                    cell_rect(
                        out,
                        x,
                        y,
                        l.term_x + col as f32 * l.cell_w,
                        y + l.cell_h,
                        run_bg,
                    );
                    if let Some(c) = other {
                        run_start = Some(col);
                        run_bg = c;
                    } else {
                        run_start = None;
                    }
                }
                (None, Some(c)) => {
                    run_start = Some(col);
                    run_bg = c;
                }
                (None, None) => {}
            }
        }

        // 2. Text runs.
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
            let ch = cell.contents();
            if ch.is_empty() || ch == " " {
                col += 1;
                continue;
            }
            let is_cur = show_cursor && row == crow && col == ccol;
            let style = (
                if is_cur {
                    theme.bg
                } else if cell.inverse() {
                    theme.color(cell.bgcolor(), false)
                } else {
                    theme.color(cell.fgcolor(), true)
                },
                cell.bold(),
                cell.italic(),
                cell.underline(),
            );
            // Block art spans the whole cell, including the line-height gap between glyphs.
            let block = matches!(ch, "▀" | "▄" | "█");
            let start_col = col;
            let mut text = String::from(ch);
            col += if cell.is_wide() { 2 } else { 1 };
            while col < cols {
                let Some(next) = screen.cell(row, col) else {
                    break;
                };
                if next.is_wide_continuation() {
                    col += 1;
                    continue;
                }
                let next_cur = show_cursor && row == crow && col == ccol;
                let next_style = (
                    if next_cur {
                        theme.bg
                    } else if next.inverse() {
                        theme.color(next.bgcolor(), false)
                    } else {
                        theme.color(next.fgcolor(), true)
                    },
                    next.bold(),
                    next.italic(),
                    next.underline(),
                );
                if next_style != style {
                    break;
                }
                let nch = next.contents();
                if (block && nch != ch) || (!block && matches!(nch, "▀" | "▄" | "█")) {
                    break;
                }
                if nch.is_empty() {
                    text.push(' ');
                } else {
                    text.push_str(nch);
                }
                col += if next.is_wide() { 2 } else { 1 };
            }
            let trimmed = text.trim_end();
            if trimmed.is_empty() {
                continue;
            }
            let x = l.term_x + start_col as f32 * l.cell_w;
            if block {
                let mid = y + l.cell_h / 2.;
                let top = if ch == "▄" { mid } else { y };
                let bottom = if ch == "▀" { mid } else { y + l.cell_h };
                cell_rect(
                    out,
                    x,
                    top,
                    l.term_x + col as f32 * l.cell_w,
                    bottom,
                    style.0,
                );
                continue;
            }
            let mut classes = Vec::new();
            if style.1 {
                classes.push("b");
            }
            if style.2 {
                classes.push("i");
            }
            if style.3 {
                classes.push("u");
            }
            let class_attr = if classes.is_empty() {
                String::new()
            } else {
                format!(r#" class="{}""#, classes.join(" "))
            };
            let _ = writeln!(
                out,
                r#"  <text x="{x:.1}" y="{baseline:.1}" fill="{}"{class_attr}>{}</text>"#,
                hex(style.0),
                xml_escape(trimmed)
            );
        }
        if prefix.is_some() {
            out.push_str("</g>");
        }
    }
    spans
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::effects::Timeline;
    use std::num::NonZeroU16;
    use std::path::Path;

    #[test]
    fn auto_zoom_moves_one_camera_without_repeating_the_window() {
        let s = Settings {
            auto_zoom: true,
            ..Settings::default()
        };
        let renderer = Renderer::new(&s, Path::new(".")).unwrap();
        let mut timeline = Timeline::new(
            24,
            Default::default(),
            Default::default(),
            (800., 400.),
            None,
            Default::default(),
        );
        timeline.push_zoom(
            0,
            1,
            crate::effects::ZoomSpec {
                scale: 1.22,
                focus: crate::effects::ZoomFocus::Auto,
            },
            crate::effects::Easing::Linear,
        );
        timeline.set_auto_pan(vec![(0., 0.), (0., 0.), (0.5, 0.), (1., 0.)]);
        timeline.push_caption(0, "Stay still".into(), None);
        assert_ne!(
            timeline.evaluate(1).cache_key(),
            timeline.evaluate(2).cache_key()
        );
        let rec = Recording {
            snapshots: vec![vt100::Parser::default().screen().clone()],
            frames: vec![0; 4],
            timeline,
            keystroke_frames: vec![],
        };
        let svg = render_svg(&rec, &renderer, &s);
        assert_eq!(svg.matches(r##"href="#k7-bg""##).count(), 1);
        assert_eq!(svg.matches(r##"href="#k7-w0""##).count(), 1);
        assert!(svg.contains("@keyframes k7cam"));
        assert!(svg.contains("scale(1.22000)"));
        assert!(svg.contains("Stay still"));
    }

    #[test]
    fn half_blocks_and_backgrounds_share_pixel_edges() {
        let s = Settings::default();
        let mut layout = Renderer::new(&s, Path::new(".")).unwrap().layout;
        layout.term_x = 0.;
        layout.term_y = 0.;
        layout.cell_w = 13.246;
        layout.cell_h = 31.;
        let mut parser =
            vt100::Parser::new(NonZeroU16::new(2).unwrap(), NonZeroU16::new(8).unwrap(), 0);
        parser.process("\x1b[48;2;169;153;222m▀\x1b[48;2;48;41;74m▀".as_bytes());
        let mut svg = String::new();
        write_screen_svg(&mut svg, parser.screen(), false, &layout, &s.theme, None);
        // Two adjacent backgrounds under a single foreground run, as in cassette.sh.
        assert!(svg.contains("M0.000 0.000H13.246V31.000"));
        assert!(svg.contains("M13.246 0.000H26.492V31.000"));
        assert!(svg.contains("M0.000 0.000H26.492V15.500"));
        assert_eq!(svg.matches("crispEdges").count(), 3);
    }

    #[test]
    fn space_crawl_projects_only_the_final_screen() {
        let mut s = Settings::default();
        assert!(s.apply("SpaceCrawl", "0s").is_err());
        s.apply("SpaceCrawl", "12s").unwrap();
        s.apply("PlaybackSpeed", "2").unwrap();
        s.apply("Title", "flight <07>").unwrap();
        let renderer = Renderer::new(&s, Path::new(".")).unwrap();
        let mut parser =
            vt100::Parser::new(NonZeroU16::new(8).unwrap(), NonZeroU16::new(40).unwrap(), 0);
        parser.process(b"old frame");
        let previous = parser.screen().clone();
        parser.process(b"\x1b[2J\x1b[H\x1b[1;38;2;1;2;3mA & B\r\n\r\n\x1b[0m<end>");
        let rec = Recording {
            snapshots: vec![previous, parser.screen().clone()],
            frames: vec![0, 1],
            timeline: Timeline::new(
                10,
                Default::default(),
                Default::default(),
                (480., 240.),
                None,
                Default::default(),
            ),
            keystroke_frames: vec![],
        };
        let svg = render_svg(&rec, &renderer, &s);
        assert!(!svg.contains("old frame"));
        assert!(svg.contains("flight &lt;07&gt;"));
        assert!(svg.contains(r##"fill="#010203" font-size="85.00" aria-label="A &amp; B""##));
        assert!(svg.contains("&lt;end&gt;"));
        assert_eq!(svg.matches("animation:flight 6s").count(), 2);
        assert!(svg.contains("matrix(1 0 -"));
        assert_eq!(svg, render_svg(&rec, &renderer, &s));
    }

    #[test]
    fn tilt_projects_the_window_and_each_terminal_row_over_a_fixed_wallpaper() {
        let s = Settings {
            width: 800,
            height: 460,
            frame: "macos".into(),
            margin: Some(30),
            background: Some("sunset".into()),
            ..Default::default()
        };
        let renderer = Renderer::new(&s, Path::new(".")).unwrap();
        let mut parser =
            vt100::Parser::new(NonZeroU16::new(8).unwrap(), NonZeroU16::new(40).unwrap(), 0);
        parser.process(b"first\r\nsecond");
        let tilt = TiltAngles::parse("-10 6").unwrap();
        let mut timeline = Timeline::new(
            24,
            Default::default(),
            tilt,
            (740., 400.),
            None,
            Default::default(),
        );
        timeline.push_resize(0, 1, (540., 280.), crate::effects::Easing::Linear);
        let rec = Recording {
            snapshots: vec![parser.screen().clone()],
            frames: vec![0, 0],
            timeline,
            keystroke_frames: vec![],
        };
        let svg = render_svg(&rec, &renderer, &s);
        // The projected upper edge must be wider than the lower one. CSS rotateX
        // flattened both edges to the same length when embedded as an image.
        let window = renderer.layout_for_window(540., 280.).window;
        let project = projector(window, tilt, 800);
        let width = |y| project(window.x + window.w, y).0 - project(window.x, y).0;
        assert!(width(window.y) > width(window.y + window.h) + 15.);
        let outline = plane::outline(&project, window, renderer.layout.radius);
        assert!(svg.contains(&outline));
        assert!(!svg.contains("perspective("));
        assert!(svg.contains(r##"href="#k7-s0-r1" transform="matrix("##));
        assert!(svg.contains(r#"id="k7-wave3""#));
        assert!(svg.contains(r#"id="k7-halo0""#));
        assert_eq!(svg.matches(r##"href="#k7-bg""##).count(), 1);
    }

    #[test]
    fn renders_animated_svg_with_escaped_content() {
        let mut s = Settings {
            width: 480,
            height: 240,
            frame: "macos".into(),
            title: "demo".into(),
            ..Default::default()
        };
        s.apply("Framerate", "10").unwrap();
        let renderer = Renderer::new(&s, Path::new(".")).unwrap();
        let mut p1 = vt100::Parser::new(
            NonZeroU16::new(renderer.layout.rows).unwrap(),
            NonZeroU16::new(renderer.layout.cols).unwrap(),
            0,
        );
        p1.process(b"echo <hello> & world");
        let s1 = p1.screen().clone();
        p1.process("\r\ndone! ▀▀▄█".as_bytes());
        let s2 = p1.screen().clone();
        let mut rec = Recording {
            snapshots: vec![s1, s2],
            frames: vec![0, 0, 1, 1],
            timeline: Timeline::new(
                10,
                Default::default(),
                Default::default(),
                (renderer.layout.window.w, renderer.layout.window.h),
                None,
                Default::default(),
            ),
            keystroke_frames: Vec::new(),
        };
        let svg = render_svg(&rec, &renderer, &s);
        assert!(svg.starts_with("<svg "));
        assert!(svg.contains("</svg>"));
        assert!(svg.contains("@keyframes"));
        assert!(svg.contains("&lt;hello&gt; &amp; world"));
        assert!(svg.contains("done!"));
        // Three block runs plus one cursor background in each snapshot.
        assert_eq!(svg.matches("crispEdges").count(), 5);

        // Effects must advance even when every frame shares a single terminal snapshot.
        use crate::effects::{Easing, HighlightSpec, TiltAngles, ZoomSpec};
        rec.frames.fill(0);
        rec.timeline.push_zoom(
            0,
            2,
            ZoomSpec {
                scale: 1.5,
                ..Default::default()
            },
            Easing::Linear,
        );
        rec.timeline.push_tilt(
            0,
            2,
            TiltAngles {
                pitch: 12.,
                ..Default::default()
            },
            Easing::Linear,
        );
        rec.timeline.push_resize(0, 2, (320., 180.), Easing::Linear);
        rec.timeline
            .push_card(0, 3, "<Intro>".into(), Some("A & B".into()));
        rec.timeline.push_highlight(
            0,
            1,
            HighlightSpec::Rows { start: 0, end: 1 },
            Easing::Linear,
        );
        rec.timeline.push_keystroke(0, "<Enter>".into());
        rec.timeline.set_cursor_positions(vec![(0., 0.5); 4]);
        rec.timeline.set_animated_background(true);
        s.animated_background = true;
        s.backdrop_blur = 12.;
        let svg = render_svg(&rec, &renderer, &s);
        assert_eq!(svg.matches("&lt;hello&gt;").count(), 1);
        for token in [
            "scale(1.50000)",
            "transform=\"matrix(",
            "k7-clip1",
            "&lt;Intro&gt;",
            "A &amp; B",
            "&lt;Enter&gt;",
            "k7-glow",
            "feGaussianBlur",
            "opacity=\".57\"",
            "opacity=\".71\"",
        ] {
            assert!(svg.contains(token), "missing {token}");
        }
    }
}
