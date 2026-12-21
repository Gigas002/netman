// SPDX-License-Identifier: GPL-3.0-only

//! Status bar — one-line summary rendered below the main body.

use ratatui::{
    style::{Modifier, Style},
    text::{Line, Span},
};

use netman_core::connection::{ConnectionStatus, NmState};

use netman_tui_ui::tokens::theme;

use crate::screens::connections::ConnectionsScreen;

#[cfg(test)]
mod tests;

/// What the status bar shows: `screen`'s status message, or NetworkManager's state and
/// the active connection.
pub fn props(screen: &ConnectionsScreen) -> Line<'static> {
    if let Some(msg) = &screen.status_message {
        Line::from(Span::styled(
            format!(" {msg}"),
            Style::default().fg(theme::WARN),
        ))
    } else {
        build_status_line(screen)
    }
}

fn build_status_line(screen: &ConnectionsScreen) -> Line<'static> {
    let state_color = if screen.nm_state.is_connected() {
        theme::ACTIVE
    } else {
        theme::WARN
    };

    let indicator = match screen.nm_state {
        NmState::ConnectedGlobal | NmState::ConnectedSite | NmState::ConnectedLocal => '●',
        NmState::Connecting => '◌',
        NmState::Disconnected | NmState::Disconnecting => '○',
        _ => '?',
    };

    let mut spans = vec![
        Span::raw(" "),
        Span::styled(
            indicator.to_string(),
            Style::default()
                .fg(state_color)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(" "),
        Span::styled(
            screen.nm_state.label().to_owned(),
            Style::default().fg(state_color),
        ),
    ];

    // Append active connection summary.
    let active = screen
        .items
        .iter()
        .filter_map(|i| i.as_connection())
        .find(|c| matches!(c.status, ConnectionStatus::Active));

    if let Some(conn) = active {
        spans.push(Span::styled("  ─  ", Style::default().fg(theme::DIM)));
        spans.push(Span::raw(conn.label().to_owned()));

        if let Some(dev) = &conn.device {
            spans.push(Span::styled(
                format!(" [{dev}]"),
                Style::default().fg(theme::DIM),
            ));
        }

        if let Some(ip4) = &conn.ip4 {
            let addr = ip4.address.split('/').next().unwrap_or(&ip4.address);
            spans.push(Span::styled(
                format!("  {addr}"),
                Style::default().fg(theme::DIM),
            ));
        }
    }

    if !screen.networking_enabled {
        spans.push(Span::styled("  ─  ", Style::default().fg(theme::DIM)));
        spans.push(Span::styled(
            "Net: off",
            Style::default()
                .fg(theme::WARN)
                .add_modifier(Modifier::BOLD),
        ));
    }
    if !screen.wireless_enabled {
        spans.push(Span::styled("  ", Style::default()));
        spans.push(Span::styled(
            "Wi-Fi: off",
            Style::default()
                .fg(theme::WARN)
                .add_modifier(Modifier::BOLD),
        ));
    }

    Line::from(spans)
}
