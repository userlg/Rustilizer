#[derive(Debug, Clone)]
pub struct AudioMetrics {
    /// Normalized time-domain waveform values [-1.0, 1.0]
    pub waveform: Vec<f32>,
    /// Smoothed frequency bins [0.0, 1.0]
    pub spectrum: Vec<f32>,
    /// Raw un-smoothed FFT magnitude bins
    pub raw_spectrum: Vec<f32>,
    /// Energy in the bass frequency band (20Hz - 250Hz) [0.0, 1.0]
    pub bass: f32,
    /// Energy in the midrange band (250Hz - 4000Hz) [0.0, 1.0]
    pub mid: f32,
    /// Energy in the treble band (4000Hz - 20000Hz) [0.0, 1.0]
    pub treble: f32,
    /// Total normalized RMS volume level [0.0, 1.0]
    pub volume: f32,
    /// Instantaneous peak level [0.0, 1.0]
    pub peak: f32,
    /// Beat/transient trigger flag (true if a bass kick was detected this frame)
    pub is_beat: bool,
    /// Current calculated dynamic gain multiplier
    pub current_gain: f32,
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
            current_gain: 1.0,
        }
    }
}
