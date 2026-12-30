use super::Visualizer;
use crate::audio::AudioMetrics;
use crate::theme::ColorTheme;
use crate::utils::{chance_for_frame, lerp, with_alpha};
use egui::{Color32, Painter, Pos2, Rect, Stroke, Ui, Vec2};
use rand::Rng;
use std::f32::consts::PI;

struct Spore {
    pos: Pos2,
    vel: Vec2,
    life: f32,
    max_life: f32,
    size: f32,
}

pub struct HollowKnightVisualizer {
    rune_rot: f32,
    tendril_phase: f32,
    spores: Vec<Spore>,
}

impl Default for HollowKnightVisualizer {
    fn default() -> Self {
        Self::new()
    }
}

impl HollowKnightVisualizer {
    pub fn new() -> Self {
        Self {
            rune_rot: 0.0,
            tendril_phase: 0.0,
            spores: Vec::with_capacity(64),
        }
    }
}

impl Visualizer for HollowKnightVisualizer {
    fn id(&self) -> &'static str {
        "hollow_knight"
    }

    fn name(&self) -> &'static str {
        "Hollow Knight (Abyss Void)"
    }

    fn description(&self) -> &'static str {
        "Void tendrils, rotating runic abyss circle, SOUL vessel, and floating dream essence spores."
    }

    fn reset(&mut self) {
        self.rune_rot = 0.0;
        self.spores.clear();
    }

    fn update(&mut self, dt: f32, audio: &AudioMetrics) {
        if audio.has_sound() {
            self.rune_rot = (self.rune_rot + (0.2 + audio.bass * 0.5) * dt) % (2.0 * PI);
            self.tendril_phase += dt * 3.0;

            let mut rng = rand::thread_rng();
            if self.spores.len() < 50 && rng.gen_bool(chance_for_frame(0.1, dt)) {
                self.spores.push(Spore {
                    pos: Pos2::new(rng.gen_range(0.2..0.8), rng.gen_range(0.6..0.95)),
                    vel: Vec2::new(rng.gen_range(-0.03..0.03), rng.gen_range(-0.15..-0.05)),
                    life: 0.0,
                    max_life: rng.gen_range(1.5..3.0),
                    size: rng.gen_range(1.5..3.5),
                });
            }
        }

        self.spores.retain_mut(|s| {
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
        let center = rect.center();
        let rune_radius = (rect.height() * 0.28) * (0.95 + audio.bass * 0.15);

        // 1. Rotating Runic Circle
        painter.circle_stroke(
            center,
            rune_radius,
            Stroke::new(2.0_f32, with_alpha(theme.primary, 140)),
        );
        painter.circle_stroke(
            center,
            rune_radius * 0.82,
            Stroke::new(1.0_f32, with_alpha(theme.secondary, 100)),
        );

        let rune_ticks = 16;
        for i in 0..rune_ticks {
            let angle = self.rune_rot + (i as f32 / rune_ticks as f32) * 2.0 * PI;
            let p1 = Pos2::new(
                center.x + angle.cos() * (rune_radius - 8.0),
                center.y + angle.sin() * (rune_radius - 8.0),
            );
            let p2 = Pos2::new(
                center.x + angle.cos() * (rune_radius + 8.0),
                center.y + angle.sin() * (rune_radius + 8.0),
            );
            painter.line_segment([p1, p2], Stroke::new(1.5_f32, theme.secondary));
        }

        // 2. Center SOUL Vessel Orb (glowing cyan soul liquid)
        let soul_level = (0.3f32 + audio.volume * 0.7f32).clamp(0.0f32, 1.0f32);
        let vessel_r = rect.height() * 0.12;
        painter.circle_filled(center, vessel_r, with_alpha(theme.surface, 180));
        painter.circle_stroke(center, vessel_r, Stroke::new(2.5_f32, Color32::WHITE));

        // Liquid fill level inside vessel
        let soul_color = with_alpha(theme.secondary, (150.0 + soul_level * 105.0) as u8);
        painter.circle_filled(center, vessel_r * soul_level * 0.85, soul_color);

        // 3. Void Tendrils (Rising from the bottom)
        let num_tendrils = 12;
        for i in 0..num_tendrils {
            let t = i as f32 / (num_tendrils - 1) as f32;
            let root_x = rect.left() + t * rect.width();
            let spec_idx = (i * audio.spectrum.len()) / num_tendrils;
            let audio_h = audio.spectrum.get(spec_idx).copied().unwrap_or(0.0);

            let max_h = rect.height() * (0.2 + audio_h * 0.45);
            let sway = (self.tendril_phase + i as f32 * 0.8).sin() * 25.0;

            let root_p = Pos2::new(root_x, rect.bottom());
            let mid_p = Pos2::new(root_x + sway * 0.5, rect.bottom() - max_h * 0.5);
            let tip_p = Pos2::new(root_x + sway, rect.bottom() - max_h);

            // Tendril quadratic curve
            let steps = 10;
            let mut prev = root_p;
            for s in 1..=steps {
                let st = s as f32 / steps as f32;
                let cur = crate::utils::quadratic_bezier(root_p, mid_p, tip_p, st);
                let stroke_w = lerp(4.0, 1.0, st);
                painter.line_segment([prev, cur], Stroke::new(stroke_w, theme.primary));
                prev = cur;
            }
        }

        // 4. Floating Dream Essence Spores
        for spore in &self.spores {
            let sx = rect.left() + spore.pos.x * rect.width();
            let sy = rect.top() + spore.pos.y * rect.height();
            let alpha = ((1.0 - spore.life / spore.max_life) * 230.0) as u8;
            painter.circle_filled(
                Pos2::new(sx, sy),
                spore.size,
                with_alpha(Color32::WHITE, alpha),
            );
        }
    }
}
