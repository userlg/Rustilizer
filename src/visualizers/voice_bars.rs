use super::Visualizer;
use crate::audio::filter::time_blend;
use crate::audio::AudioMetrics;
use crate::theme::ColorTheme;
use crate::utils::{lerp, with_alpha};
use egui::{Painter, Pos2, Rect, Ui, Vec2};
use std::f32::consts::PI;

// One bar in the center and 20 on each side. Both sides share the same levels, indexed by
// the distance from the center, so they always match.
const BARS: usize = 41;
const HALF: usize = BARS / 2 + 1;

// Where the voice lives, as a fraction of the spectrum. With 64 bars from 30 Hz to 16 kHz,
// these are about 100 Hz (center) and 4 kHz (edges).
const VOICE_LOW: f32 = 12.0 / 63.0;
const VOICE_HIGH: f32 = 49.0 / 63.0;

// Bars rise quickly with each syllable and fall gently between them.
const ATTACK_SECS: f32 = 0.030;
const RELEASE_SECS: f32 = 0.170;

// The spectrum is already normalized and changes slowly, so the bars also follow the
// loudness of each syllable, measured against a memory of the loudest sound that fades with
// a time constant of 3 s. The memory pauses in silence, so the first syllable after a pause
// is measured against the speech before it. Squaring makes the quiet moments stand out.
const LOUDNESS_MEMORY_SECS: f32 = 3.0;
const QUIETEST_LOUDNESS: f32 = 1e-4;

// The normalized spectrum sits high almost everywhere, so this share of its mean is taken
// away before drawing. What is left are the peaks of each sound.
const CONTRAST: f32 = 0.7;

// A light blur between neighboring bars: the shape flows, and each bar still reads on its own.
const BLUR: [f32; 3] = [0.15, 0.7, 0.15];

// Room the bars take: at most 60% of the window width, and a bar fills 65% of its step.
const WIDTH_SHARE: f32 = 0.60;
const MAX_STEP: f32 = 20.0;
const BAR_FILL: f32 = 0.65;
const HEIGHT_SHARE: f32 = 0.56;

pub struct VoiceBarsVisualizer {
    levels: [f32; HALF],
    loudest: f32,
}

impl Default for VoiceBarsVisualizer {
    fn default() -> Self {
        Self::new()
    }
}

impl VoiceBarsVisualizer {
    pub fn new() -> Self {
        Self {
            levels: [0.0; HALF],
            loudest: QUIETEST_LOUDNESS,
        }
    }
}

/// Spectrum level at a fractional position in 0..1, blending the two nearest bars.
fn spectrum_at(spectrum: &[f32], position: f32) -> f32 {
    if spectrum.is_empty() {
        return 0.0;
    }
    let index = position.clamp(0.0, 1.0) * (spectrum.len() - 1) as f32;
    let below = index.floor() as usize;
    let above = (below + 1).min(spectrum.len() - 1);
    lerp(spectrum[below], spectrum[above], index - below as f32)
}

/// Root mean square of the waveform.
fn loudness(waveform: &[f32]) -> f32 {
    if waveform.is_empty() {
        return 0.0;
    }
    (waveform.iter().map(|sample| sample * sample).sum::<f32>() / waveform.len() as f32).sqrt()
}

/// Makes the center bars taller than the edges: 1.0 in the center, 0.6 at the edges.
fn bell(distance: f32) -> f32 {
    0.6 + 0.4 * (distance * PI / 2.0).cos().powi(2)
}

impl Visualizer for VoiceBarsVisualizer {
    fn id(&self) -> &'static str {
        "voice_bars"
    }

    fn name(&self) -> &'static str {
        "Voice Bars"
    }

    fn description(&self) -> &'static str {
        "Rounded bars centered on the window, like the ones in narration videos."
    }

    fn reset(&mut self) {
        *self = Self::new();
    }

    fn update(&mut self, dt: f32, audio: &AudioMetrics) {
        // In silence the targets stay at zero, so the bars settle into dots and stop.
        let mut targets = [0.0; HALF];
        if audio.has_sound() {
            let loudness = loudness(&audio.waveform);
            // A broken sample would otherwise turn every bar into NaN for good.
            let loudness = if loudness.is_finite() { loudness } else { 0.0 };
            self.loudest = (self.loudest * (-dt / LOUDNESS_MEMORY_SECS).exp())
                .max(loudness)
                .max(QUIETEST_LOUDNESS);
            let envelope = (loudness / self.loudest).clamp(0.0, 1.0).powi(2);

            for (step, target) in targets.iter_mut().enumerate() {
                let distance = step as f32 / (HALF - 1) as f32;
                *target = spectrum_at(&audio.spectrum, lerp(VOICE_LOW, VOICE_HIGH, distance))
                    .clamp(0.0, 1.0);
            }
            let floor = CONTRAST * targets.iter().sum::<f32>() / HALF as f32;
            for target in &mut targets {
                let peak = ((*target - floor) / (1.0 - floor).max(0.05)).clamp(0.0, 1.0);
                // The square root lifts soft sounds, so speech stays alive between syllables.
                *target = peak.sqrt() * envelope;
            }
        }

        for step in 0..HALF {
            let mut blurred = 0.0;
            for (offset, weight) in BLUR.iter().enumerate() {
                // Across the center the neighbors are the mirrored bars of the other side.
                let neighbor = (step as isize + offset as isize - 1)
                    .unsigned_abs()
                    .min(HALF - 1);
                blurred += targets[neighbor] * weight;
            }
            let target = blurred * bell(step as f32 / (HALF - 1) as f32);

            let level = &mut self.levels[step];
            let tau = if target > *level {
                ATTACK_SECS
            } else {
                RELEASE_SECS
            };
            *level += (target - *level) * time_blend(dt, tau);
        }
    }

    fn render(
        &mut self,
        _ui: &mut Ui,
        painter: &Painter,
        rect: Rect,
        theme: &ColorTheme,
        _audio: &AudioMetrics,
    ) {
        let center = rect.center();
        let step_x = (rect.width() * WIDTH_SHARE / BARS as f32).min(MAX_STEP);
        // Bars never get wider than their step, even in a tiny window.
        let bar_width = (step_x * BAR_FILL).max(2.0).min(step_x);
        // Each halo fills half the gap on its side, so neighboring halos meet but never overlap.
        let halo_spread = (step_x - bar_width) / 2.0;
        let max_height = rect.height() * HEIGHT_SHARE;

        for bar in 0..BARS {
            let offset = bar as isize - (HALF - 1) as isize;
            let step = offset.unsigned_abs();
            let distance = step as f32 / (HALF - 1) as f32;

            // At rest a bar is a round dot: never shorter than it is wide.
            let height = (self.levels[step] * max_height).max(bar_width);
            let x = center.x + offset as f32 * step_x;
            let body = Rect::from_center_size(Pos2::new(x, center.y), Vec2::new(bar_width, height));
            let halo = body.expand(halo_spread);

            // The brightest end of the gradient sits in the center, the same on both sides.
            let color = theme.sample_gradient(0.95 - 0.6 * distance);
            painter.rect_filled(halo, halo.width() / 2.0, with_alpha(color, 40));
            painter.rect_filled(body, bar_width / 2.0, with_alpha(color, 235));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn voice_metrics() -> AudioMetrics {
        AudioMetrics {
            // Energy from 100 to 220 Hz, where the fundamental of a voice sits.
            spectrum: (0..64)
                .map(|i| if (12..20).contains(&i) { 0.9 } else { 0.1 })
                .collect(),
            waveform: (0..512).map(|i| (i as f32 * 0.2).sin() * 0.5).collect(),
            volume: 0.5,
            peak: 0.8,
            ..Default::default()
        }
    }

    fn run(visualizer: &mut VoiceBarsVisualizer, audio: &AudioMetrics, fps: f32, secs: f32) {
        for _ in 0..(fps * secs).round() as usize {
            visualizer.update(1.0 / fps, audio);
        }
    }

    #[test]
    fn the_center_bars_rise_with_a_voice() {
        let mut visualizer = VoiceBarsVisualizer::new();
        run(&mut visualizer, &voice_metrics(), 60.0, 0.5);

        let levels = visualizer.levels;
        assert!(levels[0] > 0.5, "center {}", levels[0]);
        assert!(levels[0] > levels[HALF - 1] * 2.0);
    }

    #[test]
    fn a_quieter_syllable_draws_lower_bars() {
        let mut visualizer = VoiceBarsVisualizer::new();
        run(&mut visualizer, &voice_metrics(), 60.0, 0.5);
        let loud = visualizer.levels[0];

        let quiet = AudioMetrics {
            waveform: voice_metrics().waveform.iter().map(|s| s * 0.5).collect(),
            ..voice_metrics()
        };
        run(&mut visualizer, &quiet, 60.0, 0.5);

        assert!(
            visualizer.levels[0] < loud * 0.5,
            "{} vs {loud}",
            visualizer.levels[0]
        );
    }

    #[test]
    fn the_first_syllable_after_a_long_pause_is_not_a_burst() {
        let mut visualizer = VoiceBarsVisualizer::new();
        run(&mut visualizer, &voice_metrics(), 60.0, 0.5);
        run(&mut visualizer, &AudioMetrics::default(), 60.0, 30.0);

        let whisper = AudioMetrics {
            waveform: voice_metrics().waveform.iter().map(|s| s * 0.1).collect(),
            ..voice_metrics()
        };
        run(&mut visualizer, &whisper, 60.0, 0.2);

        assert!(visualizer.levels[0] < 0.1, "{}", visualizer.levels[0]);
    }

    #[test]
    fn a_broken_sample_does_not_spread() {
        let mut visualizer = VoiceBarsVisualizer::new();
        let broken = AudioMetrics {
            waveform: vec![f32::NAN; 512],
            ..voice_metrics()
        };
        run(&mut visualizer, &broken, 60.0, 0.2);
        run(&mut visualizer, &voice_metrics(), 60.0, 0.5);

        assert!(visualizer.levels.iter().all(|level| level.is_finite()));
        assert!(visualizer.levels[0] > 0.5);
    }

    #[test]
    fn sub_bass_alone_barely_moves_the_bars() {
        let mut visualizer = VoiceBarsVisualizer::new();
        let rumble = AudioMetrics {
            spectrum: (0..64).map(|i| if i < 6 { 1.0 } else { 0.0 }).collect(),
            ..voice_metrics()
        };
        run(&mut visualizer, &rumble, 60.0, 0.5);

        assert!(visualizer.levels.iter().all(|&level| level < 0.05));
    }

    #[test]
    fn the_bars_settle_into_dots_in_silence() {
        let mut visualizer = VoiceBarsVisualizer::new();
        run(&mut visualizer, &voice_metrics(), 60.0, 0.5);
        run(&mut visualizer, &AudioMetrics::default(), 60.0, 2.0);

        assert!(visualizer.levels.iter().all(|&level| level < 0.001));
    }

    #[test]
    fn the_motion_is_the_same_at_any_frame_rate() {
        let mut slow = VoiceBarsVisualizer::new();
        let mut fast = VoiceBarsVisualizer::new();
        // A sixth of a second is a whole number of frames at both rates.
        run(&mut slow, &voice_metrics(), 30.0, 1.0 / 6.0);
        run(&mut fast, &voice_metrics(), 144.0, 1.0 / 6.0);

        for (a, b) in slow.levels.iter().zip(&fast.levels) {
            assert!((a - b).abs() < 0.02, "{a} vs {b}");
        }
    }

    #[test]
    fn short_or_empty_spectra_are_safe() {
        assert_eq!(spectrum_at(&[], 0.5), 0.0);
        assert_eq!(spectrum_at(&[0.7], 0.5), 0.7);
        assert!((spectrum_at(&[0.0, 1.0], 0.25) - 0.25).abs() < 1e-6);
    }
}
