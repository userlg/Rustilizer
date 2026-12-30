use super::Visualizer;
use crate::audio::AudioMetrics;
use crate::theme::ColorTheme;
use crate::utils::{chance_for_frame, with_alpha};
use egui::{Color32, Painter, Pos2, Rect, Stroke, Ui, Vec2};
use rand::Rng;
use std::f32::consts::PI;

struct SilkParticle {
    pos: Pos2,
    vel: Vec2,
    life: f32,
    max_life: f32,
}

pub struct SilkThreadVisualizer {
    needle_sway: f32,
    thread_phase: f32,
    particles: Vec<SilkParticle>,
}

impl Default for SilkThreadVisualizer {
    fn default() -> Self {
        Self::new()
    }
}

impl SilkThreadVisualizer {
    pub fn new() -> Self {
        Self {
            needle_sway: 0.0,
            thread_phase: 0.0,
            particles: Vec::with_capacity(48),
        }
    }
}

impl Visualizer for SilkThreadVisualizer {
    fn id(&self) -> &'static str {
        "silk_thread"
    }

    fn name(&self) -> &'static str {
        "Silk Thread (Needle & Strings)"
    }

    fn description(&self) -> &'static str {
        "Needle pendulum, vibrating resonance silk strings, and golden silk spores."
    }

    fn reset(&mut self) {
        self.needle_sway = 0.0;
        self.particles.clear();
    }

    fn update(&mut self, dt: f32, audio: &AudioMetrics) {
        if audio.has_sound() {
            self.needle_sway += (1.5 + audio.bass * 3.0) * dt;
            self.thread_phase += dt * 6.0;

            let mut rng = rand::thread_rng();
            if self.particles.len() < 40 && rng.gen_bool(chance_for_frame(0.12, dt)) {
                self.particles.push(SilkParticle {
                    pos: Pos2::new(rng.gen_range(0.2..0.8), rng.gen_range(0.2..0.8)),
                    vel: Vec2::new(rng.gen_range(-0.04..0.04), rng.gen_range(-0.06..-0.01)),
                    life: 0.0,
                    max_life: rng.gen_range(1.2..2.5),
                });
            }
        }

        self.particles.retain_mut(|p| {
            p.life += dt;
            p.pos += p.vel * dt;
            p.life < p.max_life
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

        // 1. Resonance Silk Strings (Horizontal vibrating spectrum strings)
        let num_strings = 14;
        let string_h_span = rect.height() * 0.75;
        let start_y = center.y - string_h_span * 0.5;

        for i in 0..num_strings {
            let y = start_y + (string_h_span / (num_strings - 1) as f32) * i as f32;
            let spec_idx = (i * audio.spectrum.len()) / num_strings;
            let vib_amp = audio.spectrum.get(spec_idx).copied().unwrap_or(0.0) * 35.0;

            let pts = 24;
            let mut prev = Pos2::new(rect.left(), y);
            for p in 1..=pts {
                let t = p as f32 / pts as f32;
                let x = rect.left() + t * rect.width();
                let wave = (self.thread_phase + t * 4.0 * PI).sin() * (t * PI).sin() * vib_amp;
                let cur = Pos2::new(x, y + wave);
                painter.line_segment(
                    [prev, cur],
                    Stroke::new(1.4_f32, with_alpha(theme.primary, 150)),
                );
                prev = cur;
            }
        }

        // 2. Central needle (Pendulum Swaying with Audio)
        let needle_len = rect.height() * 0.38 * (0.9 + audio.bass * 0.25);
        let angle = (self.needle_sway).sin() * (0.2 + audio.bass * 0.35);

        let anchor = Pos2::new(center.x, rect.top() + rect.height() * 0.15);
        let tip = Pos2::new(
            anchor.x + angle.sin() * needle_len,
            anchor.y + angle.cos() * needle_len,
        );

        // Suspension thread
        painter.line_segment(
            [anchor, tip],
            Stroke::new(1.5_f32, with_alpha(Color32::WHITE, 180)),
        );

        // Needle body (Diamond / Tapered Blade)
        let perp = Vec2::new(-angle.cos(), angle.sin()) * 6.0;
        let mid = Pos2::new((anchor.x + tip.x) * 0.5, (anchor.y + tip.y) * 0.5);

        painter.line_segment([anchor, mid + perp], Stroke::new(2.5_f32, theme.secondary));
        painter.line_segment([anchor, mid - perp], Stroke::new(2.5_f32, theme.secondary));
        painter.line_segment([mid + perp, tip], Stroke::new(2.5_f32, theme.secondary));
        painter.line_segment([mid - perp, tip], Stroke::new(2.5_f32, theme.secondary));

        // Needle Eye (Golden Loop at top)
        painter.circle_stroke(anchor, 5.0, Stroke::new(2.0_f32, theme.accent));

        // 3. Golden Spores
        for p in &self.particles {
            let sx = rect.left() + p.pos.x * rect.width();
            let sy = rect.top() + p.pos.y * rect.height();
            let alpha = ((1.0 - p.life / p.max_life) * 220.0) as u8;
            painter.circle_filled(Pos2::new(sx, sy), 2.5, with_alpha(theme.accent, alpha));
        }
    }
}
