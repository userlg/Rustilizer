use egui::{Event, Key, Modifiers};
use rustilizer::ui::PasteShortcut;

fn v_key(pressed: bool, modifiers: Modifiers) -> Event {
    Event::Key {
        key: Key::V,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers,
    }
}

fn paste() -> Event {
    Event::Paste("copied text".to_string())
}

#[test]
fn test_ctrl_v_fires_once_with_text_in_the_clipboard() {
    let mut shortcut = PasteShortcut::default();

    assert!(shortcut.fired(&[paste()]));
    assert!(!shortcut.fired(&[v_key(false, Modifiers::CTRL)]));
}

#[test]
fn test_ctrl_v_fires_without_text_in_the_clipboard() {
    let mut shortcut = PasteShortcut::default();

    // egui-winit sends nothing for the press, only the release.
    assert!(shortcut.fired(&[v_key(false, Modifiers::CTRL)]));
}

#[test]
fn test_holding_ctrl_v_does_not_cycle_repeatedly() {
    let mut shortcut = PasteShortcut::default();

    assert!(shortcut.fired(&[paste()]));
    assert!(!shortcut.fired(&[paste()]));
    assert!(!shortcut.fired(&[paste()]));
}

#[test]
fn test_each_new_press_fires_again() {
    let mut shortcut = PasteShortcut::default();

    assert!(shortcut.fired(&[paste()]));
    assert!(!shortcut.fired(&[v_key(false, Modifiers::CTRL)]));
    assert!(shortcut.fired(&[paste()]));
}

#[test]
fn test_releasing_ctrl_first_does_not_block_the_next_press() {
    let mut shortcut = PasteShortcut::default();

    assert!(shortcut.fired(&[paste()]));
    assert!(!shortcut.fired(&[v_key(false, Modifiers::NONE)]));
    assert!(shortcut.fired(&[paste()]));
}

#[test]
fn test_losing_focus_while_held_does_not_block_the_next_press() {
    let mut shortcut = PasteShortcut::default();

    assert!(shortcut.fired(&[paste()]));
    assert!(!shortcut.fired(&[Event::WindowFocused(false)]));
    assert!(shortcut.fired(&[paste()]));
}

#[test]
fn test_v_alone_does_not_fire() {
    let mut shortcut = PasteShortcut::default();

    assert!(!shortcut.fired(&[v_key(true, Modifiers::NONE)]));
    assert!(!shortcut.fired(&[v_key(false, Modifiers::NONE)]));
}
