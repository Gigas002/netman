// SPDX-License-Identifier: GPL-3.0-only

//! The connection editor: its fields, what they show, and how typed text goes back into
//! the profile.

use netman_core::connection::{
    Connection, ConnectionKind, ConnectionProfile, EthernetProfile, Ipv4Profile, Ipv6Profile,
    VpnProfile, WifiProfile, WifiSecurity,
};

use super::{NewConnectionKind, TextInput};

#[cfg(test)]
mod tests;

/// Identifies one editable field in the connection editor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EditorFieldId {
    /// Wi-Fi: the network name.
    Ssid,
    /// Wi-Fi: the security mode.
    Security,
    /// Wi-Fi: the pre-shared key.
    Password,
    /// Wi-Fi: whether the network hides its name.
    Hidden,
    /// Whether NetworkManager connects on its own.
    Autoconnect,
    /// The VPN brought up with this connection.
    VpnSecondary,
    /// IPv4: how the address is obtained.
    IpMethod,
    /// IPv4: the address.
    IpAddress,
    /// IPv4: the prefix length.
    Prefix,
    /// IPv4: the gateway.
    Gateway,
    /// IPv4: the DNS servers.
    Dns,
    /// IPv6: how the address is obtained.
    Ip6Method,
    /// IPv6: the address.
    Ip6Address,
    /// IPv6: the prefix length.
    Ip6Prefix,
    /// IPv6: the gateway.
    Ip6Gateway,
    /// IPv6: the DNS servers.
    Ip6Dns,
    /// Wired: the MTU.
    Mtu,
    /// Wired: the cloned MAC address.
    ClonedMac,
    /// VPN: the plugin (read-only).
    VpnServiceType,
    /// VPN: the gateway.
    VpnGateway,
    /// VPN: the user name.
    VpnUsername,
    /// VPN: the password.
    VpnPassword,
    /// VPN: the port.
    VpnPort,
    /// VPN: the protocol.
    VpnProtocol,
    /// VPN: the group.
    VpnGroup,
    /// The connection's name.
    ConnectionName,
    /// Whether to bring the connection up after saving.
    Activate,
}

/// Whether the editor is creating or updating a profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorMode {
    /// Editing a saved connection.
    Edit,
    /// Adding a new connection.
    New,
}

/// State for the connection profile editor modal.
pub struct ConnectionEditor {
    /// Editing a saved connection or adding one.
    pub mode: EditorMode,
    /// The connection being edited; `None` when adding.
    pub uuid: Option<String>,
    /// The editor's title.
    pub title: String,
    /// The profile as edited so far.
    pub profile: ConnectionProfile,
    /// The fields shown, in order.
    pub fields: Vec<EditorFieldId>,
    /// The index in `fields` of the field keys go to.
    pub focused: usize,
    /// The text of each text field.
    pub inputs: std::collections::HashMap<EditorFieldId, TextInput>,
    /// The VPNs to pick as secondary: (UUID, name).
    pub vpn_choices: Vec<(String, String)>,
    /// Whether passwords are shown in clear.
    pub show_secrets: bool,
    /// Whether to bring the connection up after saving.
    pub activate_on_save: bool,
    /// The error shown if the save failed.
    pub error: Option<String>,
}

impl ConnectionEditor {
    /// An editor for the saved connection `uuid`.
    pub fn edit(
        uuid: String,
        title: String,
        profile: ConnectionProfile,
        vpn_choices: Vec<(String, String)>,
    ) -> Self {
        let fields = editor_fields_for(&profile, false);
        let mut inputs = std::collections::HashMap::new();
        populate_inputs(&mut inputs, &profile);
        Self {
            mode: EditorMode::Edit,
            uuid: Some(uuid),
            title,
            profile,
            fields,
            focused: 0,
            inputs,
            vpn_choices,
            show_secrets: false,
            activate_on_save: false,
            error: None,
        }
    }

    /// An editor for a new connection; it activates on save by default.
    pub fn new_add(
        title: String,
        profile: ConnectionProfile,
        vpn_choices: Vec<(String, String)>,
    ) -> Self {
        let fields = editor_fields_for(&profile, true);
        let mut inputs = std::collections::HashMap::new();
        populate_inputs(&mut inputs, &profile);
        Self {
            mode: EditorMode::New,
            uuid: None,
            title,
            profile,
            fields,
            focused: 0,
            inputs,
            vpn_choices,
            show_secrets: false,
            activate_on_save: true,
            error: None,
        }
    }

    /// Whether this adds a connection rather than edits one.
    pub fn is_new(&self) -> bool {
        self.mode == EditorMode::New
    }

    pub(super) fn focused_field(&self) -> Option<EditorFieldId> {
        self.fields.get(self.focused).copied()
    }

    pub(super) fn next_field(&mut self) {
        if self.fields.is_empty() {
            return;
        }
        self.sync_focused_text();
        self.focused = (self.focused + 1) % self.fields.len();
    }

    pub(super) fn prev_field(&mut self) {
        if self.fields.is_empty() {
            return;
        }
        self.sync_focused_text();
        self.focused = (self.focused + self.fields.len() - 1) % self.fields.len();
    }

    pub(super) fn sync_focused_text(&mut self) {
        let Some(field) = self.focused_field() else {
            return;
        };
        if !field.is_text() {
            return;
        }
        let Some(input) = self.inputs.get(&field) else {
            return;
        };
        let text = input.text().to_owned();
        apply_text_field(&mut self.profile, field, &text);
    }

    pub(super) fn sync_all_text(&mut self) {
        for field in &self.fields {
            if field.is_text()
                && let Some(input) = self.inputs.get(field)
            {
                apply_text_field(&mut self.profile, *field, input.text());
            }
        }
    }

    pub(super) fn cycle_choice(&mut self, forward: bool) {
        let Some(field) = self.focused_field() else {
            return;
        };
        match field {
            EditorFieldId::Security => {
                if let ConnectionProfile::Wifi(w) = &mut self.profile {
                    w.security = if forward {
                        w.security.next_editable()
                    } else {
                        w.security.prev_editable()
                    };
                }
            }
            EditorFieldId::IpMethod => {
                if let Some(ipv4) = profile_ipv4_mut(&mut self.profile) {
                    ipv4.method = if forward {
                        ipv4.method.next()
                    } else {
                        ipv4.method.prev()
                    };
                }
            }
            EditorFieldId::Ip6Method => {
                if let Some(ipv6) = profile_ipv6_mut(&mut self.profile) {
                    ipv6.method = if forward {
                        ipv6.method.next()
                    } else {
                        ipv6.method.prev()
                    };
                }
            }
            EditorFieldId::VpnSecondary => self.cycle_vpn_secondary(forward),
            EditorFieldId::VpnProtocol => {
                if let ConnectionProfile::Vpn(v) = &mut self.profile {
                    v.protocol = if v.protocol.eq_ignore_ascii_case("tcp") {
                        "udp".into()
                    } else {
                        "tcp".into()
                    };
                }
            }
            EditorFieldId::Hidden | EditorFieldId::Autoconnect => match &mut self.profile {
                ConnectionProfile::Wifi(w) if matches!(field, EditorFieldId::Hidden) => {
                    w.hidden = !w.hidden;
                }
                ConnectionProfile::Wifi(w) if matches!(field, EditorFieldId::Autoconnect) => {
                    w.autoconnect = !w.autoconnect;
                }
                ConnectionProfile::Ethernet(e) => {
                    e.autoconnect = !e.autoconnect;
                }
                _ => {}
            },
            EditorFieldId::Activate => {
                self.activate_on_save = !self.activate_on_save;
            }
            _ => {}
        }
    }

    pub(super) fn cycle_vpn_secondary(&mut self, forward: bool) {
        let choices_len = 1 + self.vpn_choices.len();
        if choices_len <= 1 {
            set_vpn_secondary(&mut self.profile, None);
            return;
        }

        let current_idx = vpn_secondary_index(&self.profile, &self.vpn_choices);
        let next_idx = if forward {
            (current_idx + 1) % choices_len
        } else {
            (current_idx + choices_len - 1) % choices_len
        };
        let secondary = if next_idx == 0 {
            None
        } else {
            Some(self.vpn_choices[next_idx - 1].0.clone())
        };
        set_vpn_secondary(&mut self.profile, secondary);
    }

    pub(super) fn focused_input_mut(&mut self) -> Option<&mut TextInput> {
        let field = self.focused_field()?;
        self.inputs.get_mut(&field)
    }

    /// The text shown for `field`: typed text, a choice's name, or a toggle's mark.
    pub fn display_value(&self, field: EditorFieldId) -> String {
        match field {
            EditorFieldId::Security => {
                if let ConnectionProfile::Wifi(w) = &self.profile {
                    w.security.label().to_owned()
                } else {
                    String::new()
                }
            }
            EditorFieldId::Hidden => {
                if let ConnectionProfile::Wifi(w) = &self.profile {
                    if w.hidden { "yes" } else { "no" }.to_owned()
                } else {
                    String::new()
                }
            }
            EditorFieldId::Autoconnect => link_autoconnect_label(&self.profile),
            EditorFieldId::VpnSecondary => vpn_secondary_label(&self.profile, &self.vpn_choices),
            EditorFieldId::IpMethod => profile_ipv4_ref(&self.profile)
                .map(|ip| ip.method.label().to_owned())
                .unwrap_or_default(),
            EditorFieldId::Ip6Method => profile_ipv6_ref(&self.profile)
                .map(|ip| ip.method.label().to_owned())
                .unwrap_or_default(),
            EditorFieldId::VpnProtocol => {
                if let ConnectionProfile::Vpn(v) = &self.profile {
                    v.protocol.to_ascii_uppercase()
                } else {
                    String::new()
                }
            }
            EditorFieldId::VpnServiceType => {
                if let ConnectionProfile::Vpn(v) = &self.profile {
                    v.service_type.clone()
                } else {
                    String::new()
                }
            }
            EditorFieldId::Activate => {
                if self.activate_on_save {
                    "yes".into()
                } else {
                    "no".into()
                }
            }
            _ => String::new(),
        }
    }
}

// ── Connection editor helpers ─────────────────────────────────────────────────

impl EditorFieldId {
    /// The field's label.
    pub fn label(self) -> &'static str {
        match self {
            Self::Ssid => "SSID",
            Self::Security => "Security",
            Self::Password => "Password",
            Self::Hidden => "Hidden network",
            Self::Autoconnect => "Connect automatically",
            Self::VpnSecondary => "Auto-connect VPN",
            Self::IpMethod => "IPv4 method",
            Self::IpAddress => "IPv4 address",
            Self::Prefix => "IPv4 prefix",
            Self::Gateway => "IPv4 gateway",
            Self::Dns => "IPv4 DNS",
            Self::Ip6Method => "IPv6 method",
            Self::Ip6Address => "IPv6 address",
            Self::Ip6Prefix => "IPv6 prefix",
            Self::Ip6Gateway => "IPv6 gateway",
            Self::Ip6Dns => "IPv6 DNS",
            Self::Mtu => "MTU",
            Self::ClonedMac => "Cloned MAC",
            Self::VpnServiceType => "VPN service",
            Self::VpnGateway => "Gateway",
            Self::VpnUsername => "Username",
            Self::VpnPassword => "Password",
            Self::VpnPort => "Port",
            Self::VpnProtocol => "Protocol",
            Self::VpnGroup => "Group",
            Self::ConnectionName => "Name",
            Self::Activate => "Activate after save",
        }
    }

    /// Whether the field takes typed text.
    pub fn is_text(self) -> bool {
        if self == Self::VpnServiceType {
            return false;
        }
        matches!(
            self,
            Self::Ssid
                | Self::Password
                | Self::IpAddress
                | Self::Prefix
                | Self::Gateway
                | Self::Dns
                | Self::Ip6Address
                | Self::Ip6Prefix
                | Self::Ip6Gateway
                | Self::Ip6Dns
                | Self::Mtu
                | Self::ClonedMac
                | Self::ConnectionName
                | Self::VpnGateway
                | Self::VpnUsername
                | Self::VpnPassword
                | Self::VpnPort
                | Self::VpnGroup
        )
    }

    /// Whether the field holds a password.
    pub fn is_secret(self) -> bool {
        matches!(self, Self::Password | Self::VpnPassword)
    }

    /// Whether the field cycles through choices.
    pub fn is_choice(self) -> bool {
        matches!(
            self,
            Self::Security
                | Self::IpMethod
                | Self::Ip6Method
                | Self::VpnSecondary
                | Self::VpnProtocol
        )
    }

    /// Whether the field is on or off.
    pub fn is_toggle(self) -> bool {
        matches!(self, Self::Hidden | Self::Activate | Self::Autoconnect)
    }

    /// Whether the field cannot be changed.
    pub fn is_read_only(self) -> bool {
        self == Self::VpnServiceType
    }
}

pub(super) fn ipv4_editor_fields() -> Vec<EditorFieldId> {
    vec![
        EditorFieldId::IpMethod,
        EditorFieldId::IpAddress,
        EditorFieldId::Prefix,
        EditorFieldId::Gateway,
        EditorFieldId::Dns,
    ]
}

pub(super) fn ipv6_editor_fields() -> Vec<EditorFieldId> {
    vec![
        EditorFieldId::Ip6Method,
        EditorFieldId::Ip6Address,
        EditorFieldId::Ip6Prefix,
        EditorFieldId::Ip6Gateway,
        EditorFieldId::Ip6Dns,
    ]
}

pub(super) fn link_editor_fields() -> Vec<EditorFieldId> {
    vec![EditorFieldId::Autoconnect, EditorFieldId::VpnSecondary]
}

pub(super) fn vpn_extra_editor_fields(service_type: &str) -> Vec<EditorFieldId> {
    let mut fields = Vec::new();
    if service_type.contains("openvpn") {
        fields.push(EditorFieldId::VpnPort);
        fields.push(EditorFieldId::VpnProtocol);
    }
    if service_type.contains("vpnc") {
        fields.push(EditorFieldId::VpnGroup);
    }
    fields
}

pub(crate) fn editor_fields_for(profile: &ConnectionProfile, is_new: bool) -> Vec<EditorFieldId> {
    let mut fields = match profile {
        ConnectionProfile::Wifi(_) => {
            let mut wifi_fields = vec![
                EditorFieldId::Ssid,
                EditorFieldId::Security,
                EditorFieldId::Password,
                EditorFieldId::Hidden,
            ];
            wifi_fields.extend(link_editor_fields());
            wifi_fields.extend(ipv4_editor_fields());
            wifi_fields.extend(ipv6_editor_fields());
            wifi_fields
        }
        ConnectionProfile::Ethernet(_) => {
            let mut eth_fields = vec![EditorFieldId::ConnectionName];
            eth_fields.extend(link_editor_fields());
            eth_fields.extend(ipv4_editor_fields());
            eth_fields.extend(ipv6_editor_fields());
            eth_fields.push(EditorFieldId::Mtu);
            eth_fields.push(EditorFieldId::ClonedMac);
            eth_fields
        }
        ConnectionProfile::Vpn(v) => {
            let mut vpn_fields = vec![
                EditorFieldId::ConnectionName,
                EditorFieldId::VpnServiceType,
                EditorFieldId::VpnGateway,
                EditorFieldId::VpnUsername,
                EditorFieldId::VpnPassword,
            ];
            vpn_fields.extend(vpn_extra_editor_fields(&v.service_type));
            vpn_fields.extend(ipv4_editor_fields());
            vpn_fields.extend(ipv6_editor_fields());
            vpn_fields
        }
        ConnectionProfile::Unsupported { .. } => vec![],
    };
    if is_new {
        fields.push(EditorFieldId::Activate);
    }
    fields
}

pub(super) fn populate_ip_inputs<F>(set: &mut F, ipv4: &Ipv4Profile, ipv6: &Ipv6Profile)
where
    F: FnMut(EditorFieldId, &str),
{
    set(EditorFieldId::IpAddress, &ipv4.address);
    set(EditorFieldId::Prefix, &ipv4.prefix.to_string());
    set(EditorFieldId::Gateway, &ipv4.gateway);
    set(EditorFieldId::Dns, &ipv4.dns);
    set(EditorFieldId::Ip6Address, &ipv6.address);
    set(EditorFieldId::Ip6Prefix, &ipv6.prefix.to_string());
    set(EditorFieldId::Ip6Gateway, &ipv6.gateway);
    set(EditorFieldId::Ip6Dns, &ipv6.dns);
}

pub(super) fn populate_inputs(
    inputs: &mut std::collections::HashMap<EditorFieldId, TextInput>,
    profile: &ConnectionProfile,
) {
    let mut set = |field: EditorFieldId, value: &str| {
        let mut input = TextInput::new();
        input.insert_str(value);
        inputs.insert(field, input);
    };

    match profile {
        ConnectionProfile::Wifi(w) => {
            set(EditorFieldId::Ssid, &w.ssid);
            set(EditorFieldId::Password, &w.psk);
            populate_ip_inputs(&mut set, &w.ipv4, &w.ipv6);
        }
        ConnectionProfile::Ethernet(e) => {
            set(EditorFieldId::ConnectionName, &e.name);
            populate_ip_inputs(&mut set, &e.ipv4, &e.ipv6);
            set(EditorFieldId::Mtu, &e.mtu);
            set(EditorFieldId::ClonedMac, &e.cloned_mac);
        }
        ConnectionProfile::Vpn(v) => {
            set(EditorFieldId::ConnectionName, &v.name);
            set(EditorFieldId::VpnGateway, &v.gateway);
            set(EditorFieldId::VpnUsername, &v.username);
            set(EditorFieldId::VpnPassword, &v.password);
            set(EditorFieldId::VpnPort, &v.port);
            set(EditorFieldId::VpnGroup, &v.group_name);
            populate_ip_inputs(&mut set, &v.ipv4, &v.ipv6);
        }
        ConnectionProfile::Unsupported { .. } => {}
    }
}

pub(super) fn apply_text_field(profile: &mut ConnectionProfile, field: EditorFieldId, text: &str) {
    match profile {
        ConnectionProfile::Wifi(w) => match field {
            EditorFieldId::Ssid => w.ssid = text.to_owned(),
            EditorFieldId::Password => w.psk = text.to_owned(),
            EditorFieldId::IpAddress => w.ipv4.address = text.to_owned(),
            EditorFieldId::Prefix => w.ipv4.prefix = text.parse().unwrap_or(24),
            EditorFieldId::Gateway => w.ipv4.gateway = text.to_owned(),
            EditorFieldId::Dns => w.ipv4.dns = text.to_owned(),
            EditorFieldId::Ip6Address => w.ipv6.address = text.to_owned(),
            EditorFieldId::Ip6Prefix => w.ipv6.prefix = text.parse().unwrap_or(64),
            EditorFieldId::Ip6Gateway => w.ipv6.gateway = text.to_owned(),
            EditorFieldId::Ip6Dns => w.ipv6.dns = text.to_owned(),
            _ => {}
        },
        ConnectionProfile::Ethernet(e) => match field {
            EditorFieldId::ConnectionName => e.name = text.to_owned(),
            EditorFieldId::IpAddress => e.ipv4.address = text.to_owned(),
            EditorFieldId::Prefix => e.ipv4.prefix = text.parse().unwrap_or(24),
            EditorFieldId::Gateway => e.ipv4.gateway = text.to_owned(),
            EditorFieldId::Dns => e.ipv4.dns = text.to_owned(),
            EditorFieldId::Ip6Address => e.ipv6.address = text.to_owned(),
            EditorFieldId::Ip6Prefix => e.ipv6.prefix = text.parse().unwrap_or(64),
            EditorFieldId::Ip6Gateway => e.ipv6.gateway = text.to_owned(),
            EditorFieldId::Ip6Dns => e.ipv6.dns = text.to_owned(),
            EditorFieldId::Mtu => e.mtu = text.to_owned(),
            EditorFieldId::ClonedMac => e.cloned_mac = text.to_owned(),
            _ => {}
        },
        ConnectionProfile::Vpn(v) => match field {
            EditorFieldId::ConnectionName => v.name = text.to_owned(),
            EditorFieldId::VpnGateway => v.gateway = text.to_owned(),
            EditorFieldId::VpnUsername => v.username = text.to_owned(),
            EditorFieldId::VpnPassword => v.password = text.to_owned(),
            EditorFieldId::VpnPort => v.port = text.to_owned(),
            EditorFieldId::VpnGroup => v.group_name = text.to_owned(),
            EditorFieldId::IpAddress => v.ipv4.address = text.to_owned(),
            EditorFieldId::Prefix => v.ipv4.prefix = text.parse().unwrap_or(24),
            EditorFieldId::Gateway => v.ipv4.gateway = text.to_owned(),
            EditorFieldId::Dns => v.ipv4.dns = text.to_owned(),
            EditorFieldId::Ip6Address => v.ipv6.address = text.to_owned(),
            EditorFieldId::Ip6Prefix => v.ipv6.prefix = text.parse().unwrap_or(64),
            EditorFieldId::Ip6Gateway => v.ipv6.gateway = text.to_owned(),
            EditorFieldId::Ip6Dns => v.ipv6.dns = text.to_owned(),
            _ => {}
        },
        ConnectionProfile::Unsupported { .. } => {}
    }
}

pub(super) fn profile_ipv4_mut(profile: &mut ConnectionProfile) -> Option<&mut Ipv4Profile> {
    match profile {
        ConnectionProfile::Wifi(w) => Some(&mut w.ipv4),
        ConnectionProfile::Ethernet(e) => Some(&mut e.ipv4),
        ConnectionProfile::Vpn(v) => Some(&mut v.ipv4),
        ConnectionProfile::Unsupported { .. } => None,
    }
}

pub(super) fn profile_ipv4_ref(profile: &ConnectionProfile) -> Option<&Ipv4Profile> {
    match profile {
        ConnectionProfile::Wifi(w) => Some(&w.ipv4),
        ConnectionProfile::Ethernet(e) => Some(&e.ipv4),
        ConnectionProfile::Vpn(v) => Some(&v.ipv4),
        ConnectionProfile::Unsupported { .. } => None,
    }
}

pub(super) fn profile_ipv6_mut(profile: &mut ConnectionProfile) -> Option<&mut Ipv6Profile> {
    match profile {
        ConnectionProfile::Wifi(w) => Some(&mut w.ipv6),
        ConnectionProfile::Ethernet(e) => Some(&mut e.ipv6),
        ConnectionProfile::Vpn(v) => Some(&mut v.ipv6),
        ConnectionProfile::Unsupported { .. } => None,
    }
}

pub(super) fn profile_ipv6_ref(profile: &ConnectionProfile) -> Option<&Ipv6Profile> {
    match profile {
        ConnectionProfile::Wifi(w) => Some(&w.ipv6),
        ConnectionProfile::Ethernet(e) => Some(&e.ipv6),
        ConnectionProfile::Vpn(v) => Some(&v.ipv6),
        ConnectionProfile::Unsupported { .. } => None,
    }
}

pub(super) fn link_autoconnect_label(profile: &ConnectionProfile) -> String {
    let enabled = match profile {
        ConnectionProfile::Wifi(w) => w.autoconnect,
        ConnectionProfile::Ethernet(e) => e.autoconnect,
        _ => return String::new(),
    };
    if enabled { "yes" } else { "no" }.to_owned()
}

pub(super) fn vpn_secondary_label(
    profile: &ConnectionProfile,
    choices: &[(String, String)],
) -> String {
    let uuid = match profile {
        ConnectionProfile::Wifi(w) => w.vpn_secondary.as_deref(),
        ConnectionProfile::Ethernet(e) => e.vpn_secondary.as_deref(),
        _ => return "(none)".into(),
    };
    let Some(uuid) = uuid else {
        return "(none)".into();
    };
    choices
        .iter()
        .find(|(id, _)| id == uuid)
        .map(|(_, name)| name.clone())
        .unwrap_or_else(|| uuid.to_owned())
}

pub(super) fn vpn_secondary_index(
    profile: &ConnectionProfile,
    choices: &[(String, String)],
) -> usize {
    let uuid = match profile {
        ConnectionProfile::Wifi(w) => w.vpn_secondary.as_deref(),
        ConnectionProfile::Ethernet(e) => e.vpn_secondary.as_deref(),
        _ => return 0,
    };
    let Some(uuid) = uuid else {
        return 0;
    };
    choices
        .iter()
        .position(|(id, _)| id == uuid)
        .map(|idx| idx + 1)
        .unwrap_or(0)
}

pub(super) fn set_vpn_secondary(profile: &mut ConnectionProfile, secondary: Option<String>) {
    match profile {
        ConnectionProfile::Wifi(w) => w.vpn_secondary = secondary,
        ConnectionProfile::Ethernet(e) => e.vpn_secondary = secondary,
        _ => {}
    }
}

pub(super) fn demo_profile_from_connection(conn: &Connection) -> ConnectionProfile {
    match &conn.kind {
        ConnectionKind::Wifi(w) => ConnectionProfile::Wifi(WifiProfile {
            ssid: w.ssid.clone(),
            security: w.security,
            psk: String::new(),
            hidden: false,
            autoconnect: true,
            vpn_secondary: None,
            ipv4: Ipv4Profile::default(),
            ipv6: Ipv6Profile::default(),
        }),
        ConnectionKind::Ethernet => ConnectionProfile::Ethernet(EthernetProfile {
            name: conn.id.clone(),
            autoconnect: true,
            vpn_secondary: None,
            ipv4: Ipv4Profile::default(),
            ipv6: Ipv6Profile::default(),
            mtu: String::new(),
            cloned_mac: String::new(),
        }),
        ConnectionKind::Vpn(v) => ConnectionProfile::Vpn(VpnProfile {
            name: conn.id.clone(),
            service_type: v.service_type.clone(),
            ..VpnProfile::default()
        }),
        #[cfg(feature = "mobile")]
        ConnectionKind::Modem(_) => ConnectionProfile::Unsupported {
            id: conn.id.clone(),
            conn_type: "gsm".into(),
        },
        ConnectionKind::Loopback => ConnectionProfile::Unsupported {
            id: conn.id.clone(),
            conn_type: "loopback".into(),
        },
        ConnectionKind::Other(t) => ConnectionProfile::Unsupported {
            id: conn.id.clone(),
            conn_type: t.clone(),
        },
    }
}

pub(super) fn blank_profile_for(kind: NewConnectionKind) -> ConnectionProfile {
    match kind {
        NewConnectionKind::Wifi => ConnectionProfile::Wifi(WifiProfile {
            ssid: String::new(),
            security: WifiSecurity::Wpa2,
            psk: String::new(),
            hidden: false,
            autoconnect: true,
            vpn_secondary: None,
            ipv4: Ipv4Profile::default(),
            ipv6: Ipv6Profile::default(),
        }),
        NewConnectionKind::Ethernet => ConnectionProfile::Ethernet(EthernetProfile {
            name: "Wired connection".into(),
            autoconnect: true,
            vpn_secondary: None,
            ipv4: Ipv4Profile::default(),
            ipv6: Ipv6Profile::default(),
            mtu: String::new(),
            cloned_mac: String::new(),
        }),
        NewConnectionKind::Vpn => ConnectionProfile::Vpn(VpnProfile {
            name: "VPN".into(),
            service_type: "org.freedesktop.NetworkManager.openvpn".into(),
            ..VpnProfile::default()
        }),
    }
}
