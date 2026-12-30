use super::Visualizer;
use crate::audio::AudioMetrics;
use crate::theme::ColorTheme;
use crate::utils::{lerp, with_alpha};
use egui::{Color32, Painter, Pos2, Rect, Stroke, Ui};
use std::f32::consts::PI;

struct Shockwave {
    radius: f32,
    max_radius: f32,
    life: f32,
    max_life: f32,
}

pub struct CircularVisualizer {
    rotation_angle: f32,
    shockwaves: Vec<Shockwave>,
}

impl Default for CircularVisualizer {
    fn default() -> Self {
        Self::new()
    }
}

impl CircularVisualizer {
    pub fn new() -> Self {
        Self {
            rotation_angle: 0.0,
            shockwaves: Vec::with_capacity(16),
        }
    }
}

impl Visualizer for CircularVisualizer {
    fn id(&self) -> &'static str {
        "circular"
    }

    fn name(&self) -> &'static str {
        "Circular Spectrum (Cyber Dial)"
    }

    fn description(&self) -> &'static str {
        "Radial frequency analyzer with rotating cybernetics dial and explosive bass shockwaves."
    }

    fn reset(&mut self) {
        self.rotation_angle = 0.0;
        self.shockwaves.clear();
    }

    fn update(&mut self, dt: f32, audio: &AudioMetrics) {
        // Rotate smoothly, accelerating on bass (only when audio is actively playing)
        if audio.has_sound() {
            let speed = 0.35 + audio.bass * 0.8;
            self.rotation_angle = (self.rotation_angle + speed * dt) % (2.0 * PI);
        }

        // Spawn shockwave on beat
        if audio.is_beat && self.shockwaves.len() < 8 {
            self.shockwaves.push(Shockwave {
                radius: 40.0,
                max_radius: 320.0,
                life: 0.0,
                max_life: 0.7,
            });
        }

        self.shockwaves.retain_mut(|sw| {
            sw.life += dt;
            let progress = sw.life / sw.max_life;
            sw.radius = 40.0 + progress * (sw.max_radius - 40.0);
            sw.life < sw.max_life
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
        let center = rect.center();
        let base_radius = (rect.width().min(rect.height()) * 0.20).max(40.0);
        let max_bar_len = rect.width().min(rect.height()) * 0.24;

        // 1. Render expanding shockwaves
        for sw in &self.shockwaves {
            let alpha_t = 1.0 - (sw.life / sw.max_life);
            let color = with_alpha(theme.accent, (alpha_t * 200.0) as u8);
            painter.circle_stroke(center, sw.radius, Stroke::new(2.5 * alpha_t, color));
        }

        // 2. Central Reactor Orb (pulsing on bass)
        let core_r = base_radius * (0.45 + audio.bass * 0.25);
        painter.circle_filled(center, core_r * 1.3, with_alpha(theme.glow, 80));
        painter.circle_filled(center, core_r, theme.primary);
        painter.circle_stroke(center, core_r, Stroke::new(2.0_f32, Color32::WHITE));

        // 3. Inner Tech Calibration Ring
        let ring_r = base_radius * 0.85;
        painter.circle_stroke(
            center,
            ring_r,
            Stroke::new(1.5_f32, with_alpha(theme.surface, 120)),
        );
        let tick_count = 36;
        for t in 0..tick_count {
            let angle = self.rotation_angle * 0.5 + (t as f32 / tick_count as f32) * 2.0 * PI;
            let p1 = Pos2::new(
                center.x + angle.cos() * (ring_r - 4.0),
                center.y + angle.sin() * (ring_r - 4.0),
            );
            let p2 = Pos2::new(
                center.x + angle.cos() * (ring_r + 4.0),
                center.y + angle.sin() * (ring_r + 4.0),
            );
            painter.line_segment(
                [p1, p2],
                Stroke::new(1.0_f32, with_alpha(theme.secondary, 150)),
            );
        }

        // 4. Radial Frequency Bars
        let num_bars = audio.spectrum.len();
        if num_bars == 0 {
            return;
        }

        // Symmetrical rendering (2 halves for aesthetic symmetry)
        let total_rays = num_bars * 2;
        for ray_idx in 0..total_rays {
            let bar_idx = if ray_idx < num_bars {
                ray_idx
            } else {
                total_rays - 1 - ray_idx
            };

            let val = audio.spectrum[bar_idx];
            let angle = self.rotation_angle + (ray_idx as f32 / total_rays as f32) * 2.0 * PI;

            let inner_p = Pos2::new(
                center.x + angle.cos() * base_radius,
                center.y + angle.sin() * base_radius,
            );
            let bar_len = val * max_bar_len;
            let outer_p = Pos2::new(
                center.x + angle.cos() * (base_radius + bar_len),
                center.y + angle.sin() * (base_radius + bar_len),
            );

            let t = bar_idx as f32 / num_bars as f32;
            let color = theme.sample_gradient(lerp(t, 1.0, val * 0.4));

            // Wide glow line
            painter.line_segment(
                [inner_p, outer_p],
                Stroke::new(4.0_f32, with_alpha(color, 80)),
            );
            // Core beam
            painter.line_segment([inner_p, outer_p], Stroke::new(2.0_f32, color));

            // Outer floating dot
            if val > 0.05 {
                let cap_p = Pos2::new(
                    center.x + angle.cos() * (base_radius + bar_len + 4.0),
                    center.y + angle.sin() * (base_radius + bar_len + 4.0),
                );
                painter.circle_filled(cap_p, 1.8, theme.accent);
            }
        }
    }
}
