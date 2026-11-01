use crate::audio::filter::{time_blend, CavaFilter};
use crate::audio::metrics::AudioMetrics;
use rustfft::{num_complex::Complex, Fft, FftPlanner};
use std::sync::Arc;

/// Below this, a 2048-point FFT at 48 kHz cannot tell frequencies apart.
const MIN_BAR_HZ: f32 = 30.0;
const MAX_BAR_HZ: f32 = 16000.0;
/// Music loses energy as frequency rises. This slope gave the most even bars on recorded
/// music: 4.5 and above made the treble dominate, and a 3x linear boost barely helped.
const SPECTRAL_TILT_DB_PER_OCTAVE: f32 = 3.0;
const BASS_MAX_HZ: f32 = 250.0;
const MID_MAX_HZ: f32 = 4000.0;
/// About -80 dBFS. Anything quieter is treated as silence, so the AGC does not amplify noise.
const SILENCE_RMS: f32 = 0.0001;
const WAVEFORM_LEN: usize = 512;
const BAR_FALLOFF_RATE: f32 = 1.2;
const BEAT_MIN_LEVEL: f32 = 0.4;
const BEAT_RISE_RATIO: f32 = 1.35;
const BEAT_AVERAGE_TAU_SECS: f32 = 0.5;
const BEAT_MIN_INTERVAL_SECS: f32 = 0.15;

/// Where a bar reads its value from in the FFT output.
#[derive(Debug, Clone, Copy)]
enum BarSource {
    /// Bar wider than one bin: average of these bins.
    Bins { first: usize, end: usize },
    /// Bar narrower than one bin: interpolated at this fractional bin.
    Interpolated { position: f32 },
}

pub struct DspProcessor {
    fft_size: usize,
    sample_rate: u32,
    num_bars: usize,
    fft: Arc<dyn Fft<f32>>,
    window: Vec<f32>,
    fft_buffer: Vec<Complex<f32>>,
    scratch_buffer: Vec<Complex<f32>>,
    magnitudes: Vec<f32>,
    bar_sources: Vec<BarSource>,
    bar_tilts: Vec<f32>,
    bass_end_bar: usize,
    mid_end_bar: usize,
    cava_filter: CavaFilter,
    bass_average: f32,
    was_above_beat_level: bool,
    secs_since_beat: f32,
    metrics: AudioMetrics,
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

        let mut processor = Self {
            fft_size,
            sample_rate,
            num_bars,
            fft,
            window,
            fft_buffer: vec![Complex::new(0.0, 0.0); fft_size],
            scratch_buffer: vec![Complex::new(0.0, 0.0); scratch_len],
            magnitudes: vec![0.0; fft_size / 2],
            bar_sources: Vec::with_capacity(num_bars),
            bar_tilts: Vec::with_capacity(num_bars),
            bass_end_bar: 0,
            mid_end_bar: 0,
            cava_filter: CavaFilter::new(num_bars, smoothing, BAR_FALLOFF_RATE),
            bass_average: 0.0,
            was_above_beat_level: false,
            secs_since_beat: BEAT_MIN_INTERVAL_SECS,
            metrics: AudioMetrics {
                waveform: Vec::with_capacity(WAVEFORM_LEN),
                spectrum: Vec::with_capacity(num_bars),
                raw_spectrum: vec![0.0; num_bars],
                ..Default::default()
            },
        };
        processor.map_bars_to_bins();
        processor
    }

    pub fn set_smoothing(&mut self, smoothing: f32) {
        self.cava_filter.smoothing = smoothing.clamp(0.0, 1.0);
    }

    pub fn set_sample_rate(&mut self, sample_rate: u32) {
        if self.sample_rate != sample_rate {
            self.sample_rate = sample_rate;
            self.map_bars_to_bins();
        }
    }

    /// Lower and upper frequency of a bar, for the current sample rate.
    pub fn bar_edges_hz(&self, bar: usize) -> (f32, f32) {
        let nyquist = self.sample_rate as f32 / 2.0;
        let ratio = MAX_BAR_HZ.min(nyquist) / MIN_BAR_HZ;
        let edge = |index: usize| MIN_BAR_HZ * ratio.powf(index as f32 / self.num_bars as f32);
        (edge(bar), edge(bar + 1))
    }

    fn map_bars_to_bins(&mut self) {
        let bin_hz = self.sample_rate as f32 / self.fft_size as f32;
        let last_bin = (self.fft_size / 2).saturating_sub(1);

        self.bar_sources.clear();
        self.bar_tilts.clear();
        self.bass_end_bar = 0;
        self.mid_end_bar = 0;

        for bar in 0..self.num_bars {
            let (low_hz, high_hz) = self.bar_edges_hz(bar);
            let low_bin = low_hz / bin_hz;
            let high_bin = high_hz / bin_hz;

            // Bin 0 holds the DC offset, which is not part of the audible signal.
            let source = if high_bin - low_bin < 1.0 {
                BarSource::Interpolated {
                    position: (low_bin * high_bin).sqrt().clamp(1.0, last_bin as f32),
                }
            } else {
                let first = (low_bin.ceil() as usize).clamp(1, last_bin);
                let end = (high_bin.floor() as usize + 1).clamp(first + 1, last_bin + 1);
                BarSource::Bins { first, end }
            };
            self.bar_sources.push(source);

            let octaves_above_first = ((low_hz * high_hz).sqrt() / MIN_BAR_HZ).log2();
            let tilt_db = SPECTRAL_TILT_DB_PER_OCTAVE * octaves_above_first;
            self.bar_tilts.push(10f32.powf(tilt_db / 20.0));

            if high_hz <= BASS_MAX_HZ {
                self.bass_end_bar = bar + 1;
            }
            if high_hz <= MID_MAX_HZ {
                self.mid_end_bar = bar + 1;
            }
        }
    }

    /// Process time-domain raw audio samples and produce full AudioMetrics.
    /// Reuses its buffers, so it does not allocate on the per-frame path.
    pub fn process(&mut self, samples: &[f32], dt: f32, gain: f32) -> &AudioMetrics {
        self.fill_waveform(samples);
        let is_silent = self.run_fft(samples);
        self.fill_raw_bars(is_silent);

        // Apply CAVA Smoothing & AGC
        let smoothed = self
            .cava_filter
            .process(&self.metrics.raw_spectrum, dt, gain);
        self.metrics.spectrum.clear();
        self.metrics.spectrum.extend_from_slice(smoothed);

        self.update_bands();
        self.update_beat(dt);
        &self.metrics
    }

    /// Downsamples the latest samples to a fixed length for the UI.
    fn fill_waveform(&mut self, samples: &[f32]) {
        self.metrics.waveform.clear();
        if samples.is_empty() {
            return;
        }

        let waveform_len = WAVEFORM_LEN.min(samples.len());
        let step = samples.len() as f32 / waveform_len as f32;
        for i in 0..waveform_len {
            let index = ((i as f32 * step) as usize).min(samples.len() - 1);
            self.metrics.waveform.push(samples[index]);
        }
    }

    /// Fills `magnitudes` from the newest samples and returns whether they are silent.
    fn run_fft(&mut self, samples: &[f32]) -> bool {
        let latest = &samples[samples.len().saturating_sub(self.fft_size)..];
        let mean = latest.iter().sum::<f32>() / latest.len().max(1) as f32;

        // Removing the mean keeps a DC offset from leaking into the lowest bars.
        let mut energy = 0.0;
        for (i, slot) in self.fft_buffer.iter_mut().enumerate() {
            let sample = latest.get(i).map_or(0.0, |s| s - mean);
            energy += sample * sample;
            *slot = Complex::new(sample * self.window[i], 0.0);
        }
        let rms = (energy / latest.len().max(1) as f32).sqrt();

        self.fft
            .process_with_scratch(&mut self.fft_buffer, &mut self.scratch_buffer);

        let norm_factor = 2.0 / self.fft_size as f32;
        for (magnitude, bin) in self.magnitudes.iter_mut().zip(&self.fft_buffer) {
            *magnitude = bin.norm() * norm_factor;
        }

        rms < SILENCE_RMS
    }

    /// Maps the FFT bins to logarithmic frequency bars.
    fn fill_raw_bars(&mut self, is_silent: bool) {
        for (bar, raw_bar) in self.metrics.raw_spectrum.iter_mut().enumerate() {
            if is_silent {
                *raw_bar = 0.0;
                continue;
            }

            let level = match self.bar_sources[bar] {
                BarSource::Bins { first, end } => {
                    let bins = &self.magnitudes[first..end];
                    bins.iter().sum::<f32>() / bins.len() as f32
                }
                BarSource::Interpolated { position } => {
                    let below = position.floor() as usize;
                    let above = (below + 1).min(self.magnitudes.len() - 1);
                    let fraction = position - below as f32;
                    self.magnitudes[below] * (1.0 - fraction) + self.magnitudes[above] * fraction
                }
            };

            *raw_bar = level * self.bar_tilts[bar];
        }
    }

    fn update_bands(&mut self) {
        let spectrum = &self.metrics.spectrum;
        let bass_end = self.bass_end_bar.min(spectrum.len());
        let mid_end = self.mid_end_bar.clamp(bass_end, spectrum.len());

        let average = |bars: &[f32]| {
            if bars.is_empty() {
                0.0
            } else {
                bars.iter().sum::<f32>() / bars.len() as f32
            }
        };
        let strongest = |bars: &[f32]| bars.iter().fold(0.0f32, |max, &v| max.max(v));

        let bass = strongest(&spectrum[..bass_end]);
        let mid = average(&spectrum[bass_end..mid_end]);
        let treble = average(&spectrum[mid_end..]);
        let peak = strongest(spectrum);

        self.metrics.bass = bass;
        self.metrics.mid = mid;
        self.metrics.treble = treble;
        self.metrics.volume = (bass * 0.5 + mid * 0.3 + treble * 0.2).clamp(0.0, 1.0);
        self.metrics.peak = peak;
    }

    /// Fires once when bass energy rises above its recent average, at most every minimum
    /// interval. It compares the raw bars because the smoothed ones fall too slowly to
    /// show the gap between two kicks.
    fn update_beat(&mut self, dt: f32) {
        let bass_bars = &self.metrics.raw_spectrum[..self.bass_end_bar];
        let bass = bass_bars.iter().fold(0.0f32, |max, &v| max.max(v));
        let is_above =
            self.metrics.bass > BEAT_MIN_LEVEL && bass > self.bass_average * BEAT_RISE_RATIO;
        let is_rising_edge = is_above && !self.was_above_beat_level;

        self.secs_since_beat += dt;
        self.metrics.is_beat = is_rising_edge && self.secs_since_beat >= BEAT_MIN_INTERVAL_SECS;
        if self.metrics.is_beat {
            self.secs_since_beat = 0.0;
        }

        self.was_above_beat_level = is_above;
        self.bass_average += (bass - self.bass_average) * time_blend(dt, BEAT_AVERAGE_TAU_SECS);
    }
}
