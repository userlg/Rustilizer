use cpal::{FromSample, Sample};
use std::time::{Duration, Instant};

/// Mono sample history shared between the audio callback and the UI thread.
pub struct SampleRing {
    samples: Vec<f32>,
    write_pos: usize,
    last_write: Option<Instant>,
}

impl SampleRing {
    pub fn new(capacity: usize) -> Self {
        Self {
            samples: vec![0.0; capacity],
            write_pos: 0,
            last_write: None,
        }
    }

    /// Downmixes interleaved audio to mono and stores it. Does not allocate,
    /// because it runs on the real-time audio thread.
    pub fn push_interleaved<T>(&mut self, data: &[T], channels: usize, now: Instant)
    where
        T: Sample,
        f32: FromSample<T>,
    {
        let capacity = self.samples.len();
        if channels == 0 || capacity == 0 {
            return;
        }

        let frames = data.len() / channels;
        // A block larger than the ring only needs its newest frames.
        let skipped_frames = frames.saturating_sub(capacity);

        for frame in data.chunks_exact(channels).skip(skipped_frames) {
            let sum: f32 = frame.iter().map(|&s| f32::from_sample(s)).sum();
            self.samples[self.write_pos] = sum / channels as f32;
            self.write_pos = (self.write_pos + 1) % capacity;
        }

        if frames > 0 {
            self.last_write = Some(now);
        }
    }

    /// Copies the history into `out`, oldest sample first. `out` must have the
    /// ring's capacity. History older than `max_age` is discarded and read as
    /// silence: WASAPI loopback stops delivering packets when nothing is playing,
    /// so the last samples would otherwise be replayed forever.
    pub fn read_fresh(&mut self, out: &mut [f32], now: Instant, max_age: Duration) {
        let is_fresh = self
            .last_write
            .is_some_and(|written| now.saturating_duration_since(written) <= max_age);

        if !is_fresh {
            self.samples.fill(0.0);
            self.write_pos = 0;
            self.last_write = None;
        }

        let (newest, oldest) = self.samples.split_at(self.write_pos);
        out[..oldest.len()].copy_from_slice(oldest);
        out[oldest.len()..].copy_from_slice(newest);
    }
}
