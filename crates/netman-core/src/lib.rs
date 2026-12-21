// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2024 netman contributors
//
// netman is free software: you can redistribute it and/or modify it under the
// terms of the GNU General Public License as published by the Free Software
// Foundation, version 3.

//! Core library for `netman` — TUI applet analogue of network-manager-applet.
//!
//! This crate provides:
//! - [`connection`]: domain types for network connections, devices, and access
//!   points.
//! - [`error`]: unified error type.
//! - [`network`]: the `Network` port a frontend calls; [`nm`]'s `NmClient` implements it.
//! - [`nm`] *(feature = `dbus`)*: live NetworkManager interaction via D-Bus.
//! - Mobile broadband types and NM modem integration *(feature = `mobile`)*.
//!
//! Without the `dbus` feature the library compiles to pure types and helpers
//! that can be used with a mock back-end or in tests.

pub mod connection;
/// The error every fallible call returns.
pub mod error;
pub mod network;
pub mod vpn_plugins;

#[cfg(feature = "dbus")]
pub mod nm;

pub use error::Error;
pub use network::{Network, NetworkEvent};
/// The result of a `netman-core` call.
pub type Result<T> = std::result::Result<T, Error>;
