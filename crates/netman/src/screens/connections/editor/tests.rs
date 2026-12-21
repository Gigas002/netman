use super::{EditorFieldId, editor_fields_for};
use netman_core::connection::{
    ConnectionProfile, Ipv4Profile, Ipv6Profile, WifiProfile, WifiSecurity,
};

#[test]
fn wifi_editor_has_expected_fields() {
    let profile = ConnectionProfile::Wifi(WifiProfile {
        ssid: "x".into(),
        security: WifiSecurity::Wpa2,
        psk: String::new(),
        hidden: false,
        autoconnect: true,
        vpn_secondary: None,
        ipv4: Ipv4Profile::default(),
        ipv6: Ipv6Profile::default(),
    });
    let fields = editor_fields_for(&profile, false);
    assert!(fields.contains(&EditorFieldId::Ssid));
    assert!(fields.contains(&EditorFieldId::IpMethod));
    assert!(fields.contains(&EditorFieldId::Ip6Method));
    assert!(fields.contains(&EditorFieldId::Autoconnect));
}
