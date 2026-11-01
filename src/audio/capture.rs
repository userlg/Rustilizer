use crate::audio::sample_ring::{push_interleaved, SampleRing};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{
    BuildStreamError, Device, FromSample, Host, InputCallbackInfo, SampleFormat, SizedSample,
    Stream, StreamConfig,
};
use rtrb::{Consumer, Producer, RingBuffer};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

const HISTORY_CAPACITY: usize = 4096;
/// About 340 ms at 48 kHz, which outlasts the slowest repaint interval.
const QUEUE_CAPACITY: usize = 16384;
const MAX_SAMPLE_AGE: Duration = Duration::from_millis(150);
const RECONNECT_INTERVAL: Duration = Duration::from_secs(2);
const NO_DEVICE_LABEL: &str = "No Device Connected";
const LOOPBACK_PREFIX: &str = "Loopback: ";
const MIC_PREFIX: &str = "Mic: ";

pub struct AudioCaptureManager {
    host: Host,
    stream: Option<Stream>,
    queue: Option<Consumer<f32>>,
    history: SampleRing,
    stream_failed: Arc<AtomicBool>,
    read_buffer: Vec<f32>,
    requested_device: Option<String>,
    is_on_fallback: bool,
    prefer_loopback: bool,
    last_connect_attempt: Instant,
    available_devices: Vec<(String, bool)>,
    pub sample_rate: u32,
    pub active_device_name: String,
    pub is_loopback: bool,
    pub last_error: Option<String>,
}

impl Default for AudioCaptureManager {
    fn default() -> Self {
        Self::new()
    }
}

impl AudioCaptureManager {
    pub fn new() -> Self {
        Self {
            host: cpal::default_host(),
            stream: None,
            queue: None,
            history: SampleRing::new(HISTORY_CAPACITY),
            stream_failed: Arc::new(AtomicBool::new(false)),
            read_buffer: vec![0.0; HISTORY_CAPACITY],
            requested_device: None,
            is_on_fallback: false,
            prefer_loopback: true,
            last_connect_attempt: Instant::now(),
            available_devices: Vec::new(),
            sample_rate: 48000,
            active_device_name: NO_DEVICE_LABEL.to_string(),
            is_loopback: true,
            last_error: None,
        }
    }

    /// Devices found by the last `refresh_devices`.
    pub fn available_devices(&self) -> &[(String, bool)] {
        &self.available_devices
    }

    /// Queries the audio host, so call it when the list is needed, not on every frame.
    pub fn refresh_devices(&mut self) {
        let mut devices = Vec::new();
        // Output devices for loopback
        if let Ok(outputs) = self.host.output_devices() {
            for dev in outputs {
                if let Ok(name) = dev.name() {
                    devices.push((device_label(&name, true), true));
                }
            }
        }
        // Input devices (Microphone / Line In)
        if let Ok(inputs) = self.host.input_devices() {
            for dev in inputs {
                if let Ok(name) = dev.name() {
                    devices.push((device_label(&name, false), false));
                }
            }
        }
        self.available_devices = devices;
    }

    /// Starts from the saved device, falling back to the default if it is gone.
    /// The saved choice is kept, so that capture can return to it when it reappears.
    pub fn start_configured(&mut self, saved_device: Option<&str>, prefer_loopback: bool) {
        self.requested_device = saved_device.map(str::to_string);
        self.prefer_loopback = prefer_loopback;
        self.connect();
    }

    /// Switches to the chosen device. On failure the current capture keeps running.
    pub fn select_device(&mut self, label: &str) -> Result<(), String> {
        match self.open_labeled_device(label) {
            Ok(()) => {
                self.requested_device = Some(label.to_string());
                self.is_on_fallback = false;
                self.last_error = None;
                Ok(())
            }
            Err(err) => {
                let message = format!("{label}: {err}");
                self.last_error = Some(message.clone());
                Err(message)
            }
        }
    }

    /// Reconnects after the device is lost, such as when headphones are unplugged,
    /// and returns to the chosen device once it is available again.
    pub fn recover_lost_stream(&mut self) {
        if self.stream_failed.swap(false, Ordering::Relaxed) {
            self.stream = None;
            self.queue = None;
            self.active_device_name = NO_DEVICE_LABEL.to_string();
            self.connect();
            return;
        }

        if self.last_connect_attempt.elapsed() < RECONNECT_INTERVAL {
            return;
        }

        if self.stream.is_none() {
            self.connect();
        } else if self.is_on_fallback {
            self.last_connect_attempt = Instant::now();
            let requested_device = self.requested_device.clone();
            if let Some(label) = requested_device.as_deref() {
                if self.open_labeled_device(label).is_ok() {
                    self.is_on_fallback = false;
                    self.last_error = None;
                }
            }
        }
    }

    /// Latest mono samples, oldest first. Reads as silence when no audio is arriving.
    pub fn read_latest_samples(&mut self) -> &[f32] {
        let now = Instant::now();
        if let Some(queue) = &mut self.queue {
            self.history.drain(queue, now);
        }
        self.history
            .read_fresh(&mut self.read_buffer, now, MAX_SAMPLE_AGE);
        &self.read_buffer
    }

    fn connect(&mut self) {
        self.last_connect_attempt = Instant::now();
        self.is_on_fallback = false;

        let requested_device = self.requested_device.clone();
        let mut error = None;

        if let Some(label) = requested_device.as_deref() {
            match self.open_labeled_device(label) {
                Ok(()) => {
                    self.last_error = None;
                    return;
                }
                Err(err) => {
                    self.is_on_fallback = true;
                    error = Some(format!("{label}: {err}. Using the default device."));
                }
            }
        }

        if let Err(err) = self.open_default_device() {
            error = Some(err);
        }
        self.last_error = error;
    }

    fn open_labeled_device(&mut self, label: &str) -> Result<(), String> {
        let (name, is_loopback) = parse_device_label(label);
        let device = self
            .find_device(name, is_loopback)
            .ok_or_else(|| "device not found".to_string())?;
        self.open_device(&device, is_loopback)
    }

    fn open_default_device(&mut self) -> Result<(), String> {
        if self.prefer_loopback {
            if let Some(device) = self.host.default_output_device() {
                if self.open_device(&device, true).is_ok() {
                    return Ok(());
                }
            }
        }

        let device = self
            .host
            .default_input_device()
            .ok_or_else(|| "No audio device available.".to_string())?;
        self.open_device(&device, false)
    }

    fn find_device(&self, name: &str, is_loopback: bool) -> Option<Device> {
        let mut devices: Box<dyn Iterator<Item = Device>> = if is_loopback {
            Box::new(self.host.output_devices().ok()?)
        } else {
            Box::new(self.host.input_devices().ok()?)
        };
        devices.find(|dev| dev.name().is_ok_and(|dev_name| dev_name == name))
    }

    /// The running capture is replaced only once the new stream is playing.
    fn open_device(&mut self, device: &Device, is_loopback: bool) -> Result<(), String> {
        // On Windows WASAPI loopback: an input stream on an output device captures its mix
        let supported_config = if is_loopback {
            device.default_output_config()
        } else {
            device.default_input_config()
        }
        .map_err(|err| err.to_string())?;

        let stream_config = supported_config.config();
        let (producer, consumer) = RingBuffer::new(QUEUE_CAPACITY);
        let failed = Arc::new(AtomicBool::new(false));

        let stream = match supported_config.sample_format() {
            SampleFormat::F32 => build_stream::<f32>(device, &stream_config, producer, &failed),
            SampleFormat::F64 => build_stream::<f64>(device, &stream_config, producer, &failed),
            SampleFormat::I8 => build_stream::<i8>(device, &stream_config, producer, &failed),
            SampleFormat::I16 => build_stream::<i16>(device, &stream_config, producer, &failed),
            SampleFormat::I32 => build_stream::<i32>(device, &stream_config, producer, &failed),
            SampleFormat::U8 => build_stream::<u8>(device, &stream_config, producer, &failed),
            SampleFormat::U16 => build_stream::<u16>(device, &stream_config, producer, &failed),
            SampleFormat::U32 => build_stream::<u32>(device, &stream_config, producer, &failed),
            _ => Err(BuildStreamError::StreamConfigNotSupported),
        }
        .map_err(|err| err.to_string())?;
        stream.play().map_err(|err| err.to_string())?;

        let dev_name = device
            .name()
            .unwrap_or_else(|_| "Unknown Device".to_string());

        self.stream = Some(stream);
        self.queue = Some(consumer);
        self.history = SampleRing::new(HISTORY_CAPACITY);
        self.stream_failed = failed;
        self.sample_rate = stream_config.sample_rate.0;
        self.active_device_name = device_label(&dev_name, is_loopback);
        self.is_loopback = is_loopback;
        Ok(())
    }
}

/// Splits a device label from the settings list into its name and whether it is loopback.
pub fn parse_device_label(label: &str) -> (&str, bool) {
    if let Some(name) = label.strip_prefix(MIC_PREFIX) {
        (name, false)
    } else {
        (label.strip_prefix(LOOPBACK_PREFIX).unwrap_or(label), true)
    }
}

fn device_label(name: &str, is_loopback: bool) -> String {
    let prefix = if is_loopback {
        LOOPBACK_PREFIX
    } else {
        MIC_PREFIX
    };
    format!("{prefix}{name}")
}

fn build_stream<T>(
    device: &Device,
    config: &StreamConfig,
    mut queue: Producer<f32>,
    failed: &Arc<AtomicBool>,
) -> Result<Stream, BuildStreamError>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let channels = config.channels as usize;
    let failed = failed.clone();

    device.build_input_stream(
        config,
        move |data: &[T], _: &InputCallbackInfo| {
            push_interleaved(&mut queue, data, channels);
        },
        move |err| {
            eprintln!("Audio stream error: {err}");
            failed.store(true, Ordering::Relaxed);
        },
        None,
    )
}
