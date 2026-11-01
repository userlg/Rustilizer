use crate::audio::sample_ring::SampleRing;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{
    BuildStreamError, Device, FromSample, Host, InputCallbackInfo, SampleFormat, SizedSample,
    Stream, StreamConfig,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const SAMPLE_CAPACITY: usize = 4096;
const MAX_SAMPLE_AGE: Duration = Duration::from_millis(150);
const RECONNECT_INTERVAL: Duration = Duration::from_secs(2);
const NO_DEVICE_LABEL: &str = "No Device Connected";
const LOOPBACK_PREFIX: &str = "Loopback: ";
const MIC_PREFIX: &str = "Mic: ";

pub struct AudioCaptureManager {
    host: Host,
    stream: Option<Stream>,
    ring: Arc<Mutex<SampleRing>>,
    stream_failed: Arc<AtomicBool>,
    read_buffer: Vec<f32>,
    requested_device: Option<String>,
    prefer_loopback: bool,
    last_connect_attempt: Instant,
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
            ring: new_ring(),
            stream_failed: Arc::new(AtomicBool::new(false)),
            read_buffer: vec![0.0; SAMPLE_CAPACITY],
            requested_device: None,
            prefer_loopback: true,
            last_connect_attempt: Instant::now(),
            sample_rate: 48000,
            active_device_name: NO_DEVICE_LABEL.to_string(),
            is_loopback: true,
            last_error: None,
        }
    }

    pub fn list_devices(&self) -> Vec<(String, bool)> {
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
        devices
    }

    /// Starts from the saved device, falling back to the default if it is gone.
    /// The saved choice is kept, so that it is tried again on the next launch.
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

    /// Reconnects after the device is lost, such as when headphones are unplugged.
    pub fn recover_lost_stream(&mut self) {
        if self.stream_failed.swap(false, Ordering::Relaxed) {
            self.stream = None;
            self.active_device_name = NO_DEVICE_LABEL.to_string();
        }

        if self.stream.is_none() && self.last_connect_attempt.elapsed() >= RECONNECT_INTERVAL {
            self.connect();
        }
    }

    /// Latest mono samples, oldest first. Reads as silence when no audio is arriving.
    pub fn read_latest_samples(&mut self) -> &[f32] {
        if let Ok(mut ring) = self.ring.lock() {
            ring.read_fresh(&mut self.read_buffer, Instant::now(), MAX_SAMPLE_AGE);
        }
        &self.read_buffer
    }

    fn connect(&mut self) {
        self.last_connect_attempt = Instant::now();

        let requested_device = self.requested_device.clone();
        let mut error = None;

        if let Some(label) = requested_device.as_deref() {
            match self.open_labeled_device(label) {
                Ok(()) => {
                    self.last_error = None;
                    return;
                }
                Err(err) => error = Some(format!("{label}: {err}. Using the default device.")),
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

        let sample_format = supported_config.sample_format();
        let stream_config = supported_config.config();
        let ring = new_ring();
        let failed = Arc::new(AtomicBool::new(false));

        let stream = match sample_format {
            SampleFormat::F32 => build_stream::<f32>(device, &stream_config, &ring, &failed),
            SampleFormat::I16 => build_stream::<i16>(device, &stream_config, &ring, &failed),
            SampleFormat::U16 => build_stream::<u16>(device, &stream_config, &ring, &failed),
            _ => Err(BuildStreamError::StreamConfigNotSupported),
        }
        .map_err(|err| err.to_string())?;
        stream.play().map_err(|err| err.to_string())?;

        let dev_name = device
            .name()
            .unwrap_or_else(|_| "Unknown Device".to_string());

        self.stream = Some(stream);
        self.ring = ring;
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

fn new_ring() -> Arc<Mutex<SampleRing>> {
    Arc::new(Mutex::new(SampleRing::new(SAMPLE_CAPACITY)))
}

fn build_stream<T>(
    device: &Device,
    config: &StreamConfig,
    ring: &Arc<Mutex<SampleRing>>,
    failed: &Arc<AtomicBool>,
) -> Result<Stream, BuildStreamError>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let channels = config.channels as usize;
    let ring = ring.clone();
    let failed = failed.clone();

    device.build_input_stream(
        config,
        move |data: &[T], _: &InputCallbackInfo| {
            if let Ok(mut ring) = ring.lock() {
                ring.push_interleaved(data, channels, Instant::now());
            }
        },
        move |err| {
            eprintln!("Audio stream error: {err}");
            failed.store(true, Ordering::Relaxed);
        },
        None,
    )
}
