use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::Widget;

use super::*;
use crate::tokens::theme;

fn row(buf: &Buffer, y: u16) -> String {
    (0..buf.area.width).map(|x| buf[(x, y)].symbol()).collect()
}

#[test]
fn it_sits_in_the_middle() {
    let dialog = Dialog::new("Hi", 20, 6, vec![]);
    assert_eq!(
        dialog.area(Rect::new(0, 0, 80, 24)),
        Rect::new(30, 9, 20, 6)
    );
}

#[test]
fn it_leaves_room_around_it_on_a_small_screen() {
    let mut dialog = Dialog::new("Hi", 50, 30, vec![]);
    assert_eq!(dialog.area(Rect::new(0, 0, 40, 12)), Rect::new(2, 2, 36, 8));
    dialog.margin = 2;
    assert_eq!(
        dialog.area(Rect::new(0, 0, 40, 12)),
        Rect::new(2, 1, 36, 10)
    );
    assert_eq!(dialog.area(Rect::new(0, 0, 2, 2)).width, 0);
}

#[test]
fn it_clears_what_is_under_it_and_draws_its_lines() {
    let mut buf = Buffer::empty(Rect::new(0, 0, 24, 9));
    for y in 0..9 {
        buf.set_string(0, y, "x".repeat(24), ratatui::style::Style::default());
    }
    let mut dialog = Dialog::new("Sure?", 20, 5, vec![Line::raw("  Yes")]);
    dialog.tone = Tone::Warn;
    dialog.render(buf.area, &mut buf);
    assert_eq!(row(&buf, 1), "x".repeat(24));
    assert_eq!(row(&buf, 2), "xx┌ Sure? ───────────┐xx");
    assert_eq!(row(&buf, 3), "xx│  Yes             │xx");
    assert_eq!(row(&buf, 4), "xx│                  │xx");
    assert_eq!(buf[(2, 2)].fg, theme::WARN);
}
