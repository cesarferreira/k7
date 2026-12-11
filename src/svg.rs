//! Self-contained animated SVG export (`Output demo.svg`).
//! Produces crisp, Retina-sharp, zero-JavaScript animated SVGs suitable for
//! GitHub READMEs and documentation sites.

use crate::encode::frame_order;
use crate::frame::{Buttons, Side};
use crate::render::Renderer;
use crate::runner::Recording;
use crate::settings::Settings;
use crate::theme::Rgba;
use std::fmt::Write as _;

struct SvgFrame {
    snapshot_idx: u32,
    cursor_on: bool,
    caption: Option<String>,
    start_frame: usize,
    end_frame: usize,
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

/// Render a `Recording` to a self-contained animated SVG string.
pub fn render_svg(rec: &Recording, renderer: &Renderer, s: &Settings) -> String {
    let order = frame_order(rec, s);
    let total_frames = order.len().max(1);
    let fps = (s.framerate as f64 * s.playback_speed as f64).max(1.0);
    let total_secs = total_frames as f64 / fps;

    // Coalesce consecutive identical visual states.
    let mut segments: Vec<SvgFrame> = Vec::new();
    for (idx, &fi) in order.iter().enumerate() {
        let snap = rec.frames[fi];
        let cursor_on = !s.cursor_blink
            || (fi as u64 * 1000 / s.framerate.max(1) as u64 / 500).is_multiple_of(2);
        let fx = rec.timeline.evaluate(fi);
        let caption = fx
            .caption
            .and_then(|(t, a)| (a > 0.05 && !t.is_empty()).then_some(t));
        if let Some(last) = segments.last_mut()
            && last.snapshot_idx == snap
            && last.cursor_on == cursor_on
            && last.caption == caption
        {
            last.end_frame = idx + 1;
            continue;
        }
        segments.push(SvgFrame {
            snapshot_idx: snap,
            cursor_on,
            caption,
            start_frame: idx,
            end_frame: idx + 1,
        });
    }
    if segments.is_empty() {
        segments.push(SvgFrame {
            snapshot_idx: 0,
            cursor_on: true,
            caption: None,
            start_frame: 0,
            end_frame: 1,
        });
    }

    let l = &renderer.layout;
    let theme = renderer.theme();
    let frame = renderer.frame();
    let w = l.width;
    let h = l.height;
    let win = l.window;

    let mut out = String::with_capacity(64 * 1024);
    let _ = writeln!(
        out,
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}" role="img">"#
    );

    // Defs: drop shadow, window clip, background gradient.
    out.push_str("<defs>\n");
    if frame.shadow {
        let _ = writeln!(
            out,
            r#"  <filter id="k7-sh" x="-15%" y="-15%" width="130%" height="140%"><feDropShadow dx="0" dy="{:.1}" stdDeviation="{:.1}" flood-color="rgba(0,0,0,0.45)"/></filter>"#,
            frame.shadow_offset_y * 0.6,
            (frame.shadow_blur * 0.35).max(2.0)
        );
    }
    let _ = writeln!(
        out,
        r#"  <clipPath id="k7-win"><rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{:.1}"/></clipPath>"#,
        win.x, win.y, win.w, win.h, l.radius
    );
    let bg_fill = svg_background_def(&mut out, s, theme);
    out.push_str("</defs>\n");

    // Styles & keyframe animations.
    let font_stack = format!(
        "'{}', 'JetBrains Mono', 'SF Mono', Menlo, Consolas, monospace",
        xml_escape(&s.font_family)
    );
    let _ = writeln!(out, "<style>");
    let _ = writeln!(
        out,
        "  text {{ font-family: {font_stack}; font-size: {:.1}px; white-space: pre; }}",
        s.font_size
    );
    let _ = writeln!(out, "  .b {{ font-weight: 700; }}");
    let _ = writeln!(out, "  .i {{ font-style: italic; }}");
    let _ = writeln!(out, "  .u {{ text-decoration: underline; }}");

    if segments.len() > 1 {
        let _ = writeln!(
            out,
            "  .k7f {{ opacity: 0; animation-duration: {total_secs:.3}s; animation-iteration-count: infinite; animation-timing-function: step-end; }}"
        );
        for (i, seg) in segments.iter().enumerate() {
            let p0 = (seg.start_frame as f64 / total_frames as f64) * 100.0;
            let p1 = (seg.end_frame as f64 / total_frames as f64) * 100.0;
            let _ = writeln!(out, "  .f{i} {{ animation-name: k7a{i}; }}");
            if i == 0 {
                let _ = writeln!(
                    out,
                    "  @keyframes k7a{i} {{ 0% {{ opacity: 1; }} {p1:.4}% {{ opacity: 0; }} 100% {{ opacity: 0; }} }}"
                );
            } else if i + 1 == segments.len() {
                let _ = writeln!(
                    out,
                    "  @keyframes k7a{i} {{ 0% {{ opacity: 0; }} {p0:.4}% {{ opacity: 1; }} 100% {{ opacity: 1; }} }}"
                );
            } else {
                let _ = writeln!(
                    out,
                    "  @keyframes k7a{i} {{ 0% {{ opacity: 0; }} {p0:.4}% {{ opacity: 1; }} {p1:.4}% {{ opacity: 0; }} 100% {{ opacity: 0; }} }}"
                );
            }
        }
    }
    out.push_str("</style>\n");

    // Outer background.
    let _ = writeln!(out, r#"<rect width="{w}" height="{h}" fill="{bg_fill}"/>"#);

    // Window body + chrome.
    let filter_attr = if frame.shadow {
        r#" filter="url(#k7-sh)""#
    } else {
        ""
    };
    let _ = writeln!(
        out,
        r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{:.1}" fill="{}"{filter_attr}/>"#,
        win.x,
        win.y,
        win.w,
        win.h,
        l.radius,
        hex(theme.bg)
    );

    // Title bar if present.
    if l.bar_height > 0.0 {
        let bar_bg = frame
            .bar_color
            .as_deref()
            .and_then(|c| Rgba::parse(c).ok())
            .unwrap_or(theme.bg);
        let _ = writeln!(out, r#"<g clip-path="url(#k7-win)">"#);
        let _ = writeln!(
            out,
            r#"  <rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" fill="{}"/>"#,
            win.x,
            win.y,
            win.w,
            l.bar_height,
            hex(bar_bg)
        );
        let cy = win.y + l.bar_height * 0.5;
        let colors = ["#ff5f56", "#ffbd2e", "#27c93f"];
        let bx = match frame.buttons_side {
            Side::Left => win.x + 20.0,
            Side::Right => win.x + win.w - 60.0,
        };
        match frame.buttons {
            Buttons::Traffic | Buttons::Rings | Buttons::Gnome => {
                let stroke_only = matches!(frame.buttons, Buttons::Rings);
                let gnome = matches!(frame.buttons, Buttons::Gnome);
                for (i, col) in colors.iter().enumerate() {
                    let cx = bx + i as f32 * 20.0;
                    let fill_col = if gnome { "#555555" } else { *col };
                    if stroke_only {
                        let _ = writeln!(
                            out,
                            r#"  <circle cx="{cx:.1}" cy="{cy:.1}" r="6" fill="none" stroke="{fill_col}" stroke-width="1.5"/>"#
                        );
                    } else {
                        let _ = writeln!(
                            out,
                            r#"  <circle cx="{cx:.1}" cy="{cy:.1}" r="6" fill="{fill_col}"/>"#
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
        if !renderer.title().is_empty() {
            let tc = frame.title_color.as_deref().unwrap_or("#cccccc");
            let tx = win.x + win.w * 0.5;
            let _ = writeln!(
                out,
                r#"  <text x="{tx:.1}" y="{:.1}" text-anchor="middle" fill="{tc}" font-size="13">{}</text>"#,
                cy + 4.5,
                xml_escape(renderer.title())
            );
        }
        out.push_str("</g>\n");
    }

    // Frames.
    let multi = segments.len() > 1;
    for (i, seg) in segments.iter().enumerate() {
        let Some(screen) = rec.snapshots.get(seg.snapshot_idx as usize) else {
            continue;
        };
        if multi {
            let _ = writeln!(out, r#"<g class="k7f f{i}" clip-path="url(#k7-win)">"#);
        } else {
            let _ = writeln!(out, r#"<g clip-path="url(#k7-win)">"#);
        }
        write_screen_svg(&mut out, screen, seg.cursor_on, l, theme);
        if let Some(cap) = &seg.caption {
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
        }
        out.push_str("</g>\n");
    }

    out.push_str("</svg>\n");
    out
}

fn svg_background_def(out: &mut String, s: &Settings, theme: &crate::theme::Theme) -> String {
    let Some(bg) = s.background.as_deref() else {
        return hex(theme.bg);
    };
    let trimmed = bg.trim();
    if let Ok(c) = Rgba::parse(trimmed) {
        return hex(c);
    }
    let parts: Vec<&str> = trimmed.split_whitespace().collect();
    if parts.len() == 2
        && let (Ok(a), Ok(b)) = (Rgba::parse(parts[0]), Rgba::parse(parts[1]))
    {
        let _ = writeln!(
            out,
            r#"  <linearGradient id="k7-bg" x1="0%" y1="0%" x2="100%" y2="100%"><stop offset="0%" stop-color="{}"/><stop offset="100%" stop-color="{}"/></linearGradient>"#,
            hex(a),
            hex(b)
        );
        return "url(#k7-bg)".into();
    }
    if let Some(p) = crate::background::PRESETS
        .iter()
        .find(|p| p.name.eq_ignore_ascii_case(trimmed))
    {
        let [a, b] = p.base_colors();
        let _ = writeln!(
            out,
            r#"  <linearGradient id="k7-bg" x1="0%" y1="0%" x2="100%" y2="100%"><stop offset="0%" stop-color="{a}"/><stop offset="100%" stop-color="{b}"/></linearGradient>"#,
        );
        return "url(#k7-bg)".into();
    }
    hex(theme.bg)
}

fn write_screen_svg(
    out: &mut String,
    screen: &vt100::Screen,
    cursor_on: bool,
    l: &crate::render::Layout,
    theme: &crate::theme::Theme,
) {
    let (rows, cols) = (screen.size().0.get(), screen.size().1.get());
    let (crow, ccol) = screen.cursor_position();
    let show_cursor = cursor_on && !screen.hide_cursor();

    for row in 0..rows {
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
                    let rw = (col - s) as f32 * l.cell_w + 0.5;
                    let _ = writeln!(
                        out,
                        r#"  <rect x="{x:.1}" y="{y:.1}" width="{rw:.1}" height="{:.1}" fill="{}"/>"#,
                        l.cell_h + 0.5,
                        hex(run_bg)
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
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::effects::Timeline;
    use std::num::NonZeroU16;
    use std::path::Path;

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
        p1.process(b"\r\ndone!");
        let s2 = p1.screen().clone();
        let rec = Recording {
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
    }
}
