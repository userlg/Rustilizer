use egui::{Align, Color32, Frame, Layout, RichText, Slider, Stroke, Window};
use crate::theme::ThemeManager;
use crate::visualizers::VisualizerFactory;
use crate::utils::with_alpha;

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

        Window::new("🎛 Quick Controls")
            .open(is_open)
            .resizable(false)
            .collapsible(true)
            .default_width(320.0)
            .frame(
                Frame::window(&ctx.style())
                    .fill(with_alpha(current_theme.background, 230))
                    .stroke(Stroke::new(1.5, current_theme.primary))
                    .rounding(10.0),
            )
            .show(ctx, |ui| {
                ui.add_space(4.0);

                // 1. Visualizer Style Selector
                ui.label(RichText::new("🎨 Visualizer Style").color(current_theme.secondary).strong());
                let styles = visualizers.list();
                let current_id = visualizers.current_id();

                egui::ComboBox::from_id_salt("quick_style_select")
                    .selected_text(visualizers.current().name())
                    .width(ui.available_width() - 8.0)
                    .show_ui(ui, |ui| {
                        for (id, name, _) in styles {
                            let is_selected = id == current_id;
                            if ui.selectable_label(is_selected, name).clicked() {
                                visualizers.set_by_id(id);
                            }
                        }
                    });

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(4.0);

                // 2. Color Theme Selector
                ui.label(RichText::new("🌈 Color Theme").color(current_theme.secondary).strong());
                let all_themes = themes.all().to_vec();
                let cur_theme_id = themes.current_id().to_string();

                egui::Grid::new("theme_grid")
                    .num_columns(3)
                    .spacing([6.0, 6.0])
                    .show(ui, |ui| {
                        for (idx, theme) in all_themes.iter().enumerate() {
                            let is_selected = theme.id == cur_theme_id;
                            let btn_text = RichText::new(theme.name)
                                .color(if is_selected { Color32::WHITE } else { theme.primary })
                                .size(11.0);

                            if ui.button(btn_text).clicked() {
                                themes.set_by_id(theme.id);
                            }

                            if (idx + 1) % 3 == 0 {
                                ui.end_row();
                            }
                        }
                    });

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(4.0);

                // 3. Audio Sensitivity & Smoothing
                ui.label(RichText::new("🎚 DSP Tuning").color(current_theme.secondary).strong());

                ui.horizontal(|ui| {
                    ui.label(RichText::new("Gain:").color(current_theme.text));
                    ui.add(Slider::new(gain, 0.2..=5.0).step_by(0.1).text("x"));
                });

                ui.horizontal(|ui| {
                    ui.label(RichText::new("Smoothing:").color(current_theme.text));
                    ui.add(Slider::new(smoothing, 0.0..=0.98).step_by(0.02));
                });

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(4.0);

                // Quick hotkey guide
                ui.with_layout(Layout::top_down(Align::Center), |ui| {
                    ui.label(RichText::new("Shortcuts: Ctrl+H (HUD) | Ctrl+V (Style) | Ctrl+T (Theme) | F11 (Fullscreen)").size(10.0).color(with_alpha(current_theme.text, 140)));
                });
            });
    }
}
