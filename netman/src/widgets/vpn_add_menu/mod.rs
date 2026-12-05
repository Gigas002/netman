// SPDX-License-Identifier: GPL-3.0-only

//! VPN add sub-menu — installed plugins and import entry.

use crate::screens::connections::VpnAddMenu;
use netman_tui_ui::molecules::menu::Menu;

/// The VPN add sub-menu.
pub fn props(menu: &VpnAddMenu) -> Menu<'static> {
    Menu {
        title: "VPN",
        prompt: "Add VPN connection:",
        entries: (0..menu.item_count())
            .map(|idx| menu.item_label(idx))
            .collect(),
        selected: menu.selected,
        hints: &[
            &[("↑↓/jk", "navigate"), ("Enter", "select")],
            &[("Esc", "back")],
        ],
        width: 50,
    }
}

#[cfg(test)]
mod tests;
