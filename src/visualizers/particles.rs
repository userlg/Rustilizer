use super::Visualizer;
use crate::audio::AudioMetrics;
use crate::theme::ColorTheme;
use crate::utils::{chance_for_frame, decay_for_frame, lerp, with_alpha};
use egui::{Color32, Painter, Pos2, Rect, Stroke, Ui, Vec2};
use rand::Rng;

struct Particle {
    pos: Pos2,
    vel: Vec2,
    history: Vec<Pos2>,
    size: f32,
    base_color_t: f32,
}

pub struct ParticleCosmosVisualizer {
    particles: Vec<Particle>,
}

impl Default for ParticleCosmosVisualizer {
    fn default() -> Self {
        Self::new()
    }
}

impl ParticleCosmosVisualizer {
    pub fn new() -> Self {
        let mut rng = rand::thread_rng();
        let particles = (0..160)
            .map(|_| {
                let angle = rng.gen_range(0.0..std::f32::consts::PI * 2.0);
                let speed = rng.gen_range(20.0..90.0);
                Particle {
                    pos: Pos2::new(rng.gen_range(0.1..0.9), rng.gen_range(0.1..0.9)),
                    vel: Vec2::new(angle.cos() * speed, angle.sin() * speed),
                    history: Vec::with_capacity(6),
                    size: rng.gen_range(2.0..5.0),
                    base_color_t: rng.gen_range(0.0..1.0),
                }
            })
            .collect();

        Self { particles }
    }
}

impl Visualizer for ParticleCosmosVisualizer {
    fn id(&self) -> &'static str {
        "particles"
    }

    fn name(&self) -> &'static str {
        "Particle Cosmos"
    }

    fn description(&self) -> &'static str {
        "Cosmic particle physics field with trailing embers and explosive bass shockwave bursts."
    }

    fn reset(&mut self) {
        for p in &mut self.particles {
            p.history.clear();
        }
    }

    fn update(&mut self, dt: f32, audio: &AudioMetrics) {
        if !audio.has_sound() {
            for p in &mut self.particles {
                p.vel *= decay_for_frame(0.85, dt);
                if !p.history.is_empty() {
                    p.history.remove(0);
                }
            }
            return;
        }

        let mut rng = rand::thread_rng();
        let center = Pos2::new(0.5, 0.5);

        for p in &mut self.particles {
            // Track history for trails
            if p.history.len() >= 6 {
                p.history.remove(0);
            }
            p.history.push(p.pos);

            // Gravitational pull toward center
            let to_center = center - p.pos;
            let dist = to_center.length().max(0.05);
            let gravity = to_center.normalized() * (15.0 / dist);

            // Audio-driven repulsion burst on bass
            let repulsion = if audio.bass > 0.3 {
                -to_center.normalized() * (audio.bass * 250.0)
            } else {
                Vec2::ZERO
            };

            // Swirl orbital velocity
            let swirl = Vec2::new(-to_center.y, to_center.x).normalized() * 35.0;

            p.vel += (gravity + repulsion + swirl) * dt;
            p.vel *= decay_for_frame(0.94, dt); // Drag

            p.pos += (p.vel * dt) * 0.001;

            // Screen wrap
            if p.pos.x < 0.0 {
                p.pos.x = 1.0;
                p.history.clear();
            }
            if p.pos.x > 1.0 {
                p.pos.x = 0.0;
                p.history.clear();
            }
            if p.pos.y < 0.0 {
                p.pos.y = 1.0;
                p.history.clear();
            }
            if p.pos.y > 1.0 {
                p.pos.y = 0.0;
                p.history.clear();
            }

            // Random subtle jitter
            if rng.gen_bool(chance_for_frame(0.05, dt)) {
                p.vel += Vec2::new(rng.gen_range(-20.0..20.0), rng.gen_range(-20.0..20.0));
            }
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

        // Pulsing Central Singularity Core
        let core_radius = (rect.height() * 0.06) * (0.8 + audio.bass * 0.5);
        painter.circle_filled(center, core_radius * 2.0, with_alpha(theme.glow, 60));
        painter.circle_filled(center, core_radius, theme.primary);

        // Render Particles with velocity trails
        for p in &self.particles {
            let screen_pos = Pos2::new(
                rect.left() + p.pos.x * rect.width(),
                rect.top() + p.pos.y * rect.height(),
            );

            let color_t = (p.base_color_t + audio.volume * 0.4) % 1.0;
            let color = theme.sample_gradient(color_t);

            // Draw trail
            if p.history.len() > 1 {
                for i in 0..p.history.len() - 1 {
                    let h1 = Pos2::new(
                        rect.left() + p.history[i].x * rect.width(),
                        rect.top() + p.history[i].y * rect.height(),
                    );
                    let h2 = Pos2::new(
                        rect.left() + p.history[i + 1].x * rect.width(),
                        rect.top() + p.history[i + 1].y * rect.height(),
                    );
                    let trail_alpha = (i as f32 / p.history.len() as f32 * 140.0) as u8;
                    painter.line_segment(
                        [h1, h2],
                        Stroke::new(
                            lerp(0.5, p.size, i as f32 / p.history.len() as f32),
                            with_alpha(color, trail_alpha),
                        ),
                    );
                }
            }

            // Glow aura
            let particle_size = p.size * (1.0 + audio.bass * 0.8);
            painter.circle_filled(screen_pos, particle_size * 1.8, with_alpha(color, 60));
            // Solid Head
            painter.circle_filled(screen_pos, particle_size, Color32::WHITE);
        }
    }
}
