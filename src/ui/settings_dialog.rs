use crate::audio::AudioCaptureManager;
use crate::config::AppConfig;
use crate::theme::ColorTheme;
use crate::utils::with_alpha;
use egui::{Align, Color32, Frame, Layout, RichText, Slider, Stroke, Window};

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

        Window::new("Rustilizer Preferences")
            .open(is_open)
            .resizable(false)
            .collapsible(false)
            .default_width(440.0)
            .frame(
                Frame::window(&ctx.style())
                    .fill(with_alpha(theme.background, 248))
                    .stroke(Stroke::new(1.0, with_alpha(Color32::WHITE, 35)))
                    .rounding(16.0),
            )
            .show(ctx, |ui| {
                ui.add_space(6.0);

                // Section 1: Audio Device
                ui.label(
                    RichText::new("AUDIO CAPTURE HARDWARE")
                        .color(with_alpha(Color32::WHITE, 120))
                        .size(10.0)
                        .strong(),
                );
                ui.add_space(4.0);

                let devices = audio_manager.list_devices();
                let active_name = audio_manager.active_device_name.clone();

                egui::ComboBox::from_id_salt("audio_device_combo")
                    .selected_text(RichText::new(&active_name).color(Color32::WHITE).strong())
                    .width(ui.available_width() - 4.0)
                    .show_ui(ui, |ui| {
                        for (dev_name, is_loopback) in devices {
                            let is_selected = active_name == dev_name;
                            if ui.selectable_label(is_selected, &dev_name).clicked() {
                                new_device_target = Some((dev_name, is_loopback));
                            }
                        }
                    });

                ui.add_space(10.0);
                ui.separator();
                ui.add_space(8.0);

                // Section 2: DSP Parameters
                ui.label(
                    RichText::new("FFT RESOLUTION & SAMPLE RATE")
                        .color(with_alpha(Color32::WHITE, 120))
                        .size(10.0)
                        .strong(),
                );
                ui.add_space(4.0);

                ui.horizontal(|ui| {
                    ui.label(RichText::new("FFT Size:").color(with_alpha(theme.text, 200)));
                    let sizes = [512, 1024, 2048, 4096];
                    for &sz in &sizes {
                        let is_sel = config.fft_size == sz;
                        let btn =
                            egui::Button::new(RichText::new(format!("{}", sz)).color(if is_sel {
                                Color32::WHITE
                            } else {
                                with_alpha(theme.text, 160)
                            }))
                            .fill(if is_sel {
                                with_alpha(theme.primary, 160)
                            } else {
                                with_alpha(theme.surface, 80)
                            })
                            .rounding(6.0);
                        if ui.add(btn).clicked() {
                            config.fft_size = sz;
                            *on_apply = true;
                        }
                    }
                });

                ui.add_space(4.0);

                ui.horizontal(|ui| {
                    ui.label(RichText::new("Sample Rate:").color(with_alpha(theme.text, 200)));
                    let rates = [22050, 44100, 48000];
                    for &r in &rates {
                        let is_sel = config.sample_rate == r;
                        let btn = egui::Button::new(RichText::new(format!("{} Hz", r)).color(
                            if is_sel {
                                Color32::WHITE
                            } else {
                                with_alpha(theme.text, 160)
                            },
                        ))
                        .fill(if is_sel {
                            with_alpha(theme.primary, 160)
                        } else {
                            with_alpha(theme.surface, 80)
                        })
                        .rounding(6.0);
                        if ui.add(btn).clicked() {
                            config.sample_rate = r;
                            *on_apply = true;
                        }
                    }
                });

                ui.add_space(10.0);
                ui.separator();
                ui.add_space(8.0);

                // Section 3: Performance & Graphics
                ui.label(
                    RichText::new("GRAPHICS & RENDERING PERFORMANCE")
                        .color(with_alpha(Color32::WHITE, 120))
                        .size(10.0)
                        .strong(),
                );
                ui.add_space(4.0);

                ui.horizontal(|ui| {
                    ui.label(RichText::new("Target Framerate:").color(with_alpha(theme.text, 200)));
                    let fps_options = [30, 60, 120, 144];
                    for &fps in &fps_options {
                        let is_sel = config.fps_limit == fps;
                        let btn = egui::Button::new(RichText::new(format!("{} FPS", fps)).color(
                            if is_sel {
                                Color32::WHITE
                            } else {
                                with_alpha(theme.text, 160)
                            },
                        ))
                        .fill(if is_sel {
                            with_alpha(theme.secondary, 160)
                        } else {
                            with_alpha(theme.surface, 80)
                        })
                        .rounding(6.0);
                        if ui.add(btn).clicked() {
                            config.fps_limit = fps;
                        }
                    }
                });

                ui.add_space(6.0);

                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Background Dimming:").color(with_alpha(theme.text, 200)),
                    );
                    ui.add(Slider::new(&mut config.background_opacity, 0.0..=1.0).step_by(0.05));
                });

                ui.add_space(14.0);
                ui.separator();
                ui.add_space(8.0);

                // Save button
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let save_btn = egui::Button::new(
                        RichText::new("Done & Apply").color(Color32::WHITE).strong(),
                    )
                    .fill(theme.primary)
                    .rounding(8.0);

                    if ui.add(save_btn).clicked() {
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
