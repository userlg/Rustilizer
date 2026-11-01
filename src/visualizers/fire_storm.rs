use super::Visualizer;
use crate::audio::AudioMetrics;
use crate::theme::ColorTheme;
use crate::utils::{chance_for_frame, lerp, mirrored_index, with_alpha};
use egui::{Painter, Pos2, Rect, Ui, Vec2};
use rand::Rng;

struct FlameParticle {
    pos: Pos2,
    vel: Vec2,
    life: f32,
    max_life: f32,
    size: f32,
    flame_type: usize, // 0 = core flame, 1 = rising ember
}

pub struct FireStormVisualizer {
    particles: Vec<FlameParticle>,
}

impl Default for FireStormVisualizer {
    fn default() -> Self {
        Self::new()
    }
}

impl FireStormVisualizer {
    pub fn new() -> Self {
        Self {
            particles: Vec::with_capacity(200),
        }
    }
}

impl Visualizer for FireStormVisualizer {
    fn id(&self) -> &'static str {
        "fire_storm"
    }

    fn name(&self) -> &'static str {
        "Fire Storm"
    }

    fn description(&self) -> &'static str {
        "Dynamic thermal flame pillars with turbulent convection and rising embers."
    }

    fn reset(&mut self) {
        self.particles.clear();
    }

    fn update(&mut self, dt: f32, audio: &AudioMetrics) {
        let mut rng = rand::thread_rng();

        // Spawn flame particles across spectrum bars
        let num_bars = audio.spectrum.len();
        if audio.has_sound() && num_bars > 0 && self.particles.len() < 220 {
            for column in 0..num_bars {
                let val = audio.spectrum[mirrored_index(column, num_bars, num_bars)];
                if val > 0.1 && rng.gen_bool(chance_for_frame(0.25, dt)) {
                    let norm_x = (column as f32 + 0.5) / num_bars as f32;
                    let intensity = val * (0.8 + audio.bass * 0.5);

                    self.particles.push(FlameParticle {
                        pos: Pos2::new(norm_x + rng.gen_range(-0.02..0.02), 1.0),
                        vel: Vec2::new(
                            rng.gen_range(-0.05..0.05),
                            rng.gen_range(-0.8..-0.3) * intensity,
                        ),
                        life: 0.0,
                        max_life: rng.gen_range(0.4..1.2),
                        size: rng.gen_range(6.0..18.0) * (0.6 + intensity * 0.8),
                        flame_type: if rng.gen_bool(0.2) { 1 } else { 0 },
                    });
                }
            }
        }

        // Update physics
        self.particles.retain_mut(|p| {
            p.life += dt;
            p.pos += p.vel * dt;
            // Updraft turbulence
            p.vel.x += rng.gen_range(-0.15..0.15) * dt;
            p.life < p.max_life
        });
    }

    fn render(
        &mut self,
        _ui: &mut Ui,
        painter: &Painter,
        rect: Rect,
        theme: &ColorTheme,
        _audio: &AudioMetrics,
    ) {
        for p in &self.particles {
            let sx = rect.left() + p.pos.x * rect.width();
            let sy = rect.top() + p.pos.y * rect.height();

            let progress = p.life / p.max_life;
            let alpha = ((1.0 - progress) * 220.0) as u8;

            if p.flame_type == 0 {
                // Flame body: transition from white-yellow core to red-orange
                let color_t = progress;
                let color = theme.sample_gradient(lerp(0.0, 1.0, color_t));
                let size = p.size * (1.0 - progress * 0.6);

                painter.circle_filled(
                    Pos2::new(sx, sy),
                    size * 1.4,
                    with_alpha(color, (alpha as f32 * 0.4) as u8),
                );
                painter.circle_filled(Pos2::new(sx, sy), size, with_alpha(color, alpha));
            } else {
                // Rising spark ember
                let ember_color = with_alpha(theme.accent, alpha);
                painter.circle_filled(Pos2::new(sx, sy), 2.5 * (1.0 - progress), ember_color);
            }
        }
    }
}
