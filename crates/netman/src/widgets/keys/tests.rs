use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::widgets::Widget;

use super::{HELP, hint_bar};

fn help_text(width: u16, height: u16) -> String {
    let mut buf = Buffer::empty(Rect::new(0, 0, width, height));
    HELP.render(buf.area, &mut buf);
    buf.content().iter().map(|cell| cell.symbol()).collect()
}

#[test]
fn help_overlay_shows_every_line_on_a_normal_terminal() {
    // The last section was cut off by a fixed 20-row box.
    assert!(help_text(80, 40).contains("Force quit"));
}

#[test]
fn help_overlay_fits_a_tiny_terminal() {
    for (w, h) in [(10, 3), (20, 10), (1, 1), (0, 0)] {
        help_text(w, h);
    }
}

#[test]
fn the_demo_tag_ends_the_bar() {
    let tag = |demo| hint_bar(demo).spans.last().unwrap().content.to_string();
    assert_eq!(tag(true), "[DEMO]");
    assert_eq!(tag(false), "Quit");
}
