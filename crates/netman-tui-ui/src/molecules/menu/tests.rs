use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::widgets::Widget;

use super::*;

fn menu() -> Menu<'static> {
    Menu {
        title: "Add",
        prompt: "Choose:",
        entries: vec!["One".into(), "Two".into()],
        selected: 1,
        hints: &[&[("Enter", "select")], &[("Esc", "cancel")]],
        width: 30,
    }
}

fn text(line: &Line) -> String {
    line.spans.iter().map(|s| s.content.as_ref()).collect()
}

#[test]
fn the_focus_is_on_the_selected_entry() {
    let lines: Vec<String> = menu().lines().iter().map(text).collect();
    assert_eq!(
        lines,
        [
            "",
            "  Choose:",
            "",
            "    One",
            "  > Two",
            "",
            "  Enter select",
            "  Esc cancel",
        ]
    );
}

#[test]
fn it_is_as_tall_as_its_entries_and_nine_lines() {
    let mut buf = Buffer::empty(Rect::new(0, 0, 40, 20));
    menu().render(buf.area, &mut buf);
    // 11 lines high, centred: rows 4 to 14.
    assert_eq!(buf[(5, 4)].symbol(), "┌");
    assert_eq!(buf[(5, 14)].symbol(), "└");
}
