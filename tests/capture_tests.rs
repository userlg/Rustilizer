use rtrb::{Consumer, Producer, RingBuffer};
use rustilizer::audio::capture::parse_device_label;
use rustilizer::audio::sample_ring::push_interleaved;
use rustilizer::audio::SampleRing;
use std::time::{Duration, Instant};

const MAX_AGE: Duration = Duration::from_millis(150);

fn new_queue() -> (Producer<f32>, Consumer<f32>) {
    RingBuffer::new(32)
}

fn read(ring: &mut SampleRing, capacity: usize, now: Instant) -> Vec<f32> {
    let mut out = vec![9.0; capacity];
    ring.read_fresh(&mut out, now, MAX_AGE);
    out
}

#[test]
fn test_ring_downmixes_stereo_to_mono() {
    let now = Instant::now();
    let (mut producer, mut consumer) = new_queue();
    let mut ring = SampleRing::new(2);

    push_interleaved(&mut producer, &[1.0f32, 0.0, 0.5, 0.5], 2);
    ring.drain(&mut consumer, now);

    assert_eq!(read(&mut ring, 2, now), vec![0.5, 0.5]);
}

#[test]
fn test_ring_returns_samples_oldest_first_after_wrapping() {
    let now = Instant::now();
    let (mut producer, mut consumer) = new_queue();
    let mut ring = SampleRing::new(3);

    push_interleaved(&mut producer, &[1.0f32, 2.0, 3.0, 4.0], 1);
    ring.drain(&mut consumer, now);
    push_interleaved(&mut producer, &[5.0f32], 1);
    ring.drain(&mut consumer, now);

    assert_eq!(read(&mut ring, 3, now), vec![3.0, 4.0, 5.0]);
}

#[test]
fn test_ring_keeps_newest_frames_of_oversized_block() {
    let now = Instant::now();
    let (mut producer, mut consumer) = new_queue();
    let mut ring = SampleRing::new(2);

    push_interleaved(&mut producer, &[1.0f32, 2.0, 3.0, 4.0, 5.0], 1);
    ring.drain(&mut consumer, now);

    assert_eq!(read(&mut ring, 2, now), vec![4.0, 5.0]);
}

#[test]
fn test_queue_drops_new_samples_when_the_ui_stalls_and_keeps_working() {
    let now = Instant::now();
    let (mut producer, mut consumer) = RingBuffer::new(2);
    let mut ring = SampleRing::new(2);

    push_interleaved(&mut producer, &[1.0f32, 2.0, 3.0], 1);
    ring.drain(&mut consumer, now);
    assert_eq!(read(&mut ring, 2, now), vec![1.0, 2.0]);

    push_interleaved(&mut producer, &[4.0f32], 1);
    ring.drain(&mut consumer, now);
    assert_eq!(read(&mut ring, 2, now), vec![2.0, 4.0]);
}

#[test]
fn test_ring_converts_integer_formats_to_full_scale() {
    let now = Instant::now();
    let (mut producer, mut consumer) = new_queue();
    let mut ring = SampleRing::new(3);

    push_interleaved(&mut producer, &[i16::MIN, 0, i16::MAX], 1);
    ring.drain(&mut consumer, now);
    let samples = read(&mut ring, 3, now);
    assert_eq!(samples[0], -1.0);
    assert_eq!(samples[1], 0.0);
    assert!(samples[2] > 0.999 && samples[2] <= 1.0);

    push_interleaved(&mut producer, &[u16::MIN, 32768, u16::MAX], 1);
    ring.drain(&mut consumer, now);
    let samples = read(&mut ring, 3, now);
    assert_eq!(samples[0], -1.0);
    assert_eq!(samples[1], 0.0);
    assert!(samples[2] > 0.999 && samples[2] <= 1.0);

    push_interleaved(&mut producer, &[i32::MIN, 0, i32::MAX], 1);
    ring.drain(&mut consumer, now);
    let samples = read(&mut ring, 3, now);
    assert_eq!(samples[0], -1.0);
    assert_eq!(samples[1], 0.0);
    assert!(samples[2] > 0.999 && samples[2] <= 1.0);

    push_interleaved(&mut producer, &[-0.5f64, 0.0, 0.5], 1);
    ring.drain(&mut consumer, now);
    assert_eq!(read(&mut ring, 3, now), vec![-0.5, 0.0, 0.5]);
}

#[test]
fn test_ring_ignores_invalid_input() {
    let now = Instant::now();
    let (mut producer, mut consumer) = new_queue();
    let mut ring = SampleRing::new(2);

    push_interleaved(&mut producer, &[1.0f32], 0);
    push_interleaved::<f32>(&mut producer, &[], 1);
    ring.drain(&mut consumer, now);

    assert_eq!(read(&mut ring, 2, now), vec![0.0, 0.0]);
}

#[test]
fn test_ring_reads_silence_when_packets_stop() {
    let now = Instant::now();
    let (mut producer, mut consumer) = new_queue();
    let mut ring = SampleRing::new(2);
    push_interleaved(&mut producer, &[0.5f32, 0.5], 1);
    ring.drain(&mut consumer, now);

    assert_eq!(read(&mut ring, 2, now + MAX_AGE), vec![0.5, 0.5]);

    let later = now + MAX_AGE + Duration::from_millis(1);
    assert_eq!(read(&mut ring, 2, later), vec![0.0, 0.0]);
}

#[test]
fn test_ring_does_not_replay_old_audio_when_packets_resume() {
    let now = Instant::now();
    let (mut producer, mut consumer) = new_queue();
    let mut ring = SampleRing::new(3);
    push_interleaved(&mut producer, &[0.5f32, 0.5, 0.5], 1);
    ring.drain(&mut consumer, now);

    let later = now + Duration::from_secs(5);
    read(&mut ring, 3, later);
    push_interleaved(&mut producer, &[0.25f32], 1);
    ring.drain(&mut consumer, later);

    assert_eq!(read(&mut ring, 3, later), vec![0.0, 0.0, 0.25]);
}

#[test]
fn test_parse_device_label() {
    assert_eq!(parse_device_label("Loopback: Speakers"), ("Speakers", true));
    assert_eq!(parse_device_label("Mic: Headset"), ("Headset", false));
    assert_eq!(parse_device_label("Speakers"), ("Speakers", true));
    assert_eq!(
        parse_device_label("Mic: Mic: Studio"),
        ("Mic: Studio", false)
    );
}
