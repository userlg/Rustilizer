use egui::{Align, Color32, Frame, Layout, RichText, Slider, Stroke, Window};
use crate::audio::AudioCaptureManager;
use crate::config::AppConfig;
use crate::theme::ColorTheme;
use crate::utils::with_alpha;

pub struct SettingsDialog;

impl SettingsDialog {
    pub fn render(
        ctx: &egui::Context,
        is_open: &mut bool,
        config: &mut AppConfig,
        audio_manager: &mut AudioCaptureManager,
        theme: &ColorTheme,
        on_apply: &mut bool,
    ) {
        if !*is_open {
            return;
        }

        let mut should_close = false;
        let mut new_device_target: Option<(String, bool)> = None;

        Window::new("⚙ Rustilizer Preferences")
            .open(is_open)
            .resizable(false)
            .collapsible(false)
            .default_width(420.0)
            .frame(
                Frame::window(&ctx.style())
                    .fill(with_alpha(theme.background, 240))
                    .stroke(Stroke::new(2.0, theme.secondary))
                    .rounding(12.0),
            )
            .show(ctx, |ui| {
                ui.add_space(6.0);

                // Section 1: Audio Device
                ui.label(RichText::new("🔊 Audio Capture Device").color(theme.secondary).strong());
                let devices = audio_manager.list_devices();
                let active_name = audio_manager.active_device_name.clone();

                egui::ComboBox::from_id_salt("audio_device_combo")
                    .selected_text(&active_name)
                    .width(ui.available_width() - 8.0)
                    .show_ui(ui, |ui| {
                        for (dev_name, is_loopback) in devices {
                            let is_selected = active_name == dev_name;
                            if ui.selectable_label(is_selected, &dev_name).clicked() {
                                new_device_target = Some((dev_name, is_loopback));
                            }
                        }
                    });

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(6.0);

                // Section 2: DSP Parameters
                ui.label(RichText::new("📊 FFT & Signal Processing").color(theme.secondary).strong());

                ui.horizontal(|ui| {
                    ui.label(RichText::new("FFT Size:").color(theme.text));
                    let sizes = [512, 1024, 2048, 4096];
                    for &sz in &sizes {
                        if ui.selectable_label(config.fft_size == sz, format!("{}", sz)).clicked() {
                            config.fft_size = sz;
                            *on_apply = true;
                        }
                    }
                });

                ui.horizontal(|ui| {
                    ui.label(RichText::new("Sample Rate:").color(theme.text));
                    let rates = [22050, 44100, 48000];
                    for &r in &rates {
                        if ui.selectable_label(config.sample_rate == r, format!("{} Hz", r)).clicked() {
                            config.sample_rate = r;
                            *on_apply = true;
                        }
                    }
                });

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(6.0);

                // Section 3: Performance & Background
                ui.label(RichText::new("🖼 Graphics & Performance").color(theme.secondary).strong());

                ui.horizontal(|ui| {
                    ui.label(RichText::new("Target FPS:").color(theme.text));
                    let fps_options = [30, 60, 120, 144];
                    for &fps in &fps_options {
                        if ui.selectable_label(config.fps_limit == fps, format!("{}", fps)).clicked() {
                            config.fps_limit = fps;
                        }
                    }
                });

                ui.horizontal(|ui| {
                    ui.label(RichText::new("BG Opacity:").color(theme.text));
                    ui.add(Slider::new(&mut config.background_opacity, 0.0..=1.0).step_by(0.05));
                });

                ui.add_space(12.0);
                ui.separator();
                ui.add_space(6.0);

                // Save button
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button(RichText::new("Save & Close").color(Color32::WHITE).strong()).clicked() {
                        let _ = config.save();
                        should_close = true;
                    }
                });
            });

        if let Some((dev_name, is_loopback)) = new_device_target {
            audio_manager.start_capture(Some(&dev_name), is_loopback);
            config.audio_device_name = Some(dev_name);
            config.use_loopback = is_loopback;
        }

        if should_close {
            *is_open = false;
        }
    }
}
