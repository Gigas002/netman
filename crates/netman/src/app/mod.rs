// SPDX-License-Identifier: GPL-3.0-only

//! Start-up: connect to NetworkManager (or fall back to the demo), put the terminal in
//! TUI mode, and run the loop with the real ports until the user quits.

pub mod events;

use std::io;

use anyhow::Result;
use netman_core::{Network, NetworkEvent};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::crossterm::{
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use tokio::sync::mpsc::UnboundedReceiver;
use tracing::{info, instrument};

use crate::screens::connections::{ConnectionsScreen, view, view_model};
use crate::settings::Settings;
use crate::ui::{self, Ports};
use events::TerminalEvents;

/// Run the TUI application, blocking until the user exits.
#[instrument(skip(settings))]
pub async fn run(settings: Settings) -> Result<()> {
    let (mut screen, network, network_events) = connect(&settings).await;

    let mut terminal = TerminalGuard::enter()?;

    info!("netman started");

    let mut events = TerminalEvents::new(&settings, network_events);
    let mut draw = |screen: &ConnectionsScreen| -> io::Result<()> {
        terminal.draw(|frame| view::draw(frame, &view_model::build(screen, frame.area())))?;
        Ok(())
    };
    ui::run(
        &mut screen,
        Ports {
            network: network.as_deref(),
            events: &mut events,
            draw: &mut draw,
        },
    )
    .await
}

/// The screen, NetworkManager and its change signals; the demo, with neither, when
/// NetworkManager isn't there (or the `dbus` feature is off).
async fn connect(
    settings: &Settings,
) -> (
    ConnectionsScreen,
    Option<Box<dyn Network>>,
    Option<UnboundedReceiver<NetworkEvent>>,
) {
    #[cfg(feature = "dbus")]
    match netman_core::nm::NmClient::connect().await {
        Ok(nm) => {
            let network_events = nm.watch_changes().await.ok();
            let mut screen = ConnectionsScreen::live(settings.show_detail);
            let _ = screen.refresh(Some(&nm)).await;
            return (screen, Some(Box::new(nm)), network_events);
        }
        Err(e) => {
            tracing::warn!(error = %e, "NetworkManager not available, falling back to demo mode");
        }
    }
    (ConnectionsScreen::demo(settings.show_detail), None, None)
}

/// The terminal in TUI mode: raw input and the alternate screen.
///
/// Dropping the guard restores the terminal, so every way out of `run` does,
/// errors included; the panic hook does the same on a panic.
struct TerminalGuard(Terminal<CrosstermBackend<std::io::Stdout>>);

impl TerminalGuard {
    fn enter() -> Result<Self> {
        install_panic_hook();
        let terminal = Terminal::new(CrosstermBackend::new(std::io::stdout()))?;
        enable_raw_mode()?;
        // The guard exists from here on: a failure below restores raw mode too.
        let mut guard = Self(terminal);
        crate::logger::set_terminal_in_use(true);
        // Bracketed paste: a paste arrives as one Event::Paste instead of
        // key presses, where a newline would act as Enter.
        execute!(
            guard.backend_mut(),
            EnterAlternateScreen,
            ratatui::crossterm::event::EnableBracketedPaste
        )?;
        guard.hide_cursor()?;
        Ok(guard)
    }
}

impl std::ops::Deref for TerminalGuard {
    type Target = Terminal<CrosstermBackend<std::io::Stdout>>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for TerminalGuard {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        restore_terminal();
    }
}

/// Leave the alternate screen, show the cursor and turn raw mode off.
/// Safe to call when the terminal is already restored.
fn restore_terminal() {
    let _ = execute!(
        std::io::stdout(),
        ratatui::crossterm::event::DisableBracketedPaste,
        LeaveAlternateScreen,
        ratatui::crossterm::cursor::Show
    );
    let _ = disable_raw_mode();
    crate::logger::set_terminal_in_use(false);
}

/// Restore the terminal before the panic message is printed, so the message
/// is readable and the shell isn't left in raw mode.
fn install_panic_hook() {
    static INSTALLED: std::sync::Once = std::sync::Once::new();
    INSTALLED.call_once(|| {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            restore_terminal();
            previous(info);
        }));
    });
}
