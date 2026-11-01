use crate::theme::ColorTheme;
use crate::utils::with_alpha;
use egui::{Align, Color32, Context, Layout, Rect, RichText, Sense, Stroke, Ui, Vec2};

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
        let titlebar_height = 38.0;
        let (rect, _response) = ui.allocate_exact_size(
            Vec2::new(ui.available_width(), titlebar_height),
            Sense::click_and_drag(),
        );

        // Apple Frosted Acrylic Glass Header
        ui.painter()
            .rect_filled(rect, 0.0, with_alpha(theme.background, 235));
        // Subtle 1px bottom border
        ui.painter().line_segment(
            [rect.left_bottom(), rect.right_bottom()],
            Stroke::new(1.0, with_alpha(Color32::WHITE, 20)),
        );

        ui.allocate_new_ui(egui::UiBuilder::new().max_rect(rect), |child_ui| {
            child_ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.add_space(14.0);

                // 1. Apple macOS Traffic Light Controls
                let btn_radius = 5.5;
                let btn_spacing = 8.0;

                // Close Button (Red)
                let close_pos = ui.cursor().min + Vec2::new(btn_radius, 0.0);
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
                let min_pos = ui.cursor().min + Vec2::new(btn_radius, 0.0);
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
                let max_pos = ui.cursor().min + Vec2::new(btn_radius, 0.0);
                let max_rect = Rect::from_center_size(max_pos, Vec2::splat(btn_radius * 2.2));
                let max_resp = ui.allocate_rect(max_rect, Sense::click());
                let max_color = if max_resp.hovered() {
                    Color32::from_rgb(39, 201, 63)
                } else {
                    Color32::from_rgb(30, 180, 50)
                };
                ui.painter().circle_filled(max_pos, btn_radius, max_color);
                if max_resp.clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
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
                let fps_rect = Rect::from_min_size(ui.cursor().min, Vec2::new(52.0, 18.0));
                ui.painter()
                    .rect_filled(fps_rect, 9.0, with_alpha(theme.surface, 120));
                ui.painter().rect_stroke(
                    fps_rect,
                    9.0,
                    Stroke::new(1.0, with_alpha(Color32::WHITE, 25)),
                );
                ui.painter().text(
                    fps_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    format!("{:.0} FPS", fps),
                    egui::FontId::monospace(10.0),
                    with_alpha(theme.text, 190),
                );
                ui.add_space(56.0);

                // Drag window area
                let drag_space = ui.available_width() - 200.0;
                if drag_space > 0.0 {
                    let drag_rect = Rect::from_min_size(
                        ui.cursor().min,
                        Vec2::new(drag_space, titlebar_height),
                    );
                    let resp = ui.allocate_rect(drag_rect, Sense::drag());
                    if resp.dragged() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                    }
                }

                // 3. Apple-style Action Pill Buttons
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add_space(14.0);

                    // Settings Button Pill
                    let settings_btn = ui
                        .button(
                            RichText::new("⚙ Preferences")
                                .color(if *on_open_settings {
                                    theme.secondary
                                } else {
                                    Color32::from_rgb(230, 230, 235)
                                })
                                .size(11.5),
                        )
                        .on_hover_text("Open Settings & Audio Device Selection (Ctrl+,)");
                    if settings_btn.clicked() {
                        *on_open_settings = !*on_open_settings;
                    }

                    ui.add_space(6.0);

                    // Controls Button Pill
                    let controls_btn = ui
                        .button(
                            RichText::new("🎛 Controls")
                                .color(if *on_toggle_controls {
                                    theme.secondary
                                } else {
                                    Color32::from_rgb(230, 230, 235)
                                })
                                .size(11.5),
                        )
                        .on_hover_text("Toggle Quick Controls HUD (Ctrl+H)");
                    if controls_btn.clicked() {
                        *on_toggle_controls = !*on_toggle_controls;
                    }
                });
            });
        });
    }
}
