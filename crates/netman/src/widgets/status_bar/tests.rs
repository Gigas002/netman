use netman_core::connection::NmState;

use super::props;
use crate::screens::connections::ConnectionsScreen;

fn text(screen: &ConnectionsScreen) -> String {
    props(screen)
        .spans
        .iter()
        .map(|s| s.content.as_ref())
        .collect()
}

#[test]
fn a_message_replaces_the_state() {
    let mut screen = ConnectionsScreen::live(true);
    screen.status_message = Some("Scanning…".into());
    assert_eq!(text(&screen), " Scanning…");
}

#[test]
fn the_state_and_switched_off_radios_show() {
    let mut screen = ConnectionsScreen::live(true);
    screen.nm_state = NmState::Disconnected;
    screen.networking_enabled = false;
    screen.wireless_enabled = false;
    let shown = text(&screen);
    assert!(shown.starts_with(" ○ "), "{shown}");
    assert!(shown.contains("Net: off"));
    assert!(shown.ends_with("Wi-Fi: off"));
}
