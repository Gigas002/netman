// SPDX-License-Identifier: GPL-3.0-only

//! D-Bus signal subscription and filtering for NetworkManager (and ModemManager
//! under the `mobile` feature).
//!
//! Uses a small, fixed set of `path_namespace` match rules so there are no
//! per-object proxies to create or tear down as devices, active connections,
//! and access points come and go. Signals that cannot change anything
//! `netman-core` exposes (such as `AccessPoint.LastSeen`, `Device.Wireless.Bitrate`,
//! `Device.Statistics`, or routing tables) are filtered out here.

use std::collections::HashMap;
use std::num::NonZeroUsize;

use tokio::sync::mpsc::UnboundedReceiver;
use tokio_stream::StreamExt;
use zbus::{Connection, MatchRule, Variant, message::Type};

use crate::{Result, error::Error, network::NetworkEvent};

#[cfg(test)]
mod tests;

const NM_SERVICE: &str = "org.freedesktop.NetworkManager";
const NM_PATH_NAMESPACE: &str = "/org/freedesktop/NetworkManager";
#[cfg(feature = "mobile")]
const MM_SERVICE: &str = "org.freedesktop.ModemManager1";
#[cfg(feature = "mobile")]
const MM_PATH_NAMESPACE: &str = "/org/freedesktop/ModemManager1";

const STREAM_QUEUE_CAPACITY: usize = 256;

/// Subscribe to NetworkManager (and, under `mobile`, ModemManager) D-Bus signals
/// that can affect the state returned by [`crate::nm::NmClient`].
///
/// The returned channel receives classified [`NetworkEvent`] values until the
/// D-Bus connection ends or the receiver is dropped (which terminates the
/// watcher task and removes its match rules).
pub(crate) async fn watch_changes(conn: &Connection) -> Result<UnboundedReceiver<NetworkEvent>> {
    let nm_rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(NM_SERVICE)
        .path_namespace(NM_PATH_NAMESPACE)
        .build()?;
    let owner_rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender("org.freedesktop.DBus")
        .interface("org.freedesktop.DBus")
        .member("NameOwnerChanged")
        .add_arg(NM_SERVICE)
        .build()?;

    let queue = NonZeroUsize::new(STREAM_QUEUE_CAPACITY);
    let nm_stream = zbus::MessageStream::for_match_rule(nm_rule, conn, queue)
        .await
        .map_err(|e| Error::DBus(e.to_string()))?;
    let owner_stream = zbus::MessageStream::for_match_rule(owner_rule, conn, queue)
        .await
        .map_err(|e| Error::DBus(e.to_string()))?;

    let stream = nm_stream.merge(owner_stream);

    #[cfg(feature = "mobile")]
    let stream = {
        let mm_rule = MatchRule::builder()
            .msg_type(Type::Signal)
            .sender(MM_SERVICE)
            .path_namespace(MM_PATH_NAMESPACE)
            .build()?;
        let mm_stream = zbus::MessageStream::for_match_rule(mm_rule, conn, queue)
            .await
            .map_err(|e| Error::DBus(e.to_string()))?;
        stream.merge(mm_stream)
    };

    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();

    tokio::spawn(async move {
        tokio::pin!(stream);
        loop {
            tokio::select! {
                () = tx.closed() => break,
                next = stream.next() => {
                    let Some(msg) = next else {
                        break;
                    };
                    let Ok(msg) = msg else {
                        continue;
                    };
                    if let Some(event) = classify_message(&msg)
                        && tx.send(event).is_err()
                    {
                        break;
                    }
                }
            }
        }
    });

    Ok(rx)
}

/// Classify a raw D-Bus signal message into a [`NetworkEvent`], or `None` if it
/// cannot affect any state `netman-core` exposes.
pub(crate) fn classify_message(msg: &zbus::Message) -> Option<NetworkEvent> {
    let header = msg.header();
    if header.message_type() != Type::Signal {
        return None;
    }
    let interface = header.interface()?.as_str();
    let member = header.member()?.as_str();

    if interface == "org.freedesktop.DBus.Properties" && member == "PropertiesChanged" {
        let body = msg.body();
        let (prop_iface, changed, invalidated): (&str, HashMap<&str, Variant<'_>>, Vec<&str>) =
            body.deserialize().ok()?;
        let props = changed.keys().copied().chain(invalidated);
        return classify_properties_changed(prop_iface, props);
    }

    if interface == "org.freedesktop.DBus" && member == "NameOwnerChanged" {
        let body = msg.body();
        let (name, _old_owner, _new_owner): (&str, &str, &str) = body.deserialize().ok()?;
        return (name == NM_SERVICE).then_some(NetworkEvent::Changed);
    }

    classify_signal(interface, member)
}

/// Classify a non-`PropertiesChanged` D-Bus signal by `(interface, member)`.
fn classify_signal(interface: &str, member: &str) -> Option<NetworkEvent> {
    match (interface, member) {
        ("org.freedesktop.NetworkManager.Connection.Active", "StateChanged")
        | ("org.freedesktop.NetworkManager.VPN.Connection", "VpnStateChanged") => {
            Some(NetworkEvent::ActiveStateChanged)
        }
        ("org.freedesktop.NetworkManager", "StateChanged" | "DeviceAdded" | "DeviceRemoved")
        | ("org.freedesktop.NetworkManager.Settings", "NewConnection" | "ConnectionRemoved")
        | ("org.freedesktop.NetworkManager.Settings.Connection", "Updated" | "Removed")
        | ("org.freedesktop.NetworkManager.Device", "StateChanged")
        | (
            "org.freedesktop.NetworkManager.Device.Wireless",
            "AccessPointAdded" | "AccessPointRemoved",
        ) => Some(NetworkEvent::Changed),
        #[cfg(feature = "mobile")]
        ("org.freedesktop.DBus.ObjectManager", "InterfacesAdded" | "InterfacesRemoved") => {
            Some(NetworkEvent::Changed)
        }
        _ => None,
    }
}

/// Classify a `org.freedesktop.DBus.Properties.PropertiesChanged` signal by its
/// target interface and the names of changed/invalidated properties.
fn classify_properties_changed<'a>(
    interface: &str,
    props: impl IntoIterator<Item = &'a str>,
) -> Option<NetworkEvent> {
    match interface {
        "org.freedesktop.NetworkManager.Connection.Active" => {
            let mut matched = false;
            for prop in props {
                if prop == "State" {
                    return Some(NetworkEvent::ActiveStateChanged);
                }
                if matches!(prop, "Uuid" | "Devices" | "Ip4Config" | "Ip6Config") {
                    matched = true;
                }
            }
            matched.then_some(NetworkEvent::Changed)
        }
        "org.freedesktop.NetworkManager" => props
            .into_iter()
            .any(|p| {
                matches!(
                    p,
                    "State"
                        | "Connectivity"
                        | "Devices"
                        | "ActiveConnections"
                        | "NetworkingEnabled"
                        | "WirelessEnabled"
                )
            })
            .then_some(NetworkEvent::Changed),
        "org.freedesktop.NetworkManager.Settings" => props
            .into_iter()
            .any(|p| p == "Connections")
            .then_some(NetworkEvent::Changed),
        "org.freedesktop.NetworkManager.Device" => props
            .into_iter()
            .any(|p| {
                matches!(
                    p,
                    "Interface"
                        | "DeviceType"
                        | "State"
                        | "Udi"
                        | "ActiveConnection"
                        | "Ip4Config"
                        | "Ip6Config"
                )
            })
            .then_some(NetworkEvent::Changed),
        "org.freedesktop.NetworkManager.Device.Wireless" => props
            .into_iter()
            .any(|p| matches!(p, "LastScan" | "AccessPoints" | "ActiveAccessPoint"))
            .then_some(NetworkEvent::Changed),
        "org.freedesktop.NetworkManager.AccessPoint" => props
            .into_iter()
            .any(|p| {
                matches!(
                    p,
                    "Ssid"
                        | "Strength"
                        | "Flags"
                        | "WpaFlags"
                        | "RsnFlags"
                        | "Frequency"
                        | "HwAddress"
                )
            })
            .then_some(NetworkEvent::Changed),
        "org.freedesktop.NetworkManager.IP4Config" => props
            .into_iter()
            .any(|p| matches!(p, "AddressData" | "Gateway" | "NameserverData"))
            .then_some(NetworkEvent::Changed),
        "org.freedesktop.NetworkManager.IP6Config" => props
            .into_iter()
            .any(|p| matches!(p, "AddressData" | "Gateway" | "Nameservers"))
            .then_some(NetworkEvent::Changed),
        #[cfg(feature = "mobile")]
        "org.freedesktop.NetworkManager.Device.Modem" => props
            .into_iter()
            .any(|p| {
                matches!(
                    p,
                    "ModemCapabilities" | "CurrentCapabilities" | "OperatorCode" | "Apn"
                )
            })
            .then_some(NetworkEvent::Changed),
        #[cfg(feature = "mobile")]
        "org.freedesktop.ModemManager1.Modem" => props
            .into_iter()
            .any(|p| {
                matches!(
                    p,
                    "SignalQuality" | "UnlockRequired" | "Sim" | "AccessTechnologies"
                )
            })
            .then_some(NetworkEvent::Changed),
        #[cfg(feature = "mobile")]
        "org.freedesktop.ModemManager1.Modem.Modem3gpp" => props
            .into_iter()
            .any(|p| p == "OperatorName")
            .then_some(NetworkEvent::Changed),
        _ => None,
    }
}
