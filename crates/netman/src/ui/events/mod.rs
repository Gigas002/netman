// SPDX-License-Identifier: GPL-3.0-only

//! The loop's input port: what woke it up.

use std::future::Future;
use std::pin::Pin;

use ratatui::crossterm::event::{KeyCode, KeyModifiers};

/// What woke the loop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Wake {
    /// Time for a fallback refresh of NetworkManager.
    Tick,
    /// An active connection changed state (clears in-flight status and refreshes).
    StateChanged,
    /// NetworkManager (or ModemManager) reported a change (refreshes without
    /// clearing in-flight activation/deactivation status).
    NetworkChanged,
    /// Time for a background Wi-Fi scan.
    AutoScan,
    /// A key was pressed.
    Key(KeyCode, KeyModifiers),
    /// Text was pasted.
    Paste(String),
    /// Anything else (a resize, a key released): the screen is drawn again.
    Other,
    /// The input broke: the loop ends with this error.
    Failed(String),
}

/// Waiting for the next [`Wake`].
pub type Waiting<'a> = Pin<Box<dyn Future<Output = Wake> + 'a>>;

/// Where the loop's wake-ups come from.
pub trait Events {
    /// Waits for the next thing to happen.
    fn next(&mut self) -> Waiting<'_>;
}
