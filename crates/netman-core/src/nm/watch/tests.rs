use super::*;

#[test]
fn active_connection_signals_are_active_state_changes() {
    assert_eq!(
        classify_signal(
            "org.freedesktop.NetworkManager.Connection.Active",
            "StateChanged",
        ),
        Some(NetworkEvent::ActiveStateChanged)
    );
    assert_eq!(
        classify_signal(
            "org.freedesktop.NetworkManager.VPN.Connection",
            "VpnStateChanged",
        ),
        Some(NetworkEvent::ActiveStateChanged)
    );
    assert_eq!(
        classify_properties_changed(
            "org.freedesktop.NetworkManager.Connection.Active",
            ["Ip4Config", "State"],
        ),
        Some(NetworkEvent::ActiveStateChanged)
    );
    assert_eq!(
        classify_properties_changed(
            "org.freedesktop.NetworkManager.Connection.Active",
            ["Ip4Config"],
        ),
        Some(NetworkEvent::Changed)
    );
}

#[test]
fn relevant_nm_signals_and_properties_trigger_changed() {
    for (iface, member) in [
        ("org.freedesktop.NetworkManager", "StateChanged"),
        ("org.freedesktop.NetworkManager", "DeviceAdded"),
        ("org.freedesktop.NetworkManager", "DeviceRemoved"),
        ("org.freedesktop.NetworkManager.Settings", "NewConnection"),
        (
            "org.freedesktop.NetworkManager.Settings",
            "ConnectionRemoved",
        ),
        (
            "org.freedesktop.NetworkManager.Settings.Connection",
            "Updated",
        ),
        (
            "org.freedesktop.NetworkManager.Settings.Connection",
            "Removed",
        ),
        ("org.freedesktop.NetworkManager.Device", "StateChanged"),
        (
            "org.freedesktop.NetworkManager.Device.Wireless",
            "AccessPointAdded",
        ),
        (
            "org.freedesktop.NetworkManager.Device.Wireless",
            "AccessPointRemoved",
        ),
    ] {
        assert_eq!(
            classify_signal(iface, member),
            Some(NetworkEvent::Changed),
            "expected Changed for {iface}.{member}"
        );
    }

    for (iface, prop) in [
        ("org.freedesktop.NetworkManager", "WirelessEnabled"),
        ("org.freedesktop.NetworkManager", "NetworkingEnabled"),
        ("org.freedesktop.NetworkManager", "ActiveConnections"),
        ("org.freedesktop.NetworkManager", "State"),
        ("org.freedesktop.NetworkManager.Settings", "Connections"),
        ("org.freedesktop.NetworkManager.Device", "State"),
        ("org.freedesktop.NetworkManager.Device.Wireless", "LastScan"),
        ("org.freedesktop.NetworkManager.AccessPoint", "Strength"),
        ("org.freedesktop.NetworkManager.AccessPoint", "Ssid"),
        ("org.freedesktop.NetworkManager.IP4Config", "AddressData"),
        ("org.freedesktop.NetworkManager.IP4Config", "NameserverData"),
        ("org.freedesktop.NetworkManager.IP6Config", "Nameservers"),
    ] {
        assert_eq!(
            classify_properties_changed(iface, [prop]),
            Some(NetworkEvent::Changed),
            "expected Changed for {iface}.{prop}"
        );
    }
}

#[test]
fn noisy_and_unrelated_signals_are_ignored() {
    assert_eq!(
        classify_properties_changed("org.freedesktop.NetworkManager.AccessPoint", ["LastSeen"]),
        None
    );
    assert_eq!(
        classify_properties_changed(
            "org.freedesktop.NetworkManager.Device.Wireless",
            ["Bitrate"],
        ),
        None
    );
    assert_eq!(
        classify_properties_changed(
            "org.freedesktop.NetworkManager.Device.Statistics",
            ["TxBytes", "RxBytes"],
        ),
        None
    );
    assert_eq!(
        classify_properties_changed(
            "org.freedesktop.NetworkManager.IP4Config",
            ["RouteData", "Domains"],
        ),
        None
    );
    assert_eq!(
        classify_properties_changed("org.freedesktop.NetworkManager", ["Metered"]),
        None
    );
    assert_eq!(
        classify_signal("org.freedesktop.NetworkManager", "PropertiesChanged"),
        None,
        "legacy NM PropertiesChanged signal is ignored in favour of org.freedesktop.DBus.Properties"
    );
}

#[test]
fn name_owner_changed_matches_only_network_manager() {
    let nm_msg = zbus::Message::signal(
        "/org/freedesktop/DBus",
        "org.freedesktop.DBus",
        "NameOwnerChanged",
    )
    .build(&("org.freedesktop.NetworkManager", ":1.1", ":1.2"))
    .unwrap();
    assert_eq!(classify_message(&nm_msg), Some(NetworkEvent::Changed));

    let other_msg = zbus::Message::signal(
        "/org/freedesktop/DBus",
        "org.freedesktop.DBus",
        "NameOwnerChanged",
    )
    .build(&("org.freedesktop.Other", ":1.1", ":1.2"))
    .unwrap();
    assert_eq!(classify_message(&other_msg), None);
}

#[test]
fn properties_changed_checks_both_changed_and_invalidated_properties() {
    let empty: HashMap<&str, Variant<'_>> = HashMap::new();
    let msg = zbus::Message::signal(
        "/org/freedesktop/NetworkManager/Devices/1",
        "org.freedesktop.DBus.Properties",
        "PropertiesChanged",
    )
    .build(&(
        "org.freedesktop.NetworkManager.Device.Wireless",
        empty,
        vec!["LastScan"],
    ))
    .unwrap();
    assert_eq!(classify_message(&msg), Some(NetworkEvent::Changed));
}

#[cfg(feature = "mobile")]
#[test]
fn mobile_modem_signals_trigger_changed() {
    assert_eq!(
        classify_signal("org.freedesktop.DBus.ObjectManager", "InterfacesAdded"),
        Some(NetworkEvent::Changed)
    );
    for (iface, prop) in [
        ("org.freedesktop.NetworkManager.Device.Modem", "Apn"),
        ("org.freedesktop.ModemManager1.Modem", "SignalQuality"),
        ("org.freedesktop.ModemManager1.Modem", "UnlockRequired"),
        (
            "org.freedesktop.ModemManager1.Modem.Modem3gpp",
            "OperatorName",
        ),
    ] {
        assert_eq!(
            classify_properties_changed(iface, [prop]),
            Some(NetworkEvent::Changed),
            "expected Changed for {iface}.{prop}"
        );
    }
}
