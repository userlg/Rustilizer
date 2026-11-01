use crate::audio::filter::CavaFilter;
use crate::audio::metrics::AudioMetrics;
use rustfft::{num_complex::Complex, Fft, FftPlanner};
use std::sync::Arc;

pub struct DspProcessor {
    fft_size: usize,
    sample_rate: u32,
    num_bars: usize,
    fft: Arc<dyn Fft<f32>>,
    window: Vec<f32>,
    fft_buffer: Vec<Complex<f32>>,
    scratch_buffer: Vec<Complex<f32>>,
    cava_filter: CavaFilter,
    bass_history: Vec<f32>,
    bass_history_idx: usize,
}

impl DspProcessor {
    pub fn new(fft_size: usize, sample_rate: u32, num_bars: usize, smoothing: f32) -> Self {
        let mut planner = FftPlanner::new();
        let fft = planner.plan_fft_forward(fft_size);
        let scratch_len = fft.get_inplace_scratch_len();

        // Hann window pre-calculation
        let window: Vec<f32> = (0..fft_size)
            .map(|i| {
                0.5 * (1.0 - (2.0 * std::f32::consts::PI * i as f32 / (fft_size - 1) as f32).cos())
            })
            .collect();

        Self {
            fft_size,
            sample_rate,
            num_bars,
            fft,
            window,
            fft_buffer: vec![Complex::new(0.0, 0.0); fft_size],
            scratch_buffer: vec![Complex::new(0.0, 0.0); scratch_len],
            cava_filter: CavaFilter::new(num_bars, smoothing, 0.8),
            bass_history: vec![0.0; 30],
            bass_history_idx: 0,
        }
    }

    pub fn set_smoothing(&mut self, smoothing: f32) {
        self.cava_filter.smooth_factor = smoothing.clamp(0.0, 0.99);
    }

    pub fn set_sample_rate(&mut self, sample_rate: u32) {
        self.sample_rate = sample_rate;
    }

    /// Process time-domain raw audio samples and produce full AudioMetrics
    pub fn process(&mut self, samples: &[f32], dt: f32, gain: f32) -> AudioMetrics {
        if samples.is_empty() {
            return AudioMetrics::default();
        }

        // 1. Prepare waveform for UI (downsampled or clamped to fixed size)
        let waveform_len = 512.min(samples.len());
        let step = (samples.len() as f32 / waveform_len as f32).max(1.0);
        let mut waveform = Vec::with_capacity(waveform_len);
        for i in 0..waveform_len {
            let idx = ((i as f32 * step) as usize).min(samples.len() - 1);
            waveform.push(samples[idx]);
        }

        // 2. Prepare FFT input with Hann window
        let start_sample_idx = if samples.len() >= self.fft_size {
            samples.len() - self.fft_size
        } else {
            0
        };

        for i in 0..self.fft_size {
            let sample_val = if start_sample_idx + i < samples.len() {
                samples[start_sample_idx + i]
            } else {
                0.0
            };
            let windowed = sample_val * self.window[i];
            self.fft_buffer[i] = Complex::new(windowed, 0.0);
        }

        // 3. Execute in-place FFT
        self.fft
            .process_with_scratch(&mut self.fft_buffer, &mut self.scratch_buffer);

        // 4. Calculate FFT magnitude spectrum (first half: 0 to Nyquist)
        let num_fft_bins = self.fft_size / 2;
        let mut magnitudes = Vec::with_capacity(num_fft_bins);
        let norm_factor = 2.0 / self.fft_size as f32;

        for i in 0..num_fft_bins {
            let mag = self.fft_buffer[i].norm() * norm_factor;
            magnitudes.push(mag);
        }

        // 5. Map linear FFT bins to Logarithmic Frequency Bars (e.g. 64 bars from 20Hz to 20kHz)
        let mut raw_bars = vec![0.0f32; self.num_bars];
        let nyquist = (self.sample_rate as f32) / 2.0;
        let min_freq = 20.0f32;
        let max_freq = 20000.0f32.min(nyquist);

        let log_min = min_freq.ln();
        let log_max = max_freq.ln();

        for bar_idx in 0..self.num_bars {
            let f_low =
                (log_min + (log_max - log_min) * (bar_idx as f32 / self.num_bars as f32)).exp();
            let f_high = (log_min
                + (log_max - log_min) * ((bar_idx + 1) as f32 / self.num_bars as f32))
                .exp();

            let bin_low = ((f_low / nyquist) * num_fft_bins as f32).floor() as usize;
            let bin_high =
                (((f_high / nyquist) * num_fft_bins as f32).ceil() as usize).max(bin_low + 1);

            let mut sum = 0.0;
            let mut count = 0;
            for bin in bin_low..bin_high.min(num_fft_bins) {
                sum += magnitudes[bin];
                count += 1;
            }

            if count > 0 {
                // High frequency tilt compensation (pink noise curve boost)
                let tilt = 1.0 + (bar_idx as f32 / self.num_bars as f32) * 1.5;
                raw_bars[bar_idx] = (sum / count as f32) * tilt;
            }
        }

        // 6. Apply CAVA Smoothing & AGC
        let smoothed_spectrum = self.cava_filter.process(&raw_bars, dt, gain);

        // 7. Calculate Frequency Bands (Bass, Mids, Treble) & Volume
        let bass_end_idx = (self.num_bars as f32 * 0.18).round() as usize;
        let mid_end_idx = (self.num_bars as f32 * 0.65).round() as usize;

        let bass_slice = &smoothed_spectrum[0..bass_end_idx.min(self.num_bars)];
        let mid_slice =
            &smoothed_spectrum[bass_end_idx.min(self.num_bars)..mid_end_idx.min(self.num_bars)];
        let treble_slice = &smoothed_spectrum[mid_end_idx.min(self.num_bars)..];

        let bass = if !bass_slice.is_empty() {
            bass_slice.iter().cloned().fold(0.0f32, f32::max)
        } else {
            0.0
        };

        let mid = if !mid_slice.is_empty() {
            mid_slice.iter().sum::<f32>() / mid_slice.len() as f32
        } else {
            0.0
        };

        let treble = if !treble_slice.is_empty() {
            treble_slice.iter().sum::<f32>() / treble_slice.len() as f32
        } else {
            0.0
        };

        let volume = (bass * 0.5 + mid * 0.3 + treble * 0.2).clamp(0.0, 1.0);
        let peak = smoothed_spectrum.iter().cloned().fold(0.0f32, f32::max);

        // 8. Beat / Transient Detection
        let avg_bass: f32 = self.bass_history.iter().sum::<f32>() / self.bass_history.len() as f32;
        let is_beat = bass > 0.4 && bass > (avg_bass * 1.35);

        self.bass_history[self.bass_history_idx] = bass;
        self.bass_history_idx = (self.bass_history_idx + 1) % self.bass_history.len();

        AudioMetrics {
            waveform,
            spectrum: smoothed_spectrum,
            raw_spectrum: raw_bars,
            bass,
            mid,
            treble,
            volume,
            peak,
            is_beat,
            current_gain: gain,
        }
    }
}
