//! Studio edit decisions refer to source frames, never floating-point timestamps.
use anyhow::{Result, ensure};
use k7::{
    effects::{Easing, ZoomFocus, ZoomSpec},
    runner::Recording,
    settings::Settings,
};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EditList {
    frames: usize,
    preset: String,
    clips: Vec<Clip>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Clip {
    start: usize,
    end: usize,
    zoom: f32,
    x: f32,
    y: f32,
    caption: String,
}

impl EditList {
    pub fn apply(self, rec: &mut Recording, settings: &mut Settings) -> Result<()> {
        ensure!(
            self.frames == rec.frames.len(),
            "edit list does not match the recording length"
        );
        ensure!(!self.clips.is_empty(), "empty edit list");
        settings.apply("Preset", &self.preset)?;
        let mut end = 0;
        let mut keep = vec![false; self.frames];
        for c in &self.clips {
            ensure!(
                end <= c.start && c.start < c.end && c.end <= self.frames,
                "clips must be ordered, non-overlapping and within the recording"
            );
            ensure!(
                (1.0..=4.0).contains(&c.zoom)
                    && (0.0..=1.0).contains(&c.x)
                    && (0.0..=1.0).contains(&c.y),
                "invalid camera position or zoom"
            );
            keep[c.start..c.end].fill(true);
            end = c.end;
        }
        let mut boundaries = vec![0];
        rec.frames.retain(|_| {
            let i = boundaries.len() - 1;
            boundaries.push(boundaries[i] + usize::from(keep[i]));
            keep[i]
        });
        rec.keystroke_frames.retain_mut(|(i, _)| {
            if !keep.get(*i).copied().unwrap_or(false) {
                return false;
            }
            *i = boundaries[*i];
            true
        });
        rec.timeline.retime(&boundaries);
        let camera = self.clips.iter().any(|c| c.zoom != 1.0);
        let captions = self.clips.iter().any(|c| !c.caption.is_empty());
        rec.timeline.replace_tracks(camera, captions);
        for c in self.clips {
            let start = boundaries[c.start];
            if camera {
                let focus = ZoomFocus::Point(c.x, c.y);
                rec.timeline.push_zoom(
                    start,
                    0,
                    ZoomSpec {
                        scale: c.zoom,
                        focus,
                    },
                    Easing::Linear,
                );
            }
            if captions && !c.caption.is_empty() {
                rec.timeline
                    .push_caption(start, c.caption, Some(c.end - c.start));
            }
        }
        Ok(())
    }
}
