// SPDX-License-Identifier: GPL-3.0-only

//! Add-connection type picker (Wi-Fi / Ethernet / VPN).

use netman_tui_ui::molecules::menu::Menu;
use ratatui::{Frame, layout::Rect};

use crate::app::{AddConnectionMenu, NewConnectionKind};

/// Render the add-connection type menu when active.
pub fn render(frame: &mut Frame, area: Rect, menu: &AddConnectionMenu) {
    let menu = Menu {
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
    };
    frame.render_widget(menu, area);
}
