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
    pub(crate) waves: &'static [(&'static str, f32, f32, f32, f32, f32)],
    /// Soft radial glows: (color, cx, cy, radius) in 0..1 units.
    pub(crate) glows: &'static [(&'static str, f32, f32, f32)],
}

impl Preset {
    pub fn base_colors(&self) -> [&'static str; 2] {
        self.base
    }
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
        name: "tidepool",
        about: "Lagoon blue with sunlit turquoise ripples",
        base: ["#063456", "#051c39"],
        waves: &[
            ("#107284", 0.27, 0.08, 1.1, 0.4, -0.2),
            ("#18ada6", 0.49, 0.1, 1.4, 1.8, 0.12),
            ("#83dac5", 0.77, 0.06, 1.8, 1.1, 0.2),
        ],
        glows: &[("#ffe59e77", 0.82, 0.9, 0.5)],
    },
    Preset {
        name: "ember",
        about: "Burnt orange and rose against deep plum",
        base: ["#1a112f", "#862334"],
        waves: &[
            ("#bc3745", 0.58, 0.12, 1.3, 0.1, -0.3),
            ("#ec6a38", 0.72, 0.08, 1.6, 1.9, -0.2),
        ],
        glows: &[
            ("#ffbc6177", 0.92, 0.88, 0.45),
            ("#99387788", 0.08, 0.5, 0.6),
        ],
    },
    Preset {
        name: "porcelain",
        about: "Soft blue and apricot on warm white",
        base: ["#dae7ff", "#fff9f2"],
        waves: &[],
        glows: &[
            ("#ffb59799", 0.13, 0.9, 0.65),
            ("#808fe577", 0.88, 0.23, 0.62),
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
    Preset {
        name: "sequoia",
        about: "Deep emerald canopy and misty teal ridges",
        base: ["#0c3b35", "#041615"],
        waves: &[
            ("#135c50", 0.32, 0.08, 1.3, 0.6, 0.18),
            ("#1a7a68", 0.50, 0.08, 1.7, 2.3, -0.10),
            ("#0e4f47", 0.68, 0.07, 1.2, 3.8, 0.14),
            ("#072b28", 0.85, 0.05, 1.6, 1.1, -0.08),
        ],
        glows: &[
            ("#5eead444", 0.75, 0.18, 0.55),
            ("#14b8a633", 0.20, 0.85, 0.50),
        ],
    },
    Preset {
        name: "monterey",
        about: "Rich magenta, plum, and royal purple ribbons",
        base: ["#5b1266", "#160426"],
        waves: &[
            ("#8f1d82", 0.30, 0.10, 1.1, 0.4, 0.24),
            ("#c0269c", 0.48, 0.09, 1.5, 2.1, 0.16),
            ("#7e22ce", 0.66, 0.08, 1.2, 3.6, -0.14),
            ("#3b0764", 0.84, 0.06, 1.7, 0.9, -0.18),
        ],
        glows: &[
            ("#f472b655", 0.80, 0.22, 0.50),
            ("#a855f744", 0.18, 0.78, 0.55),
        ],
    },
    Preset {
        name: "big-sur",
        about: "Vibrant coral, cyan, and violet sweeping curves",
        base: ["#ff6b6b", "#1e1b4b"],
        waves: &[
            ("#fb923c", 0.28, 0.10, 1.2, 0.5, 0.22),
            ("#ec4899", 0.46, 0.09, 1.5, 2.0, -0.12),
            ("#6366f1", 0.65, 0.08, 1.3, 3.5, 0.16),
            ("#06b6d4", 0.82, 0.06, 1.7, 1.2, -0.15),
        ],
        glows: &[("#fef08a55", 0.25, 0.12, 0.50)],
    },
    Preset {
        name: "midnight",
        about: "Deep navy slate with electric-blue horizon glow",
        base: ["#0f172a", "#020617"],
        waves: &[
            ("#1e293b", 0.55, 0.06, 1.1, 0.8, 0.10),
            ("#0f172a", 0.78, 0.05, 1.5, 2.6, -0.08),
        ],
        glows: &[
            ("#38bdf844", 0.50, 0.15, 0.65),
            ("#6366f138", 0.85, 0.80, 0.55),
        ],
    },
    Preset {
        name: "cyberpunk",
        about: "Pitch dark indigo with neon pink and cyan glows",
        base: ["#09051a", "#03020a"],
        waves: &[],
        glows: &[
            ("#ff2a8566", 0.20, 0.25, 0.55),
            ("#00f0ff55", 0.82, 0.72, 0.55),
            ("#7c3aed44", 0.55, 0.45, 0.50),
        ],
    },
    Preset {
        name: "sakura",
        about: "Soft cherry-blossom pink waves for light demos",
        base: ["#ffe4ec", "#f9a8d4"],
        waves: &[
            ("#fbcfe8", 0.36, 0.08, 1.2, 0.7, 0.15),
            ("#f9a8d4", 0.58, 0.07, 1.5, 2.4, -0.10),
            ("#f472b6", 0.80, 0.05, 1.3, 3.9, 0.08),
        ],
        glows: &[("#ffffff99", 0.30, 0.15, 0.60)],
    },
    Preset {
        name: "lavender",
        about: "Airy lilac and periwinkle pastel gradient",
        base: ["#ede9fe", "#a5b4fc"],
        waves: &[
            ("#ddd6fe", 0.40, 0.07, 1.1, 0.4, 0.12),
            ("#c4b5fd", 0.64, 0.06, 1.4, 2.2, -0.10),
            ("#a78bfa", 0.85, 0.05, 1.6, 3.7, 0.06),
        ],
        glows: &[("#ffffff88", 0.70, 0.15, 0.60)],
    },
    Preset {
        name: "desert",
        about: "Terracotta dunes under a golden-hour sky",
        base: ["#fde68a", "#9a3412"],
        waves: &[
            ("#fdba74", 0.38, 0.07, 1.0, 0.3, 0.16),
            ("#ea580c", 0.58, 0.07, 1.3, 1.9, -0.12),
            ("#c2410c", 0.76, 0.06, 1.1, 3.4, 0.10),
            ("#7c2d12", 0.90, 0.04, 1.5, 0.8, -0.06),
        ],
        glows: &[("#fffbeb77", 0.78, 0.18, 0.45)],
    },
    Preset {
        name: "nordic",
        about: "Frosty Arctic slate blue with ice-blue folds",
        base: ["#3b4252", "#1d222b"],
        waves: &[
            ("#434c5e", 0.35, 0.07, 1.2, 0.9, 0.14),
            ("#4c566a", 0.55, 0.07, 1.5, 2.5, -0.10),
            ("#2e3440", 0.76, 0.06, 1.3, 4.0, 0.08),
        ],
        glows: &[
            ("#88c0d044", 0.78, 0.20, 0.55),
            ("#81a1c133", 0.22, 0.82, 0.50),
        ],
    },
    Preset {
        name: "obsidian",
        about: "Stealth matte black with a subtle steel sheen",
        base: ["#18181b", "#050507"],
        waves: &[],
        glows: &[
            ("#a1a1aa22", 0.50, 0.0, 0.85),
            ("#3f3f461a", 0.85, 0.90, 0.60),
        ],
    },
];

/// Format a background preset with a 24-bit ANSI gradient swatch bar.
pub fn format_swatch_line(p: &Preset, name_width: usize) -> String {
    let top = Rgba::parse(p.base[0]).unwrap_or(Rgba(0, 0, 0, 255));
    let bot = Rgba::parse(p.base[1]).unwrap_or(Rgba(0, 0, 0, 255));
    let mid = p
        .waves
        .first()
        .and_then(|w| Rgba::parse(w.0).ok())
        .or_else(|| p.glows.first().and_then(|g| Rgba::parse(g.0).ok()))
        .unwrap_or_else(|| top.mix(bot, 0.5));
    let stops = [top, top.mix(mid, 0.5), mid, mid.mix(bot, 0.5), bot];
    let mut bar = String::new();
    for c in stops {
        bar.push_str(&format!("\x1b[38;2;{};{};{}m██", c.0, c.1, c.2));
    }
    bar.push_str("\x1b[0m");
    format!("{bar}  {:<name_width$} {}", p.name, p.about)
}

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
        self.render_animated(w, h, 0.0)
    }

    pub fn render_animated(&self, w: u32, h: u32, phase: f32) -> Result<Pixmap> {
        let mut pm =
            Pixmap::new(w.max(1), h.max(1)).ok_or_else(|| anyhow!("invalid background size"))?;
        match self {
            Self::Solid(c) => pm.fill(c.skia()),
            Self::Gradient(cs) => {
                let (s, c) = (phase * 0.4).sin_cos();
                paint(&mut pm, |x, y| {
                    let rx = (x - 0.5) * c - (y - 0.5) * s + 0.5;
                    let ry = (x - 0.5) * s + (y - 0.5) * c + 0.5;
                    let t = ((rx + ry) / 2.0).clamp(0.0, 1.0) * (cs.len() - 1) as f32;
                    let i = (t.floor() as usize).min(cs.len() - 2);
                    cs[i].mix(cs[i + 1], t - i as f32)
                })
            }
            Self::Preset(p) => render_preset(&mut pm, p, phase),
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

pub(crate) fn wave_height(x: f32, base: f32, amp: f32, freq: f32, phase: f32, tilt: f32) -> f32 {
    let tau = std::f32::consts::TAU;
    base + tilt * (x - 0.5)
        + amp * (x * freq * tau + phase).sin()
        + amp * 0.35 * (x * freq * 2.3 * tau + phase * 1.7).sin()
}

fn render_preset(pm: &mut Pixmap, p: &Preset, anim_phase: f32) {
    let c = |s: &str| Rgba::parse(s).expect("preset colors are valid");
    let top = c(p.base[0]);
    let bottom = c(p.base[1]);
    let waves: Vec<_> = p
        .waves
        .iter()
        .enumerate()
        .map(|(i, w)| {
            let speed = if i % 2 == 0 { 0.55 } else { -0.42 };
            (c(w.0), w.1, w.2, w.3, w.4 + anim_phase * speed, w.5)
        })
        .collect();
    let glows: Vec<_> = p
        .glows
        .iter()
        .enumerate()
        .map(|(i, g)| {
            let off = anim_phase * 0.45 + i as f32 * 1.7;
            let dx = if anim_phase.abs() > 1e-4 {
                0.05 * off.sin()
            } else {
                0.0
            };
            let dy = if anim_phase.abs() > 1e-4 {
                0.04 * off.cos()
            } else {
                0.0
            };
            (c(g.0), g.1 + dx, g.2 + dy, g.3)
        })
        .collect();
    let aspect = pm.width() as f32 / pm.height() as f32;
    let edge = 1.5 / pm.height() as f32;
    paint(pm, |x, y| {
        let mut col = top.mix(bottom, y);
        for &(wc, base, amp, freq, phase, tilt) in &waves {
            let curve = wave_height(x, base, amp, freq, phase, tilt);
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
