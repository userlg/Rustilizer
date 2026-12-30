use super::Visualizer;
use crate::audio::AudioMetrics;
use crate::theme::ColorTheme;
use crate::utils::{chance_for_frame, with_alpha};
use egui::{Painter, Pos2, Rect, Stroke, Ui, Vec2};
use rand::Rng;

struct Spark {
    pos: Pos2,
    vel: Vec2,
    life: f32,
    max_life: f32,
}

pub struct WaveformVisualizer {
    scanline_phase: f32,
    sparks: Vec<Spark>,
}

impl Default for WaveformVisualizer {
    fn default() -> Self {
        Self::new()
    }
}

impl WaveformVisualizer {
    pub fn new() -> Self {
        Self {
            scanline_phase: 0.0,
            sparks: Vec::with_capacity(64),
        }
    }
}

impl Visualizer for WaveformVisualizer {
    fn id(&self) -> &'static str {
        "waveform"
    }

    fn name(&self) -> &'static str {
        "Waveform (CRT Laser)"
    }

    fn description(&self) -> &'static str {
        "High-definition laser oscilloscope beam with multi-layer neon aura and reactive electron sparks."
    }

    fn reset(&mut self) {
        self.scanline_phase = 0.0;
        self.sparks.clear();
    }

    fn update(&mut self, dt: f32, audio: &AudioMetrics) {
        if audio.has_sound() {
            self.scanline_phase = (self.scanline_phase + dt * 0.75) % 1.0;

            let mut rng = rand::thread_rng();
            if audio.peak > 0.4 && self.sparks.len() < 80 {
                for (i, &sample) in audio.waveform.iter().enumerate() {
                    if sample.abs() > 0.6 && rng.gen_bool(chance_for_frame(0.08, dt)) {
                        let norm_x = i as f32 / audio.waveform.len() as f32;
                        self.sparks.push(Spark {
                            pos: Pos2::new(norm_x, 0.5 + sample * 0.4),
                            vel: Vec2::new(rng.gen_range(-0.15..0.15), rng.gen_range(-0.3..0.3)),
                            life: 0.0,
                            max_life: rng.gen_range(0.3..0.8),
                        });
                    }
                }
            }
        }

        self.sparks.retain_mut(|s| {
            s.life += dt;
            s.pos += s.vel * dt;
            s.life < s.max_life
        });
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
        let width = rect.width() * 0.94;
        let start_x = rect.left() + rect.width() * 0.03;
        let amp_height = rect.height() * 0.38;

        // Draw Oscilloscope Grid background
        let grid_cols = 10;
        let grid_rows = 6;
        for c in 0..=grid_cols {
            let x = start_x + (width / grid_cols as f32) * c as f32;
            painter.line_segment(
                [
                    Pos2::new(x, center_y - amp_height),
                    Pos2::new(x, center_y + amp_height),
                ],
                Stroke::new(1.0_f32, with_alpha(theme.surface, 50)),
            );
        }
        for r in 0..=grid_rows {
            let y = (center_y - amp_height) + (amp_height * 2.0 / grid_rows as f32) * r as f32;
            painter.line_segment(
                [Pos2::new(start_x, y), Pos2::new(start_x + width, y)],
                Stroke::new(1.0_f32, with_alpha(theme.surface, 50)),
            );
        }

        // Center zero line
        painter.line_segment(
            [
                Pos2::new(start_x, center_y),
                Pos2::new(start_x + width, center_y),
            ],
            Stroke::new(1.0_f32, with_alpha(theme.secondary, 80)),
        );

        if audio.waveform.is_empty() {
            return;
        }

        let step_x = width / (audio.waveform.len() - 1) as f32;
        let points: Vec<Pos2> = audio
            .waveform
            .iter()
            .enumerate()
            .map(|(i, &sample)| {
                let x = start_x + i as f32 * step_x;
                let y = center_y - sample * amp_height;
                Pos2::new(x, y)
            })
            .collect();

        // 1. Wide Neon Glow Aura Pass
        for i in 0..points.len() - 1 {
            let t = i as f32 / points.len() as f32;
            let color = theme.sample_gradient(t);
            painter.line_segment(
                [points[i], points[i + 1]],
                Stroke::new(8.0_f32, with_alpha(color, 45)),
            );
            painter.line_segment(
                [points[i], points[i + 1]],
                Stroke::new(4.0_f32, with_alpha(color, 110)),
            );
            // Crisp Laser Core
            painter.line_segment(
                [points[i], points[i + 1]],
                Stroke::new(2.0_f32, egui::Color32::WHITE),
            );
        }

        // 2. Horizontal CRT Scanline Laser Sweep
        let scan_x = start_x + self.scanline_phase * width;
        painter.line_segment(
            [
                Pos2::new(scan_x, center_y - amp_height),
                Pos2::new(scan_x, center_y + amp_height),
            ],
            Stroke::new(2.5_f32, with_alpha(theme.accent, 140)),
        );

        // 3. Render Electron sparks
        for spark in &self.sparks {
            let sx = start_x + spark.pos.x * width;
            let sy = center_y + (spark.pos.y - 0.5) * amp_height * 2.0;
            let alpha_t = 1.0 - (spark.life / spark.max_life);
            let color = with_alpha(theme.primary, (alpha_t * 240.0) as u8);
            painter.circle_filled(Pos2::new(sx, sy), 2.5 * alpha_t, color);
        }
    }
}
