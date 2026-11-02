use egui::{Event, Key};

/// Detects Ctrl+V whatever the clipboard holds. egui-winit reports the press as a paste
/// and reports nothing if the clipboard has no text, such as after copying an image. The
/// key's release always arrives, so it covers that case.
#[derive(Default)]
pub struct PasteShortcut {
    press_was_seen: bool,
}

impl PasteShortcut {
    /// Returns true once per Ctrl+V, even while the keys are held down.
    pub fn fired(&mut self, events: &[Event]) -> bool {
        let mut fired = false;

        for event in events {
            match event {
                Event::Paste(_) => fired |= self.note_press(),
                Event::Key {
                    key: Key::V,
                    pressed,
                    modifiers,
                    ..
                } => {
                    let is_ctrl = modifiers.ctrl || modifiers.command;
                    if *pressed {
                        fired |= is_ctrl && self.note_press();
                    } else {
                        fired |= is_ctrl && !self.press_was_seen;
                        self.press_was_seen = false;
                    }
                }
                // The release is never delivered if the window loses focus first.
                Event::WindowFocused(false) => self.press_was_seen = false,
                _ => {}
            }
        }

        fired
    }

    fn note_press(&mut self) -> bool {
        !std::mem::replace(&mut self.press_was_seen, true)
    }
}
