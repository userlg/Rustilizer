use rtrb::RingBuffer;
use rustilizer::audio::sample_ring::push_interleaved;
use rustilizer::audio::{DspProcessor, SampleRing};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::time::{Duration, Instant};

thread_local! {
    static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
}

/// Counts per thread, so the test harness's own threads do not affect the result.
struct CountingAllocator;

unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = ALLOCATIONS.try_with(|count| count.set(count.get() + 1));
        System.alloc(layout)
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout)
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let _ = ALLOCATIONS.try_with(|count| count.set(count.get() + 1));
        System.realloc(ptr, layout, new_size)
    }
}

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

#[test]
fn test_audio_path_does_not_allocate_per_frame() {
    let (mut producer, mut consumer) = RingBuffer::new(4096);
    let mut ring = SampleRing::new(2048);
    let mut read_buffer = vec![0.0f32; 2048];
    let mut dsp = DspProcessor::new(2048, 48000, 64, 0.25);
    let block: Vec<f32> = (0..1600).map(|i| (i as f32 * 0.05).sin() * 0.5).collect();
    let now = Instant::now();
    let max_age = Duration::from_millis(150);

    let before = ALLOCATIONS.with(Cell::get);
    for _ in 0..120 {
        push_interleaved(&mut producer, &block, 2);
        ring.drain(&mut consumer, now);
        ring.read_fresh(&mut read_buffer, now, max_age);
        dsp.process(&read_buffer, 1.0 / 60.0, 1.0);
    }
    let allocations = ALLOCATIONS.with(Cell::get) - before;

    assert_eq!(allocations, 0);
}
