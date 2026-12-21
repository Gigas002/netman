use ratatui::style::Style;

use super::*;
use crate::tokens::theme;

#[test]
fn the_focused_entry_is_marked() {
    let line = menu_entry("Wi-Fi", true);
    assert_eq!(line.spans[0].content, "  > Wi-Fi");
    assert_eq!(line.spans[0].style, theme::focused_entry());
    let line = menu_entry("VPN", false);
    assert_eq!(line.spans[0].content, "    VPN");
    assert_eq!(line.spans[0].style, Style::default());
}
