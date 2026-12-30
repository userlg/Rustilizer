use super::Visualizer;
use crate::audio::AudioMetrics;
use crate::theme::{ColorTheme, PHOSPHOR_BRIGHT, PHOSPHOR_DIM, PHOSPHOR_LEAD, PHOSPHOR_MID};
use crate::utils::{chance_for_frame, lerp_color, with_alpha};
use egui::{FontId, Painter, Pos2, Rect, Stroke, Ui};
use rand::Rng;

/// Only characters in egui's monospace font. Any other one is drawn as an empty box.
pub const MATRIX_GLYPHS: &str = "0123456789ABCDEFGHJKLMNPQRSTUVWXYZ#$%&*+<>=?@";

struct Column {
    x_norm: f32,
    y: f32,
    speed: f32,
    chars: Vec<char>,
    length: usize,
}

pub struct MatrixRainVisualizer {
    columns: Vec<Column>,
    glyph_set: Vec<char>,
}

impl Default for MatrixRainVisualizer {
    fn default() -> Self {
        Self::new()
    }
}

impl MatrixRainVisualizer {
    pub fn new() -> Self {
        let glyph_set: Vec<char> = MATRIX_GLYPHS.chars().collect();
        let mut rng = rand::thread_rng();

        let num_cols = 48;
        let columns = (0..num_cols)
            .map(|i| {
                let length = rng.gen_range(8..22);
                let chars = (0..length)
                    .map(|_| glyph_set[rng.gen_range(0..glyph_set.len())])
                    .collect();
                Column {
                    x_norm: i as f32 / num_cols as f32,
                    y: rng.gen_range(-1.0..1.0),
                    speed: rng.gen_range(0.3..0.9),
                    chars,
                    length,
                }
            })
            .collect();

        Self { columns, glyph_set }
    }
}

impl Visualizer for MatrixRainVisualizer {
    fn id(&self) -> &'static str {
        "matrix_rain"
    }

    fn name(&self) -> &'static str {
        "Matrix Cyber Rain"
    }

    fn description(&self) -> &'static str {
        "Retro green phosphor matrix streams with audio-accelerated drop velocity and corner HUD."
    }

    fn reset(&mut self) {
        let mut rng = rand::thread_rng();
        for col in &mut self.columns {
            col.y = rng.gen_range(-1.0..0.0);
        }
    }

    fn update(&mut self, dt: f32, audio: &AudioMetrics) {
        if !audio.has_sound() {
            return;
        }

        let mut rng = rand::thread_rng();
        let num_cols = self.columns.len().max(1);

        for (i, col) in self.columns.iter_mut().enumerate() {
            let spec_idx = (i * audio.spectrum.len()) / num_cols;
            let audio_boost = audio.spectrum.get(spec_idx).copied().unwrap_or(0.0);

            // Speed up based on local frequency band energy
            let speed = col.speed * (1.0 + audio_boost * 2.5);
            col.y += speed * dt;

            // Mutate glyphs on treble hits
            if audio.treble > 0.2 && rng.gen_bool(chance_for_frame(0.1, dt)) {
                let rand_idx = rng.gen_range(0..col.chars.len());
                col.chars[rand_idx] = self.glyph_set[rng.gen_range(0..self.glyph_set.len())];
            }

            // Reset when column falls off screen
            if col.y > 1.3 {
                col.y = rng.gen_range(-0.4..-0.05);
                col.speed = rng.gen_range(0.3..0.9);
            }
        }
    }

    fn render(
        &mut self,
        _ui: &mut Ui,
        painter: &Painter,
        rect: Rect,
        _theme: &ColorTheme,
        _audio: &AudioMetrics,
    ) {
        let font_id = FontId::monospace(14.0);
        let char_h = 16.0;

        // Draw Corner HUD frames
        let hud_size = 28.0;
        let hud_stroke = Stroke::new(2.0_f32, PHOSPHOR_MID);
        // Top-Left
        painter.line_segment(
            [
                rect.left_top(),
                Pos2::new(rect.left() + hud_size, rect.top()),
            ],
            hud_stroke,
        );
        painter.line_segment(
            [
                rect.left_top(),
                Pos2::new(rect.left(), rect.top() + hud_size),
            ],
            hud_stroke,
        );
        // Top-Right
        painter.line_segment(
            [
                rect.right_top(),
                Pos2::new(rect.right() - hud_size, rect.top()),
            ],
            hud_stroke,
        );
        painter.line_segment(
            [
                rect.right_top(),
                Pos2::new(rect.right(), rect.top() + hud_size),
            ],
            hud_stroke,
        );
        // Bottom-Left
        painter.line_segment(
            [
                rect.left_bottom(),
                Pos2::new(rect.left() + hud_size, rect.bottom()),
            ],
            hud_stroke,
        );
        painter.line_segment(
            [
                rect.left_bottom(),
                Pos2::new(rect.left(), rect.bottom() - hud_size),
            ],
            hud_stroke,
        );
        // Bottom-Right
        painter.line_segment(
            [
                rect.right_bottom(),
                Pos2::new(rect.right() - hud_size, rect.bottom()),
            ],
            hud_stroke,
        );
        painter.line_segment(
            [
                rect.right_bottom(),
                Pos2::new(rect.right(), rect.bottom() - hud_size),
            ],
            hud_stroke,
        );

        // Render Matrix columns
        for col in &self.columns {
            let x = rect.left() + col.x_norm * rect.width();

            for (c_idx, &ch) in col.chars.iter().enumerate() {
                let y = rect.top() + (col.y * rect.height()) - (c_idx as f32 * char_h);
                if y >= rect.top() && y <= rect.bottom() {
                    let pos = Pos2::new(x, y);

                    if c_idx == 0 {
                        // Glowing lead character
                        painter.text(
                            pos,
                            egui::Align2::CENTER_CENTER,
                            ch.to_string(),
                            font_id.clone(),
                            PHOSPHOR_LEAD,
                        );
                    } else {
                        let fade = 1.0 - (c_idx as f32 / col.length as f32);
                        let trail = lerp_color(PHOSPHOR_DIM, PHOSPHOR_BRIGHT, fade);
                        let color = with_alpha(trail, (fade * 220.0) as u8);
                        painter.text(
                            pos,
                            egui::Align2::CENTER_CENTER,
                            ch.to_string(),
                            font_id.clone(),
                            color,
                        );
                    }
                }
            }
        }
    }
}
