//! Font discovery (fontdb) + rasterization (fontdue) with per-glyph fallback.

use anyhow::{Context, Result, anyhow};
use fontdb::{Database, Family, Query, Stretch, Style, Weight};
use fontdue::{Font, FontSettings};
use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;

pub struct Glyph {
    /// Offset of the bitmap's left edge from the pen position.
    pub left: i32,
    /// Offset of the bitmap's top edge from the baseline (negative = above).
    pub top: i32,
    pub width: usize,
    pub height: usize,
    pub coverage: Vec<u8>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Variant {
    pub bold: bool,
    pub italic: bool,
}

pub struct Fonts {
    db: Database,
    family_name: String,
    /// regular, bold, italic, bold-italic
    faces: [Rc<Font>; 4],
    fallbacks: HashMap<fontdb::ID, Option<Rc<Font>>>,
    fallback_for: HashMap<char, Option<Rc<Font>>>,
    cache: HashMap<(char, Variant, u32), Rc<Glyph>>,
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
        let regular = Rc::new(load(&db, regular_id).ok_or_else(|| anyhow!("failed to load font"))?);
        let variant = |w, s| -> Rc<Font> {
            match pick(w, s)
                .filter(|id| *id != regular_id)
                .and_then(|id| load(&db, id))
            {
                Some(f) => Rc::new(f),
                None => regular.clone(),
            }
        };
        let faces = [
            regular.clone(),
            variant(Weight::BOLD, Style::Normal),
            variant(Weight::NORMAL, Style::Italic),
            variant(Weight::BOLD, Style::Italic),
        ];
        let lm = regular
            .horizontal_line_metrics(size)
            .ok_or_else(|| anyhow!("font has no horizontal metrics"))?;
        let advance = regular.metrics('M', size).advance_width;
        Ok(Self {
            db,
            family_name,
            faces,
            fallbacks: HashMap::new(),
            fallback_for: HashMap::new(),
            cache: HashMap::new(),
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
    pub fn ui_font(&mut self, bold: bool) -> Rc<Font> {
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
                return Rc::new(f);
            }
        }
        self.faces[if bold { 1 } else { 0 }].clone()
    }

    fn face_for(&mut self, c: char, v: Variant) -> Rc<Font> {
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

    fn find_fallback(&mut self, c: char) -> Option<Rc<Font>> {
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
                .or_insert_with(|| load(db, id).map(Rc::new))
                .clone();
            if font.is_some() {
                return font;
            }
        }
        None
    }

    pub fn glyph(&mut self, c: char, v: Variant) -> Rc<Glyph> {
        let key = (c, v, self.size.to_bits());
        if let Some(g) = self.cache.get(&key) {
            return g.clone();
        }
        let font = self.face_for(c, v);
        let (m, coverage) = font.rasterize(c, self.size);
        let g = Rc::new(Glyph {
            left: m.xmin,
            top: -(m.ymin + m.height as i32),
            width: m.width,
            height: m.height,
            coverage,
        });
        self.cache.insert(key, g.clone());
        g
    }
}
