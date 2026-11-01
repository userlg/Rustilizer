use rustilizer::audio::{CavaFilter, DspProcessor};
use std::f32::consts::PI;

#[test]
fn test_cava_filter_smoothing() {
    let mut filter = CavaFilter::new(16, 0.8, 0.5);

    let raw_input = vec![1.0; 16];
    let smoothed_1 = filter.process(&raw_input, 0.016, 1.0);
    assert_eq!(smoothed_1.len(), 16);
    assert!(smoothed_1[0] > 0.0);

    let smoothed_2 = filter.process(&raw_input, 0.016, 1.0);
    assert!(smoothed_2[0] >= smoothed_1[0]);
}

#[test]
fn test_cava_filter_falloff() {
    let mut filter = CavaFilter::new(8, 0.8, 0.5);

    let high = vec![1.0; 8];
    let _ = filter.process(&high, 0.016, 1.0);
    let peak_val = filter.process(&high, 0.016, 1.0)[0];

    let silence = vec![0.0; 8];
    let fallen = filter.process(&silence, 0.1, 1.0);
    assert!(fallen[0] < peak_val);
}

#[test]
fn test_dsp_processor_sine_wave() {
    let sample_rate = 44100;
    let fft_size = 1024;
    let num_bars = 32;
    let mut dsp = DspProcessor::new(fft_size, sample_rate, num_bars, 0.8);

    // Generate 100Hz pure sine wave (Bass region)
    let freq = 100.0;
    let samples: Vec<f32> = (0..fft_size)
        .map(|i| (2.0 * PI * freq * i as f32 / sample_rate as f32).sin())
        .collect();

    let metrics = dsp.process(&samples, 0.016, 1.0);

    assert_eq!(metrics.spectrum.len(), num_bars);
    assert!(
        metrics.bass > 0.0,
        "Bass energy should be detected for 100Hz sine"
    );
    assert!(metrics.volume > 0.0);
    assert!(metrics.has_sound());
}

#[test]
fn test_tone_lands_in_its_bar_at_the_real_sample_rate() {
    let num_bars = 64;
    let tone_hz = 1000.0f32;

    for sample_rate in [44100u32, 48000] {
        let mut dsp = DspProcessor::new(4096, sample_rate, num_bars, 0.8);
        dsp.set_sample_rate(sample_rate);
        let samples: Vec<f32> = (0..4096)
            .map(|i| (2.0 * PI * tone_hz * i as f32 / sample_rate as f32).sin() * 0.5)
            .collect();

        let metrics = dsp.process(&samples, 0.016, 1.0);
        let peak_bar = metrics
            .raw_spectrum
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .map(|(bar, _)| bar)
            .unwrap();

        let bar_low_hz = 20.0 * 1000f32.powf(peak_bar as f32 / num_bars as f32);
        let bar_high_hz = 20.0 * 1000f32.powf((peak_bar + 1) as f32 / num_bars as f32);
        assert!(
            bar_low_hz <= tone_hz && tone_hz <= bar_high_hz,
            "{sample_rate} Hz: bar {peak_bar} covers {bar_low_hz}-{bar_high_hz} Hz"
        );
    }
}

#[test]
fn test_dsp_processor_silence() {
    let sample_rate = 44100;
    let fft_size = 1024;
    let num_bars = 32;
    let mut dsp = DspProcessor::new(fft_size, sample_rate, num_bars, 0.8);

    let silence_samples = vec![0.0f32; fft_size];
    let metrics = dsp.process(&silence_samples, 0.016, 1.0);

    assert_eq!(metrics.spectrum.len(), num_bars);
    assert_eq!(metrics.volume, 0.0);
    assert_eq!(metrics.peak, 0.0);
    assert!(
        !metrics.has_sound(),
        "Silence must not be detected as sound"
    );
}
