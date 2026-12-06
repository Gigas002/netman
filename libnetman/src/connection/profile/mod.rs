// SPDX-License-Identifier: GPL-3.0-only

//! Editable connection profile settings (saved NM profiles, not live IP config).

use serde::{Deserialize, Serialize};

use super::WifiSecurity;

/// IPv4 configuration method for a saved connection profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IpMethod {
    /// Automatic (DHCP, or SLAAC for IPv6).
    Auto,
    /// A fixed address.
    Manual,
    /// No address of this family.
    Disabled,
    /// Shared with other computers (this host routes for them).
    Shared,
    /// A link-local address only.
    LinkLocal,
}

impl IpMethod {
    /// The name shown for this method.
    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Automatic (DHCP)",
            Self::Manual => "Manual",
            Self::Disabled => "Disabled",
            Self::Shared => "Shared",
            Self::LinkLocal => "Link-local",
        }
    }

    /// Every method, in the order the editor cycles through them.
    pub fn all() -> &'static [Self] {
        &[
            Self::Auto,
            Self::Manual,
            Self::Disabled,
            Self::Shared,
            Self::LinkLocal,
        ]
    }

    /// The method after this one, wrapping around.
    pub fn next(self) -> Self {
        let all = Self::all();
        let idx = all.iter().position(|m| *m == self).unwrap_or(0);
        all[(idx + 1) % all.len()]
    }

    /// The method before this one, wrapping around.
    pub fn prev(self) -> Self {
        let all = Self::all();
        let idx = all.iter().position(|m| *m == self).unwrap_or(0);
        all[(idx + all.len() - 1) % all.len()]
    }
}

/// IPv4 settings stored in a connection profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ipv4Profile {
    /// How the address is obtained.
    pub method: IpMethod,
    /// Host address without prefix (e.g. `192.168.1.10`).
    pub address: String,
    /// CIDR prefix length (e.g. `24`).
    pub prefix: u32,
    /// The default gateway; empty for none.
    pub gateway: String,
    /// Primary DNS server address.
    pub dns: String,
}

impl Default for Ipv4Profile {
    fn default() -> Self {
        Self {
            method: IpMethod::Auto,
            address: String::new(),
            prefix: 24,
            gateway: String::new(),
            dns: String::new(),
        }
    }
}

/// IPv6 settings stored in a connection profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ipv6Profile {
    /// How the address is obtained.
    pub method: IpMethod,
    /// Host address without prefix (e.g. `2001:db8::10`).
    pub address: String,
    /// CIDR prefix length (e.g. `64`).
    pub prefix: u32,
    /// The default gateway; empty for none.
    pub gateway: String,
    /// Primary DNS server address.
    pub dns: String,
}

impl Default for Ipv6Profile {
    fn default() -> Self {
        Self {
            method: IpMethod::Auto,
            address: String::new(),
            prefix: 64,
            gateway: String::new(),
            dns: String::new(),
        }
    }
}

/// Editable Wi-Fi profile fields.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WifiProfile {
    /// The network's name.
    pub ssid: String,
    /// The security mode.
    pub security: WifiSecurity,
    /// Pre-shared key; empty means "leave unchanged" on save.
    pub psk: String,
    /// Whether the network hides its SSID.
    pub hidden: bool,
    /// Whether NetworkManager connects on its own.
    pub autoconnect: bool,
    /// VPN profile UUID to activate when this connection comes up.
    pub vpn_secondary: Option<String>,
    /// IPv4 settings.
    pub ipv4: Ipv4Profile,
    /// IPv6 settings.
    pub ipv6: Ipv6Profile,
}

/// Editable Ethernet profile fields.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EthernetProfile {
    /// Connection display name (NM `connection.id`).
    pub name: String,
    /// Whether NetworkManager connects on its own.
    pub autoconnect: bool,
    /// VPN profile UUID to activate when this connection comes up.
    pub vpn_secondary: Option<String>,
    /// IPv4 settings.
    pub ipv4: Ipv4Profile,
    /// IPv6 settings.
    pub ipv6: Ipv6Profile,
    /// Empty string means leave MTU unchanged / default.
    pub mtu: String,
    /// Empty string means leave MAC unchanged / default.
    pub cloned_mac: String,
}

/// Editable VPN profile fields.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VpnProfile {
    /// Connection display name (NM `connection.id`).
    pub name: String,
    /// The VPN plugin's D-Bus service type.
    pub service_type: String,
    /// VPN gateway / remote host (plugin-specific key).
    pub gateway: String,
    /// The user name; empty for none.
    pub username: String,
    /// VPN password; stored in `vpn-secrets` when non-empty.
    pub password: String,
    /// OpenVPN port; empty leaves unchanged.
    pub port: String,
    /// OpenVPN transport (`tcp` / `udp`).
    pub protocol: String,
    /// Cisco VPNC group name.
    pub group_name: String,
    /// IPv4 settings.
    pub ipv4: Ipv4Profile,
    /// IPv6 settings.
    pub ipv6: Ipv6Profile,
}

impl Default for VpnProfile {
    fn default() -> Self {
        Self {
            name: String::new(),
            service_type: String::new(),
            gateway: String::new(),
            username: String::new(),
            password: String::new(),
            port: String::new(),
            protocol: "udp".into(),
            group_name: String::new(),
            ipv4: Ipv4Profile::default(),
            ipv6: Ipv6Profile::default(),
        }
    }
}

/// Top-level editable profile, keyed by connection kind.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConnectionProfile {
    /// A Wi-Fi profile.
    Wifi(WifiProfile),
    /// A wired profile.
    Ethernet(EthernetProfile),
    /// A VPN profile.
    Vpn(VpnProfile),
    /// Connection types without an editor (loopback, etc.).
    Unsupported {
        /// The connection's name.
        id: String,
        /// NetworkManager's type name.
        conn_type: String,
    },
}

impl ConnectionProfile {
    /// Whether the editor can change this profile.
    pub fn is_editable(&self) -> bool {
        !matches!(self, Self::Unsupported { .. })
    }
}
