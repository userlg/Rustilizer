use crate::theme::ColorTheme;
use crate::utils::with_alpha;
use egui::{Align, Color32, Context, Layout, Pos2, Rect, RichText, Sense, Stroke, Ui, Vec2};

pub struct TitleBar;

fn toggle_maximized(ctx: &Context) {
    let is_maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
    ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_maximized));
}

impl TitleBar {
    pub fn render(
        ui: &mut Ui,
        ctx: &Context,
        theme: &ColorTheme,
        current_style_name: &str,
        fps: f32,
        background_alpha: u8,
    ) {
        let titlebar_height = 38.0;
        let (rect, _response) = ui.allocate_exact_size(
            Vec2::new(ui.available_width(), titlebar_height),
            Sense::click_and_drag(),
        );

        // Subtle 1px bottom border, which fades along with the window background
        let border_alpha = (background_alpha as u32 * 20 / 255) as u8;
        ui.painter().line_segment(
            [rect.left_bottom(), rect.right_bottom()],
            Stroke::new(1.0_f32, with_alpha(Color32::WHITE, border_alpha)),
        );

        ui.allocate_new_ui(egui::UiBuilder::new().max_rect(rect), |child_ui| {
            child_ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.add_space(14.0);

                // 1. Apple macOS Traffic Light Controls
                let btn_radius = 5.5;
                let btn_spacing = 8.0;

                // Close Button (Red)
                let close_pos = Pos2::new(ui.cursor().min.x + btn_radius, rect.center().y);
                let close_rect = Rect::from_center_size(close_pos, Vec2::splat(btn_radius * 2.2));
                let close_resp = ui.allocate_rect(close_rect, Sense::click());
                let close_color = if close_resp.hovered() {
                    Color32::from_rgb(255, 95, 86)
                } else {
                    Color32::from_rgb(235, 85, 76)
                };
                ui.painter()
                    .circle_filled(close_pos, btn_radius, close_color);
                if close_resp.clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }

                ui.add_space(btn_spacing);

                // Minimize Button (Yellow)
                let min_pos = Pos2::new(ui.cursor().min.x + btn_radius, rect.center().y);
                let min_rect = Rect::from_center_size(min_pos, Vec2::splat(btn_radius * 2.2));
                let min_resp = ui.allocate_rect(min_rect, Sense::click());
                let min_color = if min_resp.hovered() {
                    Color32::from_rgb(255, 189, 46)
                } else {
                    Color32::from_rgb(235, 170, 36)
                };
                ui.painter().circle_filled(min_pos, btn_radius, min_color);
                if min_resp.clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                }

                ui.add_space(btn_spacing);

                // Maximize Button (Green)
                let max_pos = Pos2::new(ui.cursor().min.x + btn_radius, rect.center().y);
                let max_rect = Rect::from_center_size(max_pos, Vec2::splat(btn_radius * 2.2));
                let max_resp = ui.allocate_rect(max_rect, Sense::click());
                let max_color = if max_resp.hovered() {
                    Color32::from_rgb(39, 201, 63)
                } else {
                    Color32::from_rgb(30, 180, 50)
                };
                ui.painter().circle_filled(max_pos, btn_radius, max_color);
                if max_resp.clicked() {
                    toggle_maximized(ctx);
                }

                ui.add_space(20.0);

                // 2. App Identity & Current Visualizer Badge
                ui.label(
                    RichText::new("Rustilizer")
                        .color(Color32::from_rgb(245, 245, 247))
                        .strong()
                        .size(13.0),
                );
                ui.label(RichText::new("·").color(with_alpha(Color32::WHITE, 60)));
                ui.label(
                    RichText::new(current_style_name)
                        .color(with_alpha(theme.text, 180))
                        .size(12.0),
                );

                // FPS Pill Badge
                ui.add_space(8.0);
                let fps_rect = Rect::from_min_size(
                    Pos2::new(ui.cursor().min.x, rect.center().y - 9.0),
                    Vec2::new(52.0, 18.0),
                );
                ui.painter()
                    .rect_filled(fps_rect, 9.0, with_alpha(theme.surface, 120));
                ui.painter().rect_stroke(
                    fps_rect,
                    9.0,
                    Stroke::new(1.0_f32, with_alpha(Color32::WHITE, 25)),
                );
                ui.painter().text(
                    fps_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    format!("{fps:.0} FPS"),
                    egui::FontId::monospace(10.0),
                    with_alpha(theme.text, 190),
                );
                ui.add_space(56.0);

                // Drag window area
                let drag_space = ui.available_width();
                if drag_space > 0.0 {
                    let drag_rect = Rect::from_min_size(
                        Pos2::new(ui.cursor().min.x, rect.top()),
                        Vec2::new(drag_space, titlebar_height),
                    );
                    let resp = ui.allocate_rect(drag_rect, Sense::click_and_drag());
                    if resp.drag_started() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                    }
                    if resp.double_clicked() {
                        toggle_maximized(ctx);
                    }
                }
            });
        });
    }
}
