use rustilizer::audio::AudioMetrics;
use rustilizer::visualizers::VisualizerFactory;

#[test]
fn test_visualizer_factory_instantiation() {
    let factory = VisualizerFactory::new("spectrum_bars");
    assert_eq!(factory.current_id(), "spectrum_bars");
    assert_eq!(factory.list().len(), 14);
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
    let mut dummy_metrics = AudioMetrics::default();
    dummy_metrics.bass = 0.8;
    dummy_metrics.volume = 0.5;

    // Run update steps without panic
    for _ in 0..10 {
        factory.current_mut().update(0.016, &dummy_metrics);
    }
}
