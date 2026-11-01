use rustilizer::config::AppConfig;

#[test]
fn test_default_config_validity() {
    let cfg = AppConfig::default();
    assert_eq!(cfg.visualizer_style, "spectrum_bars");
    assert_eq!(cfg.theme, "cyberpunk");
    assert_eq!(cfg.fps_limit, 60);
    assert!(cfg.smoothing >= 0.0 && cfg.smoothing <= 1.0);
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
    assert!(!cfg.transparent_background);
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
