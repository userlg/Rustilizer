/// CAVA-inspired smoothing filter with gravity falloff and auto-gain control (AGC).
#[derive(Debug, Clone)]
pub struct CavaFilter {
    pub num_bars: usize,
    pub smooth_factor: f32,
    pub falloff_rate: f32,
    pub noise_floor: f32,
    prev_values: Vec<f32>,
    peak_hold: Vec<f32>,
    running_max: f32,
}

impl CavaFilter {
    pub fn new(num_bars: usize, smooth_factor: f32, falloff_rate: f32) -> Self {
        Self {
            num_bars,
            smooth_factor: smooth_factor.clamp(0.0, 0.99),
            falloff_rate,
            noise_floor: 0.0005,
            prev_values: vec![0.0; num_bars],
            peak_hold: vec![0.0; num_bars],
            running_max: 0.01,
        }
    }

    pub fn resize(&mut self, num_bars: usize) {
        if self.num_bars != num_bars {
            self.num_bars = num_bars;
            self.prev_values.resize(num_bars, 0.0);
            self.peak_hold.resize(num_bars, 0.0);
        }
    }

    pub fn reset(&mut self) {
        self.prev_values.fill(0.0);
        self.peak_hold.fill(0.0);
        self.running_max = 0.01;
    }

    /// Process raw frequency bins and return smoothed values normalized to [0.0, 1.0].
    pub fn process(&mut self, raw_bins: &[f32], dt: f32, user_gain: f32) -> Vec<f32> {
        let len = self.num_bars.min(raw_bins.len());
        let mut output = vec![0.0; len];

        // 1. Find instant max for AGC tracking
        let mut current_instant_max = 0.0001f32;
        for &val in raw_bins.iter().take(len) {
            if val > current_instant_max {
                current_instant_max = val;
            }
        }

        // 2. Smooth running max (fast attack, slow decay)
        if current_instant_max > self.running_max {
            self.running_max = self.running_max * 0.7 + current_instant_max * 0.3;
        } else {
            self.running_max = (self.running_max * 0.995).max(0.005);
        }

        let dynamic_scale = (1.0 / self.running_max.max(0.0001)) * user_gain;

        // 3. Apply smoothing, gravity falloff, and clipping
        for i in 0..len {
            let mut val = raw_bins[i];

            // Noise gate
            if val < self.noise_floor {
                val = 0.0;
            }

            // Normalize with dynamic AGC
            let target = (val * dynamic_scale).clamp(0.0, 1.0);

            // Exponential smoothing & gravity
            let prev = self.prev_values[i];
            let smoothed = if target > prev {
                // Rising: fast responsive attack
                prev * (1.0 - self.smooth_factor) + target * self.smooth_factor
            } else {
                // Falling: gravity falloff
                let fall = self.falloff_rate * dt.max(0.016);
                (prev - fall).max(target).max(0.0)
            };

            self.prev_values[i] = smoothed;
            output[i] = smoothed;
        }

        output
    }
}
