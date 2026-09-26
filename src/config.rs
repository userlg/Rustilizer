use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub theme: String,
    pub visualizer_style: String,
    pub sample_rate: u32,
    pub fft_size: usize,
    pub smoothing: f32,
    pub gain: f32,
    pub fps_limit: u32,
    pub background_image_path: Option<String>,
    pub background_opacity: f32,
    pub is_fullscreen: bool,
    pub audio_device_name: Option<String>,
    pub use_loopback: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            theme: "cyberpunk".to_string(),
            visualizer_style: "spectrum_bars".to_string(),
            sample_rate: 48000,
            fft_size: 2048,
            smoothing: 0.80,
            gain: 1.5,
            fps_limit: 60,
            background_image_path: None,
            background_opacity: 0.35,
            is_fullscreen: false,
            audio_device_name: None,
            use_loopback: true,
        }
    }
}

impl AppConfig {
    pub fn config_path() -> PathBuf {
        if let Some(proj_dirs) = directories::ProjectDirs::from("com", "Rustilizer", "Rustilizer") {
            let config_dir = proj_dirs.config_dir();
            let _ = fs::create_dir_all(config_dir);
            config_dir.join("config.json")
        } else {
            PathBuf::from("config.json")
        }
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        if path.exists() {
            if let Ok(content) = fs::read_to_string(&path) {
                if let Ok(config) = serde_json::from_str::<Self>(&content) {
                    return config;
                }
            }
        }
        Self::default()
    }

    pub fn save(&self) -> Result<(), std::io::Error> {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        fs::write(path, json)
    }
}
