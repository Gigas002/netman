use netman_core::vpn_plugins::VpnPluginInfo;

use super::props;
use crate::screens::connections::VpnAddMenu;

#[test]
fn plugins_come_before_the_import_entry() {
    let menu = VpnAddMenu {
        plugins: vec![VpnPluginInfo {
            name: "wireguard".into(),
            service_type: "org.freedesktop.NetworkManager.wireguard".into(),
            label: "WireGuard".into(),
        }],
        selected: 1,
    };
    let menu = props(&menu);
    assert_eq!(
        menu.entries,
        ["Configure WireGuard…", "[ Import from file… ]"]
    );
    assert_eq!(menu.selected, 1);
}
