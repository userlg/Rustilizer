pub mod app;
pub mod audio;
pub mod config;
pub mod theme;
pub mod ui;
pub mod utils;
pub mod visualizers;

pub use app::RustilizerApp;
pub use audio::{AudioCaptureManager, AudioMetrics, CavaFilter, DspProcessor};
pub use config::AppConfig;
pub use theme::{ColorTheme, ThemeManager};
pub use visualizers::{Visualizer, VisualizerFactory};
