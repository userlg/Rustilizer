use super::Visualizer;
use crate::audio::AudioMetrics;
use crate::theme::ColorTheme;
use crate::utils::with_alpha;
use egui::{Painter, Pos2, Rect, Stroke, Ui};
use std::f32::consts::PI;

pub struct AudioWavesVisualizer {
    phase: f32,
}

impl Default for AudioWavesVisualizer {
    fn default() -> Self {
        Self::new()
    }
}

impl AudioWavesVisualizer {
    pub fn new() -> Self {
        Self { phase: 0.0 }
    }
}

impl Visualizer for AudioWavesVisualizer {
    fn id(&self) -> &'static str {
        "audio_waves"
    }

    fn name(&self) -> &'static str {
        "Audio Bezier Waves"
    }

    fn description(&self) -> &'static str {
        "Multi-layered flowing harmonic neon ribbon waves with dynamic phase offsets."
    }

    fn reset(&mut self) {
        self.phase = 0.0;
    }

    fn update(&mut self, dt: f32, audio: &AudioMetrics) {
        if audio.has_sound() {
            self.phase += (1.2 + audio.volume * 2.0) * dt;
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
        let center_y = rect.center().y;
        let num_layers = 5;
        let points_per_wave = 36;
        let step_x = rect.width() / (points_per_wave - 1) as f32;

        for layer in 0..num_layers {
            let layer_t = layer as f32 / num_layers as f32;
            let phase_offset = self.phase + layer_t * PI;
            let amp = if audio.has_sound() {
                (rect.height() * 0.22) * (0.1 + audio.volume * 0.9) * (1.0 - layer_t * 0.3)
            } else {
                0.0
            };

            let mut prev = Pos2::new(rect.left(), center_y);
            let color = theme.sample_gradient(layer_t);

            for p in 0..points_per_wave {
                let x = rect.left() + p as f32 * step_x;
                let norm_p = p as f32 / points_per_wave as f32;

                let wave1 = ((norm_p * 4.0 * PI) + phase_offset).sin();
                let wave2 = ((norm_p * 8.0 * PI) - phase_offset * 0.7).cos() * 0.4;
                let envelope = (norm_p * PI).sin(); // window envelope

                let y = center_y + (wave1 + wave2) * envelope * amp;
                let cur = Pos2::new(x, y);

                if p > 0 {
                    // Draw neon glow ribbon
                    painter.line_segment([prev, cur], Stroke::new(4.0_f32, with_alpha(color, 60)));
                    painter.line_segment([prev, cur], Stroke::new(2.0_f32, with_alpha(color, 200)));
                }
                prev = cur;
            }
        }
    }
}
