//! Backgrounds behind the window: procedural wallpapers, solid colors,
//! gradients, or an image file (cover-fit).

use crate::theme::Rgba;
use anyhow::{Context, Result, anyhow};
use std::path::{Path, PathBuf};
use tiny_skia::Pixmap;

#[derive(Debug, Clone)]
pub enum Background {
    Solid(Rgba),
    Gradient(Vec<Rgba>),
    Preset(&'static Preset),
    Image(PathBuf),
}

#[derive(Debug)]
pub struct Preset {
    pub name: &'static str,
    pub about: &'static str,
    /// Top-to-bottom base gradient.
    base: [&'static str; 2],
    /// Wave bands drawn back to front: (color, baseline 0..1, amplitude, frequency, phase, tilt).
    waves: &'static [(&'static str, f32, f32, f32, f32, f32)],
    /// Soft radial glows: (color, cx, cy, radius) in 0..1 units.
    glows: &'static [(&'static str, f32, f32, f32)],
}

pub const PRESETS: &[Preset] = &[
    Preset {
        name: "sonoma",
        about: "Deep indigo and violet waves",
        base: ["#2a0f7a", "#12062e"],
        waves: &[
            ("#4b1fb0", 0.30, 0.10, 1.2, 0.3, 0.25),
            ("#6a2bd1", 0.48, 0.09, 1.6, 1.9, 0.18),
            ("#8b3fe0", 0.66, 0.07, 1.1, 3.4, -0.10),
            ("#3d1192", 0.80, 0.06, 1.9, 5.0, -0.22),
            ("#1a0646", 0.93, 0.05, 1.4, 0.8, 0.05),
        ],
        glows: &[
            ("#c04dff55", 0.85, 0.15, 0.55),
            ("#3b6bff44", 0.1, 0.9, 0.5),
        ],
    },
    Preset {
        name: "ventura",
        about: "Warm amber and orange folds",
        base: ["#f6a04d", "#7a1f0b"],
        waves: &[
            ("#f9b35b", 0.28, 0.09, 1.1, 0.8, 0.30),
            ("#f28a32", 0.45, 0.09, 1.5, 2.2, 0.20),
            ("#e0611e", 0.62, 0.08, 1.2, 4.0, -0.12),
            ("#b23a12", 0.79, 0.06, 1.7, 1.0, -0.20),
            ("#6d1c08", 0.92, 0.05, 1.3, 2.7, 0.05),
        ],
        glows: &[("#ffe29a66", 0.2, 0.1, 0.6)],
    },
    Preset {
        name: "ocean",
        about: "Teal and deep-sea blue swells",
        base: ["#0b5d8f", "#03152e"],
        waves: &[
            ("#0f7fb0", 0.32, 0.09, 1.3, 1.0, 0.2),
            ("#0a95b5", 0.50, 0.08, 1.7, 2.6, 0.12),
            ("#08739a", 0.67, 0.07, 1.2, 4.2, -0.15),
            ("#04395e", 0.83, 0.06, 1.6, 0.4, -0.08),
        ],
        glows: &[("#5ff2e566", 0.8, 0.2, 0.5)],
    },
    Preset {
        name: "sunset",
        about: "Pink to orange dusk gradient with soft hills",
        base: ["#ff7eb3", "#ff9a5a"],
        waves: &[
            ("#ff6f91", 0.55, 0.07, 1.0, 0.5, 0.15),
            ("#e8577f", 0.70, 0.06, 1.4, 2.0, -0.1),
            ("#9b3d6b", 0.84, 0.05, 1.2, 3.3, 0.08),
            ("#4a1f45", 0.94, 0.04, 1.6, 1.2, 0.0),
        ],
        glows: &[("#fff2b088", 0.5, 0.35, 0.35)],
    },
    Preset {
        name: "forest",
        about: "Layered green hills",
        base: ["#9fd8a8", "#103c2a"],
        waves: &[
            ("#6cc28a", 0.40, 0.08, 1.2, 0.2, 0.15),
            ("#3f9a66", 0.57, 0.08, 1.6, 2.4, -0.1),
            ("#24734b", 0.73, 0.06, 1.3, 4.1, 0.12),
            ("#0f3f28", 0.88, 0.05, 1.8, 1.3, -0.05),
        ],
        glows: &[],
    },
    Preset {
        name: "aurora",
        about: "Dark night with green and violet glows",
        base: ["#081226", "#04060f"],
        waves: &[],
        glows: &[
            ("#2ef0a066", 0.25, 0.30, 0.55),
            ("#7b4dff66", 0.75, 0.25, 0.5),
            ("#00c2ff44", 0.55, 0.85, 0.5),
        ],
    },
    Preset {
        name: "graphite",
        about: "Neutral dark grey with a soft vignette",
        base: ["#3a3d45", "#15161a"],
        waves: &[],
        glows: &[("#ffffff14", 0.5, 0.0, 0.9)],
    },
    Preset {
        name: "paper",
        about: "Light warm grey, good for light themes",
        base: ["#f4f1ec", "#dcd7cf"],
        waves: &[],
        glows: &[("#ffffffaa", 0.3, 0.1, 0.7)],
    },
];

impl Background {
    /// `sonoma` | `#1e1e2e` | `#ff0080 #7928ca` (gradient) | path to png/jpg.
    pub fn parse(value: &str, base: &Path) -> Result<Self> {
        let v = value.trim();
        if let Some(p) = PRESETS.iter().find(|p| p.name.eq_ignore_ascii_case(v)) {
            return Ok(Self::Preset(p));
        }
        if v.starts_with('#') || v.eq_ignore_ascii_case("transparent") {
            let colors = v
                .split(|c: char| c == ',' || c.is_whitespace())
                .filter(|s| !s.is_empty())
                .map(Rgba::parse)
                .collect::<Result<Vec<_>>>()?;
            return Ok(if colors.len() == 1 {
                Self::Solid(colors[0])
            } else {
                Self::Gradient(colors)
            });
        }
        let path = base.join(v);
        if path.is_file() {
            return Ok(Self::Image(path));
        }
        let names: Vec<_> = PRESETS.iter().map(|p| p.name).collect();
        Err(anyhow!(
            "unknown background `{v}`: use a preset ({}), a #hex color, \"#a #b\" gradient, or an image path",
            names.join(", ")
        ))
    }

    pub fn render(&self, w: u32, h: u32) -> Result<Pixmap> {
        let mut pm =
            Pixmap::new(w.max(1), h.max(1)).ok_or_else(|| anyhow!("invalid background size"))?;
        match self {
            Self::Solid(c) => pm.fill(c.skia()),
            Self::Gradient(cs) => paint(&mut pm, |x, y| {
                // Diagonal gradient across the stops.
                let t = ((x + y) / 2.0).clamp(0.0, 1.0) * (cs.len() - 1) as f32;
                let i = (t.floor() as usize).min(cs.len() - 2);
                cs[i].mix(cs[i + 1], t - i as f32)
            }),
            Self::Preset(p) => render_preset(&mut pm, p),
            Self::Image(path) => {
                let img = image::open(path)
                    .with_context(|| format!("loading {}", path.display()))?
                    .to_rgba8();
                let (iw, ih) = (img.width() as f32, img.height() as f32);
                let scale = (w as f32 / iw).max(h as f32 / ih);
                let resized = image::imageops::resize(
                    &img,
                    (iw * scale).ceil() as u32,
                    (ih * scale).ceil() as u32,
                    image::imageops::FilterType::Triangle,
                );
                let ox = (resized.width() - w) / 2;
                let oy = (resized.height() - h) / 2;
                let data = pm.data_mut();
                for y in 0..h {
                    for x in 0..w {
                        let p = resized.get_pixel(x + ox, y + oy).0;
                        let a = p[3] as u32;
                        let i = ((y * w + x) * 4) as usize;
                        data[i] = (p[0] as u32 * a / 255) as u8;
                        data[i + 1] = (p[1] as u32 * a / 255) as u8;
                        data[i + 2] = (p[2] as u32 * a / 255) as u8;
                        data[i + 3] = p[3];
                    }
                }
            }
        }
        Ok(pm)
    }
}

fn paint(pm: &mut Pixmap, f: impl Fn(f32, f32) -> Rgba) {
    let (w, h) = (pm.width(), pm.height());
    let data = pm.data_mut();
    for y in 0..h {
        for x in 0..w {
            let c = f(x as f32 / w as f32, y as f32 / h as f32);
            let i = ((y * w + x) * 4) as usize;
            let a = c.3 as u32;
            data[i] = (c.0 as u32 * a / 255) as u8;
            data[i + 1] = (c.1 as u32 * a / 255) as u8;
            data[i + 2] = (c.2 as u32 * a / 255) as u8;
            data[i + 3] = c.3;
        }
    }
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn render_preset(pm: &mut Pixmap, p: &Preset) {
    let c = |s: &str| Rgba::parse(s).expect("preset colors are valid");
    let top = c(p.base[0]);
    let bottom = c(p.base[1]);
    let waves: Vec<_> = p
        .waves
        .iter()
        .map(|w| (c(w.0), w.1, w.2, w.3, w.4, w.5))
        .collect();
    let glows: Vec<_> = p.glows.iter().map(|g| (c(g.0), g.1, g.2, g.3)).collect();
    let aspect = pm.width() as f32 / pm.height() as f32;
    let edge = 1.5 / pm.height() as f32;
    paint(pm, |x, y| {
        let mut col = top.mix(bottom, y);
        for &(wc, base, amp, freq, phase, tilt) in &waves {
            let tau = std::f32::consts::TAU;
            let curve = base
                + tilt * (x - 0.5)
                + amp * (x * freq * tau + phase).sin()
                + amp * 0.35 * (x * freq * 2.3 * tau + phase * 1.7).sin();
            let inside = smoothstep(curve - edge, curve + edge, y);
            if inside > 0.0 {
                // Lit crest fading into the band's body gives the folded-silk look.
                let depth = ((y - curve) / 0.18).clamp(0.0, 1.0);
                let lit = wc.mix(Rgba(255, 255, 255, 255), 0.10 * (1.0 - depth));
                let body = lit.mix(Rgba(0, 0, 0, 255), 0.25 * depth);
                // Darker rim just above the crest = cast shadow on the band behind.
                col = col.mix(body, inside);
            } else {
                let shade = 1.0 - smoothstep(curve - 0.05, curve, y);
                col = col.mix(Rgba(0, 0, 0, 255), 0.18 * (1.0 - shade));
            }
        }
        for &(gc, cx, cy, r) in &glows {
            let dx = (x - cx) * aspect;
            let dy = y - cy;
            let d = (dx * dx + dy * dy).sqrt() / r;
            let t = (1.0 - d).clamp(0.0, 1.0);
            let t = t * t * (gc.3 as f32 / 255.0);
            col = col.mix(gc.with_alpha(255), t);
        }
        col
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_variants() {
        let base = Path::new(".");
        assert!(matches!(
            Background::parse("Sonoma", base).unwrap(),
            Background::Preset(_)
        ));
        assert!(matches!(
            Background::parse("#123456", base).unwrap(),
            Background::Solid(_)
        ));
        assert!(matches!(
            Background::parse("#000 #fff", base).unwrap(),
            Background::Gradient(_)
        ));
        assert!(Background::parse("does-not-exist.png", base).is_err());
    }

    #[test]
    fn presets_render() {
        for p in PRESETS {
            let pm = Background::Preset(p).render(64, 40).unwrap();
            assert_eq!(pm.pixel(10, 10).unwrap().alpha(), 255, "{}", p.name);
        }
    }
}
