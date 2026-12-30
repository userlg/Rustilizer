use rustilizer::config::AppConfig;
use rustilizer::{ThemeManager, VisualizerFactory};
use std::fs;
use std::path::PathBuf;

/// A clean config path of its own for each test.
fn temp_config_path(test_name: &str) -> PathBuf {
    let dir = std::env::temp_dir()
        .join(format!("rustilizer-tests-{}", std::process::id()))
        .join(test_name);
    let _ = fs::remove_dir_all(&dir);
    dir.join("config.json")
}

#[test]
fn test_default_config_validity() {
    let cfg = AppConfig::default();
    assert_eq!(cfg.visualizer_style, "spectrum_bars");
    assert_eq!(cfg.theme, "cyberpunk");
    assert_eq!(cfg.fps_limit, 60);
    assert!(cfg.bar_smoothing >= 0.0 && cfg.bar_smoothing <= 1.0);
    assert!(cfg.gain > 0.0);
}

#[test]
fn test_existing_config_with_removed_sample_rate_still_loads() {
    let json = serde_json::to_value(AppConfig {
        theme: "aurora".to_string(),
        ..Default::default()
    })
    .map(|mut value| {
        value["sample_rate"] = 44100.into();
        value
    })
    .expect("Serialization failed");

    let cfg: AppConfig = serde_json::from_value(json).expect("Old config must still load");
    assert_eq!(cfg.theme, "aurora");
}

#[test]
fn test_config_missing_fields_keep_saved_preferences() {
    let cfg: AppConfig =
        serde_json::from_str(r#"{"theme":"aurora","gain":2.5}"#).expect("Partial config must load");

    assert_eq!(cfg.theme, "aurora");
    assert_eq!(cfg.gain, 2.5);
    assert_eq!(cfg.background_transparency, 0);
    assert_eq!(cfg.fft_size, AppConfig::default().fft_size);
}

#[test]
fn test_config_json_serialization() {
    let cfg = AppConfig {
        theme: "aurora".to_string(),
        visualizer_style: "synthwave_grid".to_string(),
        gain: 2.5,
        ..Default::default()
    };

    let json_str = serde_json::to_string(&cfg).expect("Serialization failed");
    let deserialized: AppConfig = serde_json::from_str(&json_str).expect("Deserialization failed");

    assert_eq!(deserialized.theme, "aurora");
    assert_eq!(deserialized.visualizer_style, "synthwave_grid");
    assert_eq!(deserialized.gain, 2.5);
}

#[test]
fn test_old_inverted_smoothing_value_is_ignored() {
    let cfg: AppConfig =
        serde_json::from_str(r#"{"smoothing":0.8}"#).expect("Old config must load");
    assert_eq!(cfg.bar_smoothing, AppConfig::default().bar_smoothing);
}

#[test]
fn test_load_without_a_file_uses_defaults_without_a_message() {
    let (cfg, message) = AppConfig::load_from(&temp_config_path("missing"));
    assert_eq!(cfg.theme, AppConfig::default().theme);
    assert!(message.is_none());
}

#[test]
fn test_save_and_load_round_trip_replacing_the_previous_file() {
    let path = temp_config_path("round_trip");

    for theme in ["aurora", "cyberpunk"] {
        let cfg = AppConfig {
            theme: theme.to_string(),
            ..Default::default()
        };
        cfg.save_to(&path).expect("Save failed");

        let (loaded, message) = AppConfig::load_from(&path);
        assert_eq!(loaded.theme, theme);
        assert!(message.is_none());
    }
    assert!(!path.with_extension("json.tmp").exists());
}

#[test]
fn test_corrupt_file_is_kept_and_reported() {
    let path = temp_config_path("corrupt");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, "{ not json").unwrap();

    let (cfg, message) = AppConfig::load_from(&path);

    assert_eq!(cfg.theme, AppConfig::default().theme);
    assert!(message.is_some());
    let backup = path.with_extension("json.corrupt");
    assert_eq!(fs::read_to_string(backup).unwrap(), "{ not json");
}

#[test]
fn test_load_replaces_values_the_app_cannot_use() {
    let path = temp_config_path("invalid");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(
        &path,
        r#"{"fft_size":777,"fps_limit":0,"gain":99.0,"bar_smoothing":-3.0,"background_transparency":250,"theme":"aurora"}"#,
    )
    .unwrap();

    let (cfg, _) = AppConfig::load_from(&path);

    assert_eq!(cfg.fft_size, AppConfig::default().fft_size);
    assert_eq!(cfg.fps_limit, AppConfig::default().fps_limit);
    assert_eq!(cfg.gain, 5.0);
    assert_eq!(cfg.bar_smoothing, 0.0);
    assert_eq!(cfg.background_transparency, 100);
    assert_eq!(cfg.theme, "aurora");
}

#[test]
fn test_validated_replaces_values_json_cannot_hold() {
    let cfg = AppConfig {
        gain: f32::NAN,
        bar_smoothing: f32::INFINITY,
        ..Default::default()
    }
    .validated();

    assert_eq!(cfg.gain, AppConfig::default().gain);
    assert_eq!(cfg.bar_smoothing, AppConfig::default().bar_smoothing);
}

#[test]
fn test_renamed_styles_and_palettes_load_from_old_preferences() {
    for (old, new) in [
        ("hollow_knight", "abyss"),
        ("city_of_tears", "rainy_city"),
        ("silksong", "silk_thread"),
    ] {
        let path = temp_config_path(&format!("renamed_{old}"));
        let saved = AppConfig {
            theme: old.to_string(),
            visualizer_style: old.to_string(),
            ..Default::default()
        };
        saved.save_to(&path).expect("Save failed");

        let (config, message) = AppConfig::load_from(&path);
        assert!(message.is_none());
        assert_eq!(
            VisualizerFactory::new(&config.visualizer_style).current_id(),
            new
        );
        assert_eq!(ThemeManager::new(&config.theme).current_id(), new);
    }
}
