// SPDX-License-Identifier: GPL-3.0-only

//! VPN add sub-menu — installed plugins and import entry.

use netman_tui_ui::molecules::menu::Menu;
use ratatui::{Frame, layout::Rect};

use crate::app::VpnAddMenu;

/// Render the VPN add sub-menu when active.
pub fn render(frame: &mut Frame, area: Rect, menu: &VpnAddMenu) {
    let menu = Menu {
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
    };
    frame.render_widget(menu, area);
}
