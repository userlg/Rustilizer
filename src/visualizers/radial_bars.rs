use super::Visualizer;
use crate::audio::AudioMetrics;
use crate::theme::ColorTheme;
use crate::utils::{lerp, with_alpha};
use egui::{Painter, Pos2, Rect, Stroke, Ui};
use std::f32::consts::PI;

pub struct RadialBarsVisualizer {
    rotation: f32,
}

impl Default for RadialBarsVisualizer {
    fn default() -> Self {
        Self::new()
    }
}

impl RadialBarsVisualizer {
    pub fn new() -> Self {
        Self { rotation: 0.0 }
    }
}

impl Visualizer for RadialBarsVisualizer {
    fn id(&self) -> &'static str {
        "radial_bars"
    }

    fn name(&self) -> &'static str {
        "Radial Bars (Sunburst)"
    }

    fn description(&self) -> &'static str {
        "Segmented solar flare rays rotating around a reactive pulsing outrun core."
    }

    fn reset(&mut self) {
        self.rotation = 0.0;
    }

    fn update(&mut self, dt: f32, audio: &AudioMetrics) {
        if audio.has_sound() {
            self.rotation = (self.rotation + (0.3 + audio.bass * 0.6) * dt) % (2.0 * PI);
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
        let base_r = rect.width().min(rect.height()) * 0.18;
        let max_ray_len = rect.width().min(rect.height()) * 0.28;

        // Pulsing Solar Core
        let core_r = base_r * (0.8 + audio.bass * 0.3);
        painter.circle_filled(center, core_r * 1.4, with_alpha(theme.glow, 60));
        painter.circle_filled(center, core_r, theme.primary);

        let num_bars = audio.spectrum.len();
        if num_bars == 0 {
            return;
        }

        let num_rays = 64;
        let seg_count = 10;

        for r in 0..num_rays {
            let spec_idx = (r * num_bars) / num_rays;
            let val = audio.spectrum.get(spec_idx).copied().unwrap_or(0.0);
            let angle = self.rotation + (r as f32 / num_rays as f32) * 2.0 * PI;

            let active_segs = ((val * seg_count as f32).round() as usize).min(seg_count);
            let seg_len = max_ray_len / seg_count as f32;

            for s in 0..seg_count {
                if s < active_segs {
                    let r1 = base_r + (s as f32 * seg_len) + 2.0;
                    let r2 = base_r + ((s + 1) as f32 * seg_len) - 2.0;

                    let p1 = Pos2::new(center.x + angle.cos() * r1, center.y + angle.sin() * r1);
                    let p2 = Pos2::new(center.x + angle.cos() * r2, center.y + angle.sin() * r2);

                    let t = s as f32 / seg_count as f32;
                    let color = theme.sample_gradient(lerp(0.0, 1.0, t));
                    painter.line_segment([p1, p2], Stroke::new(3.0_f32, color));
                }
            }
        }
    }
}
