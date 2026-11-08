pub mod audio_waves;
pub mod circular;
pub mod city_of_tears;
pub mod cymatics;
pub mod fire_storm;
pub mod frequency_rings;
pub mod hollow_knight;
pub mod matrix_rain;
pub mod oscilloscope;
pub mod particles;
pub mod radial_bars;
pub mod silksong;
pub mod spectral_loom;
pub mod spectrum_bars;
pub mod synthwave_grid;
pub mod voice_bars;
pub mod waveform;

use crate::audio::AudioMetrics;
use crate::theme::ColorTheme;
use egui::{Painter, Rect, Ui};

pub trait Visualizer: Send + Sync {
    fn id(&self) -> &'static str;
    fn name(&self) -> &'static str;
    fn description(&self) -> &'static str;
    fn update(&mut self, dt: f32, audio: &AudioMetrics);
    fn render(
        &mut self,
        ui: &mut Ui,
        painter: &Painter,
        rect: Rect,
        theme: &ColorTheme,
        audio: &AudioMetrics,
    );
    fn reset(&mut self) {}
}

pub struct VisualizerFactory {
    visualizers: Vec<Box<dyn Visualizer>>,
    current_index: usize,
}

impl VisualizerFactory {
    pub fn new(initial_id: &str) -> Self {
        let visualizers: Vec<Box<dyn Visualizer>> = vec![
            Box::new(spectrum_bars::SpectrumBarsVisualizer::new()),
            Box::new(waveform::WaveformVisualizer::new()),
            Box::new(circular::CircularVisualizer::new()),
            Box::new(synthwave_grid::SynthwaveGridVisualizer::new()),
            Box::new(particles::ParticleCosmosVisualizer::new()),
            Box::new(matrix_rain::MatrixRainVisualizer::new()),
            Box::new(fire_storm::FireStormVisualizer::new()),
            Box::new(hollow_knight::HollowKnightVisualizer::new()),
            Box::new(city_of_tears::CityOfTearsVisualizer::new()),
            Box::new(silksong::SilksongVisualizer::new()),
            Box::new(oscilloscope::OscilloscopeVisualizer::new()),
            Box::new(radial_bars::RadialBarsVisualizer::new()),
            Box::new(frequency_rings::FrequencyRingsVisualizer::new()),
            Box::new(audio_waves::AudioWavesVisualizer::new()),
            Box::new(spectral_loom::SpectralLoomVisualizer::new()),
            Box::new(cymatics::CymaticsVisualizer::new()),
            Box::new(voice_bars::VoiceBarsVisualizer::new()),
        ];

        let current_index = visualizers
            .iter()
            .position(|v| v.id() == initial_id)
            .unwrap_or(0);

        Self {
            visualizers,
            current_index,
        }
    }

    pub fn current(&self) -> &dyn Visualizer {
        self.visualizers[self.current_index].as_ref()
    }

    pub fn current_mut(&mut self) -> &mut dyn Visualizer {
        self.visualizers[self.current_index].as_mut()
    }

    pub fn current_id(&self) -> &'static str {
        self.visualizers[self.current_index].id()
    }

    pub fn set_by_id(&mut self, id: &str) -> bool {
        if let Some(idx) = self.visualizers.iter().position(|v| v.id() == id) {
            self.current_index = idx;
            self.visualizers[self.current_index].reset();
            true
        } else {
            false
        }
    }

    pub fn next(&mut self) {
        self.current_index = (self.current_index + 1) % self.visualizers.len();
        self.visualizers[self.current_index].reset();
    }

    pub fn prev(&mut self) {
        if self.current_index == 0 {
            self.current_index = self.visualizers.len() - 1;
        } else {
            self.current_index -= 1;
        }
        self.visualizers[self.current_index].reset();
    }

    pub fn list(&self) -> Vec<(&'static str, &'static str, &'static str)> {
        self.visualizers
            .iter()
            .map(|v| (v.id(), v.name(), v.description()))
            .collect()
    }
}
