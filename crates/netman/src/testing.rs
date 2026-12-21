// SPDX-License-Identifier: GPL-3.0-only

//! Hand-written fakes at the ports, for tests.

use std::sync::{Arc, Mutex};

use netman_core::Error;

use crate::ui::events::{Events, Waiting, Wake};
use netman_core::connection::{Connection, ConnectionProfile, NmState, WifiSecurity};
use netman_core::network::{Call, Network};

/// What the fake network holds and what it was asked.
#[derive(Debug, Clone)]
pub struct NetworkState {
    /// The overall state it reports.
    pub nm_state: NmState,
    /// Whether networking is on.
    pub networking: bool,
    /// Whether the Wi-Fi radio is on.
    pub wireless: bool,
    /// The connections it lists.
    pub connections: Vec<Connection>,
    /// Its `LastScan`.
    pub last_scan: i64,
    /// The profile it returns for any UUID; `None` fails the read.
    pub profile: Option<ConnectionProfile>,
    /// When set, every change fails with this message.
    pub refuse: Option<String>,
    /// Every change asked for, in order.
    pub calls: Vec<String>,
}

impl Default for NetworkState {
    fn default() -> Self {
        Self {
            nm_state: NmState::ConnectedGlobal,
            networking: true,
            wireless: true,
            connections: Vec::new(),
            last_scan: 100,
            profile: None,
            refuse: None,
            calls: Vec::new(),
        }
    }
}

/// A network in memory: it reads from a shared [`NetworkState`] and records each change;
/// clones share the state, so a test keeps one to look at.
#[derive(Debug, Clone, Default)]
pub struct FakeNetwork(pub Arc<Mutex<NetworkState>>);

impl FakeNetwork {
    /// The changes asked for so far.
    pub fn calls(&self) -> Vec<String> {
        self.0.lock().unwrap().calls.clone()
    }

    fn read<T: Send + 'static>(&self, f: impl FnOnce(&NetworkState) -> T) -> Call<'_, T> {
        let value = f(&self.0.lock().unwrap());
        Box::pin(async move { Ok(value) })
    }

    fn change<T: Send + 'static>(
        &self,
        call: String,
        f: impl FnOnce(&mut NetworkState) -> T,
    ) -> Call<'_, T> {
        let mut state = self.0.lock().unwrap();
        state.calls.push(call);
        let result = match &state.refuse {
            Some(why) => Err(Error::OperationFailed(why.clone())),
            None => Ok(f(&mut state)),
        };
        Box::pin(async move { result })
    }
}

impl Network for FakeNetwork {
    fn state(&self) -> Call<'_, NmState> {
        self.read(|s| s.nm_state)
    }
    fn networking_enabled(&self) -> Call<'_, bool> {
        self.read(|s| s.networking)
    }
    fn wireless_enabled(&self) -> Call<'_, bool> {
        self.read(|s| s.wireless)
    }
    fn set_networking_enabled(&self, enabled: bool) -> Call<'_, ()> {
        self.change(format!("networking {enabled}"), |s| s.networking = enabled)
    }
    fn set_wireless_enabled(&self, enabled: bool) -> Call<'_, ()> {
        self.change(format!("wireless {enabled}"), |s| s.wireless = enabled)
    }
    fn connections(&self) -> Call<'_, Vec<Connection>> {
        self.read(|s| s.connections.clone())
    }
    fn request_wifi_scan(&self) -> Call<'_, ()> {
        self.change("scan".into(), |_| ())
    }
    fn last_scan(&self) -> Call<'_, i64> {
        self.read(|s| s.last_scan)
    }
    fn activate<'a>(&'a self, uuid: &'a str) -> Call<'a, ()> {
        self.change(format!("activate {uuid}"), |_| ())
    }
    fn deactivate<'a>(&'a self, uuid: &'a str) -> Call<'a, ()> {
        self.change(format!("deactivate {uuid}"), |_| ())
    }
    fn add_and_activate_wifi<'a>(
        &'a self,
        ssid: &'a str,
        security: WifiSecurity,
        password: Option<&'a str>,
        hidden: bool,
    ) -> Call<'a, ()> {
        self.change(
            format!("wifi {ssid} {security:?} {password:?} hidden={hidden}"),
            |_| (),
        )
    }
    fn connection_profile<'a>(&'a self, uuid: &'a str) -> Call<'a, ConnectionProfile> {
        let profile = self.0.lock().unwrap().profile.clone();
        let uuid = uuid.to_owned();
        Box::pin(async move { profile.ok_or(Error::ConnectionNotFound(uuid)) })
    }
    fn update_connection_profile<'a>(
        &'a self,
        uuid: &'a str,
        _profile: &'a ConnectionProfile,
    ) -> Call<'a, ()> {
        self.change(format!("update {uuid}"), |_| ())
    }
    fn add_connection_profile<'a>(
        &'a self,
        _profile: &'a ConnectionProfile,
        activate: bool,
    ) -> Call<'a, String> {
        self.change(format!("add activate={activate}"), |_| {
            "new-uuid".to_owned()
        })
    }
    fn import_vpn<'a>(
        &'a self,
        plugin_name: &'a str,
        path: &'a str,
        activate: bool,
    ) -> Call<'a, String> {
        self.change(
            format!("import {plugin_name} {path} activate={activate}"),
            |_| "vpn-uuid".to_owned(),
        )
    }
    fn delete_connection<'a>(&'a self, uuid: &'a str) -> Call<'a, ()> {
        self.change(format!("delete {uuid}"), |_| ())
    }
    #[cfg(feature = "mobile")]
    fn send_sim_pin<'a>(&'a self, pin: &'a str) -> Call<'a, ()> {
        self.change(format!("pin {pin}"), |_| ())
    }
}

/// Runs `future` to its end on a fresh single-threaded runtime.
pub fn block_on<F: std::future::Future>(future: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a test runtime")
        .block_on(future)
}

/// Wake-ups from a script, in order; `Failed` once it runs out, so a loop never hangs.
#[derive(Debug, Default)]
pub struct ScriptedEvents(pub std::collections::VecDeque<Wake>);

impl ScriptedEvents {
    /// The wake-ups `wakes`, in order.
    pub fn new(wakes: impl IntoIterator<Item = Wake>) -> Self {
        Self(wakes.into_iter().collect())
    }
}

impl Events for ScriptedEvents {
    fn next(&mut self) -> Waiting<'_> {
        let wake = self
            .0
            .pop_front()
            .unwrap_or_else(|| Wake::Failed("script over".into()));
        Box::pin(async move { wake })
    }
}
