use rustilizer::audio::AudioMetrics;
use rustilizer::theme::ThemeManager;
use rustilizer::visualizers::matrix_rain::MATRIX_GLYPHS;
use rustilizer::visualizers::{Visualizer, VisualizerFactory};

#[test]
fn test_visualizer_factory_instantiation() {
    let factory = VisualizerFactory::new("spectrum_bars");
    assert_eq!(factory.current_id(), "spectrum_bars");
    assert_eq!(factory.list().len(), 17);
}

#[test]
fn test_matrix_retro_palette_is_green() {
    let themes = ThemeManager::new("matrix_retro");
    let theme = themes.current();

    assert_eq!(theme.id, "matrix_retro");
    assert!(theme.primary.g() > theme.primary.r() && theme.primary.g() > theme.primary.b());
}

#[test]
fn test_matrix_glyphs_exist_in_the_font() {
    let ctx = egui::Context::default();
    let _ = ctx.run(egui::RawInput::default(), |_| {});

    let font = egui::FontId::monospace(14.0);
    for glyph in MATRIX_GLYPHS.chars() {
        assert!(ctx.fonts(|fonts| fonts.has_glyph(&font, glyph)), "{glyph}");
    }
}

#[test]
fn test_visualizer_cycling() {
    let mut factory = VisualizerFactory::new("spectrum_bars");
    let initial_id = factory.current_id();
    factory.next();
    assert_ne!(factory.current_id(), initial_id);

    factory.prev();
    assert_eq!(factory.current_id(), initial_id);
}

#[test]
fn test_visualizer_physics_updates() {
    let mut factory = VisualizerFactory::new("particles");
    let dummy_metrics = AudioMetrics {
        bass: 0.8,
        volume: 0.5,
        ..Default::default()
    };

    // Run update steps without panic
    for _ in 0..10 {
        factory.current_mut().update(0.016, &dummy_metrics);
    }
}

fn active_metrics() -> AudioMetrics {
    AudioMetrics {
        waveform: (0..512).map(|i| (i as f32 * 0.1).sin() * 0.5).collect(),
        spectrum: vec![0.8; 64],
        raw_spectrum: vec![0.5; 64],
        bass: 0.9,
        mid: 0.6,
        treble: 0.5,
        volume: 0.7,
        peak: 1.0,
        is_beat: true,
    }
}

/// Runs update and render inside a headless egui frame, with no window or GPU.
fn render_shapes(visualizer: &mut dyn Visualizer, audio: &AudioMetrics) -> Vec<egui::Shape> {
    let theme = ThemeManager::new("cyberpunk").current().clone();
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1280.0, 720.0),
        )),
        ..Default::default()
    };

    let output = egui::Context::default().run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let rect = ui.available_rect_before_wrap();
            let painter = ui.painter_at(rect);
            for _ in 0..5 {
                visualizer.update(0.016, audio);
                visualizer.render(ui, &painter, rect, &theme, audio);
            }
        });
    });

    output
        .shapes
        .into_iter()
        .map(|clipped| clipped.shape)
        .collect()
}

#[test]
fn test_all_visualizers_render_active_audio() {
    let mut factory = VisualizerFactory::new("spectrum_bars");
    let audio = active_metrics();

    for _ in 0..factory.list().len() {
        let id = factory.current_id();
        let shapes = render_shapes(factory.current_mut(), &audio);
        assert!(!shapes.is_empty(), "{id} drew nothing");
        factory.next();
    }
}

#[test]
fn test_all_visualizers_survive_silence_and_unusual_metrics() {
    let mut factory = VisualizerFactory::new("spectrum_bars");
    let empty = AudioMetrics {
        waveform: Vec::new(),
        spectrum: Vec::new(),
        raw_spectrum: Vec::new(),
        ..active_metrics()
    };
    let short = AudioMetrics {
        waveform: vec![0.1],
        spectrum: vec![0.5; 3],
        raw_spectrum: vec![0.5; 3],
        ..active_metrics()
    };

    for _ in 0..factory.list().len() {
        for audio in [&AudioMetrics::default(), &empty, &short] {
            for shape in render_shapes(factory.current_mut(), audio) {
                assert!(
                    !shape.visual_bounding_rect().any_nan(),
                    "{} produced a NaN coordinate",
                    factory.current_id()
                );
            }
        }
        factory.next();
    }
}

#[test]
fn test_new_visualizers_are_centered() {
    let audio = active_metrics();
    for id in ["spectral_loom", "cymatics", "voice_bars"] {
        let mut factory = VisualizerFactory::new(id);
        assert_eq!(factory.current_id(), id);

        let shapes = render_shapes(factory.current_mut(), &audio);
        let mean_x = shapes
            .iter()
            .map(|shape| shape.visual_bounding_rect().center().x)
            .sum::<f32>()
            / shapes.len() as f32;

        assert!(
            (mean_x - 640.0).abs() < 1280.0 * 0.03,
            "{id} leans to x = {mean_x}"
        );
    }
}

#[test]
fn test_palette_ids_are_unique() {
    let mut themes = ThemeManager::new("cyberpunk");
    let mut ids = Vec::new();
    loop {
        let id = themes.current_id().to_string();
        if ids.contains(&id) {
            break;
        }
        ids.push(id);
        themes.next();
    }

    assert_eq!(ids.len(), 15);
    assert!(ids.iter().any(|id| id == "kintsugi") && ids.iter().any(|id| id == "botanical_noir"));
}
