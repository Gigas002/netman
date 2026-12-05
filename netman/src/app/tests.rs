use libnetman::connection::{
    Connection, ConnectionKind, ConnectionProfile, ConnectionStatus, EthernetProfile, Ipv4Profile,
    Ipv6Profile, NmState, VpnProfile, WifiInfo, WifiMode, WifiProfile, WifiSecurity,
};

use super::{
    Action, App, EditorFieldId, ListItem, build_list_items, editor_fields_for, is_inflight_status,
};

fn wifi(ssid: &str, strength: u8, active: bool) -> Connection {
    Connection {
        id: ssid.into(),
        uuid: format!("uuid-{ssid}"),
        kind: ConnectionKind::Wifi(WifiInfo {
            ssid: ssid.into(),
            strength,
            security: WifiSecurity::Wpa2,
            frequency: Some(5180),
            bssid: None,
            mode: WifiMode::Infrastructure,
        }),
        status: if active {
            ConnectionStatus::Active
        } else {
            ConnectionStatus::Inactive
        },
        ip4: None,
        ip6: None,
        device: None,
        saved: true,
    }
}

fn ethernet(id: &str) -> Connection {
    Connection {
        id: id.into(),
        uuid: format!("uuid-{id}"),
        kind: ConnectionKind::Ethernet,
        status: ConnectionStatus::Inactive,
        ip4: None,
        ip6: None,
        device: None,
        saved: true,
    }
}

#[test]
fn build_list_items_groups_by_type() {
    let conns = vec![
        ethernet("eth0"),
        wifi("Home", 90, true),
        wifi("Cafe", 50, false),
    ];
    let items = build_list_items(conns);

    // First section: Wi-Fi header + 2 connections + hidden entry
    assert!(matches!(&items[0], ListItem::Header(h) if h == "Wi-Fi"));
    assert!(items[1].is_connection());
    assert!(items[2].is_connection());
    assert!(matches!(&items[3], ListItem::HiddenWifiConnect));
    // Second section: Ethernet header + 1 connection
    assert!(matches!(&items[4], ListItem::Header(h) if h == "Ethernet"));
    assert!(items[5].is_connection());
    assert_eq!(items.len(), 6);
}

#[test]
fn build_list_items_empty_input_includes_hidden_entry() {
    let items = build_list_items(vec![]);
    assert_eq!(items.len(), 2);
    assert!(matches!(&items[0], ListItem::Header(h) if h == "Wi-Fi"));
    assert!(matches!(&items[1], ListItem::HiddenWifiConnect));
}

#[test]
fn hidden_wifi_entry_is_selectable() {
    let items = build_list_items(vec![]);
    assert!(items[1].is_selectable());
    assert!(!items[1].is_connection());
}

#[test]
fn nm_state_label_connected_global() {
    assert_eq!(NmState::ConnectedGlobal.label(), "Connected");
}

#[test]
fn connection_status_indicator_active() {
    assert_eq!(ConnectionStatus::Active.indicator(), '●');
}

#[test]
fn inflight_status_messages() {
    assert!(is_inflight_status("Activating…"));
    assert!(is_inflight_status("Deactivating…"));
    assert!(!is_inflight_status("Activation failed: no device"));
    assert!(!is_inflight_status("Demo mode — connect not available"));
}

#[test]
fn editor_fields_vary_by_connection_type() {
    let wifi = editor_fields_for(
        &ConnectionProfile::Wifi(WifiProfile {
            ssid: "x".into(),
            security: WifiSecurity::Wpa2,
            psk: String::new(),
            hidden: false,
            autoconnect: true,
            vpn_secondary: None,
            ipv4: Ipv4Profile::default(),
            ipv6: Ipv6Profile::default(),
        }),
        false,
    );
    assert!(wifi.contains(&EditorFieldId::Ssid));
    assert!(!wifi.contains(&EditorFieldId::Mtu));

    let eth = editor_fields_for(
        &ConnectionProfile::Ethernet(EthernetProfile {
            name: "eth".into(),
            autoconnect: true,
            vpn_secondary: None,
            ipv4: Ipv4Profile::default(),
            ipv6: Ipv6Profile::default(),
            mtu: String::new(),
            cloned_mac: String::new(),
        }),
        false,
    );
    assert!(eth.contains(&EditorFieldId::ConnectionName));
    assert!(!eth.contains(&EditorFieldId::Activate));

    let eth_new = editor_fields_for(
        &ConnectionProfile::Ethernet(EthernetProfile {
            name: "eth".into(),
            autoconnect: true,
            vpn_secondary: None,
            ipv4: Ipv4Profile::default(),
            ipv6: Ipv6Profile::default(),
            mtu: String::new(),
            cloned_mac: String::new(),
        }),
        true,
    );
    assert!(eth_new.contains(&EditorFieldId::Activate));

    let vpn = editor_fields_for(
        &ConnectionProfile::Vpn(VpnProfile {
            name: "vpn".into(),
            service_type: "org.freedesktop.NetworkManager.openvpn".into(),
            ..VpnProfile::default()
        }),
        false,
    );
    assert!(vpn.contains(&EditorFieldId::VpnGateway));
    assert!(vpn.contains(&EditorFieldId::VpnPort));
    assert!(vpn.contains(&EditorFieldId::VpnServiceType));
}

#[cfg(feature = "mobile")]
#[test]
fn build_list_items_includes_mobile_section() {
    use libnetman::connection::{AccessTechnology, ModemInfo};

    let conns = vec![Connection {
        id: "LTE".into(),
        uuid: "uuid-lte".into(),
        kind: ConnectionKind::Modem(ModemInfo {
            apn: Some("internet".into()),
            operator_name: Some("Carrier".into()),
            operator_code: None,
            signal_quality: 80,
            access_technology: AccessTechnology::Lte,
            sim_locked: false,
        }),
        status: ConnectionStatus::Inactive,
        ip4: None,
        ip6: None,
        device: Some("wwan0".into()),
        saved: true,
    }];

    let items = build_list_items(conns);
    assert!(
        items
            .iter()
            .any(|i| matches!(i, ListItem::Header(h) if h == "Mobile"))
    );
}

// ── App behavior ──────────────────────────────────────────────────────────────

/// An `App` showing `connections`, as if NetworkManager had returned them.
fn app_with(connections: Vec<Connection>) -> super::App {
    super::App {
        items: build_list_items(connections),
        selected: 0,
        show_detail: true,
        nm_state: NmState::ConnectedGlobal,
        networking_enabled: true,
        wireless_enabled: true,
        demo_mode: false,
        show_help: false,
        status_message: None,
        password_prompt: None,
        hidden_network_prompt: None,
        connection_editor: None,
        add_connection_menu: None,
        vpn_add_menu: None,
        vpn_import_prompt: None,
        delete_confirm_prompt: None,
        scan_pending: None,
        #[cfg(feature = "mobile")]
        pin_unlock_prompt: None,
        nm: None,
        state_watcher: super::StateChangeWaiter::new(None),
    }
}

fn visible(ssid: &str, strength: u8, security: WifiSecurity) -> Connection {
    let mut c = wifi(ssid, strength, false);
    c.uuid = format!("visible:{ssid}");
    c.saved = false;
    if let ConnectionKind::Wifi(w) = &mut c.kind {
        w.security = security;
    }
    c
}

#[test]
fn enter_on_an_owe_network_connects_without_a_password() {
    use ratatui::crossterm::event::{KeyCode, KeyModifiers};
    let mut app = app_with(vec![visible("Enhanced-Open", 70, WifiSecurity::Owe)]);

    let action = app.handle_key(KeyCode::Enter, KeyModifiers::NONE);

    assert!(app.password_prompt.is_none());
    assert!(matches!(
        action,
        super::Action::ConnectUnsaved {
            security: WifiSecurity::Owe,
            password: None,
            ..
        }
    ));
}

#[test]
fn selection_follows_the_connection_when_a_refresh_reorders_the_list() {
    let mut app = app_with(vec![wifi("Strong", 90, false), wifi("Weak", 40, false)]);
    app.selected = 1;
    assert_eq!(app.selected_conn().unwrap().id, "Weak");

    // Signal changed: "Weak" now sorts first.
    app.set_items(build_list_items(vec![
        wifi("Strong", 30, false),
        wifi("Weak", 80, false),
    ]));

    assert_eq!(app.selected_conn().unwrap().id, "Weak");
}

#[test]
fn selection_stays_in_range_when_the_selected_connection_disappears() {
    let mut app = app_with(vec![
        wifi("A", 90, false),
        wifi("B", 80, false),
        wifi("C", 70, false),
    ]);
    app.selected = 3; // the "Connect to hidden…" row
    app.set_items(build_list_items(vec![wifi("A", 90, false)]));
    assert!(app.selected_hidden_wifi());

    app.selected = 0;
    app.set_items(build_list_items(vec![wifi("B", 80, false)]));
    assert_eq!(app.selected_conn().unwrap().id, "B");
}

#[test]
fn scanning_status_clears_when_last_scan_moves() {
    let mut app = app_with(vec![]);
    app.status_message = Some(super::SCANNING.into());
    app.scan_pending = Some(5_000);

    app.note_last_scan(Some(5_000));
    assert_eq!(app.status_message.as_deref(), Some(super::SCANNING));

    app.note_last_scan(Some(9_000));
    assert_eq!(app.status_message, None);
    assert_eq!(app.scan_pending, None);
}

#[test]
fn scanning_status_clears_when_last_scan_is_unavailable() {
    let mut app = app_with(vec![]);
    app.status_message = Some(super::SCANNING.into());
    app.scan_pending = Some(-1);

    app.note_last_scan(None);

    assert_eq!(app.status_message, None);
}

#[test]
fn auto_scan_only_with_nm_and_wifi_on() {
    let mut app = app_with(vec![]);
    assert!(app.wants_auto_scan());
    app.wireless_enabled = false;
    assert!(!app.wants_auto_scan());
    app.wireless_enabled = true;
    app.networking_enabled = false;
    assert!(!app.wants_auto_scan());
    app.networking_enabled = true;
    app.demo_mode = true;
    assert!(!app.wants_auto_scan());
}

#[test]
fn auto_scan_timer_follows_settings() {
    let mut settings = crate::settings::Settings::default();
    assert!(settings.auto_scan);
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .unwrap();
    let _guard = runtime.enter();
    assert_eq!(
        super::auto_scan_timer(&settings).map(|t| t.period()),
        Some(std::time::Duration::from_secs(30))
    );
    settings.scan_interval = 0;
    assert!(super::auto_scan_timer(&settings).is_none());
    settings.scan_interval = 30;
    settings.auto_scan = false;
    assert!(super::auto_scan_timer(&settings).is_none());
}

#[test]
fn pasted_text_loses_newlines_and_control_characters() {
    use ratatui::crossterm::event::{KeyCode, KeyModifiers};
    let mut app = app_with(vec![visible("Cafe", 70, WifiSecurity::Wpa2)]);
    app.handle_key(KeyCode::Enter, KeyModifiers::NONE);
    assert!(app.password_prompt.is_some());

    app.handle_paste("hunter2\r\n");

    assert_eq!(
        app.password_prompt.as_ref().unwrap().input.text(),
        "hunter2"
    );
}

#[test]
fn vpn_menu_without_plugins_says_so() {
    let mut app = app_with(vec![]);
    app.demo_mode = false;

    app.open_vpn_add_menu_with(Vec::new());

    assert!(app.vpn_add_menu.is_none());
    assert_eq!(
        app.status_message.as_deref(),
        Some("No VPN plugins installed.")
    );
}

#[test]
fn vpn_menu_in_demo_mode_offers_a_sample_plugin() {
    let mut app = app_with(vec![]);
    app.demo_mode = true;

    app.open_vpn_add_menu_with(Vec::new());

    assert_eq!(app.vpn_add_menu.unwrap().plugins.len(), 1);
}

fn hidden_prompt_app() -> App {
    let mut app = app_with(vec![]);
    app.hidden_network_prompt = Some(crate::app::HiddenNetworkPrompt::new());
    app
}

fn type_text(app: &mut App, text: &str) {
    use ratatui::crossterm::event::{KeyCode, KeyModifiers};
    for c in text.chars() {
        app.handle_key(KeyCode::Char(c), KeyModifiers::NONE);
    }
}

fn press(app: &mut App, code: ratatui::crossterm::event::KeyCode) -> Action {
    app.handle_key(code, ratatui::crossterm::event::KeyModifiers::NONE)
}

#[test]
fn hidden_network_defaults_to_wpa2_with_a_password() {
    use ratatui::crossterm::event::KeyCode;
    let mut app = hidden_prompt_app();
    type_text(&mut app, "Attic");
    press(&mut app, KeyCode::Tab); // security
    press(&mut app, KeyCode::Tab); // password
    type_text(&mut app, "hunter22");

    match press(&mut app, KeyCode::Enter) {
        Action::ConnectUnsaved {
            ssid,
            security,
            password,
            hidden,
        } => {
            assert_eq!(ssid, "Attic");
            assert_eq!(security, WifiSecurity::Wpa2);
            assert_eq!(password.as_deref(), Some("hunter22"));
            assert!(hidden);
        }
        _ => panic!("expected a connect action"),
    }
}

#[test]
fn hidden_network_can_be_wpa3_only() {
    use ratatui::crossterm::event::KeyCode;
    let mut app = hidden_prompt_app();
    type_text(&mut app, "Attic");
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Right); // WPA3
    press(&mut app, KeyCode::Tab);
    type_text(&mut app, "hunter22");

    assert!(matches!(
        press(&mut app, KeyCode::Enter),
        Action::ConnectUnsaved {
            security: WifiSecurity::Wpa3,
            ..
        }
    ));
}

#[test]
fn hidden_owe_network_skips_the_password() {
    use ratatui::crossterm::event::KeyCode;
    let mut app = hidden_prompt_app();
    type_text(&mut app, "Attic");
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Left); // wraps to OWE
    assert_eq!(
        app.hidden_network_prompt.as_ref().unwrap().security,
        WifiSecurity::Owe
    );
    // Tab goes back to the SSID: there is no password field to visit.
    press(&mut app, KeyCode::Tab);
    assert_eq!(
        app.hidden_network_prompt.as_ref().unwrap().focused,
        crate::app::HiddenPromptField::Ssid
    );

    assert!(matches!(
        press(&mut app, KeyCode::Enter),
        Action::ConnectUnsaved {
            security: WifiSecurity::Owe,
            password: None,
            ..
        }
    ));
}

#[test]
fn hidden_wpa2_without_a_password_is_refused() {
    use ratatui::crossterm::event::KeyCode;
    let mut app = hidden_prompt_app();
    type_text(&mut app, "Attic");

    assert!(matches!(press(&mut app, KeyCode::Enter), Action::Continue));

    let prompt = app.hidden_network_prompt.as_ref().unwrap();
    assert!(
        prompt
            .error
            .as_deref()
            .unwrap()
            .contains("needs a password")
    );
    assert_eq!(prompt.focused, crate::app::HiddenPromptField::Password);
}

// ── Actions through the Network port ─────────────────────────────────────────

use crate::testing::{FakeNetwork, block_on};

/// An app on `fake`, showing its connections, refreshed from it once.
fn live(fake: &FakeNetwork) -> App {
    let mut app = app_with(fake.0.lock().unwrap().connections.clone());
    app.nm = Some(Box::new(fake.clone()));
    block_on(app.refresh()).unwrap();
    app
}

/// Moves the cursor down onto the connection named `id`.
fn select(app: &mut App, id: &str) {
    for _ in 0..app.items.len() {
        if app.selected_conn().is_some_and(|c| c.id == id) {
            return;
        }
        press(app, ratatui::crossterm::event::KeyCode::Down);
    }
    panic!("{id} is not in the list");
}

fn run(app: &mut App, keys: &[ratatui::crossterm::event::KeyCode]) {
    for key in keys {
        let action = press(app, *key);
        block_on(app.perform(action));
    }
}

#[test]
fn a_refresh_reads_the_network() {
    let fake = FakeNetwork::default();
    {
        let mut state = fake.0.lock().unwrap();
        state.nm_state = NmState::Disconnected;
        state.wireless = false;
        state.connections = vec![wifi("Home", 80, false)];
    }
    let app = live(&fake);
    assert_eq!(app.nm_state, NmState::Disconnected);
    assert!(!app.wireless_enabled);
    assert_eq!(app.selected_conn().unwrap().id, "Home");
    assert!(fake.calls().is_empty(), "a refresh changes nothing");
}

#[test]
fn enter_and_d_activate_and_deactivate_the_selection() {
    use ratatui::crossterm::event::KeyCode;
    let fake = FakeNetwork::default();
    fake.0.lock().unwrap().connections = vec![ethernet("Wired"), wifi("Home", 80, true)];
    let mut app = live(&fake);

    select(&mut app, "Wired");
    run(&mut app, &[KeyCode::Enter]);
    select(&mut app, "Home");
    run(&mut app, &[KeyCode::Char('d')]);

    assert_eq!(
        fake.calls(),
        ["activate uuid-Wired", "deactivate uuid-Home"]
    );
}

#[test]
fn toggling_wifi_asks_the_network_and_says_so() {
    use ratatui::crossterm::event::KeyCode;
    let fake = FakeNetwork::default();
    let mut app = live(&fake);

    run(&mut app, &[KeyCode::Char('w')]);

    assert_eq!(fake.calls(), ["wireless false"]);
    assert!(!app.wireless_enabled);
    assert_eq!(app.status_message.as_deref(), Some("Wi-Fi disabled."));
}

#[test]
fn a_refused_toggle_reports_the_error() {
    use ratatui::crossterm::event::KeyCode;
    let fake = FakeNetwork::default();
    fake.0.lock().unwrap().refuse = Some("not allowed".into());
    let mut app = live(&fake);

    run(&mut app, &[KeyCode::Char('n')]);

    assert!(app.networking_enabled, "unchanged when refused");
    assert_eq!(
        app.status_message.as_deref(),
        Some("Toggle failed: operation failed: not allowed")
    );
}

#[test]
fn a_scan_waits_for_last_scan_to_move() {
    use ratatui::crossterm::event::KeyCode;
    let fake = FakeNetwork::default();
    let mut app = live(&fake);

    run(&mut app, &[KeyCode::Char('r')]);
    assert_eq!(fake.calls(), ["scan"]);
    assert_eq!(app.scan_pending, Some(100));

    fake.0.lock().unwrap().last_scan = 200;
    block_on(app.refresh()).unwrap();
    assert_eq!(app.scan_pending, None);
}

#[test]
fn deleting_asks_first_then_deletes() {
    use ratatui::crossterm::event::KeyCode;
    let fake = FakeNetwork::default();
    fake.0.lock().unwrap().connections = vec![ethernet("Wired")];
    let mut app = live(&fake);
    select(&mut app, "Wired");
    let uuid = app.selected_conn().unwrap().uuid.clone();

    run(&mut app, &[KeyCode::Char('D')]);
    assert!(fake.calls().is_empty(), "nothing before the confirmation");
    run(&mut app, &[KeyCode::Enter]);

    assert_eq!(fake.calls(), [format!("delete {uuid}")]);
    assert!(app.delete_confirm_prompt.is_none());
}

#[test]
fn editing_reads_the_profile_and_saves_it_back() {
    use ratatui::crossterm::event::KeyCode;
    let fake = FakeNetwork::default();
    {
        let mut state = fake.0.lock().unwrap();
        state.connections = vec![ethernet("Wired")];
        state.profile = Some(ConnectionProfile::Ethernet(EthernetProfile {
            name: "Wired".into(),
            autoconnect: true,
            vpn_secondary: None,
            ipv4: Ipv4Profile::default(),
            ipv6: Ipv6Profile::default(),
            mtu: String::new(),
            cloned_mac: String::new(),
        }));
    }
    let mut app = live(&fake);
    select(&mut app, "Wired");
    let uuid = app.selected_conn().unwrap().uuid.clone();

    run(&mut app, &[KeyCode::Char('e')]);
    assert!(app.connection_editor.is_some());
    run(&mut app, &[KeyCode::Enter]);

    assert_eq!(fake.calls(), [format!("update {uuid}")]);
}

#[test]
fn an_unreadable_profile_is_reported() {
    use ratatui::crossterm::event::KeyCode;
    let fake = FakeNetwork::default();
    fake.0.lock().unwrap().connections = vec![ethernet("Wired")];
    let mut app = live(&fake);
    select(&mut app, "Wired");

    run(&mut app, &[KeyCode::Char('e')]);

    assert!(app.connection_editor.is_none());
    assert!(
        app.status_message
            .as_deref()
            .unwrap_or("")
            .contains("connection not found"),
        "{:?}",
        app.status_message
    );
}
