//! Font discovery (fontdb) + rasterization (fontdue) with per-glyph fallback.

use anyhow::{Context, Result, anyhow};
use fontdb::{Database, Family, Query, Stretch, Style, Weight};
use fontdue::{Font, FontSettings};
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

pub struct Glyph {
    /// Offset of the bitmap's left edge from the pen position.
    pub left: i32,
    /// Offset of the bitmap's top edge from the baseline (negative = above).
    pub top: i32,
    pub width: usize,
    pub height: usize,
    pub coverage: Vec<u8>,
    /// Straight-alpha RGBA bitmap for color emoji (overrides `coverage` when `Some`).
    pub color_rgba: Option<Vec<u8>>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Variant {
    pub bold: bool,
    pub italic: bool,
}

#[derive(Clone)]
pub struct Fonts {
    db: Arc<Database>,
    family_name: String,
    /// regular, bold, italic, bold-italic
    faces: [Arc<Font>; 4],
    face_ids: [fontdb::ID; 4],
    emoji_ids: Vec<fontdb::ID>,
    fallbacks: HashMap<fontdb::ID, Option<Arc<Font>>>,
    fallback_for: HashMap<char, Option<Arc<Font>>>,
    cache: HashMap<(char, Variant, u32), Arc<Glyph>>,
    ligature_cache: HashMap<(String, Variant, u32), Option<Arc<Glyph>>>,
    pub size: f32,
    pub ascent: f32,
    pub descent: f32,
    pub advance: f32,
}

const MONO_FALLBACKS: &[&str] = &[
    "JetBrains Mono",
    "SF Mono",
    "Menlo",
    "Cascadia Code",
    "Fira Code",
    "Hack",
    "DejaVu Sans Mono",
    "Liberation Mono",
    "Noto Sans Mono",
    "Ubuntu Mono",
    "Consolas",
];

fn load(db: &Database, id: fontdb::ID) -> Option<Font> {
    db.with_face_data(id, |data, index| {
        Font::from_bytes(
            data,
            FontSettings {
                collection_index: index,
                scale: 40.0,
                ..Default::default()
            },
        )
        .ok()
    })
    .flatten()
}

impl Fonts {
    pub fn new(family: &str, size: f32) -> Result<Self> {
        let mut db = Database::new();
        db.load_system_fonts();
        let custom_family = if Path::new(family).is_file() {
            let before: Vec<_> = db.faces().map(|f| f.id).collect();
            db.load_font_file(family)
                .with_context(|| format!("loading font {family}"))?;
            db.faces()
                .find(|f| !before.contains(&f.id))
                .and_then(|f| f.families.first().map(|n| n.0.clone()))
        } else {
            None
        };
        let family = custom_family.as_deref().unwrap_or(family);

        let mut families: Vec<&str> = vec![family];
        families.extend(MONO_FALLBACKS.iter().filter(|f| **f != family));
        let pick = |weight: Weight, style: Style| -> Option<fontdb::ID> {
            for fam in &families {
                let q = Query {
                    families: &[Family::Name(fam)],
                    weight,
                    stretch: Stretch::Normal,
                    style,
                };
                if let Some(id) = db.query(&q) {
                    // fontdb happily returns a different family's face; insist on the name.
                    let face = db.face(id)?;
                    if face
                        .families
                        .iter()
                        .any(|(n, _)| n.eq_ignore_ascii_case(fam))
                    {
                        return Some(id);
                    }
                }
            }
            db.query(&Query {
                families: &[Family::Monospace],
                weight,
                stretch: Stretch::Normal,
                style,
            })
        };
        let regular_id = pick(Weight::NORMAL, Style::Normal).ok_or_else(|| {
            anyhow!("no monospace font found; install one or `Set FontFamily \"/path/font.ttf\"`")
        })?;
        let family_name = db
            .face(regular_id)
            .and_then(|face| face.families.first())
            .map(|(name, _)| name.clone())
            .context("selected font has no family name")?;
        let regular =
            Arc::new(load(&db, regular_id).ok_or_else(|| anyhow!("failed to load font"))?);
        let variant = |w, s| -> (fontdb::ID, Arc<Font>) {
            match pick(w, s)
                .filter(|id| *id != regular_id)
                .and_then(|id| load(&db, id).map(|f| (id, f)))
            {
                Some((id, f)) => (id, Arc::new(f)),
                None => (regular_id, regular.clone()),
            }
        };
        let (bold_id, bold) = variant(Weight::BOLD, Style::Normal);
        let (italic_id, italic) = variant(Weight::NORMAL, Style::Italic);
        let (bi_id, bi) = variant(Weight::BOLD, Style::Italic);
        let faces = [regular.clone(), bold, italic, bi];
        let face_ids = [regular_id, bold_id, italic_id, bi_id];
        let emoji_ids: Vec<fontdb::ID> = db
            .faces()
            .filter(|f| {
                f.families
                    .iter()
                    .any(|(n, _)| n.to_ascii_lowercase().contains("emoji"))
            })
            .map(|f| f.id)
            .collect();
        let lm = regular
            .horizontal_line_metrics(size)
            .ok_or_else(|| anyhow!("font has no horizontal metrics"))?;
        let advance = regular.metrics('M', size).advance_width;
        Ok(Self {
            db: Arc::new(db),
            family_name,
            faces,
            face_ids,
            emoji_ids,
            fallbacks: HashMap::new(),
            fallback_for: HashMap::new(),
            cache: HashMap::new(),
            ligature_cache: HashMap::new(),
            size,
            ascent: lm.ascent,
            descent: lm.descent,
            advance,
        })
    }

    pub fn family_name(&self) -> &str {
        &self.family_name
    }

    /// A proportional UI font for window titles (falls back to the mono face).
    pub fn ui_font(&mut self, bold: bool) -> Arc<Font> {
        let weight = if bold {
            Weight::SEMIBOLD
        } else {
            Weight::NORMAL
        };
        let fams = [
            Family::Name("SF Pro Text"),
            Family::Name("Inter"),
            Family::Name("Segoe UI"),
            Family::Name("Ubuntu"),
            Family::Name("Cantarell"),
            Family::Name("Noto Sans"),
            Family::Name("DejaVu Sans"),
            Family::SansSerif,
        ];
        for fam in fams {
            let q = Query {
                families: &[fam],
                weight,
                stretch: Stretch::Normal,
                style: Style::Normal,
            };
            if let Some(f) = self.db.query(&q).and_then(|id| load(&self.db, id)) {
                return Arc::new(f);
            }
        }
        self.faces[if bold { 1 } else { 0 }].clone()
    }

    fn face_for(&mut self, c: char, v: Variant) -> Arc<Font> {
        let idx = v.bold as usize + 2 * v.italic as usize;
        let primary = &self.faces[idx];
        if primary.lookup_glyph_index(c) != 0 || c == ' ' {
            return primary.clone();
        }
        if self.faces[0].lookup_glyph_index(c) != 0 {
            return self.faces[0].clone();
        }
        if let Some(f) = self.fallback_for.get(&c) {
            return f.clone().unwrap_or_else(|| self.faces[idx].clone());
        }
        let found = self.find_fallback(c);
        self.fallback_for.insert(c, found.clone());
        found.unwrap_or_else(|| self.faces[idx].clone())
    }

    fn find_fallback(&mut self, c: char) -> Option<Arc<Font>> {
        let mut ids: Vec<(bool, fontdb::ID)> = self
            .db
            .faces()
            .filter(|f| !f.families.iter().any(|(n, _)| n.contains("Emoji")))
            .map(|f| (!f.monospaced, f.id))
            .collect();
        ids.sort_by_key(|(not_mono, _)| *not_mono);
        for (_, id) in ids {
            let has = self
                .db
                .with_face_data(id, |data, i| {
                    ttf_parser::Face::parse(data, i)
                        .ok()
                        .and_then(|f| f.glyph_index(c))
                        .is_some()
                })
                .unwrap_or(false);
            if !has {
                continue;
            }
            let db = &self.db;
            let font = self
                .fallbacks
                .entry(id)
                .or_insert_with(|| load(db, id).map(Arc::new))
                .clone();
            if font.is_some() {
                return font;
            }
        }
        None
    }

    pub fn glyph(&mut self, c: char, v: Variant) -> Arc<Glyph> {
        let key = (c, v, self.size.to_bits());
        if let Some(g) = self.cache.get(&key) {
            return g.clone();
        }
        if !c.is_ascii()
            && is_emoji_candidate(c)
            && let Some(g) = self.rasterize_color_emoji(c)
        {
            self.cache.insert(key, g.clone());
            return g;
        }
        let font = self.face_for(c, v);
        let (m, coverage) = font.rasterize(c, self.size);
        let g = Arc::new(Glyph {
            left: m.xmin,
            top: -(m.ymin + m.height as i32),
            width: m.width,
            height: m.height,
            coverage,
            color_rgba: None,
        });
        self.cache.insert(key, g.clone());
        g
    }

    /// Try to shape an operator sequence (e.g. `->`, `=>`, `!=`, `::`) into a
    /// single OpenType ligature glyph using `swash`.
    pub fn ligature(&mut self, seq: &str, v: Variant) -> Option<Arc<Glyph>> {
        if seq.len() < 2 {
            return None;
        }
        let key = (seq.to_string(), v, self.size.to_bits());
        if let Some(cached) = self.ligature_cache.get(&key) {
            return cached.clone();
        }
        let idx = v.bold as usize + 2 * v.italic as usize;
        let face_id = self.face_ids[idx];
        let size = self.size;
        let result = self
            .db
            .with_face_data(face_id, |data, face_index| {
                let font = swash::FontRef::from_index(data, face_index as usize)?;
                let mut shape_ctx = swash::shape::ShapeContext::new();
                let mut shaper = shape_ctx
                    .builder(font)
                    .size(size)
                    .features(&[("calt", 1), ("liga", 1)])
                    .build();
                shaper.add_str(seq);
                let mut glyph_ids: Vec<u16> = Vec::new();
                shaper.shape_with(|cluster| {
                    for g in cluster.glyphs {
                        if g.id != 0 {
                            glyph_ids.push(g.id);
                        }
                    }
                });
                // A true ligature collapses N characters into 1 glyph (or fewer than N
                // where the first glyph differs from the unshaped first char).
                let first_unshaped = seq.chars().next().map(|c| font.charmap().map(c))?;
                if glyph_ids.len() != 1 || glyph_ids[0] == first_unshaped {
                    return None;
                }
                let gid = glyph_ids[0];
                let mut scale_ctx = swash::scale::ScaleContext::new();
                let mut scaler = scale_ctx.builder(font).size(size).hint(true).build();
                let img = swash::scale::Render::new(&[swash::scale::Source::Outline])
                    .format(swash::zeno::Format::Alpha)
                    .render(&mut scaler, gid)?;
                let w = img.placement.width as usize;
                let h = img.placement.height as usize;
                if w == 0 || h == 0 {
                    return None;
                }
                Some(Arc::new(Glyph {
                    left: img.placement.left,
                    top: -img.placement.top,
                    width: w,
                    height: h,
                    coverage: img.data,
                    color_rgba: None,
                }))
            })
            .flatten();
        self.ligature_cache.insert(key, result.clone());
        result
    }

    fn rasterize_color_emoji(&self, c: char) -> Option<Arc<Glyph>> {
        use swash::scale::{Render, ScaleContext, Source, StrikeWith, image::Content};
        let size = self.size;
        for &id in &self.emoji_ids {
            let rendered = self
                .db
                .with_face_data(id, |data, face_index| {
                    let font = swash::FontRef::from_index(data, face_index as usize)?;
                    let gid = font.charmap().map(c);
                    if gid == 0 {
                        return None;
                    }
                    let mut ctx = ScaleContext::new();
                    let mut scaler = ctx.builder(font).size(size).build();
                    let img = Render::new(&[
                        Source::ColorBitmap(StrikeWith::BestFit),
                        Source::ColorOutline(0),
                        Source::Outline,
                    ])
                    .render(&mut scaler, gid)?;
                    let w = img.placement.width as usize;
                    let h = img.placement.height as usize;
                    if w == 0 || h == 0 {
                        return None;
                    }
                    match img.content {
                        Content::Color => {
                            let target = size.round().max(1.0) as u32;
                            if w as u32 > target + 4 || h as u32 > target + 4 {
                                let src = image::RgbaImage::from_raw(w as u32, h as u32, img.data)?;
                                let scale = (target as f32 / w.max(h) as f32).min(1.0);
                                let nw = (w as f32 * scale).round().max(1.0) as u32;
                                let nh = (h as f32 * scale).round().max(1.0) as u32;
                                let resized = image::imageops::resize(
                                    &src,
                                    nw,
                                    nh,
                                    image::imageops::FilterType::Triangle,
                                );
                                Some(Arc::new(Glyph {
                                    left: 0,
                                    top: -(nh as i32) + (size * 0.15).round() as i32,
                                    width: nw as usize,
                                    height: nh as usize,
                                    coverage: Vec::new(),
                                    color_rgba: Some(resized.into_raw()),
                                }))
                            } else {
                                Some(Arc::new(Glyph {
                                    left: img.placement.left,
                                    top: -img.placement.top,
                                    width: w,
                                    height: h,
                                    coverage: Vec::new(),
                                    color_rgba: Some(img.data),
                                }))
                            }
                        }
                        _ => Some(Arc::new(Glyph {
                            left: img.placement.left,
                            top: -img.placement.top,
                            width: w,
                            height: h,
                            coverage: img.data,
                            color_rgba: None,
                        })),
                    }
                })
                .flatten();
            if rendered.is_some() {
                return rendered;
            }
        }
        None
    }
}

fn is_emoji_candidate(c: char) -> bool {
    let cp = c as u32;
    matches!(
        cp,
        0x2300..=0x23FF
            | 0x2600..=0x27BF
            | 0x2B00..=0x2BFF
            | 0x1F000..=0x1FAFF
    )
}
