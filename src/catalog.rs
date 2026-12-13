//! Community downloads are plain TOML. Only built-in, portable styles are accepted.
use anyhow::{Context, Result, ensure};
use k7::{background, frame, preview, settings::Settings, theme};
use std::{fmt::Write, path::Path};

fn style(src: &str) -> Result<Settings> {
    let mut s = Settings {
        width: 480,
        height: 270,
        font_size: 12.,
        ..Settings::default()
    };
    let profile = src.parse::<toml::Table>()?;
    ensure!(!profile.is_empty(), "empty profile");
    for (key, v) in profile {
        let text = v.as_str().unwrap_or_default();
        let valid = match key.as_str() {
            "Theme" => theme::names().any(|name| name == text),
            "Frame" => frame::Frame::builtin(text).is_some(),
            "Background" => background::PRESETS.iter().any(|p| p.name == text),
            "FontFamily" => matches!(text, "JetBrains Mono" | "Fira Code" | "DejaVu Sans Mono"),
            "Margin" => v.as_integer().is_some_and(|n| (0..=120).contains(&n)),
            _ => false,
        };
        ensure!(valid, "unsupported community setting {key}={v}");
        s.apply(
            &key,
            &v.as_integer()
                .map_or_else(|| text.to_owned(), |n| n.to_string()),
        )?;
    }
    s.margin = s.margin.map(|n| n / 2);
    Ok(s)
}

pub fn append(dir: &Path, html: &mut String) -> Result<()> {
    let mut entries = std::fs::read_dir(dir)?.collect::<std::io::Result<Vec<_>>>()?;
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        if path.extension().is_none_or(|e| e != "toml") {
            continue;
        }
        let name = path
            .file_stem()
            .and_then(|s| s.to_str())
            .context("missing profile name")?;
        ensure!(
            name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-'),
            "use letters, digits and hyphens for profile names"
        );
        ensure!(
            entry.file_type()?.is_file() && entry.metadata()?.len() <= 8192,
            "expected a regular profile up to 8 KiB"
        );
        let src = std::fs::read_to_string(&path)?;
        let settings = style(&src).with_context(|| path.display().to_string())?;
        let png = super::still(&settings, Path::new("."))?.encode_png()?;
        let image = preview::base64_encode(&png);
        let data = preview::base64_encode(src.as_bytes());
        write!(
            html,
            "<article><img alt='' src='data:image/png;base64,{image}'><a download='{name}.toml' href='data:application/toml;base64,{data}'>Download {name} ↓</a><code>k7 preview --profile {name}.toml</code></article>"
        )?;
    }
    Ok(())
}

#[test]
fn reject_paths_and_commands() {
    for input in [
        "Frame='local.toml'",
        "Background='secret.png'",
        "Shell='bash'",
        "Margin=9000",
    ] {
        assert!(style(input).is_err());
    }
    assert!(style("Frame='macos'\nBackground='ember'").is_ok());
}
