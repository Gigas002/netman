// SPDX-License-Identifier: GPL-3.0-only

//! Add-connection type picker (Wi-Fi / Ethernet / VPN).

use crate::screens::connections::{AddConnectionMenu, NewConnectionKind};
use netman_tui_ui::molecules::menu::Menu;

/// The add-connection type menu.
pub fn props(menu: &AddConnectionMenu) -> Menu<'static> {
    Menu {
        title: "Add connection",
        prompt: "Choose connection type:",
        entries: NewConnectionKind::all()
            .iter()
            .map(|kind| kind.label().to_owned())
            .collect(),
        selected: menu.selected,
        hints: &[
            &[("↑↓/jk", "navigate"), ("Enter", "select")],
            &[("Esc", "cancel")],
        ],
        width: 44,
    }
}

#[cfg(test)]
mod tests;
