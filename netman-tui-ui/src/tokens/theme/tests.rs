use ratatui::style::{Color, Modifier};

use super::*;

#[test]
fn signal_colors_follow_the_thresholds() {
    assert_eq!(signal(100), Color::Green);
    assert_eq!(signal(75), Color::Green);
    assert_eq!(signal(74), Color::Yellow);
    assert_eq!(signal(50), Color::Yellow);
    assert_eq!(signal(49), Color::LightRed);
    assert_eq!(signal(25), Color::LightRed);
    assert_eq!(signal(24), Color::Red);
    assert_eq!(signal(0), Color::Red);
}

#[test]
fn focus_styles_are_in_the_accent() {
    for style in [key(), focused_label(), focused_entry(), focused_choice()] {
        assert_eq!(style.fg, Some(ACCENT));
    }
    assert!(focused_entry().add_modifier.contains(Modifier::REVERSED));
    assert!(focused_label().add_modifier.contains(Modifier::UNDERLINED));
}

#[test]
fn the_selected_row_has_a_background() {
    assert_eq!(selected_row().bg, Some(SELECTED_BG));
    assert_eq!(selected_row().fg, None);
}
