// SPDX-License-Identifier: GPL-3.0-only

//! What the connections screen shows, built from its state without drawing: the list, the
//! detail panel, the status and hint lines, the help, and the open dialogs.

use netman_tui_ui::molecules::{dialog::Dialog, menu::Menu};
use ratatui::layout::Rect;
use ratatui::text::Line;

use super::ConnectionsScreen;
use crate::widgets::{
    add_connection_menu, connection_editor, connection_list, delete_confirm_prompt, detail_panel,
    hidden_network_prompt, keys, password_prompt, status_bar, vpn_add_menu, vpn_import_prompt,
};

#[cfg(test)]
mod tests;

/// A dialog or menu over the screen.
#[derive(Debug, Clone, PartialEq)]
pub enum Overlay {
    /// A dialog.
    Dialog(Dialog<'static>),
    /// A menu.
    Menu(Menu<'static>),
}

/// The whole screen.
#[derive(Debug, Clone, PartialEq)]
pub struct ConnectionsVm {
    /// The connection list.
    pub list: connection_list::Props,
    /// The detail panel, when shown.
    pub detail: Option<detail_panel::Props>,
    /// The status line.
    pub status: Line<'static>,
    /// The hint bar.
    pub hints: Line<'static>,
    /// Whether the help is open.
    pub help: bool,
    /// The open dialogs, drawn in this order.
    pub overlays: Vec<Overlay>,
}

/// What `screen` shows on a terminal of `area`.
pub fn build(screen: &ConnectionsScreen, area: Rect) -> ConnectionsVm {
    let width = area.width;
    let mut overlays = Vec::new();
    if let Some(prompt) = &screen.password_prompt {
        overlays.push(Overlay::Dialog(password_prompt::props(prompt, width)));
    }
    #[cfg(feature = "mobile")]
    if let Some(prompt) = &screen.pin_unlock_prompt {
        overlays.push(Overlay::Dialog(crate::widgets::pin_prompt::props(
            prompt, width,
        )));
    }
    if let Some(prompt) = &screen.hidden_network_prompt {
        overlays.push(Overlay::Dialog(hidden_network_prompt::props(prompt, width)));
    }
    if let Some(menu) = &screen.add_connection_menu {
        overlays.push(Overlay::Menu(add_connection_menu::props(menu)));
    }
    if let Some(menu) = &screen.vpn_add_menu {
        overlays.push(Overlay::Menu(vpn_add_menu::props(menu)));
    }
    if let Some(prompt) = &screen.vpn_import_prompt {
        overlays.push(Overlay::Dialog(vpn_import_prompt::props(prompt, width)));
    }
    if let Some(editor) = &screen.connection_editor {
        overlays.push(Overlay::Dialog(connection_editor::props(editor, width)));
    }
    if let Some(prompt) = &screen.delete_confirm_prompt {
        overlays.push(Overlay::Dialog(delete_confirm_prompt::props(prompt)));
    }
    ConnectionsVm {
        list: connection_list::props(screen),
        detail: screen.show_detail.then(|| detail_panel::props(screen)),
        status: status_bar::props(screen),
        hints: keys::hint_bar(screen.demo_mode),
        help: screen.show_help,
        overlays,
    }
}
