// SPDX-License-Identifier: GPL-3.0-only

//! The connections screen's pieces: each turns the screen's state into what
//! `netman-tui-ui` draws (its dialogs and menus, or lines for the panels).

pub mod add_connection_menu;
pub mod connection_editor;
pub mod connection_list;
pub mod delete_confirm_prompt;
pub mod detail_panel;
pub mod hidden_network_prompt;
pub mod keys;
pub mod password_prompt;
#[cfg(feature = "mobile")]
pub mod pin_prompt;
pub mod status_bar;
pub mod vpn_add_menu;
pub mod vpn_import_prompt;
