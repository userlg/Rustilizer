use rustilizer::audio::{CavaFilter, DspProcessor};
use std::f32::consts::PI;

const FRAME_DT: f32 = 1.0 / 60.0;

fn tone(hz: f32, amplitude: f32, sample_rate: u32, len: usize) -> Vec<f32> {
    (0..len)
        .map(|i| (2.0 * PI * hz * i as f32 / sample_rate as f32).sin() * amplitude)
        .collect()
}

fn peak_bar(raw_spectrum: &[f32]) -> usize {
    raw_spectrum
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(b.1))
        .map(|(bar, _)| bar)
        .unwrap()
}

/// Bands after the bars and the AGC have had one second to settle.
fn settled_bands(hz: f32) -> (f32, f32, f32) {
    let mut dsp = DspProcessor::new(2048, 48000, 64, 0.25);
    let samples = tone(hz, 0.5, 48000, 2048);
    for _ in 0..60 {
        dsp.process(&samples, FRAME_DT, 1.0);
    }
    let metrics = dsp.process(&samples, FRAME_DT, 1.0);
    (metrics.bass, metrics.mid, metrics.treble)
}

/// Bar value after a sequence of constant input, simulated at a given frame rate.
fn bar_after(fps: f32, stages: &[(f32, f32)]) -> f32 {
    let mut filter = CavaFilter::new(1, 0.25, 1.2);
    let mut value = 0.0;
    for &(input, seconds) in stages {
        for _ in 0..(seconds * fps).round() as usize {
            value = filter.process(&[input], 1.0 / fps, 1.0)[0];
        }
    }
    value
}

/// Counts beats over a kick train: 100 ms of bass every 500 ms.
fn count_kick_beats(fps: usize, kicks: usize) -> usize {
    let mut dsp = DspProcessor::new(2048, 48000, 64, 0.25);
    let kick = tone(60.0, 0.8, 48000, 2048);
    let silence = vec![0.0; 2048];
    let dt = 1.0 / fps as f32;

    let mut beats = 0;
    for frame in 0..kicks * fps / 2 {
        let position_in_period = frame % (fps / 2);
        let is_kick = position_in_period < fps / 10;
        let samples = if is_kick { &kick } else { &silence };
        if dsp.process(samples, dt, 1.0).is_beat {
            beats += 1;
        }
    }
    beats
}

#[test]
fn test_cava_filter_smoothing() {
    let mut filter = CavaFilter::new(16, 0.8, 0.5);

    let raw_input = vec![1.0; 16];
    let smoothed_1 = filter.process(&raw_input, 0.016, 1.0).to_vec();
    assert_eq!(smoothed_1.len(), 16);
    assert!(smoothed_1[0] > 0.0);

    let smoothed_2 = filter.process(&raw_input, 0.016, 1.0).to_vec();
    assert!(smoothed_2[0] > smoothed_1[0]);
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
fn test_more_smoothing_means_a_slower_response() {
    let first_frame =
        |smoothing| CavaFilter::new(1, smoothing, 1.2).process(&[1.0], FRAME_DT, 1.0)[0];

    assert_eq!(first_frame(0.0), 1.0);
    assert!(first_frame(0.25) > first_frame(0.9));
}

#[test]
fn test_bars_respond_the_same_at_any_frame_rate() {
    let rise = [(1.0, 0.1)];
    let rise_and_fall = [(1.0, 1.0), (0.0, 0.3)];

    for stages in [&rise[..], &rise_and_fall[..]] {
        let at_60 = bar_after(60.0, stages);
        for fps in [30.0, 144.0] {
            let difference = (bar_after(fps, stages) - at_60).abs();
            assert!(difference < 0.01, "{fps} FPS differs by {difference}");
        }
    }
}

#[test]
fn test_dsp_processor_sine_wave() {
    let sample_rate = 44100;
    let fft_size = 1024;
    let num_bars = 32;
    let mut dsp = DspProcessor::new(fft_size, sample_rate, num_bars, 0.8);

    let samples = tone(100.0, 1.0, sample_rate, fft_size);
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
fn test_each_tone_activates_only_its_own_band() {
    let (bass, mid, treble) = settled_bands(100.0);
    assert!(bass > 0.5, "bass {bass}");
    assert!(mid < 0.1 && treble < 0.1, "mid {mid}, treble {treble}");

    let (bass, mid, treble) = settled_bands(1000.0);
    assert!(mid > 0.02, "mid {mid}");
    assert!(bass < 0.1 && treble < 0.1, "bass {bass}, treble {treble}");

    let (bass, mid, treble) = settled_bands(8000.0);
    assert!(treble > 0.02, "treble {treble}");
    assert!(bass < 0.1 && mid < 0.1, "bass {bass}, mid {mid}");
}

#[test]
fn test_tone_lands_in_its_bar_at_the_real_sample_rate() {
    let num_bars = 64;
    let tone_hz = 1000.0;

    for sample_rate in [44100u32, 48000, 96000] {
        // Starts at another rate, as the app does until the device reports its own.
        let mut dsp = DspProcessor::new(4096, 22050, num_bars, 0.8);
        dsp.set_sample_rate(sample_rate);

        let samples = tone(tone_hz, 0.5, sample_rate, 4096);
        let bar = peak_bar(&dsp.process(&samples, 0.016, 1.0).raw_spectrum);

        let (low_hz, high_hz) = dsp.bar_edges_hz(bar);
        assert!(
            low_hz <= tone_hz && tone_hz <= high_hz,
            "{sample_rate} Hz: bar {bar} covers {low_hz}-{high_hz} Hz"
        );
    }
}

#[test]
fn test_tones_near_the_ends_of_the_range_land_close_to_their_bar() {
    for tone_hz in [30.0, 15000.0] {
        let mut dsp = DspProcessor::new(4096, 48000, 64, 0.25);
        let samples = tone(tone_hz, 0.5, 48000, 4096);
        let bar = peak_bar(&dsp.process(&samples, 0.016, 1.0).raw_spectrum);

        let (low_hz, high_hz) = dsp.bar_edges_hz(bar);
        assert!(
            low_hz <= tone_hz * 1.3 && tone_hz / 1.3 <= high_hz,
            "{tone_hz} Hz peaked in bar {bar}, covering {low_hz}-{high_hz} Hz"
        );
    }
}

#[test]
fn test_every_bar_reads_a_bin_at_every_fft_size() {
    for fft_size in [512, 1024, 2048, 4096] {
        let mut dsp = DspProcessor::new(fft_size, 48000, 64, 0.25);
        let noise: Vec<f32> = (0..fft_size)
            .map(|i| ((i * i * 7919 % 1000) as f32 / 500.0 - 1.0) * 0.5)
            .collect();

        let metrics = dsp.process(&noise, FRAME_DT, 1.0);
        assert_eq!(metrics.raw_spectrum.len(), 64);
        assert!(
            metrics.raw_spectrum.iter().all(|bar| bar.is_finite()),
            "FFT size {fft_size}"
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

#[test]
fn test_dc_offset_alone_is_silent() {
    let mut dsp = DspProcessor::new(2048, 48000, 64, 0.25);
    let offset = vec![0.1f32; 2048];

    for _ in 0..30 {
        assert!(!dsp.process(&offset, FRAME_DT, 1.0).has_sound());
    }
}

#[test]
fn test_quiet_signal_is_sound_but_noise_below_the_gate_is_not() {
    let settled_has_sound = |rms: f32| {
        let mut dsp = DspProcessor::new(2048, 48000, 64, 0.25);
        let samples = tone(440.0, rms * 2f32.sqrt(), 48000, 2048);
        for _ in 0..30 {
            dsp.process(&samples, FRAME_DT, 1.0);
        }
        dsp.process(&samples, FRAME_DT, 1.0).has_sound()
    };

    assert!(settled_has_sound(0.0015), "-56 dBFS should be sound");
    assert!(!settled_has_sound(0.00003), "-90 dBFS should be silence");
}

#[test]
fn test_faint_hiss_does_not_become_tall_bars() {
    let mut dsp = DspProcessor::new(2048, 48000, 64, 0.25);
    // A fixed pseudo-random sequence with an RMS near -70 dBFS.
    let mut state = 1u32;
    let hiss: Vec<f32> = (0..2048)
        .map(|_| {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            ((state >> 16) as f32 / 32768.0 - 1.0) * 0.0005
        })
        .collect();

    let mut tallest = 0.0f32;
    for _ in 0..60 {
        let spectrum = &dsp.process(&hiss, FRAME_DT, 1.5).spectrum;
        tallest = spectrum.iter().fold(tallest, |max, &bar| max.max(bar));
    }

    assert!(tallest < 0.25, "tallest bar {tallest}");
}

#[test]
fn test_pink_noise_moves_every_band() {
    // Pink noise loses 3 dB per octave, the usual approximation of the long-term spectrum
    // of music. Filtered white noise, using Paul Kellet's three-pole approximation.
    let mut state = 1u32;
    let (mut b0, mut b1, mut b2) = (0.0f32, 0.0f32, 0.0f32);
    let pink: Vec<f32> = (0..96000)
        .map(|_| {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            let white = (state >> 16) as f32 / 32768.0 - 1.0;
            b0 = 0.99765 * b0 + white * 0.0990460;
            b1 = 0.96300 * b1 + white * 0.2965164;
            b2 = 0.57000 * b2 + white * 1.0526913;
            (b0 + b1 + b2 + white * 0.1848) * 0.02
        })
        .collect();

    let mut dsp = DspProcessor::new(2048, 48000, 64, 0.25);
    let (mut bass, mut mid, mut treble) = (0.0, 0.0, 0.0);
    let blocks = pink.windows(2048).step_by(800);
    let count = blocks.clone().count() as f32;
    for block in blocks {
        let metrics = dsp.process(block, FRAME_DT, 1.5);
        bass += metrics.bass / count;
        mid += metrics.mid / count;
        treble += metrics.treble / count;
    }

    assert!(bass > 0.3, "bass {bass}");
    assert!(mid > 0.3, "mid {mid}");
    assert!(treble > 0.3, "treble {treble}");
}

#[test]
fn test_constant_tone_fires_at_most_one_beat() {
    let mut dsp = DspProcessor::new(2048, 48000, 64, 0.25);
    let samples = tone(60.0, 0.8, 48000, 2048);

    let beats = (0..300)
        .filter(|_| dsp.process(&samples, FRAME_DT, 1.0).is_beat)
        .count();

    assert!(beats <= 1, "{beats} beats from a constant tone");
}

#[test]
fn test_kick_train_fires_one_beat_per_kick_at_any_frame_rate() {
    for fps in [30, 60, 144] {
        let beats = count_kick_beats(fps, 10);
        assert!((9..=10).contains(&beats), "{fps} FPS: {beats} of 10 kicks");
    }
}
