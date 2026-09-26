use std::sync::{Arc, Mutex};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, Host, Stream};

pub struct AudioCaptureManager {
    #[allow(dead_code)]
    host: Host,
    stream: Option<Stream>,
    sample_buffer: Arc<Mutex<Vec<f32>>>,
    pub sample_rate: u32,
    pub active_device_name: String,
    pub is_loopback: bool,
    synthetic_phase: f32,
}

impl AudioCaptureManager {
    pub fn new() -> Self {
        let host = cpal::default_host();
        let sample_buffer = Arc::new(Mutex::new(vec![0.0; 4096]));

        let mut manager = Self {
            host,
            stream: None,
            sample_buffer,
            sample_rate: 48000,
            active_device_name: "Initializing...".to_string(),
            is_loopback: true,
            synthetic_phase: 0.0,
        };

        manager.start_capture(None, true);
        manager
    }

    pub fn list_devices(&self) -> Vec<(String, bool)> {
        let mut devices = Vec::new();
        // Output devices for loopback
        if let Ok(outputs) = self.host.output_devices() {
            for dev in outputs {
                if let Ok(name) = dev.name() {
                    devices.push((format!("Loopback: {}", name), true));
                }
            }
        }
        // Input devices (Microphone / Line In)
        if let Ok(inputs) = self.host.input_devices() {
            for dev in inputs {
                if let Ok(name) = dev.name() {
                    devices.push((format!("Mic: {}", name), false));
                }
            }
        }
        devices
    }

    pub fn start_capture(&mut self, device_name: Option<&str>, prefer_loopback: bool) {
        // Stop any running stream
        self.stream = None;

        let host = cpal::default_host();
        let mut selected_device: Option<Device> = None;
        let mut is_loopback_target = prefer_loopback;

        // 1. Search by name if provided
        if let Some(target) = device_name {
            let clean_target = target
                .trim_start_matches("Loopback: ")
                .trim_start_matches("Mic: ");

            if target.starts_with("Mic: ") {
                if let Ok(inputs) = host.input_devices() {
                    for dev in inputs {
                        if let Ok(name) = dev.name() {
                            if name.contains(clean_target) {
                                selected_device = Some(dev);
                                is_loopback_target = false;
                                break;
                            }
                        }
                    }
                }
            } else if let Ok(outputs) = host.output_devices() {
                for dev in outputs {
                    if let Ok(name) = dev.name() {
                        if name.contains(clean_target) {
                            selected_device = Some(dev);
                            is_loopback_target = true;
                            break;
                        }
                    }
                }
            }
        }

        // 2. Fallback to default output (loopback) or default input
        if selected_device.is_none() {
            if prefer_loopback {
                selected_device = host.default_output_device();
                is_loopback_target = true;
            }
            if selected_device.is_none() {
                selected_device = host.default_input_device();
                is_loopback_target = false;
            }
        }

        if let Some(device) = selected_device {
            let dev_name = device.name().unwrap_or_else(|_| "Unknown Device".to_string());

            // On Windows WASAPI loopback: we open default_output_config or default_input_config
            let config_res = if is_loopback_target {
                device.default_output_config()
            } else {
                device.default_input_config()
            };

            if let Ok(config) = config_res {
                self.sample_rate = config.sample_rate().0;
                let channels = config.channels() as usize;
                let buf_arc = self.sample_buffer.clone();

                let err_fn = |err| eprintln!("Audio stream error: {}", err);

                let stream_res = match config.sample_format() {
                    cpal::SampleFormat::F32 => {
                        device.build_input_stream(
                            &config.into(),
                            move |data: &[f32], _: &cpal::InputCallbackInfo| {
                                write_samples_to_buffer(data, channels, &buf_arc);
                            },
                            err_fn,
                            None,
                        )
                    }
                    cpal::SampleFormat::I16 => {
                        device.build_input_stream(
                            &config.into(),
                            move |data: &[i16], _: &cpal::InputCallbackInfo| {
                                let floats: Vec<f32> = data
                                    .iter()
                                    .map(|&s| s as f32 / i16::MAX as f32)
                                    .collect();
                                write_samples_to_buffer(&floats, channels, &buf_arc);
                            },
                            err_fn,
                            None,
                        )
                    }
                    cpal::SampleFormat::U16 => {
                        device.build_input_stream(
                            &config.into(),
                            move |data: &[u16], _: &cpal::InputCallbackInfo| {
                                let floats: Vec<f32> = data
                                    .iter()
                                    .map(|&s| (s as f32 - 32768.0) / 32768.0)
                                    .collect();
                                write_samples_to_buffer(&floats, channels, &buf_arc);
                            },
                            err_fn,
                            None,
                        )
                    }
                    _ => Err(cpal::BuildStreamError::StreamConfigNotSupported),
                };

                if let Ok(stream) = stream_res {
                    let _ = stream.play();
                    self.stream = Some(stream);
                    self.active_device_name = if is_loopback_target {
                        format!("Loopback: {}", dev_name)
                    } else {
                        format!("Mic: {}", dev_name)
                    };
                    self.is_loopback = is_loopback_target;
                    return;
                }
            }
        }

        self.active_device_name = "Synthesizer Fallback (No Device)".to_string();
    }

    /// Read latest samples. If silence is detected or no device is connected,
    /// synthesizes smooth demo harmonics.
    pub fn read_latest_samples(&mut self, dt: f32) -> Vec<f32> {
        let mut buffer = if let Ok(guard) = self.sample_buffer.lock() {
            guard.clone()
        } else {
            vec![0.0; 2048]
        };

        // Check if real audio is silent
        let max_val = buffer.iter().cloned().fold(0.0f32, |m, v| m.max(v.abs()));
        if max_val < 0.0005 {
            // Procedural synthesizer fallback generator
            self.synthetic_phase += dt * 2.0 * std::f32::consts::PI;
            let len = buffer.len();
            for i in 0..len {
                let t = (i as f32 / len as f32) * 4.0 * std::f32::consts::PI + self.synthetic_phase;
                let bass_kick = ((self.synthetic_phase * 1.5).sin().powi(4) * 0.7) * (t * 2.0).sin();
                let mid_synth = (t * 5.5).sin() * 0.3 * (self.synthetic_phase * 0.5).sin().abs();
                let high_sparkle = (t * 14.0).sin() * 0.15 * (self.synthetic_phase * 2.0).cos().abs();
                buffer[i] = (bass_kick + mid_synth + high_sparkle) * 0.6;
            }
        }

        buffer
    }
}

fn write_samples_to_buffer(data: &[f32], channels: usize, buffer_arc: &Arc<Mutex<Vec<f32>>>) {
    if data.is_empty() || channels == 0 {
        return;
    }

    let frames = data.len() / channels;
    if let Ok(mut guard) = buffer_arc.lock() {
        let target_len = guard.len();
        if frames >= target_len {
            // Overwrite buffer with downmixed mono audio
            for i in 0..target_len {
                let frame_idx = frames - target_len + i;
                let mut sum = 0.0;
                for c in 0..channels {
                    sum += data[frame_idx * channels + c];
                }
                guard[i] = sum / channels as f32;
            }
        } else {
            // Shift existing and append new
            guard.rotate_left(frames);
            let start = target_len - frames;
            for i in 0..frames {
                let mut sum = 0.0;
                for c in 0..channels {
                    sum += data[i * channels + c];
                }
                guard[start + i] = sum / channels as f32;
            }
        }
    }
}
