use super::Visualizer;
use crate::audio::AudioMetrics;
use crate::theme::ColorTheme;
use crate::utils::with_alpha;
use egui::{Painter, Rect, Stroke, Ui};
use rand::Rng;

struct Ring {
    radius: f32,
    max_radius: f32,
    life: f32,
    max_life: f32,
    color_t: f32,
}

pub struct FrequencyRingsVisualizer {
    rings: Vec<Ring>,
}

impl Default for FrequencyRingsVisualizer {
    fn default() -> Self {
        Self::new()
    }
}

impl FrequencyRingsVisualizer {
    pub fn new() -> Self {
        Self {
            rings: Vec::with_capacity(32),
        }
    }
}

impl Visualizer for FrequencyRingsVisualizer {
    fn id(&self) -> &'static str {
        "frequency_rings"
    }

    fn name(&self) -> &'static str {
        "Frequency Rings (Shockwave)"
    }

    fn description(&self) -> &'static str {
        "Expanding multi-frequency harmonic ripple rings and diamond particle shockwaves."
    }

    fn reset(&mut self) {
        self.rings.clear();
    }

    fn update(&mut self, dt: f32, audio: &AudioMetrics) {
        let mut rng = rand::thread_rng();

        // Spawn ring on beat or high energy
        if (audio.is_beat || audio.bass > 0.4) && self.rings.len() < 24 {
            self.rings.push(Ring {
                radius: 10.0,
                max_radius: rng.gen_range(220.0..420.0),
                life: 0.0,
                max_life: rng.gen_range(0.8..1.5),
                color_t: rng.gen_range(0.0..1.0),
            });
        }

        self.rings.retain_mut(|r| {
            r.life += dt;
            let prog = r.life / r.max_life;
            r.radius = 10.0 + prog * (r.max_radius - 10.0);
            r.life < r.max_life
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

        // Pulsing core
        let core_r = 25.0 * (1.0 + audio.bass * 0.6);
        painter.circle_filled(center, core_r * 1.5, with_alpha(theme.glow, 70));
        painter.circle_filled(center, core_r, theme.primary);

        // Render expanding rings
        for ring in &self.rings {
            let prog = ring.life / ring.max_life;
            let alpha = ((1.0 - prog) * 220.0) as u8;
            let col = theme.sample_gradient(ring.color_t);
            painter.circle_stroke(
                center,
                ring.radius,
                Stroke::new(2.5 * (1.0 - prog), with_alpha(col, alpha)),
            );
        }
    }
}
