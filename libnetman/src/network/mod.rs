// SPDX-License-Identifier: GPL-3.0-only

//! The `Network` port: what a frontend asks of NetworkManager. `NmClient` implements it
//! over D-Bus (feature `dbus`); tests implement it with a fake, so a frontend's actions are
//! checked without a bus.

use std::future::Future;
use std::pin::Pin;

use crate::Result;
use crate::connection::{Connection, ConnectionProfile, NmState, WifiSecurity};

#[cfg(test)]
mod tests;

/// A call in flight: a boxed future, so that `dyn Network` works.
pub type Call<'a, T> = Pin<Box<dyn Future<Output = Result<T>> + Send + 'a>>;

/// A change reported by NetworkManager (or ModemManager, under `mobile`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetworkEvent {
    /// An active connection changed state (connecting, activated, deactivating,
    /// deactivated). Frontends clear in-flight activation/deactivation status and
    /// refresh.
    ActiveStateChanged,
    /// Other NetworkManager (or ModemManager) state changed: radios, devices, saved
    /// profiles, IP configs, access points, or scan results. Frontends refresh without
    /// clearing in-flight activation/deactivation status.
    Changed,
}

/// NetworkManager, as a frontend sees it.
pub trait Network: Send + Sync {
    /// The overall state.
    fn state(&self) -> Call<'_, NmState>;
    /// Whether networking is on.
    fn networking_enabled(&self) -> Call<'_, bool>;
    /// Whether the Wi-Fi radio is on.
    fn wireless_enabled(&self) -> Call<'_, bool>;
    /// Turns networking on or off.
    fn set_networking_enabled(&self, enabled: bool) -> Call<'_, ()>;
    /// Turns the Wi-Fi radio on or off.
    fn set_wireless_enabled(&self, enabled: bool) -> Call<'_, ()>;
    /// Every connection: saved profiles, active ones, and Wi-Fi networks in range.
    fn connections(&self) -> Call<'_, Vec<Connection>>;
    /// Asks the Wi-Fi device to scan.
    fn request_wifi_scan(&self) -> Call<'_, ()>;
    /// When the Wi-Fi device last finished a scan (NetworkManager's `LastScan`).
    fn last_scan(&self) -> Call<'_, i64>;
    /// Brings up the saved connection `uuid`.
    fn activate<'a>(&'a self, uuid: &'a str) -> Call<'a, ()>;
    /// Takes down the active connection `uuid`.
    fn deactivate<'a>(&'a self, uuid: &'a str) -> Call<'a, ()>;
    /// Saves a profile for the Wi-Fi network `ssid` and brings it up.
    fn add_and_activate_wifi<'a>(
        &'a self,
        ssid: &'a str,
        security: WifiSecurity,
        password: Option<&'a str>,
        hidden: bool,
    ) -> Call<'a, ()>;
    /// The saved profile of `uuid`, secrets included where readable.
    fn connection_profile<'a>(&'a self, uuid: &'a str) -> Call<'a, ConnectionProfile>;
    /// Saves `profile` over the connection `uuid`.
    fn update_connection_profile<'a>(
        &'a self,
        uuid: &'a str,
        profile: &'a ConnectionProfile,
    ) -> Call<'a, ()>;
    /// Saves `profile` as a new connection, brings it up if `activate`; returns its UUID.
    fn add_connection_profile<'a>(
        &'a self,
        profile: &'a ConnectionProfile,
        activate: bool,
    ) -> Call<'a, String>;
    /// Imports the VPN configuration at `path` with the plugin `plugin_name`, brings it up
    /// if `activate`; returns its UUID.
    fn import_vpn<'a>(
        &'a self,
        plugin_name: &'a str,
        path: &'a str,
        activate: bool,
    ) -> Call<'a, String>;
    /// Deletes the saved connection `uuid`.
    fn delete_connection<'a>(&'a self, uuid: &'a str) -> Call<'a, ()>;
    /// Unlocks the SIM of the first locked modem with `pin`.
    #[cfg(feature = "mobile")]
    fn send_sim_pin<'a>(&'a self, pin: &'a str) -> Call<'a, ()>;
}
