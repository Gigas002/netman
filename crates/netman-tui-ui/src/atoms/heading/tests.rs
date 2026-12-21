use ratatui::style::Modifier;

use super::*;
use crate::tokens::theme;

#[test]
fn the_rule_runs_to_the_edge() {
    let line = group_rule("VPN", 10, false);
    assert_eq!(line.spans[0].content, " VPN ");
    assert_eq!(line.spans[1].content, "─────");
    assert_eq!(line.spans[0].style.fg, Some(theme::HEADER));
    assert_eq!(
        group_rule("VPN", 10, true).spans[0].style.fg,
        Some(theme::DIM)
    );
}

#[test]
fn a_narrow_list_gets_no_rule() {
    assert_eq!(group_rule("Ethernet", 4, false).spans[1].content, "");
}

#[test]
fn headings_are_indented() {
    assert_eq!(title("Help").spans[0].content, "  Help");
    assert!(
        section("View").spans[0]
            .style
            .add_modifier
            .contains(Modifier::UNDERLINED)
    );
    assert_eq!(
        accent_section("IPv4").spans[0].style.fg,
        Some(theme::ACCENT)
    );
}
