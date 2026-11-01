use egui::viewport::ResizeDirection;
use egui::{Context, CursorIcon, Pos2, Rect, ViewportCommand};

const BORDER_WIDTH: f32 = 6.0;

/// Which window edge or corner a pointer position would resize, if any.
pub fn resize_direction_at(pos: Pos2, window: Rect) -> Option<ResizeDirection> {
    let at_left = pos.x <= window.left() + BORDER_WIDTH;
    let at_right = pos.x >= window.right() - BORDER_WIDTH;
    let at_top = pos.y <= window.top() + BORDER_WIDTH;
    let at_bottom = pos.y >= window.bottom() - BORDER_WIDTH;

    match (at_left, at_right, at_top, at_bottom) {
        (true, _, true, _) => Some(ResizeDirection::NorthWest),
        (_, true, true, _) => Some(ResizeDirection::NorthEast),
        (true, _, _, true) => Some(ResizeDirection::SouthWest),
        (_, true, _, true) => Some(ResizeDirection::SouthEast),
        (true, _, _, _) => Some(ResizeDirection::West),
        (_, true, _, _) => Some(ResizeDirection::East),
        (_, _, true, _) => Some(ResizeDirection::North),
        (_, _, _, true) => Some(ResizeDirection::South),
        _ => None,
    }
}

/// A window without decorations has no system border, so the edges are handled here.
pub fn handle_window_resize(ctx: &Context) {
    let is_maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
    if is_maximized || ctx.is_using_pointer() {
        return;
    }

    let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) else {
        return;
    };
    let Some(direction) = resize_direction_at(pos, ctx.screen_rect()) else {
        return;
    };

    ctx.set_cursor_icon(match direction {
        ResizeDirection::North | ResizeDirection::South => CursorIcon::ResizeVertical,
        ResizeDirection::East | ResizeDirection::West => CursorIcon::ResizeHorizontal,
        ResizeDirection::NorthEast | ResizeDirection::SouthWest => CursorIcon::ResizeNeSw,
        ResizeDirection::NorthWest | ResizeDirection::SouthEast => CursorIcon::ResizeNwSe,
    });

    if ctx.input(|i| i.pointer.primary_pressed()) {
        ctx.send_viewport_cmd(ViewportCommand::BeginResize(direction));
    }
}
