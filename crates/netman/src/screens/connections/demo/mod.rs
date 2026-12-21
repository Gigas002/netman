// SPDX-License-Identifier: GPL-3.0-only

//! The demo's sample data.

use netman_core::connection::{Connection, ConnectionStatus};

use super::{ListItem, build_list_items};

pub(super) fn demo_vpn_plugins() -> Vec<netman_core::vpn_plugins::VpnPluginInfo> {
    vec![netman_core::vpn_plugins::VpnPluginInfo {
        name: "openvpn".into(),
        service_type: "org.freedesktop.NetworkManager.openvpn".into(),
        label: "OpenVPN".into(),
    }]
}

pub(super) fn demo_connections() -> Vec<ListItem> {
    use netman_core::connection::{
        ConnectionKind, Ip4Config, Ip6Config, VpnInfo, WifiInfo, WifiMode, WifiSecurity,
    };

    let demo: Vec<Connection> = vec![
        Connection {
            id: "Home Network".into(),
            uuid: "11111111-0000-0000-0000-000000000001".into(),
            kind: ConnectionKind::Wifi(WifiInfo {
                ssid: "Home Network".into(),
                strength: 87,
                security: WifiSecurity::Wpa3,
                frequency: Some(5180),
                bssid: Some("aa:bb:cc:dd:ee:ff".into()),
                mode: WifiMode::Infrastructure,
            }),
            status: ConnectionStatus::Active,
            ip4: Some(Ip4Config {
                address: "192.168.1.100/24".into(),
                gateway: Some("192.168.1.1".into()),
                nameservers: vec!["1.1.1.1".into(), "8.8.8.8".into()],
            }),
            ip6: Some(Ip6Config {
                address: "2001:db8::100/64".into(),
                gateway: Some("fe80::1".into()),
                nameservers: vec!["2001:4860:4860::8888".into()],
            }),
            device: Some("wlan0".into()),
            saved: true,
        },
        Connection {
            id: "Neighbour WiFi".into(),
            uuid: "11111111-0000-0000-0000-000000000002".into(),
            kind: ConnectionKind::Wifi(WifiInfo {
                ssid: "Neighbour WiFi".into(),
                strength: 42,
                security: WifiSecurity::Wpa2,
                frequency: Some(2437),
                bssid: Some("11:22:33:44:55:66".into()),
                mode: WifiMode::Infrastructure,
            }),
            status: ConnectionStatus::Inactive,
            ip4: None,
            ip6: None,
            device: None,
            saved: true,
        },
        Connection {
            id: "CoffeeShop".into(),
            uuid: "11111111-0000-0000-0000-000000000003".into(),
            kind: ConnectionKind::Wifi(WifiInfo {
                ssid: "CoffeeShop".into(),
                strength: 61,
                security: WifiSecurity::None,
                frequency: Some(5240),
                bssid: None,
                mode: WifiMode::Infrastructure,
            }),
            status: ConnectionStatus::Inactive,
            ip4: None,
            ip6: None,
            device: None,
            saved: true,
        },
        Connection {
            id: "GuestWiFi".into(),
            uuid: "visible:GuestWiFi".into(),
            kind: ConnectionKind::Wifi(WifiInfo {
                ssid: "GuestWiFi".into(),
                strength: 38,
                security: WifiSecurity::Wpa2,
                frequency: Some(2462),
                bssid: Some("99:88:77:66:55:44".into()),
                mode: WifiMode::Infrastructure,
            }),
            status: ConnectionStatus::Inactive,
            ip4: None,
            ip6: None,
            device: None,
            saved: false,
        },
        Connection {
            id: "Wired Connection 1".into(),
            uuid: "22222222-0000-0000-0000-000000000001".into(),
            kind: ConnectionKind::Ethernet,
            status: ConnectionStatus::Inactive,
            ip4: None,
            ip6: None,
            device: Some("eth0".into()),
            saved: true,
        },
        Connection {
            id: "Work VPN".into(),
            uuid: "33333333-0000-0000-0000-000000000001".into(),
            kind: ConnectionKind::Vpn(VpnInfo {
                service_type: "org.freedesktop.NetworkManager.openvpn".into(),
            }),
            status: ConnectionStatus::Inactive,
            ip4: None,
            ip6: None,
            device: None,
            saved: true,
        },
        #[cfg(feature = "mobile")]
        Connection {
            id: "Mobile Broadband".into(),
            uuid: "44444444-0000-0000-0000-000000000001".into(),
            kind: ConnectionKind::Modem(netman_core::connection::ModemInfo {
                apn: Some("internet".into()),
                operator_name: Some("Demo Mobile".into()),
                operator_code: Some("00101".into()),
                signal_quality: 78,
                access_technology: netman_core::connection::AccessTechnology::Lte,
                sim_locked: false,
            }),
            status: ConnectionStatus::Inactive,
            ip4: None,
            ip6: None,
            device: Some("wwan0".into()),
            saved: true,
        },
    ];

    build_list_items(demo)
}
