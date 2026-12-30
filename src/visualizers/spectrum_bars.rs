use super::Visualizer;
use crate::audio::AudioMetrics;
use crate::theme::ColorTheme;
use crate::utils::{chance_for_frame, lerp, mirrored_index, with_alpha};
use egui::{Painter, Pos2, Rect, Stroke, Ui, Vec2};
use rand::Rng;

struct Ember {
    pos: Pos2,
    vel: Vec2,
    life: f32,
    max_life: f32,
    size: f32,
}

pub struct SpectrumBarsVisualizer {
    peak_caps: Vec<f32>,
    peak_vels: Vec<f32>,
    embers: Vec<Ember>,
}

impl Default for SpectrumBarsVisualizer {
    fn default() -> Self {
        Self::new()
    }
}

impl SpectrumBarsVisualizer {
    pub fn new() -> Self {
        Self {
            peak_caps: vec![0.0; 64],
            peak_vels: vec![0.0; 64],
            embers: Vec::with_capacity(128),
        }
    }
}

impl Visualizer for SpectrumBarsVisualizer {
    fn id(&self) -> &'static str {
        "spectrum_bars"
    }

    fn name(&self) -> &'static str {
        "Spectrum Bars (LED Pro)"
    }

    fn description(&self) -> &'static str {
        "Segmented LED frequency columns, bass in the center, with peak caps and floating embers."
    }

    fn reset(&mut self) {
        self.peak_caps.fill(0.0);
        self.peak_vels.fill(0.0);
        self.embers.clear();
    }

    fn update(&mut self, dt: f32, audio: &AudioMetrics) {
        let num_bars = audio.spectrum.len();
        if self.peak_caps.len() != num_bars {
            self.peak_caps.resize(num_bars, 0.0);
            self.peak_vels.resize(num_bars, 0.0);
        }

        // Update peak caps physics
        for i in 0..num_bars {
            let val = audio.spectrum[i];
            if val >= self.peak_caps[i] {
                self.peak_caps[i] = val;
                self.peak_vels[i] = 0.0;
            } else {
                self.peak_vels[i] += 1.8 * dt;
                self.peak_caps[i] = (self.peak_caps[i] - self.peak_vels[i] * dt)
                    .max(val)
                    .max(0.0);
            }
        }

        // Spawn embers on energetic bars
        let mut rng = rand::thread_rng();
        if audio.volume > 0.1 && self.embers.len() < 120 {
            for column in 0..num_bars {
                let val = audio.spectrum[mirrored_index(column, num_bars, num_bars)];
                if val > 0.5 && rng.gen_bool(chance_for_frame(0.12, dt)) {
                    let bar_norm = column as f32 / num_bars as f32;
                    self.embers.push(Ember {
                        pos: Pos2::new(bar_norm, 1.0 - val),
                        vel: Vec2::new(rng.gen_range(-0.04..0.04), rng.gen_range(-0.35..-0.1)),
                        life: 0.0,
                        max_life: rng.gen_range(0.6..1.4),
                        size: rng.gen_range(1.5..3.5),
                    });
                }
            }
        }

        // Update embers
        self.embers.retain_mut(|e| {
            e.life += dt;
            e.pos += e.vel * dt;
            e.vel.x += rng.gen_range(-0.02..0.02) * dt;
            e.life < e.max_life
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
        let num_bars = audio.spectrum.len();
        if num_bars == 0 {
            return;
        }

        let total_width = rect.width() * 0.92;
        let start_x = rect.left() + rect.width() * 0.04;
        let bottom_y = rect.bottom() - rect.height() * 0.12;
        let max_bar_h = rect.height() * 0.72;

        let bar_spacing = (total_width / num_bars as f32) * 0.22;
        let bar_width =
            ((total_width - bar_spacing * (num_bars - 1) as f32) / num_bars as f32).max(2.0);

        let segments = 28;
        let seg_gap = 2.0;

        // Render Glassmorphic backplate guide lines
        for g in 1..=4 {
            let y = bottom_y - (max_bar_h * (g as f32 / 4.0));
            painter.line_segment(
                [Pos2::new(start_x, y), Pos2::new(start_x + total_width, y)],
                Stroke::new(1.0_f32, with_alpha(theme.surface, 60)),
            );
        }

        // Render LED bars
        for column in 0..num_bars {
            let i = mirrored_index(column, num_bars, num_bars);
            let x = start_x + column as f32 * (bar_width + bar_spacing);
            let bar_val = audio.spectrum[i];
            let active_segments = ((bar_val * segments as f32).round() as usize).min(segments);
            let seg_height = (max_bar_h / segments as f32) - seg_gap;

            let bar_t = i as f32 / num_bars as f32;

            // Draw segmented column
            for s in 0..segments {
                let seg_y = bottom_y - (s as f32 + 1.0) * (seg_height + seg_gap);
                let seg_rect =
                    Rect::from_min_size(Pos2::new(x, seg_y), Vec2::new(bar_width, seg_height));

                if s < active_segments {
                    let seg_t = s as f32 / segments as f32;
                    let color = theme.sample_gradient(lerp(bar_t, 1.0, seg_t * 0.5));
                    let glow_alpha = (180.0 + seg_t * 75.0) as u8;
                    painter.rect_filled(seg_rect, 1.5, with_alpha(color, glow_alpha));
                } else {
                    // Inactive LED segment
                    painter.rect_filled(seg_rect, 1.0, with_alpha(theme.surface, 40));
                }
            }

            // Draw Peak Cap with neon highlight
            if i < self.peak_caps.len() && self.peak_caps[i] > 0.02 {
                let peak_y = bottom_y - self.peak_caps[i] * max_bar_h;
                let cap_rect = Rect::from_min_size(
                    Pos2::new(x - 0.5, peak_y - 3.0),
                    Vec2::new(bar_width + 1.0, 3.5),
                );
                painter.rect_filled(cap_rect, 1.0, theme.accent);
                painter.rect_stroke(
                    cap_rect.expand(1.0),
                    1.0,
                    Stroke::new(1.0_f32, with_alpha(theme.glow, 140)),
                );
            }
        }

        // Render floating embers
        for ember in &self.embers {
            let screen_x = start_x + ember.pos.x * total_width;
            let screen_y = bottom_y - (1.0 - ember.pos.y) * max_bar_h;
            let alpha_t = 1.0 - (ember.life / ember.max_life);
            let alpha = (alpha_t * 220.0) as u8;
            let color = with_alpha(theme.accent, alpha);
            painter.circle_filled(Pos2::new(screen_x, screen_y), ember.size * alpha_t, color);
        }

        // Base glow line
        painter.line_segment(
            [
                Pos2::new(start_x, bottom_y + 4.0),
                Pos2::new(start_x + total_width, bottom_y + 4.0),
            ],
            Stroke::new(2.0_f32, with_alpha(theme.primary, 180)),
        );
    }
}
