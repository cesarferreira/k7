//! Procedural keyboard sound synthesis (and custom WAV sample mixing) for
//! MP4/WebM recordings. Zero external audio crates required.

use anyhow::{Context, Result, bail};
use std::f32::consts::TAU;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

const SAMPLE_RATE: u32 = 44_100;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Preset {
    Mechanical,
    Thock,
    Soft,
}

impl Preset {
    fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "mechanical" | "mech" | "click" => Some(Self::Mechanical),
            "thock" | "creamy" | "deep" => Some(Self::Thock),
            "soft" | "laptop" | "subtle" => Some(Self::Soft),
            _ => None,
        }
    }
}

/// Synthesize a 44.1 kHz 16-bit mono WAV track aligned to `keystroke_frames`.
pub fn render_wav(
    spec: &str,
    base_dir: &Path,
    keystroke_frames: &[(usize, bool)],
    total_frames: usize,
    fps: u32,
    playback_speed: f32,
    out_wav: &Path,
) -> Result<()> {
    let rate = (fps.max(1) as f64) * (playback_speed.max(0.01) as f64);
    let duration_secs = (total_frames as f64 / rate).max(0.1);
    let total_samples = ((duration_secs + 0.15) * SAMPLE_RATE as f64).ceil() as usize;
    let mut mix = vec![0.0_f32; total_samples];

    if let Some(preset) = Preset::parse(spec) {
        for (idx, &(frame, is_heavy)) in keystroke_frames.iter().enumerate() {
            let t = frame as f64 / rate;
            let start = (t * SAMPLE_RATE as f64).round() as usize;
            let click = synth_click(preset, is_heavy, idx as u64);
            mix_into(&mut mix, start, &click, 1.0);
        }
    } else {
        let path = base_dir.join(spec);
        let sample = load_pcm16_wav(&path)
            .with_context(|| format!("loading Sound sample {}", path.display()))?;
        for &(frame, is_heavy) in keystroke_frames {
            let t = frame as f64 / rate;
            let start = (t * SAMPLE_RATE as f64).round() as usize;
            let gain = if is_heavy { 1.15 } else { 0.9 };
            mix_into(&mut mix, start, &sample, gain);
        }
    }

    write_pcm16_wav(out_wav, &mix)
}

fn mix_into(dst: &mut [f32], start: usize, src: &[f32], gain: f32) {
    if start >= dst.len() {
        return;
    }
    let len = src.len().min(dst.len() - start);
    for i in 0..len {
        dst[start + i] += src[i] * gain;
    }
}

/// Deterministic xorshift PRNG for noise transients and natural per-key pitch variance.
fn next_rand(state: &mut u64) -> f32 {
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    ((x as u32) as f32 / (u32::MAX as f32)) * 2.0 - 1.0
}

fn synth_click(preset: Preset, is_heavy: bool, seed: u64) -> Vec<f32> {
    let mut rng = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(1);
    let pitch_jitter = 1.0 + next_rand(&mut rng) * 0.08;
    let heavy_pitch = if is_heavy { 0.72 } else { 1.0 };
    let heavy_gain = if is_heavy { 1.25 } else { 1.0 };

    let len_ms: f32 = match preset {
        Preset::Mechanical => 38.0,
        Preset::Thock => 55.0,
        Preset::Soft => 26.0,
    };
    let n = ((len_ms / 1000.0) * SAMPLE_RATE as f32) as usize;
    let mut out = vec![0.0_f32; n];
    let mut lp = 0.0_f32;

    for (i, sample) in out.iter_mut().enumerate() {
        let t = i as f32 / SAMPLE_RATE as f32;
        let noise = next_rand(&mut rng);
        let s = match preset {
            Preset::Mechanical => {
                // Sharp tactile click + mid-frequency switch body resonance
                let env_click = (-t * 420.0).exp();
                let env_body = (-t * 140.0).exp();
                let f1 = 2100.0 * pitch_jitter * heavy_pitch;
                let f2 = 420.0 * pitch_jitter * heavy_pitch;
                let click = noise * env_click * 0.55 + (TAU * f1 * t).sin() * env_click * 0.25;
                let body = (TAU * f2 * t).sin() * env_body * 0.35;
                (click + body) * 0.65
            }
            Preset::Thock => {
                // Low-passed creamy PBT bottom-out thock
                lp = lp * 0.72 + noise * 0.28;
                let env_thud = (-t * 95.0).exp();
                let env_tap = (-t * 260.0).exp();
                let f_low = 195.0 * pitch_jitter * heavy_pitch;
                let f_mid = 640.0 * pitch_jitter * heavy_pitch;
                let thud = (TAU * f_low * t).sin() * env_thud * 0.65;
                let tap = (lp * 0.45 + (TAU * f_mid * t).sin() * 0.2) * env_tap;
                (thud + tap) * 0.72
            }
            Preset::Soft => {
                // Subtle low-volume laptop key tap
                lp = lp * 0.8 + noise * 0.2;
                let env = (-t * 240.0).exp();
                let f = 520.0 * pitch_jitter * heavy_pitch;
                (lp * 0.45 + (TAU * f * t).sin() * 0.25) * env * 0.42
            }
        };
        *sample = s * heavy_gain;
    }
    out
}

fn load_pcm16_wav(path: &Path) -> Result<Vec<f32>> {
    let bytes = std::fs::read(path)?;
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        bail!("expected a PCM WAV file");
    }
    let mut pos = 12usize;
    let mut channels = 1u16;
    let mut bits_per_sample = 16u16;
    let mut data_slice: Option<&[u8]> = None;
    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos + 4];
        let size = u32::from_le_bytes(bytes[pos + 4..pos + 8].try_into().unwrap()) as usize;
        pos += 8;
        if pos + size > bytes.len() {
            break;
        }
        if id == b"fmt " && size >= 16 {
            channels = u16::from_le_bytes(bytes[pos + 2..pos + 4].try_into().unwrap());
            bits_per_sample = u16::from_le_bytes(bytes[pos + 14..pos + 16].try_into().unwrap());
        } else if id == b"data" {
            data_slice = Some(&bytes[pos..pos + size]);
            break;
        }
        pos += size + (size % 2);
    }
    if bits_per_sample != 16 {
        bail!("only 16-bit PCM WAV samples are supported (got {bits_per_sample}-bit)");
    }
    let data = data_slice.ok_or_else(|| anyhow::anyhow!("WAV missing data chunk"))?;
    let step = (channels.max(1) as usize) * 2;
    let mut out = Vec::with_capacity(data.len() / step);
    for frame in data.chunks_exact(step) {
        let mut sum = 0.0_f32;
        for ch in 0..channels.max(1) as usize {
            let s = i16::from_le_bytes([frame[ch * 2], frame[ch * 2 + 1]]);
            sum += s as f32 / 32768.0;
        }
        out.push(sum / channels.max(1) as f32);
    }
    Ok(out)
}

fn write_pcm16_wav(path: &Path, samples: &[f32]) -> Result<()> {
    let file = File::create(path).with_context(|| format!("creating {}", path.display()))?;
    let mut w = BufWriter::new(file);
    let data_bytes = (samples.len() * 2) as u32;
    let riff_size = 36 + data_bytes;

    w.write_all(b"RIFF")?;
    w.write_all(&riff_size.to_le_bytes())?;
    w.write_all(b"WAVE")?;
    w.write_all(b"fmt ")?;
    w.write_all(&16u32.to_le_bytes())?; // PCM fmt chunk size
    w.write_all(&1u16.to_le_bytes())?; // PCM format
    w.write_all(&1u16.to_le_bytes())?; // mono
    w.write_all(&SAMPLE_RATE.to_le_bytes())?;
    w.write_all(&(SAMPLE_RATE * 2).to_le_bytes())?; // byte rate
    w.write_all(&2u16.to_le_bytes())?; // block align
    w.write_all(&16u16.to_le_bytes())?; // bits per sample
    w.write_all(b"data")?;
    w.write_all(&data_bytes.to_le_bytes())?;

    for &s in samples {
        // Soft-clip to prevent harsh distortion on rapid overlapping keypresses
        let clipped = s.tanh().clamp(-1.0, 1.0);
        let v = (clipped * 32767.0).round() as i16;
        w.write_all(&v.to_le_bytes())?;
    }
    w.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_valid_wav_file() {
        let dir = std::env::temp_dir().join(format!("k7-audio-test-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let out = dir.join("test.wav");
        render_wav("thock", &dir, &[(5, false), (12, true)], 50, 50, 1.0, &out).unwrap();
        let bytes = std::fs::read(&out).unwrap();
        assert_eq!(&bytes[0..4], b"RIFF");
        assert_eq!(&bytes[8..12], b"WAVE");
        assert!(bytes.len() > 44_100);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
