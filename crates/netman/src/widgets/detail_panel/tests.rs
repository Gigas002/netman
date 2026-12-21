use super::props;
use crate::screens::connections::ConnectionsScreen;

fn text(screen: &ConnectionsScreen) -> String {
    props(screen)
        .lines
        .iter()
        .map(|l| {
            l.spans
                .iter()
                .map(|s| s.content.as_ref())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn nothing_selected_says_so() {
    let mut screen = ConnectionsScreen::live(true);
    screen.items.clear();
    assert_eq!(text(&screen), "  No connection selected");
}

#[test]
fn a_selected_connection_shows_its_fields() {
    let screen = ConnectionsScreen::demo(true);
    let shown = text(&screen);
    assert!(shown.contains("  Type        Wi-Fi"), "{shown}");
    assert!(shown.contains("  Status: "), "{shown}");
}
