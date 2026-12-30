use super::Visualizer;
use crate::audio::AudioMetrics;
use crate::theme::ColorTheme;
use crate::utils::with_alpha;
use egui::{Painter, Pos2, Rect, Stroke, Ui};

pub struct OscilloscopeVisualizer {
    phase_offset: f32,
}

impl Default for OscilloscopeVisualizer {
    fn default() -> Self {
        Self::new()
    }
}

impl OscilloscopeVisualizer {
    pub fn new() -> Self {
        Self { phase_offset: 0.0 }
    }
}

impl Visualizer for OscilloscopeVisualizer {
    fn id(&self) -> &'static str {
        "oscilloscope"
    }

    fn name(&self) -> &'static str {
        "Oscilloscope (Lissajous)"
    }

    fn description(&self) -> &'static str {
        "Classic X-Y Lissajous phase curves with CRT phosphor decay and reticle grid."
    }

    fn reset(&mut self) {
        self.phase_offset = 0.0;
    }

    fn update(&mut self, dt: f32, audio: &AudioMetrics) {
        if audio.has_sound() {
            self.phase_offset += (0.5 + audio.bass * 1.5) * dt;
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
        let scope_r = (rect.width().min(rect.height()) * 0.38).max(50.0);

        // 1. Circular CRT Bezel & Crosshairs
        painter.circle_stroke(
            center,
            scope_r,
            Stroke::new(2.0_f32, with_alpha(theme.surface, 180)),
        );
        painter.circle_stroke(
            center,
            scope_r * 0.5,
            Stroke::new(1.0_f32, with_alpha(theme.surface, 80)),
        );

        // Crosshair axes
        painter.line_segment(
            [
                Pos2::new(center.x - scope_r, center.y),
                Pos2::new(center.x + scope_r, center.y),
            ],
            Stroke::new(1.0_f32, with_alpha(theme.surface, 120)),
        );
        painter.line_segment(
            [
                Pos2::new(center.x, center.y - scope_r),
                Pos2::new(center.x, center.y + scope_r),
            ],
            Stroke::new(1.0_f32, with_alpha(theme.surface, 120)),
        );

        if audio.waveform.len() < 32 {
            return;
        }

        // 2. Lissajous Phase Trajectory Generation
        let samples = &audio.waveform;
        let half_len = samples.len() / 2;
        let mut points = Vec::with_capacity(half_len);

        for i in 0..half_len {
            let x_val = samples[i];
            let y_val = samples[i + half_len];

            // Harmonic modulation
            let rot = self.phase_offset;
            let rot_x = x_val * rot.cos() - y_val * rot.sin();
            let rot_y = x_val * rot.sin() + y_val * rot.cos();

            let px = center.x + rot_x * scope_r * 0.85;
            let py = center.y + rot_y * scope_r * 0.85;
            points.push(Pos2::new(px, py));
        }

        // Draw Lissajous trajectory with phosphor glow
        for i in 0..points.len() - 1 {
            let t = i as f32 / points.len() as f32;
            let col = theme.sample_gradient(t);
            // Outer glow
            painter.line_segment(
                [points[i], points[i + 1]],
                Stroke::new(4.0_f32, with_alpha(col, 60)),
            );
            // Core beam
            painter.line_segment([points[i], points[i + 1]], Stroke::new(1.8_f32, col));
        }
    }
}
