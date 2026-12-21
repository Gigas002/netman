use ratatui::layout::Rect;

use super::{Overlay, build};
use crate::screens::connections::{ConnectionsScreen, DeleteConfirmPrompt, PasswordPrompt};

const SCREEN: Rect = Rect::new(0, 0, 80, 24);

#[test]
fn the_demo_shows_its_tag_and_the_details() {
    let screen = ConnectionsScreen::demo(true);
    let vm = build(&screen, SCREEN);
    let hints: String = vm.hints.spans.iter().map(|s| s.content.as_ref()).collect();
    assert!(hints.ends_with("[DEMO]"), "{hints}");
    assert!(vm.detail.is_some());
    assert!(vm.overlays.is_empty());
    assert!(!vm.help);
}

#[test]
fn the_details_go_when_hidden() {
    let screen = ConnectionsScreen::live(false);
    assert!(build(&screen, SCREEN).detail.is_none());
}

#[test]
fn dialogs_stack_in_a_fixed_order() {
    let mut screen = ConnectionsScreen::live(true);
    screen.delete_confirm_prompt = Some(DeleteConfirmPrompt::new("u".into(), "Home".into()));
    screen.password_prompt = Some(PasswordPrompt::new(
        "Cafe".into(),
        netman_core::connection::WifiSecurity::Wpa2,
    ));
    let titles: Vec<String> = build(&screen, SCREEN)
        .overlays
        .iter()
        .map(|o| match o {
            Overlay::Dialog(d) => d.title.clone(),
            Overlay::Menu(m) => m.title.to_owned(),
        })
        .collect();
    assert_eq!(titles, ["Connect to Wi-Fi", "Confirm delete"]);
}
