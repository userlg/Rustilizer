use crate::audio::{AudioCaptureManager, DspProcessor};
use crate::config::AppConfig;
use crate::theme::ThemeManager;
use crate::ui::{QuickMenu, SettingsDialog, TitleBar};
use crate::visualizers::VisualizerFactory;
use egui::{CentralPanel, Color32, Context, Key, ViewportCommand};
use std::time::Instant;

pub struct RustilizerApp {
    config: AppConfig,
    audio_capture: AudioCaptureManager,
    dsp: DspProcessor,
    visualizers: VisualizerFactory,
    themes: ThemeManager,
    show_controls: bool,
    show_settings: bool,
    last_frame_instant: Instant,
    fps: f32,
    frame_count: u32,
    fps_timer: Instant,
}

impl RustilizerApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let config = AppConfig::load();
        let mut audio_capture = AudioCaptureManager::new();

        audio_capture.start_configured(config.audio_device_name.as_deref(), config.use_loopback);

        let dsp = DspProcessor::new(
            config.fft_size,
            audio_capture.sample_rate,
            64,
            config.smoothing,
        );

        let visualizers = VisualizerFactory::new(&config.visualizer_style);
        let themes = ThemeManager::new(&config.theme);

        Self {
            config,
            audio_capture,
            dsp,
            visualizers,
            themes,
            show_controls: false, // Default: Menu deactivated until toggled with Ctrl+H
            show_settings: false,
            last_frame_instant: Instant::now(),
            fps: 60.0,
            frame_count: 0,
            fps_timer: Instant::now(),
        }
    }

    fn handle_shortcuts(&mut self, ctx: &Context) {
        let input = ctx.input(|i| i.clone());
        let wants_keyboard = ctx.wants_keyboard_input();
        let is_ctrl = (input.modifiers.ctrl || input.modifiers.command)
            && !input.modifiers.alt
            && !input.modifiers.shift;

        // Ctrl+X: Exit / Close application immediately
        // Note: egui/winit intercepts Ctrl+X as Event::Cut before generating Key::X
        let is_cut = !wants_keyboard
            && (input.events.iter().any(|e| matches!(e, egui::Event::Cut))
                || (is_ctrl && input.key_pressed(Key::X)));
        if is_cut {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }

        // F11: Fullscreen
        if input.key_pressed(Key::F11) {
            self.config.is_fullscreen = !self.config.is_fullscreen;
            ctx.send_viewport_cmd(ViewportCommand::Fullscreen(self.config.is_fullscreen));
        }

        // Ctrl+H: Toggle Controls HUD (Open if closed, close if open)
        if is_ctrl && input.key_pressed(Key::H) {
            self.show_controls = !self.show_controls;
        }

        // Ctrl+V: Next Visualizer Style
        // Note: egui/winit intercepts Ctrl+V as Event::Paste before generating Key::V
        let is_paste = !wants_keyboard
            && (input
                .events
                .iter()
                .any(|e| matches!(e, egui::Event::Paste(_)))
                || (is_ctrl && input.key_pressed(Key::V)));
        if is_paste {
            self.visualizers.next();
            self.config.visualizer_style = self.visualizers.current_id().to_string();
        }

        // Ctrl+T: Next Color Theme
        if is_ctrl && input.key_pressed(Key::T) {
            self.themes.next();
            self.config.theme = self.themes.current_id().to_string();
        }

        // Ctrl+,: Settings Preferences Modal
        if is_ctrl && input.key_pressed(Key::Comma) {
            self.show_settings = !self.show_settings;
        }

        // ESC: Close open dialogs / HUD or Exit Fullscreen
        if input.key_pressed(Key::Escape) {
            if self.show_settings {
                self.show_settings = false;
            } else if self.show_controls {
                self.show_controls = false;
            } else if self.config.is_fullscreen {
                self.config.is_fullscreen = false;
                ctx.send_viewport_cmd(ViewportCommand::Fullscreen(false));
            }
        }
    }
}

impl eframe::App for RustilizerApp {
    // The central panel paints the opaque background, so the window itself stays clear.
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0; 4]
    }

    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        let now = Instant::now();
        let dt = now
            .duration_since(self.last_frame_instant)
            .as_secs_f32()
            .min(0.1);
        self.last_frame_instant = now;

        // FPS smoothing
        self.frame_count += 1;
        if self.fps_timer.elapsed().as_secs_f32() >= 0.5 {
            self.fps = (self.frame_count as f32) / self.fps_timer.elapsed().as_secs_f32();
            self.frame_count = 0;
            self.fps_timer = Instant::now();
        }

        // Handle keyboard shortcuts
        self.handle_shortcuts(ctx);

        // 1. Capture & Process Audio
        self.audio_capture.recover_lost_stream();
        self.dsp.set_sample_rate(self.audio_capture.sample_rate);
        self.dsp.set_smoothing(self.config.smoothing);
        let samples = self.audio_capture.read_latest_samples();
        let audio_metrics = self.dsp.process(samples, dt, self.config.gain);

        // 2. Update Visualizer Physics
        self.visualizers.current_mut().update(dt, &audio_metrics);

        // 3. Render Canvas
        let current_theme = self.themes.current().clone();

        let background = if self.config.transparent_background {
            Color32::TRANSPARENT
        } else {
            current_theme.background
        };

        CentralPanel::default()
            .frame(egui::Frame::none().fill(background))
            .show(ctx, |ui| {
                // Render TitleBar (if not in fullscreen)
                if !self.config.is_fullscreen {
                    TitleBar::render(
                        ui,
                        ctx,
                        &current_theme,
                        self.visualizers.current().name(),
                        self.fps,
                        self.config.transparent_background,
                    );
                }

                // Visualizer Canvas Area
                let canvas_rect = ui.available_rect_before_wrap();
                let painter = ui.painter_at(canvas_rect);

                self.visualizers.current_mut().render(
                    ui,
                    &painter,
                    canvas_rect,
                    &current_theme,
                    &audio_metrics,
                );
            });

        // 4. Overlays & Dialogs
        QuickMenu::render(
            ctx,
            &mut self.show_controls,
            &mut self.visualizers,
            &mut self.themes,
            &mut self.config.gain,
            &mut self.config.smoothing,
        );

        let mut should_reinit_dsp = false;
        SettingsDialog::render(
            ctx,
            &mut self.show_settings,
            &mut self.config,
            &mut self.audio_capture,
            &current_theme,
            &mut should_reinit_dsp,
        );

        if should_reinit_dsp {
            self.dsp = DspProcessor::new(
                self.config.fft_size,
                self.audio_capture.sample_rate,
                64,
                self.config.smoothing,
            );
        }

        // Request continuous GPU redraw
        ctx.request_repaint();
    }

    fn save(&mut self, _storage: &mut dyn eframe::Storage) {
        self.config.theme = self.themes.current_id().to_string();
        self.config.visualizer_style = self.visualizers.current_id().to_string();
        let _ = self.config.save();
    }
}
