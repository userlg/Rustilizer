use egui::Color32;

/// Linearly interpolates between two f32 values.
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

/// Linearly interpolates between two Color32 values.
pub fn lerp_color(c1: Color32, c2: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let r = (c1.r() as f32 + (c2.r() as f32 - c1.r() as f32) * t) as u8;
    let g = (c1.g() as f32 + (c2.g() as f32 - c1.g() as f32) * t) as u8;
    let b = (c1.b() as f32 + (c2.b() as f32 - c1.b() as f32) * t) as u8;
    let a = (c1.a() as f32 + (c2.a() as f32 - c1.a() as f32) * t) as u8;
    Color32::from_rgba_premultiplied(r, g, b, a)
}

/// Returns a color with modified alpha transparency.
pub fn with_alpha(color: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
}

/// Alpha of the window background for a transparency percentage.
pub fn background_alpha(transparency_percent: u32) -> u8 {
    (255 * (100 - transparency_percent.min(100)) / 100) as u8
}

/// Which item a position across the screen shows, so that the first items sit at the
/// center and the last ones at both edges. Used to keep the bass in the middle.
pub fn mirrored_index(position: usize, positions: usize, items: usize) -> usize {
    let distance_from_center = ((2 * position + 1) as f32 / positions as f32 - 1.0).abs();
    ((distance_from_center * items as f32) as usize).min(items.saturating_sub(1))
}

/// Multiplies a color's brightness.
pub fn multiply_color(color: Color32, factor: f32) -> Color32 {
    let r = ((color.r() as f32 * factor).clamp(0.0, 255.0)) as u8;
    let g = ((color.g() as f32 * factor).clamp(0.0, 255.0)) as u8;
    let b = ((color.b() as f32 * factor).clamp(0.0, 255.0)) as u8;
    Color32::from_rgba_premultiplied(r, g, b, color.a())
}

/// Calculates quadratic Bezier curve point at t in [0.0, 1.0].
pub fn quadratic_bezier(p0: egui::Pos2, p1: egui::Pos2, p2: egui::Pos2, t: f32) -> egui::Pos2 {
    let t = t.clamp(0.0, 1.0);
    let one_minus_t = 1.0 - t;
    let x = one_minus_t * one_minus_t * p0.x + 2.0 * one_minus_t * t * p1.x + t * t * p2.x;
    let y = one_minus_t * one_minus_t * p0.y + 2.0 * one_minus_t * t * p1.y + t * t * p2.y;
    egui::pos2(x, y)
}

/// Converts a chance tuned per frame at 60 FPS into the chance for a frame lasting `dt`,
/// so that effects spawn at the same rate at any frame rate.
pub fn chance_for_frame(chance_at_60_fps: f64, dt: f32) -> f64 {
    (chance_at_60_fps * dt as f64 * 60.0).clamp(0.0, 1.0)
}

/// Converts a per-frame decay factor tuned at 60 FPS into the factor for a frame lasting `dt`.
pub fn decay_for_frame(factor_at_60_fps: f32, dt: f32) -> f32 {
    factor_at_60_fps.powf(dt * 60.0)
}
