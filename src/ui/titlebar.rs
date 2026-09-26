use egui::{Align, Color32, Context, Layout, Rect, RichText, Sense, Stroke, Ui, Vec2};
use crate::theme::ColorTheme;
use crate::utils::with_alpha;

pub struct TitleBar;

impl TitleBar {
    pub fn render(
        ui: &mut Ui,
        ctx: &Context,
        theme: &ColorTheme,
        current_style_name: &str,
        fps: f32,
        on_toggle_controls: &mut bool,
        on_open_settings: &mut bool,
    ) {
        let titlebar_height = 34.0;
        let (rect, _response) = ui.allocate_exact_size(
            Vec2::new(ui.available_width(), titlebar_height),
            Sense::click_and_drag(),
        );

        // Glassmorphic titlebar background
        ui.painter().rect_filled(rect, 0.0, with_alpha(theme.background, 220));
        ui.painter().line_segment(
            [rect.left_bottom(), rect.right_bottom()],
            Stroke::new(1.0, with_alpha(theme.surface, 150)),
        );

        ui.allocate_new_ui(egui::UiBuilder::new().max_rect(rect), |child_ui| {
            child_ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.add_space(10.0);
                ui.label(RichText::new("🦀 Rustilizer").color(theme.secondary).strong());
                ui.label(RichText::new("—").color(theme.surface));
                ui.label(RichText::new(current_style_name).color(theme.text));

                // FPS badge
                ui.add_space(8.0);
                let fps_text = format!("{:.0} FPS", fps);
                ui.label(RichText::new(fps_text).color(with_alpha(theme.text, 140)).small());

                // Drag window on the empty titlebar space
                let drag_space = ui.available_width() - 210.0;
                if drag_space > 0.0 {
                    let drag_rect = Rect::from_min_size(ui.cursor().min, Vec2::new(drag_space, titlebar_height));
                    let resp = ui.allocate_rect(drag_rect, Sense::drag());
                    if resp.dragged() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                    }
                }

                // Right-aligned Window Action Buttons
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add_space(8.0);

                    // Close Button
                    if ui.button(RichText::new("✕").color(Color32::from_rgb(255, 100, 100))).clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }

                    // Maximize / Restore
                    if ui.button(RichText::new("🗖").color(theme.text)).clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
                    }

                    // Minimize
                    if ui.button(RichText::new("🗕").color(theme.text)).clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                    }

                    // Settings button
                    if ui.button(RichText::new("⚙ Settings").color(theme.accent)).clicked() {
                        *on_open_settings = true;
                    }

                    // Toggle Quick Controls HUD
                    if ui.button(RichText::new("🎛 Controls").color(theme.primary)).clicked() {
                        *on_toggle_controls = !*on_toggle_controls;
                    }
                });
            });
        });
    }
}
