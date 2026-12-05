use super::props;
use crate::screens::connections::AddConnectionMenu;

#[test]
fn every_kind_is_an_entry() {
    let menu = props(&AddConnectionMenu::new());
    assert_eq!(menu.entries, ["Wi-Fi", "Ethernet", "VPN"]);
    assert_eq!(menu.selected, 0);
}
