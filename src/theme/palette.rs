use crate::utils::lerp_color;
use egui::Color32;

#[derive(Debug, Clone)]
pub struct ColorTheme {
    pub id: &'static str,
    pub name: &'static str,
    pub primary: Color32,
    pub secondary: Color32,
    pub accent: Color32,
    pub background: Color32,
    pub surface: Color32,
    pub glow: Color32,
    pub text: Color32,
    pub gradient_stops: Vec<Color32>,
}

impl ColorTheme {
    /// Sample the gradient at position t in [0.0, 1.0]
    pub fn sample_gradient(&self, t: f32) -> Color32 {
        if self.gradient_stops.is_empty() {
            return self.primary;
        }
        if self.gradient_stops.len() == 1 {
            return self.gradient_stops[0];
        }

        let t = t.clamp(0.0, 1.0);
        let count = self.gradient_stops.len() - 1;
        let scaled = t * count as f32;
        let idx = (scaled.floor() as usize).min(count - 1);
        let fraction = scaled - idx as f32;

        lerp_color(
            self.gradient_stops[idx],
            self.gradient_stops[idx + 1],
            fraction,
        )
    }
}
