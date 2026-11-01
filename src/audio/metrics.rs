#[derive(Debug, Clone)]
pub struct AudioMetrics {
    /// Time-domain waveform values [-1.0, 1.0]
    pub waveform: Vec<f32>,
    /// Smoothed frequency bars normalized by the AGC [0.0, 1.0]
    pub spectrum: Vec<f32>,
    /// Un-smoothed bar magnitudes. Relative values for display, not calibrated levels.
    pub raw_spectrum: Vec<f32>,
    /// Strongest bar in the bass band (30 Hz - 250 Hz) [0.0, 1.0]
    pub bass: f32,
    /// Average bar in the midrange band (250 Hz - 4000 Hz) [0.0, 1.0]
    pub mid: f32,
    /// Average bar in the treble band (above 4000 Hz) [0.0, 1.0]
    pub treble: f32,
    /// Weighted mix of the three bands [0.0, 1.0]
    pub volume: f32,
    /// Strongest smoothed bar [0.0, 1.0]
    pub peak: f32,
    /// True only on the frame a bass transient starts
    pub is_beat: bool,
}

impl AudioMetrics {
    /// Returns true if there is actual audible sound playing (above the silence noise floor).
    #[inline]
    pub fn has_sound(&self) -> bool {
        self.volume > 0.002 || self.peak > 0.005
    }
}

impl Default for AudioMetrics {
    fn default() -> Self {
        Self {
            waveform: vec![0.0; 512],
            spectrum: vec![0.0; 64],
            raw_spectrum: vec![0.0; 64],
            bass: 0.0,
            mid: 0.0,
            treble: 0.0,
            volume: 0.0,
            peak: 0.0,
            is_beat: false,
        }
    }
}
