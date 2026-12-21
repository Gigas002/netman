// SPDX-License-Identifier: GPL-3.0-only

//! Domain types for network connections, devices, and access points.
//!
//! These types mirror the data exposed by NetworkManager but are decoupled
//! from D-Bus specifics so the rest of the application can be tested without a
//! running NM daemon.

use serde::{Deserialize, Serialize};

pub mod profile;

pub use profile::{
    ConnectionProfile, EthernetProfile, IpMethod, Ipv4Profile, Ipv6Profile, VpnProfile, WifiProfile,
};

// ── Connection ────────────────────────────────────────────────────────────────

/// A network connection known to NetworkManager (saved or active).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Connection {
    /// Human-readable connection name (from NM connection profile).
    pub id: String,
    /// Unique identifier assigned by NetworkManager.
    pub uuid: String,
    /// Connection kind and its type-specific data.
    pub kind: ConnectionKind,
    /// Current lifecycle state.
    pub status: ConnectionStatus,
    /// IPv4 network layer details; populated only for active connections.
    pub ip4: Option<Ip4Config>,
    /// IPv6 network layer details; populated only for active connections.
    pub ip6: Option<Ip6Config>,
    /// Interface name of the attached device (e.g. `wlan0`, `eth0`).
    pub device: Option<String>,
    /// Whether this entry is a saved NM profile (`true`) or a visible-only AP (`false`).
    pub saved: bool,
}

impl Connection {
    /// Returns `true` if the connection is currently active.
    pub fn is_active(&self) -> bool {
        matches!(self.status, ConnectionStatus::Active)
    }

    /// Returns `true` if this entry is a saved connection profile.
    pub fn is_saved(&self) -> bool {
        self.saved
    }

    /// Returns a short label suitable for UI list display.
    pub fn label(&self) -> &str {
        match &self.kind {
            ConnectionKind::Wifi(w) => &w.ssid,
            _ => &self.id,
        }
    }
}

// ── ConnectionKind ────────────────────────────────────────────────────────────

/// The type-specific data for a connection.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ConnectionKind {
    /// A Wi-Fi network, saved or seen in a scan.
    Wifi(WifiInfo),
    /// A wired connection.
    Ethernet,
    /// A VPN.
    Vpn(VpnInfo),
    /// Mobile broadband.
    #[cfg(feature = "mobile")]
    Modem(ModemInfo),
    /// The loopback interface.
    Loopback,
    /// Any other NetworkManager type, by its type name.
    Other(String),
}

impl ConnectionKind {
    /// Short type label used for section headers and detail views.
    pub fn type_label(&self) -> &str {
        match self {
            Self::Wifi(_) => "Wi-Fi",
            Self::Ethernet => "Ethernet",
            Self::Vpn(_) => "VPN",
            #[cfg(feature = "mobile")]
            Self::Modem(_) => "Mobile",
            Self::Loopback => "Loopback",
            Self::Other(t) => t.as_str(),
        }
    }
}

// ── WifiInfo ──────────────────────────────────────────────────────────────────

/// Wi-Fi–specific connection data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WifiInfo {
    /// SSID as a UTF-8 string.
    pub ssid: String,
    /// Signal strength 0–100.
    pub strength: u8,
    /// Security mode.
    pub security: WifiSecurity,
    /// Operating frequency in MHz (e.g. 2412 for 2.4 GHz channel 1).
    pub frequency: Option<u32>,
    /// Access-point hardware address (BSSID).
    pub bssid: Option<String>,
    /// Wi-Fi mode (infrastructure, ad-hoc, …).
    pub mode: WifiMode,
}

impl WifiInfo {
    /// Renders signal strength as a bar: `▁▂▃▄▅▆▇█` (4-character wide).
    pub fn strength_bar(&self) -> String {
        let bars = (self.strength as usize * 4 / 100).min(4);
        let filled = "█".repeat(bars);
        let empty = "░".repeat(4 - bars);
        format!("{filled}{empty}")
    }

    /// Frequency band label: "2.4 GHz", "5 GHz", "6 GHz" or "60 GHz".
    pub fn band_label(&self) -> Option<&'static str> {
        match self.frequency? {
            2400..=2500 => Some("2.4 GHz"),
            4900..=5924 => Some("5 GHz"),
            5925..=7125 => Some("6 GHz"),
            57000..=71000 => Some("60 GHz"),
            _ => None,
        }
    }
}

/// Wi-Fi security modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WifiSecurity {
    /// Open: no encryption.
    None,
    /// WEP.
    Wep,
    /// WPA (personal).
    Wpa,
    /// WPA2 (personal).
    Wpa2,
    /// WPA3 (SAE).
    Wpa3,
    /// Opportunistic Wireless Encryption ("Enhanced Open"): encrypted, no password.
    Owe,
    /// WPA/WPA2 Enterprise (802.1X).
    Enterprise,
}

impl WifiSecurity {
    /// The name shown for this mode.
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "Open",
            Self::Wep => "WEP",
            Self::Wpa => "WPA",
            Self::Wpa2 => "WPA2",
            Self::Wpa3 => "WPA3",
            Self::Owe => "OWE",
            Self::Enterprise => "802.1X",
        }
    }

    /// Whether traffic is encrypted.
    pub fn is_secured(self) -> bool {
        !matches!(self, Self::None)
    }

    /// Whether connecting asks for a password (OWE is encrypted but has none).
    pub fn needs_password(self) -> bool {
        matches!(self, Self::Wep | Self::Wpa | Self::Wpa2 | Self::Wpa3)
    }

    /// Security modes the connection editor allows cycling through.
    pub fn editable_values() -> &'static [Self] {
        &[Self::None, Self::Wpa2, Self::Wpa3]
    }

    /// The editable mode after this one, wrapping around.
    pub fn next_editable(self) -> Self {
        let all = Self::editable_values();
        let idx = all.iter().position(|s| *s == self).unwrap_or(0);
        all[(idx + 1) % all.len()]
    }

    /// The editable mode before this one, wrapping around.
    pub fn prev_editable(self) -> Self {
        let all = Self::editable_values();
        let idx = all.iter().position(|s| *s == self).unwrap_or(0);
        all[(idx + all.len() - 1) % all.len()]
    }
}

/// Wi-Fi operating mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WifiMode {
    /// A network with an access point.
    Infrastructure,
    /// Ad-hoc (IBSS).
    AdHoc,
    /// This device is the access point (a hotspot).
    Ap,
    /// 802.11s mesh.
    Mesh,
    /// Not reported.
    Unknown,
}

// ── VpnInfo ───────────────────────────────────────────────────────────────────

/// VPN-specific connection data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VpnInfo {
    /// VPN service type (e.g. `org.freedesktop.NetworkManager.openvpn`).
    pub service_type: String,
}

// ── ModemInfo ─────────────────────────────────────────────────────────────────

/// Mobile broadband access technology label.
#[cfg(feature = "mobile")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AccessTechnology {
    /// Not reported.
    Unknown,
    /// 2G (GSM, GPRS, EDGE).
    Gsm,
    /// 3G (UMTS, HSPA).
    Umts,
    /// 4G (LTE).
    Lte,
    /// 5G (NR).
    Nr5G,
}

#[cfg(feature = "mobile")]
impl AccessTechnology {
    /// The name shown for this technology.
    pub fn label(self) -> &'static str {
        match self {
            Self::Unknown => "Unknown",
            Self::Gsm => "GSM",
            Self::Umts => "3G",
            Self::Lte => "4G",
            Self::Nr5G => "5G",
        }
    }
}

/// Mobile broadband (GSM / LTE / 5G) connection data.
#[cfg(feature = "mobile")]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModemInfo {
    /// Access Point Name from the connection profile or live session.
    pub apn: Option<String>,
    /// Mobile network operator name (from ModemManager when available).
    pub operator_name: Option<String>,
    /// MCC+MNC operator code (from NM or ModemManager).
    pub operator_code: Option<String>,
    /// Signal quality 0–100.
    pub signal_quality: u8,
    /// Current radio access technology.
    pub access_technology: AccessTechnology,
    /// Whether the SIM requires a PIN before use.
    pub sim_locked: bool,
}

#[cfg(feature = "mobile")]
impl ModemInfo {
    /// Renders signal strength as a bar: `▁▂▃▄▅▆▇█` (4-character wide).
    pub fn strength_bar(&self) -> String {
        let bars = (self.signal_quality as usize * 4 / 100).min(4);
        let filled = "█".repeat(bars);
        let empty = "░".repeat(4 - bars);
        format!("{filled}{empty}")
    }

    /// Short operator label for list display.
    pub fn operator_label(&self) -> &str {
        self.operator_name
            .as_deref()
            .or(self.operator_code.as_deref())
            .unwrap_or("Mobile")
    }
}

// ── ConnectionStatus ──────────────────────────────────────────────────────────

/// Lifecycle state of a connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConnectionStatus {
    /// Connection is fully established.
    Active,
    /// Connection is in the process of being established.
    Activating,
    /// Connection is being deactivated.
    Deactivating,
    /// Connection is saved but not currently active.
    Inactive,
    /// State cannot be determined.
    Unknown,
}

impl ConnectionStatus {
    /// The one-character mark shown before the connection.
    pub fn indicator(self) -> char {
        match self {
            Self::Active => '●',
            Self::Activating | Self::Deactivating => '◌',
            Self::Inactive => '○',
            Self::Unknown => '?',
        }
    }

    /// The name shown for this status.
    pub fn label(self) -> &'static str {
        match self {
            Self::Active => "Active",
            Self::Activating => "Activating…",
            Self::Deactivating => "Deactivating…",
            Self::Inactive => "Inactive",
            Self::Unknown => "Unknown",
        }
    }
}

// ── Ip4Config ─────────────────────────────────────────────────────────────────

/// IPv4 network configuration for an active connection.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ip4Config {
    /// Address in CIDR notation (e.g. `192.168.1.100/24`).
    pub address: String,
    /// Default gateway address.
    pub gateway: Option<String>,
    /// DNS server addresses.
    pub nameservers: Vec<String>,
}

// ── Ip6Config ─────────────────────────────────────────────────────────────────

/// IPv6 network configuration for an active connection.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ip6Config {
    /// Address in CIDR notation (e.g. `2001:db8::1/64`).
    pub address: String,
    /// Default gateway address.
    pub gateway: Option<String>,
    /// DNS server addresses.
    pub nameservers: Vec<String>,
}

/// Merge live scan data into saved Wi-Fi connections and append visible-only APs.
///
/// For each saved Wi-Fi profile whose SSID appears in `access_points`, live
/// signal / frequency / BSSID / security data replaces the stale profile values.
/// Access points with no matching saved profile are appended as unsaved entries.
pub fn merge_wifi_scan_data(connections: &mut Vec<Connection>, access_points: Vec<WifiInfo>) {
    use std::collections::{HashMap, HashSet};

    // Keep the strongest AP per SSID.
    let mut best_by_ssid: HashMap<String, WifiInfo> = HashMap::new();
    for ap in access_points {
        best_by_ssid
            .entry(ap.ssid.clone())
            .and_modify(|existing| {
                if ap.strength > existing.strength {
                    *existing = ap.clone();
                }
            })
            .or_insert(ap);
    }

    let mut saved_ssids = HashSet::new();

    for conn in connections.iter_mut() {
        let ConnectionKind::Wifi(wifi) = &mut conn.kind else {
            continue;
        };
        saved_ssids.insert(wifi.ssid.clone());
        if let Some(live) = best_by_ssid.get(&wifi.ssid) {
            wifi.strength = live.strength;
            wifi.frequency = live.frequency;
            wifi.bssid = live.bssid.clone();
            wifi.security = live.security;
        }
    }

    for (ssid, ap) in best_by_ssid {
        if saved_ssids.contains(&ssid) {
            continue;
        }
        connections.push(Connection {
            id: ssid.clone(),
            uuid: format!("visible:{ssid}"),
            kind: ConnectionKind::Wifi(ap),
            status: ConnectionStatus::Inactive,
            ip4: None,
            ip6: None,
            device: None,
            saved: false,
        });
    }
}

/// Returns mobile signal strength for sorting, or 0 for non-mobile entries.
#[cfg(feature = "mobile")]
pub fn modem_strength(conn: &Connection) -> u8 {
    match &conn.kind {
        ConnectionKind::Modem(m) => m.signal_quality,
        _ => 0,
    }
}

/// Merge live modem device data into saved GSM connections.
#[cfg(feature = "mobile")]
pub fn merge_modem_live_data(connections: &mut [Connection], live: &[ModemLiveData]) {
    let fallback = live.first().filter(|_| live.len() == 1);

    for conn in connections.iter_mut() {
        let ConnectionKind::Modem(modem) = &mut conn.kind else {
            continue;
        };
        let device = conn.device.as_deref();
        let data = live
            .iter()
            .find(|d| device.is_some_and(|dev| dev == d.interface.as_str()))
            .or(fallback);
        let Some(data) = data else {
            continue;
        };
        apply_modem_live(modem, data);
    }
}

#[cfg(feature = "mobile")]
fn apply_modem_live(modem: &mut ModemInfo, data: &ModemLiveData) {
    if let Some(apn) = &data.apn {
        modem.apn = Some(apn.clone());
    }
    if let Some(name) = &data.operator_name {
        modem.operator_name = Some(name.clone());
    }
    if let Some(code) = &data.operator_code {
        modem.operator_code = Some(code.clone());
    }
    modem.signal_quality = data.signal_quality;
    modem.access_technology = data.access_technology;
    modem.sim_locked = data.sim_locked;
}

/// Live modem device data fetched from NM / ModemManager.
#[cfg(feature = "mobile")]
#[derive(Debug, Clone)]
pub struct ModemLiveData {
    /// The modem's network interface.
    pub interface: String,
    /// The access point name in use.
    pub apn: Option<String>,
    /// The operator's name.
    pub operator_name: Option<String>,
    /// The operator's MCC/MNC code.
    pub operator_code: Option<String>,
    /// Signal quality, 0–100.
    pub signal_quality: u8,
    /// The radio technology in use.
    pub access_technology: AccessTechnology,
    /// Whether the SIM waits for its PIN.
    pub sim_locked: bool,
}

/// Returns Wi-Fi signal strength for sorting, or 0 for non-Wi-Fi entries.
pub fn wifi_strength(conn: &Connection) -> u8 {
    match &conn.kind {
        ConnectionKind::Wifi(w) => w.strength,
        _ => 0,
    }
}

// ── NmState ───────────────────────────────────────────────────────────────────

/// Overall NetworkManager connectivity state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NmState {
    /// NetworkManager reported no state.
    Unknown,
    /// Networking is off.
    Asleep,
    /// No active connection.
    Disconnected,
    /// Connections are going down.
    Disconnecting,
    /// A connection is coming up.
    Connecting,
    /// Connected, without a route to other hosts.
    ConnectedLocal,
    /// Connected to the site, without internet.
    ConnectedSite,
    /// Connected to the internet.
    ConnectedGlobal,
}

impl NmState {
    /// The state for NetworkManager's `NMState` value; unknown values are `Unknown`.
    pub fn from_u32(v: u32) -> Self {
        match v {
            10 => Self::Asleep,
            20 => Self::Disconnected,
            30 => Self::Disconnecting,
            40 => Self::Connecting,
            50 => Self::ConnectedLocal,
            60 => Self::ConnectedSite,
            70 => Self::ConnectedGlobal,
            _ => Self::Unknown,
        }
    }

    /// The name shown for this state.
    pub fn label(self) -> &'static str {
        match self {
            Self::Unknown => "Unknown",
            Self::Asleep => "Asleep",
            Self::Disconnected => "Disconnected",
            Self::Disconnecting => "Disconnecting…",
            Self::Connecting => "Connecting…",
            Self::ConnectedLocal => "Connected (local only)",
            Self::ConnectedSite => "Connected (site)",
            Self::ConnectedGlobal => "Connected",
        }
    }

    /// Whether any connection is up (local, site or global).
    pub fn is_connected(self) -> bool {
        matches!(
            self,
            Self::ConnectedLocal | Self::ConnectedSite | Self::ConnectedGlobal
        )
    }
}

// ── ConnectivityState ─────────────────────────────────────────────────────────

/// Internet connectivity check result (separate from NM state).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConnectivityState {
    /// Not checked.
    Unknown,
    /// No network.
    None,
    /// Behind a captive portal.
    Portal,
    /// Connected, but the internet is not reachable.
    Limited,
    /// The internet is reachable.
    Full,
}

impl ConnectivityState {
    /// The state for NetworkManager's `NMConnectivityState` value; unknown values are `Unknown`.
    pub fn from_u32(v: u32) -> Self {
        match v {
            1 => Self::None,
            2 => Self::Portal,
            3 => Self::Limited,
            4 => Self::Full,
            _ => Self::Unknown,
        }
    }
}

#[cfg(test)]
mod tests;
