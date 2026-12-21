// SPDX-License-Identifier: GPL-3.0-only
use thiserror::Error;

/// Unified error type for `netman-core`.
#[derive(Debug, Error)]
pub enum Error {
    /// The bus call failed.
    #[error("D-Bus error: {0}")]
    DBus(String),

    /// NetworkManager is not on the bus.
    #[error("NetworkManager is not running or not reachable")]
    NmUnavailable,

    /// No device by that name or path.
    #[error("device not found: {0}")]
    DeviceNotFound(String),

    /// No connection with that UUID.
    #[error("connection not found: {0}")]
    ConnectionNotFound(String),

    /// No access point with that SSID.
    #[error("access point not found: {0}")]
    AccessPointNotFound(String),

    /// NetworkManager returned something unexpected.
    #[error("invalid state: {0}")]
    InvalidState(String),

    /// NetworkManager refused the request.
    #[error("operation failed: {0}")]
    OperationFailed(String),
}

#[cfg(feature = "dbus")]
impl From<zbus::Error> for Error {
    fn from(e: zbus::Error) -> Self {
        Self::DBus(e.to_string())
    }
}

#[cfg(feature = "dbus")]
impl From<zbus::fdo::Error> for Error {
    fn from(e: zbus::fdo::Error) -> Self {
        Self::DBus(e.to_string())
    }
}

#[cfg(test)]
mod tests;
