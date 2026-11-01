/// Slowest bar attack, reached at full smoothing.
const MAX_ATTACK_TAU_SECS: f32 = 0.2;
/// How much full smoothing slows the bars' fall.
const SMOOTHING_FALL_SLOWDOWN: f32 = 2.0;
const AGC_ATTACK_TAU_SECS: f32 = 0.046;
const AGC_RELEASE_TAU_SECS: f32 = 3.3;
/// Keeps the AGC from turning faint hiss, which the spectral tilt boosts, into tall bars.
const AGC_MIN_LEVEL: f32 = 0.002;

/// Fraction of the way a value moves toward its target in `dt`, with time constant
/// `tau`. It makes the response the same at any frame rate.
pub fn time_blend(dt: f32, tau: f32) -> f32 {
    if tau <= 0.0 {
        1.0
    } else {
        1.0 - (-dt / tau).exp()
    }
}

/// CAVA-inspired smoothing filter with gravity falloff and auto-gain control (AGC).
#[derive(Debug, Clone)]
pub struct CavaFilter {
    /// 0.0 follows the signal at once; 1.0 is the slowest response.
    pub smoothing: f32,
    /// Bar fall speed without smoothing, in full scale per second.
    pub falloff_rate: f32,
    prev_values: Vec<f32>,
    running_max: f32,
}

impl CavaFilter {
    pub fn new(num_bars: usize, smoothing: f32, falloff_rate: f32) -> Self {
        Self {
            smoothing: smoothing.clamp(0.0, 1.0),
            falloff_rate,
            prev_values: vec![0.0; num_bars],
            running_max: 0.01,
        }
    }

    /// Process raw frequency bins and return smoothed values normalized to [0.0, 1.0].
    pub fn process(&mut self, raw_bins: &[f32], dt: f32, user_gain: f32) -> &[f32] {
        let len = self.prev_values.len().min(raw_bins.len());

        // 1. Find instant max for AGC tracking
        let instant_max = raw_bins.iter().take(len).fold(0.0f32, |max, &v| max.max(v));

        // 2. Smooth running max (fast attack, slow decay)
        let agc_blend = if instant_max > self.running_max {
            time_blend(dt, AGC_ATTACK_TAU_SECS)
        } else {
            time_blend(dt, AGC_RELEASE_TAU_SECS)
        };
        self.running_max += (instant_max - self.running_max) * agc_blend;
        self.running_max = self.running_max.max(AGC_MIN_LEVEL);

        let dynamic_scale = user_gain / self.running_max;

        // 3. Apply smoothing and gravity falloff
        let attack_blend = time_blend(dt, self.smoothing * MAX_ATTACK_TAU_SECS);
        let fall = self.falloff_rate * dt / (1.0 + self.smoothing * SMOOTHING_FALL_SLOWDOWN);

        for (prev, &raw) in self.prev_values.iter_mut().zip(raw_bins) {
            let target = (raw * dynamic_scale).clamp(0.0, 1.0);
            *prev = if target > *prev {
                *prev + (target - *prev) * attack_blend
            } else {
                (*prev - fall).max(target)
            };
        }

        &self.prev_values[..len]
    }
}
