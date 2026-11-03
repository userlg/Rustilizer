use super::Visualizer;
use crate::audio::AudioMetrics;
use crate::theme::ColorTheme;
use crate::utils::with_alpha;
use egui::{Painter, Pos2, Rect, Ui};
use rand::Rng;
use std::f32::consts::PI;

const SAND_GRAINS: usize = 900;

// Vibration modes (n, m) of the plate, from the simplest figure to the most detailed.
const MODES: [(f32, f32); 8] = [
    (1.0, 2.0),
    (1.0, 3.0),
    (2.0, 3.0),
    (1.0, 4.0),
    (2.0, 5.0),
    (3.0, 4.0),
    (3.0, 5.0),
    (4.0, 5.0),
];

// Shortest time a figure stays before a beat can change it, so the sand can settle.
const MIN_MODE_SECONDS: f32 = 2.0;

// How far a grain sitting on a crest wanders in one second, in plate units.
const SHAKE: f32 = 0.18;

/// How strongly the plate vibrates at (x, y), with x and y in [-1, 1], between -2 and 2. It is
/// zero on the nodal lines, where the sand gathers, and the figure is the same on both sides.
fn plate_amplitude((n, m): (f32, f32), x: f32, y: f32) -> f32 {
    (n * PI * x).cos() * (m * PI * y).cos() - (m * PI * x).cos() * (n * PI * y).cos()
}

pub struct CymaticsVisualizer {
    grains: Vec<Pos2>,
    mode: usize,
    seconds_in_mode: f32,
}

impl Default for CymaticsVisualizer {
    fn default() -> Self {
        Self::new()
    }
}

impl CymaticsVisualizer {
    pub fn new() -> Self {
        let mut rng = rand::thread_rng();
        let grains = (0..SAND_GRAINS)
            .map(|_| Pos2::new(rng.gen_range(-1.0..1.0), rng.gen_range(-1.0..1.0)))
            .collect();

        Self {
            grains,
            mode: 0,
            seconds_in_mode: 0.0,
        }
    }
}

/// Picks a more detailed figure the more the sound leans toward the treble.
fn mode_for_spectrum(spectrum: &[f32]) -> usize {
    let total: f32 = spectrum.iter().sum();
    if spectrum.len() < 2 || total <= f32::EPSILON {
        return 0;
    }
    let centroid = spectrum
        .iter()
        .enumerate()
        .map(|(i, level)| i as f32 * level)
        .sum::<f32>()
        / (total * (spectrum.len() - 1) as f32);

    ((centroid * MODES.len() as f32) as usize).min(MODES.len() - 1)
}

impl Visualizer for CymaticsVisualizer {
    fn id(&self) -> &'static str {
        "cymatics"
    }

    fn name(&self) -> &'static str {
        "Chladni Cymatics"
    }

    fn description(&self) -> &'static str {
        "Sand on a vibrating plate gathering along the nodal lines; each beat strikes a new figure."
    }

    fn reset(&mut self) {
        *self = Self::new();
    }

    fn update(&mut self, dt: f32, audio: &AudioMetrics) {
        if !audio.has_sound() {
            return;
        }

        self.seconds_in_mode += dt;
        if audio.is_beat && self.seconds_in_mode >= MIN_MODE_SECONDS {
            let mode = mode_for_spectrum(&audio.spectrum);
            if mode != self.mode {
                self.mode = mode;
                self.seconds_in_mode = 0.0;
            }
        }

        // Grains on a crest are shaken hard and grains on a nodal line barely move. The step
        // grows with the square root of dt, so the sand spreads alike at any frame rate.
        let mut rng = rand::thread_rng();
        let step = SHAKE * (0.5 + audio.volume) * dt.sqrt();
        let mode = MODES[self.mode];
        for grain in &mut self.grains {
            let shake = plate_amplitude(mode, grain.x, grain.y).abs() * step;
            grain.x = (grain.x + rng.gen_range(-1.0..1.0) * shake).clamp(-1.0, 1.0);
            grain.y = (grain.y + rng.gen_range(-1.0..1.0) * shake).clamp(-1.0, 1.0);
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
        let plate = rect.shrink(rect.width().min(rect.height()) * 0.04);
        let center = plate.center();
        let half = plate.size() / 2.0;
        let radius = 1.3 + audio.volume * 0.9;

        for grain in &self.grains {
            let pos = Pos2::new(center.x + grain.x * half.x, center.y + grain.y * half.y);
            // Grains near the center take the start of the gradient, the corners its end.
            let distance =
                (grain.x * grain.x + grain.y * grain.y).sqrt() / std::f32::consts::SQRT_2;
            painter.circle_filled(
                pos,
                radius,
                with_alpha(theme.sample_gradient(0.3 + 0.7 * distance), 220),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mean_amplitude(visualizer: &CymaticsVisualizer) -> f32 {
        let mode = MODES[visualizer.mode];
        let total: f32 = visualizer
            .grains
            .iter()
            .map(|g| plate_amplitude(mode, g.x, g.y).abs())
            .sum();
        total / visualizer.grains.len() as f32
    }

    #[test]
    fn sand_gathers_on_the_nodal_lines() {
        let mut visualizer = CymaticsVisualizer::new();
        let audio = AudioMetrics {
            spectrum: vec![0.5; 64],
            volume: 0.6,
            peak: 0.8,
            ..Default::default()
        };
        let scattered = mean_amplitude(&visualizer);

        for _ in 0..600 {
            visualizer.update(1.0 / 60.0, &audio);
        }

        assert!(mean_amplitude(&visualizer) < scattered * 0.5);
    }

    #[test]
    fn sand_stays_still_in_silence() {
        let mut visualizer = CymaticsVisualizer::new();
        let before = visualizer.grains.clone();

        visualizer.update(1.0 / 60.0, &AudioMetrics::default());

        assert_eq!(visualizer.grains, before);
    }

    #[test]
    fn treble_picks_a_more_detailed_figure() {
        let bass: Vec<f32> = (0..64).map(|i| if i < 8 { 1.0 } else { 0.0 }).collect();
        let treble: Vec<f32> = (0..64).map(|i| if i > 56 { 1.0 } else { 0.0 }).collect();

        assert!(mode_for_spectrum(&bass) < mode_for_spectrum(&treble));
        assert_eq!(mode_for_spectrum(&[]), 0);
    }
}
