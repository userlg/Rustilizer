use egui::viewport::ResizeDirection;
use egui::{pos2, Rect};
use rustilizer::app::next_repaint_delay;
use rustilizer::ui::window_resize::resize_direction_at;
use rustilizer::utils::{background_alpha, mirrored_index};
use std::time::Duration;

fn window() -> Rect {
    Rect::from_min_max(pos2(0.0, 0.0), pos2(800.0, 600.0))
}

#[test]
fn test_resize_direction_at_edges_and_corners() {
    let cases = [
        (pos2(0.0, 0.0), ResizeDirection::NorthWest),
        (pos2(800.0, 0.0), ResizeDirection::NorthEast),
        (pos2(0.0, 600.0), ResizeDirection::SouthWest),
        (pos2(800.0, 600.0), ResizeDirection::SouthEast),
        (pos2(3.0, 300.0), ResizeDirection::West),
        (pos2(797.0, 300.0), ResizeDirection::East),
        (pos2(400.0, 3.0), ResizeDirection::North),
        (pos2(400.0, 597.0), ResizeDirection::South),
    ];

    for (pos, expected) in cases {
        assert!(
            resize_direction_at(pos, window()) == Some(expected),
            "wrong direction at {pos:?}"
        );
    }
}

#[test]
fn test_no_resize_inside_the_window() {
    assert!(resize_direction_at(pos2(400.0, 300.0), window()).is_none());
    assert!(resize_direction_at(pos2(7.0, 7.0), window()).is_none());
}

#[test]
fn test_background_alpha_follows_the_transparency_percentage() {
    assert_eq!(background_alpha(0), 255);
    assert_eq!(background_alpha(50), 127);
    assert_eq!(background_alpha(100), 0);
    assert_eq!(background_alpha(250), 0);
}

#[test]
fn test_mirrored_index_puts_first_items_at_the_center_and_is_symmetric() {
    let positions = 64;
    let bars = 64;

    assert_eq!(mirrored_index(31, positions, bars), 1);
    assert_eq!(mirrored_index(32, positions, bars), 1);
    assert_eq!(mirrored_index(0, positions, bars), 63);
    assert_eq!(mirrored_index(63, positions, bars), 63);
    for position in 0..positions {
        assert_eq!(
            mirrored_index(position, positions, bars),
            mirrored_index(positions - 1 - position, positions, bars)
        );
    }
    assert_eq!(mirrored_index(0, 12, 0), 0);
}

#[test]
fn test_repaint_follows_the_fps_limit_while_animating() {
    let delay_at = |fps| next_repaint_delay(fps, true, Duration::ZERO);

    assert!(delay_at(30) > delay_at(60));
    assert!(delay_at(60) > delay_at(144));
    assert!(delay_at(60) < Duration::from_secs_f32(1.0 / 60.0));
}

#[test]
fn test_repaint_discounts_the_time_spent_on_the_frame() {
    let idle_frame = next_repaint_delay(60, true, Duration::ZERO);
    let busy_frame = next_repaint_delay(60, true, Duration::from_millis(5));
    assert_eq!(idle_frame - busy_frame, Duration::from_millis(5));

    let overrun = next_repaint_delay(60, true, Duration::from_millis(50));
    assert_eq!(overrun, Duration::ZERO);
}

#[test]
fn test_repaint_slows_down_when_idle() {
    let delay = next_repaint_delay(144, false, Duration::ZERO);
    assert_eq!(delay, Duration::from_millis(100));
}
