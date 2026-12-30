use super::Visualizer;
use crate::audio::AudioMetrics;
use crate::theme::ColorTheme;
use crate::utils::with_alpha;
use egui::{Painter, Pos2, Rect, Stroke, Ui};
use rand::Rng;

struct RainDrop {
    pos: Pos2,
    speed: f32,
    length: f32,
}

struct Ripple {
    pos: Pos2,
    radius: f32,
    max_radius: f32,
    life: f32,
    max_life: f32,
}

pub struct CityOfTearsVisualizer {
    raindrops: Vec<RainDrop>,
    ripples: Vec<Ripple>,
}

impl Default for CityOfTearsVisualizer {
    fn default() -> Self {
        Self::new()
    }
}

impl CityOfTearsVisualizer {
    pub fn new() -> Self {
        let mut rng = rand::thread_rng();
        let raindrops = (0..120)
            .map(|_| RainDrop {
                pos: Pos2::new(rng.gen_range(0.0..1.0), rng.gen_range(-0.5..1.0)),
                speed: rng.gen_range(0.8..1.6),
                length: rng.gen_range(12.0..28.0),
            })
            .collect();

        Self {
            raindrops,
            ripples: Vec::with_capacity(32),
        }
    }
}

impl Visualizer for CityOfTearsVisualizer {
    fn id(&self) -> &'static str {
        "city_of_tears"
    }

    fn name(&self) -> &'static str {
        "City of Tears (Rain & Spires)"
    }

    fn description(&self) -> &'static str {
        "Gothic cathedral spires, audio-reactive falling rain, water floor ripples, and memorial fountain streams."
    }

    fn reset(&mut self) {
        self.ripples.clear();
    }

    fn update(&mut self, dt: f32, audio: &AudioMetrics) {
        self.ripples.retain_mut(|r| {
            r.life += dt;
            let prog = r.life / r.max_life;
            r.radius = 2.0 + prog * (r.max_radius - 2.0);
            r.life < r.max_life
        });

        if !audio.has_sound() {
            return;
        }

        let mut rng = rand::thread_rng();
        let floor_y = 0.88;

        for drop in &mut self.raindrops {
            let speed = drop.speed * (1.0 + audio.bass * 1.5);
            drop.pos.y += speed * dt;

            // Hit floor -> spawn ripple
            if drop.pos.y >= floor_y {
                if self.ripples.len() < 30 && rng.gen_bool(0.3) {
                    self.ripples.push(Ripple {
                        pos: Pos2::new(drop.pos.x, floor_y),
                        radius: 2.0,
                        max_radius: rng.gen_range(15.0..35.0),
                        life: 0.0,
                        max_life: rng.gen_range(0.4..0.9),
                    });
                }
                drop.pos.y = rng.gen_range(-0.3..-0.05);
                drop.pos.x = rng.gen_range(0.0..1.0);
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
        let floor_y = rect.top() + rect.height() * 0.88;

        // 1. Gothic Spires Background Silhouette
        let num_spires = 9;
        for i in 0..num_spires {
            let x = rect.left() + (rect.width() / (num_spires - 1) as f32) * i as f32;
            let spire_h = rect.height() * (0.35 + (i as f32 * 1.3).sin().abs() * 0.25);
            let spire_w = rect.width() * 0.07;

            // Triangular spire top
            let p_top = Pos2::new(x, floor_y - spire_h);
            let p_left = Pos2::new(x - spire_w * 0.5, floor_y);
            let p_right = Pos2::new(x + spire_w * 0.5, floor_y);

            painter.line_segment(
                [p_top, p_left],
                Stroke::new(1.5_f32, with_alpha(theme.surface, 160)),
            );
            painter.line_segment(
                [p_top, p_right],
                Stroke::new(1.5_f32, with_alpha(theme.surface, 160)),
            );
        }

        // 2. Central Memorial Fountain Streams (Audio Spectrum Water Arcs)
        let fountain_x = rect.center().x;
        let fountain_y = floor_y - rect.height() * 0.15;
        let num_streams = 12;

        for i in 0..num_streams {
            let spec_idx = (i * audio.spectrum.len()) / num_streams;
            let val = audio.spectrum.get(spec_idx).copied().unwrap_or(0.0);

            let arc_w = (rect.width() * 0.18) * ((i + 1) as f32 / num_streams as f32);
            let arc_h = (rect.height() * 0.35) * (0.2 + val * 0.8);

            // Left stream
            let p_left_ctrl = Pos2::new(fountain_x - arc_w * 0.5, fountain_y - arc_h);
            let p_left_end = Pos2::new(fountain_x - arc_w, floor_y);
            let mut prev = Pos2::new(fountain_x, fountain_y);
            for s in 1..=8 {
                let t = s as f32 / 8.0;
                let cur = crate::utils::quadratic_bezier(
                    Pos2::new(fountain_x, fountain_y),
                    p_left_ctrl,
                    p_left_end,
                    t,
                );
                painter.line_segment(
                    [prev, cur],
                    Stroke::new(1.8_f32, with_alpha(theme.secondary, 180)),
                );
                prev = cur;
            }

            // Right stream
            let p_right_ctrl = Pos2::new(fountain_x + arc_w * 0.5, fountain_y - arc_h);
            let p_right_end = Pos2::new(fountain_x + arc_w, floor_y);
            prev = Pos2::new(fountain_x, fountain_y);
            for s in 1..=8 {
                let t = s as f32 / 8.0;
                let cur = crate::utils::quadratic_bezier(
                    Pos2::new(fountain_x, fountain_y),
                    p_right_ctrl,
                    p_right_end,
                    t,
                );
                painter.line_segment(
                    [prev, cur],
                    Stroke::new(1.8_f32, with_alpha(theme.secondary, 180)),
                );
                prev = cur;
            }
        }

        // 3. Falling Raindrops
        for drop in &self.raindrops {
            let sx = rect.left() + drop.pos.x * rect.width();
            let sy = rect.top() + drop.pos.y * rect.height();
            painter.line_segment(
                [Pos2::new(sx - 2.0, sy), Pos2::new(sx, sy + drop.length)],
                Stroke::new(1.2_f32, with_alpha(theme.primary, 130)),
            );
        }

        // 4. Water Ripples on Floor
        for r in &self.ripples {
            let rx = rect.left() + r.pos.x * rect.width();
            let ry = rect.top() + r.pos.y * rect.height();
            let alpha = ((1.0 - r.life / r.max_life) * 180.0) as u8;
            painter.circle_stroke(
                Pos2::new(rx, ry),
                r.radius,
                Stroke::new(1.0_f32, with_alpha(theme.accent, alpha)),
            );
        }

        // Floor line
        painter.line_segment(
            [
                Pos2::new(rect.left(), floor_y),
                Pos2::new(rect.right(), floor_y),
            ],
            Stroke::new(2.0_f32, theme.primary),
        );
    }
}
