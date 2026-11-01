use cpal::{FromSample, Sample};
use rtrb::{Consumer, Producer};
use std::time::{Duration, Instant};

/// Downmixes interleaved audio to mono and queues it for the UI thread. Runs on the
/// real-time audio thread, so it neither blocks nor allocates. If the queue is full,
/// which means the UI has stalled, the new samples are dropped.
pub fn push_interleaved<T>(queue: &mut Producer<f32>, data: &[T], channels: usize)
where
    T: Sample,
    f32: FromSample<T>,
{
    if channels == 0 {
        return;
    }

    for frame in data.chunks_exact(channels) {
        let sum: f32 = frame.iter().map(|&s| f32::from_sample(s)).sum();
        let _ = queue.push(sum / channels as f32);
    }
}

/// Mono sample history owned by the UI thread and fed from the audio queue.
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

    /// Moves everything waiting in the queue into the history.
    pub fn drain(&mut self, queue: &mut Consumer<f32>, now: Instant) {
        let waiting = queue.slots();
        if waiting == 0 || self.samples.is_empty() {
            return;
        }

        if let Ok(chunk) = queue.read_chunk(waiting) {
            let (first, second) = chunk.as_slices();
            for &sample in first.iter().chain(second) {
                self.samples[self.write_pos] = sample;
                self.write_pos = (self.write_pos + 1) % self.samples.len();
            }
            chunk.commit_all();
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
