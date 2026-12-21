use ratatui::{Terminal, backend::TestBackend};

use super::draw;
use crate::screens::connections::{ConnectionsScreen, view_model};

fn screen_text(screen: &ConnectionsScreen, width: u16, height: u16) -> Vec<String> {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal
        .draw(|frame| draw(frame, &view_model::build(screen, frame.area())))
        .unwrap();
    let buf = terminal.backend().buffer();
    (0..height)
        .map(|y| (0..width).map(|x| buf[(x, y)].symbol()).collect())
        .collect()
}

#[test]
fn the_list_and_the_details_sit_side_by_side() {
    let rows = screen_text(&ConnectionsScreen::demo(true), 100, 20);
    assert!(rows[0].contains("netman — NetworkManager"), "{}", rows[0]);
    assert!(rows[0].contains("Details"), "{}", rows[0]);
    assert!(rows[18].contains("Demo mode"), "{}", rows[18]);
    assert!(rows[19].starts_with("↑↓/jk Navigate"), "{}", rows[19]);
}

#[test]
fn the_help_covers_the_screen() {
    let mut screen = ConnectionsScreen::demo(true);
    screen.show_help = true;
    let text = screen_text(&screen, 80, 40).concat();
    assert!(text.contains("netman — Help"));
    assert!(text.contains("Force quit"));
}

#[test]
fn tiny_terminals_draw_without_panicking() {
    let mut screen = ConnectionsScreen::demo(true);
    screen.show_help = true;
    screen.open_add_connection_menu();
    for (w, h) in [(0, 0), (1, 1), (10, 3), (20, 8)] {
        screen_text(&screen, w, h);
    }
}
