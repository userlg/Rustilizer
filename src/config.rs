use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub const FFT_SIZES: [usize; 4] = [512, 1024, 2048, 4096];
pub const FPS_LIMITS: [u32; 4] = [30, 60, 120, 144];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub theme: String,
    pub visualizer_style: String,
    pub fft_size: usize,
    /// 0.0 follows the audio at once; 1.0 is the slowest response. Saved under a new
    /// name because the old `smoothing` value meant the opposite.
    pub bar_smoothing: f32,
    pub gain: f32,
    pub fps_limit: u32,
    /// Percentage from 0 (opaque) to 100 (only the visualizer is visible).
    pub background_transparency: u32,
    pub is_fullscreen: bool,
    pub audio_device_name: Option<String>,
    pub use_loopback: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            theme: "cyberpunk".to_string(),
            visualizer_style: "spectrum_bars".to_string(),
            fft_size: 2048,
            bar_smoothing: 0.25,
            gain: 1.5,
            fps_limit: 60,
            background_transparency: 0,
            is_fullscreen: false,
            audio_device_name: None,
            use_loopback: true,
        }
    }
}

/// Three styles and their palettes were renamed. Preferences saved under the old ids
/// keep working.
fn current_id(id: String) -> String {
    match id.as_str() {
        "hollow_knight" => "abyss".to_string(),
        "city_of_tears" => "rainy_city".to_string(),
        "silksong" => "silk_thread".to_string(),
        _ => id,
    }
}

impl AppConfig {
    pub fn config_path() -> PathBuf {
        if let Some(proj_dirs) = directories::ProjectDirs::from("com", "Rustilizer", "Rustilizer") {
            proj_dirs.config_dir().join("config.json")
        } else {
            PathBuf::from("config.json")
        }
    }

    /// Returns the saved configuration, plus a message if it could not be used.
    pub fn load() -> (Self, Option<String>) {
        Self::load_from(&Self::config_path())
    }

    pub fn load_from(path: &Path) -> (Self, Option<String>) {
        let content = match fs::read_to_string(path) {
            Ok(content) => content,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                return (Self::default(), None);
            }
            Err(err) => {
                let message = format!("Could not read preferences: {err}");
                return (Self::default(), Some(message));
            }
        };

        match serde_json::from_str::<Self>(&content) {
            Ok(config) => (config.validated(), None),
            Err(err) => {
                // Keeps the unreadable file, because the next save replaces it.
                let backup = path.with_extension("json.corrupt");
                let _ = fs::copy(path, &backup);
                let message = format!(
                    "Preferences were unreadable and were reset ({err}). A copy is at {}.",
                    backup.display()
                );
                (Self::default(), Some(message))
            }
        }
    }

    /// Replaces values that the application cannot use with safe ones.
    pub fn validated(mut self) -> Self {
        let defaults = Self::default();

        self.theme = current_id(self.theme);
        self.visualizer_style = current_id(self.visualizer_style);
        if !FFT_SIZES.contains(&self.fft_size) {
            self.fft_size = defaults.fft_size;
        }
        if !FPS_LIMITS.contains(&self.fps_limit) {
            self.fps_limit = defaults.fps_limit;
        }
        self.background_transparency = self.background_transparency.min(100);
        self.gain = if self.gain.is_finite() {
            self.gain.clamp(0.2, 5.0)
        } else {
            defaults.gain
        };
        self.bar_smoothing = if self.bar_smoothing.is_finite() {
            self.bar_smoothing.clamp(0.0, 1.0)
        } else {
            defaults.bar_smoothing
        };
        self
    }

    pub fn save(&self) -> Result<(), std::io::Error> {
        self.save_to(&Self::config_path())
    }

    /// Writes to a temporary file first, so an interrupted save cannot damage the
    /// existing preferences.
    pub fn save_to(&self, path: &Path) -> Result<(), std::io::Error> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self).map_err(std::io::Error::other)?;
        let temporary = path.with_extension("json.tmp");
        fs::write(&temporary, json)?;
        fs::rename(&temporary, path)
    }
}
