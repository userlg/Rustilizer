use super::Visualizer;
use crate::audio::AudioMetrics;
use crate::theme::ColorTheme;
use crate::utils::{lerp, mirrored_index, with_alpha};
use egui::{Painter, Pos2, Rect, Shape, Stroke, Ui, Vec2};
use std::f32::consts::{PI, TAU};

// Strings on each side of the center, and points along each string.
const STRINGS_PER_SIDE: usize = 16;
const POINTS_PER_STRING: usize = 24;

pub struct SpectralLoomVisualizer {
    phase: f32,
}

impl Default for SpectralLoomVisualizer {
    fn default() -> Self {
        Self::new()
    }
}

impl SpectralLoomVisualizer {
    pub fn new() -> Self {
        Self { phase: 0.0 }
    }
}

impl Visualizer for SpectralLoomVisualizer {
    fn id(&self) -> &'static str {
        "spectral_loom"
    }

    fn name(&self) -> &'static str {
        "Spectral Loom"
    }

    fn description(&self) -> &'static str {
        "Glowing strings stretched from a central anchor to both edges, plucked by the spectrum."
    }

    fn reset(&mut self) {
        self.phase = 0.0;
    }

    fn update(&mut self, dt: f32, audio: &AudioMetrics) {
        if audio.has_sound() {
            self.phase = (self.phase + (1.5 + audio.mid * 3.0) * dt) % TAU;
        }
    }

    fn render(
        &mut self,
        _ui: &mut Ui,
        painter: &Painter,
        rect: Rect,
        theme: &ColorTheme,
        audio: &AudioMetrics,
    ) {
        let center = rect.center();
        let min_side = rect.width().min(rect.height());
        let anchor_r = min_side * 0.05 * (1.0 + audio.bass * 0.4);
        let max_bend = rect.height() * 0.09;
        let ripples = 2.0 + audio.treble * 3.0;

        painter.circle_filled(center, anchor_r * 2.2, with_alpha(theme.glow, 50));

        for string in 0..STRINGS_PER_SIDE {
            // The bass strings run through the middle, the treble ones along the top and bottom.
            let band = mirrored_index(string, STRINGS_PER_SIDE, audio.spectrum.len());
            let level = audio
                .spectrum
                .get(band)
                .copied()
                .unwrap_or(0.0)
                .clamp(0.0, 1.0);
            let row = (string as f32 + 0.5) / STRINGS_PER_SIDE as f32;
            let end_y = lerp(rect.top(), rect.bottom(), lerp(0.08, 0.92, row));
            let bend = max_bend * level;
            let color = theme.sample_gradient(0.15 + 0.85 * level);
            let stroke = Stroke::new(
                1.0 + level * 2.0,
                with_alpha(color, 120 + (level * 135.0) as u8),
            );

            for side in [-1.0_f32, 1.0] {
                let end = Pos2::new(center.x + side * (rect.width() * 0.48), end_y);
                let points = (0..POINTS_PER_STRING)
                    .map(|k| {
                        let t = k as f32 / (POINTS_PER_STRING - 1) as f32;
                        // The ends stay fixed while the middle of the string vibrates.
                        let wave = (PI * t).sin() * (self.phase + t * ripples * TAU).sin();
                        center + (end - center) * t + Vec2::new(0.0, bend * wave)
                    })
                    .collect();
                painter.add(Shape::line(points, stroke));
            }
        }

        painter.circle_filled(center, anchor_r, theme.primary);
    }
}
