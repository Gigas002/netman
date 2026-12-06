use ratatui::style::Style;

use super::*;
use crate::tokens::theme;

fn text(line: &Line) -> String {
    line.spans.iter().map(|s| s.content.as_ref()).collect()
}

#[test]
fn a_label_takes_the_accent_with_the_focus() {
    assert_eq!(text(&label("SSID", true)), "  SSID");
    assert_eq!(label("SSID", true).spans[0].style, theme::focused_label());
    assert_eq!(label("SSID", false).spans[0].style, theme::dim());
}

#[test]
fn labelled_values_keep_their_style() {
    let line = labelled("Network: ", Span::styled("home", theme::accent()));
    assert_eq!(text(&line), "  Network: home");
    assert_eq!(line.spans[0].style, theme::dim());
    assert_eq!(line.spans[1].style, theme::accent());
}

#[test]
fn a_focused_choice_is_reversed() {
    assert_eq!(choice("WPA2", true).spans[0].style, theme::focused_choice());
    assert_eq!(choice("WPA2", false).spans[0].style, Style::default());
    assert_eq!(text(&cycler("WPA2")), "  ◀ WPA2 ▶");
    assert_eq!(text(&error("nope")), "  nope");
}

#[test]
fn the_cursor_sits_on_its_character() {
    let line = text_field("abc", 1, 40);
    assert_eq!(text(&line), "  abc");
    assert_eq!(line.spans[2].style, theme::cursor());
    assert_eq!(line.spans[1].style, Style::default());
}

#[test]
fn a_cursor_past_the_end_is_not_drawn_but_an_empty_field_shows_one() {
    let line = text_field("abc", 3, 40);
    assert!(line.spans.iter().all(|s| s.style == Style::default()));
    let empty = text_field("", 0, 40);
    assert_eq!(text(&empty), "   ");
    assert_eq!(empty.spans[1].style, theme::cursor());
}

#[test]
fn long_text_is_cut_and_the_cursor_kept_inside() {
    // 10 columns wide: 4 characters fit.
    let line = text_field("abcdefgh", 7, 10);
    assert_eq!(text(&line), "  abcd");
    assert_eq!(line.spans[4].style, theme::cursor());
}

#[test]
fn a_dialog_too_narrow_shows_an_empty_cursor() {
    assert_eq!(text(&text_field("abc", 0, 4)), "   ");
}
