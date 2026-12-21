// SPDX-License-Identifier: GPL-3.0-only

//! The terminal's loop: [`run`] drives the connections screen from NetworkManager and
//! the [`events::Events`] port, and draws through a function it is given, so the loop is
//! tested without a terminal, a bus or waiting.
//!
//! It draws once per wake-up: a key, a network change signal, a fallback tick, or a scan
//! timer. Between them it sleeps; nothing on screen can change.

pub mod events;

use std::io;

use anyhow::Result;
use netman_core::Network;
use tracing::warn;

use crate::screens::connections::{Action, ConnectionsScreen};
use events::{Events, Wake};

#[cfg(test)]
mod tests;

/// The loop's ports.
pub struct Ports<'a> {
    /// NetworkManager; `None` in demo mode.
    pub network: Option<&'a dyn Network>,
    /// What wakes the loop.
    pub events: &'a mut dyn Events,
    /// Draws the screen.
    pub draw: &'a mut dyn FnMut(&ConnectionsScreen) -> io::Result<()>,
}

/// Runs until the user quits.
///
/// # Errors
///
/// `draw`'s, or the input's when it breaks.
pub async fn run(screen: &mut ConnectionsScreen, ports: Ports<'_>) -> Result<()> {
    let Ports {
        network,
        events,
        draw,
    } = ports;
    loop {
        draw(screen)?;
        match events.next().await {
            Wake::Tick => {
                if let Err(e) = screen.refresh(network).await {
                    warn!(error = %e, "refresh failed");
                }
            }
            Wake::StateChanged => {
                screen.clear_inflight_status();
                if let Err(e) = screen.refresh(network).await {
                    warn!(error = %e, "refresh after state change failed");
                }
            }
            Wake::NetworkChanged => {
                if let Err(e) = screen.refresh(network).await {
                    warn!(error = %e, "refresh after network change failed");
                }
            }
            Wake::AutoScan => screen.on_auto_scan(network).await,
            Wake::Key(code, modifiers) => match screen.handle_key(code, modifiers) {
                Action::Quit => return Ok(()),
                action => screen.perform(network, action).await,
            },
            Wake::Paste(text) => screen.handle_paste(&text),
            Wake::Other => {}
            Wake::Failed(why) => return Err(anyhow::anyhow!(why)),
        }
    }
}
