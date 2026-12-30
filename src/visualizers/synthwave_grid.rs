use super::Visualizer;
use crate::audio::AudioMetrics;
use crate::theme::ColorTheme;
use crate::utils::{lerp, with_alpha};
use egui::{Color32, Painter, Pos2, Rect, Stroke, Ui};
use rand::Rng;

struct Star {
    pos: Pos2,
    size: f32,
    alpha: f32,
}

pub struct SynthwaveGridVisualizer {
    scroll_z: f32,
    stars: Vec<Star>,
}

impl Default for SynthwaveGridVisualizer {
    fn default() -> Self {
        Self::new()
    }
}

impl SynthwaveGridVisualizer {
    pub fn new() -> Self {
        let mut rng = rand::thread_rng();
        let stars = (0..80)
            .map(|_| Star {
                pos: Pos2::new(rng.gen_range(0.0..1.0), rng.gen_range(0.0..0.55)),
                size: rng.gen_range(1.0..2.2),
                alpha: rng.gen_range(0.3..0.9),
            })
            .collect();

        Self {
            scroll_z: 0.0,
            stars,
        }
    }
}

impl Visualizer for SynthwaveGridVisualizer {
    fn id(&self) -> &'static str {
        "synthwave_grid"
    }

    fn name(&self) -> &'static str {
        "Synthwave Outrun 3D"
    }

    fn description(&self) -> &'static str {
        "3D perspective scrolling neon wireframe grid, reactive mountains, and audio-pulsing retro sun."
    }

    fn reset(&mut self) {
        self.scroll_z = 0.0;
    }

    fn update(&mut self, dt: f32, audio: &AudioMetrics) {
        if audio.has_sound() {
            let speed = 0.45 + audio.bass * 0.6;
            self.scroll_z = (self.scroll_z + speed * dt) % 1.0;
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
        let horizon_y = rect.top() + rect.height() * 0.52;
        let vanishing_x = rect.center().x;

        // 1. Starfield
        for star in &self.stars {
            let sx = rect.left() + star.pos.x * rect.width();
            let sy = rect.top() + star.pos.y * rect.height();
            let color = with_alpha(Color32::WHITE, (star.alpha * 200.0) as u8);
            painter.circle_filled(Pos2::new(sx, sy), star.size, color);
        }

        // 2. Retro Outrun Sun (pulsing on bass)
        let sun_radius = (rect.height() * 0.22) * (0.95 + audio.bass * 0.25);
        let sun_center = Pos2::new(vanishing_x, horizon_y - sun_radius * 0.6);

        // Sun Glow aura
        painter.circle_filled(sun_center, sun_radius * 1.35, with_alpha(theme.primary, 70));
        // Sun Body
        painter.circle_filled(sun_center, sun_radius, theme.primary);

        // Horizontal slit lines on the lower half of the sun
        let slit_count = 7;
        for s in 0..slit_count {
            let t = (s as f32 + 1.0) / (slit_count as f32 + 1.0);
            let slit_y = sun_center.y + (t * sun_radius);
            let slit_thickness = 1.5 + t * 4.0;
            let dx = (sun_radius.powi(2) - (slit_y - sun_center.y).powi(2))
                .max(0.0)
                .sqrt();
            if dx > 0.0 {
                let slit_rect = Rect::from_min_max(
                    Pos2::new(sun_center.x - dx, slit_y - slit_thickness * 0.5),
                    Pos2::new(sun_center.x + dx, slit_y + slit_thickness * 0.5),
                );
                painter.rect_filled(slit_rect, 0.0, theme.background);
            }
        }

        // 3. Audio-reactive Wireframe Mountains
        let num_m_points = 24;
        let m_step = rect.width() / (num_m_points - 1) as f32;
        let mut mountain_points = Vec::with_capacity(num_m_points);

        for i in 0..num_m_points {
            let x = rect.left() + i as f32 * m_step;
            let spec_idx = (i * audio.spectrum.len()) / num_m_points;
            let audio_boost = audio.spectrum.get(spec_idx).copied().unwrap_or(0.0);
            let raw_h = ((i as f32 * 0.8).sin() * 0.5 + 0.5) * (rect.height() * 0.18);
            let peak_h = raw_h * (0.5 + audio_boost * 1.2);
            mountain_points.push(Pos2::new(x, horizon_y - peak_h));
        }

        for i in 0..mountain_points.len() - 1 {
            let p1 = mountain_points[i];
            let p2 = mountain_points[i + 1];
            painter.line_segment([p1, p2], Stroke::new(2.5_f32, theme.secondary));
            // Fill mountain body to horizon
            let bottom2 = Pos2::new(p2.x, horizon_y);
            painter.rect_filled(
                Rect::from_min_max(Pos2::new(p1.x, p1.y.min(p2.y)), bottom2),
                0.0,
                with_alpha(theme.background, 180),
            );
        }

        // 4. Horizon line
        painter.line_segment(
            [
                Pos2::new(rect.left(), horizon_y),
                Pos2::new(rect.right(), horizon_y),
            ],
            Stroke::new(3.0_f32, theme.accent),
        );

        // 5. 3D Perspective Grid
        let grid_depth_lines = 16;
        for i in 0..grid_depth_lines {
            let raw_z = (i as f32 / grid_depth_lines as f32)
                + self.scroll_z * (1.0 / grid_depth_lines as f32);
            let z = raw_z % 1.0;
            let y = horizon_y + (z.powf(2.5)) * (rect.bottom() - horizon_y);

            let alpha = (z * 220.0) as u8;
            let width_scale = z.powf(1.8);
            let line_w = rect.width() * width_scale * 1.2;

            painter.line_segment(
                [
                    Pos2::new(vanishing_x - line_w * 0.5, y),
                    Pos2::new(vanishing_x + line_w * 0.5, y),
                ],
                Stroke::new(lerp(1.0, 3.0, z), with_alpha(theme.primary, alpha)),
            );
        }

        // Perspective longitudinal lines
        let num_long = 18;
        for i in 0..=num_long {
            let t = i as f32 / num_long as f32;
            let bottom_x = rect.left() - rect.width() * 0.2 + t * (rect.width() * 1.4);
            painter.line_segment(
                [
                    Pos2::new(vanishing_x, horizon_y),
                    Pos2::new(bottom_x, rect.bottom()),
                ],
                Stroke::new(1.8_f32, with_alpha(theme.secondary, 150)),
            );
        }
    }
}
