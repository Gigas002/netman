use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::widgets::Widget;

use super::*;

const HELP: Help = Help {
    heading: "app — Help",
    sections: &[
        ("Move", &[("j", "Down"), ("k", "Up")]),
        ("Quit", &[("q", "Quit")]),
    ],
};

fn text(line: &Line) -> String {
    line.spans.iter().map(|s| s.content.as_ref()).collect()
}

#[test]
fn sections_are_separated_and_keys_aligned() {
    let lines: Vec<String> = HELP.lines().iter().map(text).collect();
    assert_eq!(
        lines,
        [
            "  app — Help",
            "",
            "  Move",
            "  j           Down",
            "  k           Up",
            "",
            "  Quit",
            "  q           Quit",
        ]
    );
}

#[test]
fn it_fits_its_lines_when_it_can() {
    let mut buf = Buffer::empty(Rect::new(0, 0, 60, 14));
    HELP.render(buf.area, &mut buf);
    // 8 lines and 2 borders, centred: rows 2 to 11.
    assert_eq!(buf[(4, 2)].symbol(), "┌");
    assert_eq!(buf[(4, 11)].symbol(), "└");
}
