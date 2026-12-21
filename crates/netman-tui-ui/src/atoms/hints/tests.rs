use super::*;
use crate::tokens::theme;

fn text(line: &Line) -> String {
    line.spans.iter().map(|s| s.content.as_ref()).collect()
}

#[test]
fn dialog_hints_are_indented_and_spaced() {
    let line = key_hints(&[("Enter", "connect"), ("Esc", "cancel")]);
    assert_eq!(text(&line), "  Enter connect   Esc cancel");
    assert_eq!(line.spans[0].style, theme::accent());
    assert_eq!(line.spans[2].content, "Esc");
}

#[test]
fn the_bar_ends_with_its_tag() {
    let line = hint_bar(&[("q", "Quit"), ("?", "Help")], Some("[DEMO]"));
    assert_eq!(text(&line), "q Quit  ? Help  [DEMO]");
    assert_eq!(line.spans[0].style, theme::key());
    assert_eq!(line.spans[2].style, theme::dim());
    assert_eq!(line.spans.last().unwrap().style, theme::alert());
}

#[test]
fn no_hints_draw_nothing() {
    assert_eq!(text(&key_hints(&[])), "");
    assert_eq!(text(&hint_bar(&[], None)), "");
}
