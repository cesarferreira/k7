use super::hex;
use crate::background::{Preset, wave_height};
use crate::render::Bounds;
use crate::theme::Rgba;
use std::fmt::Write as _;

/// Reuse each sampled crest at increasing depths to shade the band along its
/// curve (a straight SVG gradient would light only one side of a hill).
pub(super) fn layers(out: &mut String, preset: &Preset, id: &str, screen: Bounds) {
    let Bounds { x, y, w, h } = screen;
    let _ = write!(
        out,
        r#"<g clip-path="url(#{id}-display)"><g transform="translate({x} {y})">"#
    );
    for (i, &(color, base, amp, freq, phase, tilt)) in preset.waves.iter().enumerate() {
        let color = Rgba::parse(color).expect("valid preset color");
        let mut path = String::new();
        for step in 0..=96 {
            let t = step as f32 / 96.;
            let crest = wave_height(t, base, amp, freq, phase, tilt);
            let _ = write!(path, "{:.1},{:.1} ", t * w, crest * h);
        }
        let _ = writeln!(
            out,
            r#"<defs><path id="{id}-wave{i}" d="M{path}V{}H0Z"/></defs>"#,
            h * 1.1
        );
        for step in 1..=6 {
            let _ = write!(
                out,
                r##"<use href="#{id}-wave{i}" y="{:.1}" opacity=".032"/>"##,
                -0.05 * h * step as f32 / 6.
            );
        }
        for step in 0..=24 {
            let depth = step as f32 / 24.;
            let lit = color.mix(Rgba(255, 255, 255, 255), 0.10 * (1. - depth));
            let body = lit.mix(Rgba(0, 0, 0, 255), 0.25 * depth);
            let _ = write!(
                out,
                r##"<use href="#{id}-wave{i}" y="{:.1}" fill="{}"/>"##,
                depth * h * 0.18,
                hex(body)
            );
        }
    }
    for (i, &(color, cx, cy, r)) in preset.glows.iter().enumerate() {
        let color = Rgba::parse(color).expect("valid preset color");
        let _ = write!(out, r#"<radialGradient id="{id}-halo{i}">"#);
        for step in 0..=6 {
            let t = step as f32 / 6.;
            let _ = write!(
                out,
                r#"<stop offset="{t:.3}" stop-color="{}" stop-opacity="{:.3}"/>"#,
                hex(color.with_alpha(255)),
                (1. - t).powi(2) * color.3 as f32 / 255.
            );
        }
        let _ = writeln!(
            out,
            r#"</radialGradient><circle cx="{}" cy="{}" r="{}" fill="url(#{id}-halo{i})"/>"#,
            cx * w,
            cy * h,
            r * h
        );
    }
    out.push_str("</g></g>");
}
