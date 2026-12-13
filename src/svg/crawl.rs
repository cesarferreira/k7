//! A cinematic SVG presentation of the final terminal screen. Each row is a
//! separate plane: moving away from the camera shrinks both type and spacing.
use super::{hex, xml_escape};
use crate::{render::Renderer, settings::Settings};
use std::{fmt::Write as _, time::Duration};

pub(super) fn render(
    screen: &vt100::Screen,
    renderer: &Renderer,
    s: &Settings,
    duration: Duration,
) -> String {
    let (_, width) = screen.size();
    let rows: Vec<_> = screen.rows(0, width.get()).collect();
    let first = rows
        .iter()
        .position(|line| !line.trim().is_empty())
        .unwrap_or_default();
    let end = rows
        .iter()
        .rposition(|line| !line.trim().is_empty())
        .map_or(0, |i| i + 1);
    // Leave a beat between loops; preserve intentional blank lines within the log.
    let slots = end - first + 10;
    let seconds = duration.as_secs_f64() / s.playback_speed as f64;
    let mut out = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{}" height="{}" viewBox="-600 0 1200 675" style="background:#030511" role="img"><title>{}</title>"##,
        renderer.layout.width,
        renderer.layout.height,
        xml_escape(&s.title)
    );
    let (sky, planet) = include_str!("orbit.svg")
        .split_once(r#"<g id="stars"/>"#)
        .expect("starfield layer");
    out.push_str(sky);
    stars(&mut out);
    out.push_str(planet);
    projection(&mut out, slots);
    let _ = writeln!(
        out,
        r##"<g font-family="'{}','DejaVu Sans Mono',monospace" text-anchor="middle" font-weight="bold">"##,
        xml_escape(&s.font_family)
    );
    if !s.title.is_empty() {
        let _ = writeln!(
            out,
            r##"<g fill="#b3e5ff" font-size="14" letter-spacing="3"><path d="M-558 31l7 6-7 6m11 0h9" fill="none" stroke="#6afeed" stroke-width="2.5"/><text x="-524" y="43" text-anchor="start">{}</text></g>"##,
            xml_escape(&s.title)
        );
    }
    for (row, raw) in rows.iter().enumerate().take(end).skip(first) {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        let cell = (0..width.get())
            .filter_map(|col| screen.cell(row as u16, col))
            .find(|c| !c.contents().trim().is_empty());
        let color = match cell.map(|c| c.fgcolor()) {
            None | Some(vt100::Color::Default) => "#ffda72".to_owned(),
            Some(c) => hex(s.theme.color(c, true)),
        };
        let heading = cell.is_some_and(|c| c.bold());
        let size = if heading { 85.0_f32 } else { 56.0_f32 };
        let size = size.min(1660. / line.chars().count() as f32);
        // Start with the opening heading already in view, then stream rows from below.
        let age = (slots + 5 - (row - first)) % slots;
        let delay = seconds * age as f64 / slots as f64;
        let _ = writeln!(
            out,
            r#"<g style="animation:flight {seconds}s linear -{delay:.5}s infinite" fill="{color}" font-size="{size:.2}" aria-label="{}">"#,
            xml_escape(line)
        );
        // Lean glyphs toward the vanishing point, without relying on CSS 3D
        // transforms (flattened by some SVG viewers). Keep complex scripts intact.
        if line.is_ascii() {
            for (i, ch) in line.char_indices().filter(|(_, ch)| *ch != ' ') {
                let x = (i as f32 - (line.len() - 1) as f32 / 2.) * size * 0.61;
                let _ = write!(
                    out,
                    r#"<text transform="matrix(1 0 {:.3} 1 {x:.1} 0)">{}</text>"#,
                    x / 614.,
                    xml_escape(&ch.to_string())
                );
            }
        } else {
            let _ = write!(out, "<text>{}</text>", xml_escape(line));
        }
        out.push_str("</g>\n");
    }
    out.push_str("</g></svg>\n");
    out
}

fn projection(out: &mut String, slots: usize) {
    out.push_str("<style>@keyframes flight{");
    // Pinhole projection: y = horizon + focal_length / depth. Sample the curve
    // once, not once per frame or row. The browser interpolates between samples.
    let travel = slots.min(13);
    for step in 0..=travel * 4 {
        let age = step as f32 / 4.;
        let scale = 1. / (1. + 0.24 * age);
        let y = 120. + 614. * scale;
        let alpha = ((travel as f32 - age) / 4.).min(1.);
        let _ = write!(
            out,
            "{:.4}%{{transform:translateY({y:.2}px) scale({scale:.5},{:.5});opacity:{alpha:.3}}}",
            100. * age / slots as f32,
            0.89 * scale.powf(1.28)
        );
    }
    out.push_str("100%{opacity:0}}</style>\n");
}

fn stars(out: &mut String) {
    // Deterministic star positions keep repeated renders and repository diffs stable.
    let mut seed = 7_u32;
    let mut rand = |limit: u32| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) % limit
    };
    for (count, size, color) in [
        (340, 1.0, "#8eafe4"),
        (130, 1.8, "#eef5ff"),
        (24, 2.6, "#9ffcff"),
    ] {
        let mut path = String::new();
        for _ in 0..count {
            let _ = write!(path, "M{} {}h.1", rand(1200) as i32 - 600, rand(315));
        }
        let _ = writeln!(
            out,
            r#"<path d="{path}" stroke="{color}" stroke-width="{size}" stroke-linecap="round"><animate attributeName="opacity" values=".35;1;.35" dur="{}s" repeatCount="indefinite"/></path>"#,
            rand(5) + 3
        );
    }
    for _ in 0..7 {
        let _ = write!(
            out,
            r##"<path d="M-7 0L-.7 -.7 0 -7 .7 -.7 7 0 .7 .7 0 7 -.7 .7Z" fill="#cdfaff" opacity=".9" transform="translate({} {})"/>"##,
            rand(1100) as i32 - 550,
            rand(125) + 45
        );
    }
}
