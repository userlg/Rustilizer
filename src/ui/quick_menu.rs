use crate::theme::ThemeManager;
use crate::utils::with_alpha;
use crate::visualizers::VisualizerFactory;
use egui::{Align, Color32, Frame, Layout, RichText, Slider, Stroke, Window};

pub struct QuickMenu;

impl QuickMenu {
    pub fn render(
        ctx: &egui::Context,
        is_open: &mut bool,
        visualizers: &mut VisualizerFactory,
        themes: &mut ThemeManager,
        gain: &mut f32,
        smoothing: &mut f32,
    ) {
        if !*is_open {
            return;
        }

        let current_theme = themes.current().clone();

        Window::new("Quick Controls")
            .open(is_open)
            .resizable(false)
            .collapsible(true)
            .default_width(340.0)
            .frame(
                Frame::window(&ctx.style())
                    .fill(with_alpha(current_theme.background, 245))
                    .stroke(Stroke::new(1.0_f32, with_alpha(Color32::WHITE, 30)))
                    .rounding(14.0),
            )
            .show(ctx, |ui| {
                ui.add_space(6.0);

                // 1. Visualizer Style Section
                ui.label(
                    RichText::new("VISUALIZER STYLE")
                        .color(with_alpha(Color32::WHITE, 120))
                        .size(10.0)
                        .strong(),
                );
                ui.add_space(3.0);

                let styles = visualizers.list();
                let current_id = visualizers.current_id();

                egui::ComboBox::from_id_salt("quick_style_select")
                    .selected_text(
                        RichText::new(visualizers.current().name())
                            .color(Color32::WHITE)
                            .strong(),
                    )
                    .width(ui.available_width() - 4.0)
                    .show_ui(ui, |ui| {
                        for (id, name, desc) in styles {
                            let is_selected = id == current_id;
                            if ui
                                .selectable_label(is_selected, format!("{name} — {desc}"))
                                .clicked()
                            {
                                visualizers.set_by_id(id);
                            }
                        }
                    });

                ui.add_space(10.0);
                ui.separator();
                ui.add_space(8.0);

                // 2. Color Theme Section
                ui.label(
                    RichText::new("COLOR THEME")
                        .color(with_alpha(Color32::WHITE, 120))
                        .size(10.0)
                        .strong(),
                );
                ui.add_space(4.0);

                let all_themes = themes.all().to_vec();
                let cur_theme_id = themes.current_id().to_string();

                egui::Grid::new("theme_grid")
                    .num_columns(3)
                    .spacing([6.0, 6.0])
                    .show(ui, |ui| {
                        for (idx, theme) in all_themes.iter().enumerate() {
                            let is_selected = theme.id == cur_theme_id;
                            let btn_text = RichText::new(theme.name)
                                .color(if is_selected {
                                    Color32::WHITE
                                } else {
                                    with_alpha(theme.text, 180)
                                })
                                .size(11.0);

                            let btn = egui::Button::new(btn_text)
                                .fill(if is_selected {
                                    with_alpha(theme.primary, 160)
                                } else {
                                    with_alpha(theme.surface, 100)
                                })
                                .stroke(Stroke::new(
                                    1.0_f32,
                                    if is_selected {
                                        theme.secondary
                                    } else {
                                        with_alpha(Color32::WHITE, 15)
                                    },
                                ))
                                .rounding(6.0);

                            if ui.add(btn).clicked() {
                                themes.set_by_id(theme.id);
                            }

                            if (idx + 1) % 3 == 0 {
                                ui.end_row();
                            }
                        }
                    });

                ui.add_space(10.0);
                ui.separator();
                ui.add_space(8.0);

                // 3. Audio Sensitivity & Smoothing
                ui.label(
                    RichText::new("DSP CALIBRATION")
                        .color(with_alpha(Color32::WHITE, 120))
                        .size(10.0)
                        .strong(),
                );
                ui.add_space(4.0);

                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Gain Sensitivity")
                            .color(with_alpha(current_theme.text, 200))
                            .size(12.0),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add(
                            Slider::new(gain, 0.2..=5.0)
                                .step_by(0.1)
                                .text("x")
                                .show_value(true),
                        );
                    });
                });

                ui.add_space(4.0);

                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Smoothing Factor")
                            .color(with_alpha(current_theme.text, 200))
                            .size(12.0),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add(
                            Slider::new(smoothing, 0.0..=0.98)
                                .step_by(0.02)
                                .show_value(true),
                        );
                    });
                });

                ui.add_space(10.0);
                ui.separator();
                ui.add_space(6.0);

                // Quick hotkey guide
                ui.with_layout(Layout::top_down(Align::Center), |ui| {
                    ui.label(
                        RichText::new(
                            "Ctrl+H (HUD) · Ctrl+, (Preferences) · Ctrl+V (Style) · Ctrl+T (Theme) · F11 (Fullscreen)",
                        )
                        .size(10.0)
                        .color(with_alpha(Color32::WHITE, 110)),
                    );
                });
                ui.add_space(2.0);
            });
    }
}
