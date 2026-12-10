//! Window frames ("chrome") drawn around the terminal. Built-ins are plain
//! TOML so users can export one, tweak it and load it with `Set Frame "x.toml"`.

use anyhow::{Context, Result, anyhow};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Buttons {
    /// Filled red/yellow/green circles (macOS).
    Traffic,
    /// Outlined circles.
    Rings,
    /// Minimise / maximise / close glyphs (Windows).
    Windows,
    /// Round grey buttons with glyphs (GNOME / Ubuntu).
    Gnome,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Side {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Align {
    Left,
    Center,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Frame {
    /// Title bar height in px (0 = no bar).
    pub bar_height: u32,
    /// Title bar color; omit to use the theme background (seamless bar).
    pub bar_color: Option<String>,
    /// 1px line between the bar and the terminal.
    pub bar_separator: Option<String>,
    /// Window corner radius in px.
    pub radius: f32,
    pub border_color: Option<String>,
    pub border_width: f32,
    /// Subtle inner highlight just inside the border (macOS-style).
    pub highlight_color: Option<String>,
    pub buttons: Buttons,
    pub buttons_side: Side,
    pub button_size: f32,
    pub button_gap: f32,
    /// Title text color; omit to derive it from the theme foreground.
    pub title_color: Option<String>,
    pub title_align: Align,
    pub title_size: f32,
    pub title_bold: bool,
    /// Drop shadow (only visible when there is a margin around the window).
    pub shadow: bool,
    pub shadow_color: String,
    pub shadow_blur: f32,
    pub shadow_offset_y: f32,
}

impl Default for Frame {
    fn default() -> Self {
        Self {
            bar_height: 0,
            bar_color: None,
            bar_separator: None,
            radius: 0.0,
            border_color: None,
            border_width: 0.0,
            highlight_color: None,
            buttons: Buttons::None,
            buttons_side: Side::Left,
            button_size: 13.0,
            button_gap: 8.0,
            title_color: None,
            title_align: Align::Center,
            title_size: 14.0,
            title_bold: false,
            shadow: false,
            shadow_color: "#00000088".into(),
            shadow_blur: 36.0,
            shadow_offset_y: 18.0,
        }
    }
}

pub const BUILTIN: &[(&str, &str)] = &[
    ("none", "Plain terminal, no chrome"),
    (
        "minimal",
        "Rounded corners, thin border and shadow, no title bar",
    ),
    (
        "macos",
        "macOS window: traffic lights, centered title, grey bar",
    ),
    (
        "macos-seamless",
        "macOS window whose bar blends into the terminal (Ghostty/modern look)",
    ),
    (
        "macos-light",
        "Light macOS title bar (pair with a light theme)",
    ),
    ("rings", "Outlined traffic lights, seamless bar"),
    (
        "windows",
        "Windows 11 style: square-ish, controls on the right",
    ),
    (
        "gnome",
        "GNOME/Ubuntu: dark header bar with round controls on the right",
    ),
];

impl Frame {
    pub fn builtin(name: &str) -> Option<Self> {
        let base = Self::default();
        let mac = Self {
            bar_height: 40,
            bar_color: Some("#2a2b33".into()),
            bar_separator: Some("#0b0b0f".into()),
            radius: 12.0,
            border_color: Some("#00000099".into()),
            border_width: 1.0,
            highlight_color: Some("#ffffff1f".into()),
            buttons: Buttons::Traffic,
            title_color: Some("#c9c9d1".into()),
            title_bold: true,
            shadow: true,
            ..base.clone()
        };
        Some(match name.to_ascii_lowercase().as_str() {
            "none" => base,
            "minimal" => Self {
                radius: 10.0,
                border_color: Some("#00000080".into()),
                border_width: 1.0,
                highlight_color: Some("#ffffff1a".into()),
                shadow: true,
                ..base
            },
            "macos" | "colorful" => mac,
            "colorfulright" => Self {
                buttons_side: Side::Right,
                ..mac
            },
            "macos-seamless" => Self {
                bar_height: 44,
                bar_color: None,
                bar_separator: None,
                title_align: Align::Left,
                title_color: None,
                title_size: 15.0,
                title_bold: false,
                radius: 14.0,
                border_color: Some("#4a4b55".into()),
                highlight_color: None,
                ..mac
            },
            "macos-light" => Self {
                bar_color: Some("#ececec".into()),
                bar_separator: Some("#d0d0d0".into()),
                title_color: Some("#4d4d4d".into()),
                border_color: Some("#00000040".into()),
                highlight_color: Some("#ffffff80".into()),
                shadow_color: "#00000055".into(),
                ..mac
            },
            "rings" => Self {
                buttons: Buttons::Rings,
                bar_color: None,
                bar_separator: None,
                ..mac
            },
            "ringsright" => Self {
                buttons: Buttons::Rings,
                buttons_side: Side::Right,
                bar_color: None,
                bar_separator: None,
                ..mac
            },
            "windows" => Self {
                bar_height: 36,
                bar_color: Some("#202020".into()),
                bar_separator: None,
                radius: 8.0,
                border_color: Some("#3b3b3b".into()),
                highlight_color: None,
                buttons: Buttons::Windows,
                buttons_side: Side::Right,
                button_size: 11.0,
                title_align: Align::Left,
                title_color: Some("#ffffff".into()),
                title_bold: false,
                title_size: 13.0,
                ..mac.clone()
            },
            "gnome" | "ubuntu" => Self {
                bar_height: 46,
                bar_color: Some("#303030".into()),
                bar_separator: Some("#1c1c1c".into()),
                radius: 12.0,
                border_color: Some("#00000099".into()),
                highlight_color: Some("#ffffff14".into()),
                buttons: Buttons::Gnome,
                buttons_side: Side::Right,
                button_size: 24.0,
                button_gap: 12.0,
                title_color: Some("#ffffff".into()),
                title_bold: true,
                ..mac
            },
            _ => return None,
        })
    }

    /// Built-in name, or a path to a TOML frame file (relative to `base`).
    pub fn load(value: &str, base: &Path) -> Result<Self> {
        if let Some(f) = Self::builtin(value) {
            return Ok(f);
        }
        let path = base.join(value);
        if !path.exists() {
            let names: Vec<_> = BUILTIN.iter().map(|b| b.0).collect();
            return Err(anyhow!(
                "unknown frame `{value}`: not a built-in ({}) or an existing .toml file",
                names.join(", ")
            ));
        }
        let src = std::fs::read_to_string(&path)
            .with_context(|| format!("reading {}", path.display()))?;
        let frame: Self =
            toml::from_str(&src).with_context(|| format!("parsing frame {}", path.display()))?;
        frame.validate()?;
        Ok(frame)
    }

    pub fn validate(&self) -> Result<()> {
        for c in [
            &self.bar_color,
            &self.bar_separator,
            &self.border_color,
            &self.highlight_color,
            &self.title_color,
        ]
        .into_iter()
        .flatten()
        .chain([&self.shadow_color])
        {
            crate::theme::Rgba::parse(c)?;
        }
        Ok(())
    }

    pub fn to_toml(&self) -> String {
        toml::to_string_pretty(self).expect("frame serializes")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_builtins_resolve_and_roundtrip() {
        for (name, _) in BUILTIN {
            let f = Frame::builtin(name).unwrap();
            f.validate().unwrap();
            let back: Frame = toml::from_str(&f.to_toml()).unwrap();
            assert_eq!(back, f, "{name}");
        }
    }

    #[test]
    fn partial_toml_uses_defaults() {
        let f: Frame = toml::from_str("bar_height = 30\nbuttons = \"traffic\"").unwrap();
        assert_eq!(f.bar_height, 30);
        assert_eq!(f.buttons, Buttons::Traffic);
        assert!(toml::from_str::<Frame>("nope = 1").is_err());
    }
}
