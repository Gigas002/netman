use super::{Row, props};
use crate::screens::connections::ConnectionsScreen;

#[test]
fn groups_and_entries_follow_the_list() {
    let screen = ConnectionsScreen::demo(true);
    let list = props(&screen);
    assert_eq!(list.rows.len(), screen.items.len());
    assert!(matches!(&list.rows[0], Row::Group { name, switched_off: false } if name == "Wi-Fi"));
    assert_eq!(list.selected, Some(1));
    assert_eq!(list.title, " netman — NetworkManager ");
}

#[test]
fn switched_off_radios_dim_the_group_and_the_border() {
    let mut screen = ConnectionsScreen::demo(true);
    screen.wireless_enabled = false;
    screen.networking_enabled = false;
    let list = props(&screen);
    assert!(
        matches!(&list.rows[0], Row::Group { name, switched_off: true } if name == "Wi-Fi (disabled)")
    );
    assert!(!list.networking);
    assert_eq!(list.title, " netman — NetworkManager (networking off) ");
}
