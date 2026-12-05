// SPDX-License-Identifier: GPL-3.0-only

//! TUI rendering layer.
//!
//! Each sub-module owns exactly one visual element.  `draw` is the single
//! entry point called from the event loop: it lays out the frame and delegates
//! to each element's render function.

mod add_connection_menu;
mod connection_editor;
mod connection_list;
mod delete_confirm_prompt;
mod detail_panel;
mod hidden_network_prompt;
mod password_prompt;
#[cfg(feature = "mobile")]
mod pin_prompt;
mod status_bar;
mod text_input;
mod vpn_add_menu;
mod vpn_import_prompt;

#[cfg(test)]
mod tests;

pub use text_input::TextInput;

use netman_tui_ui::{atoms::hints, molecules::help::Help};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    widgets::Paragraph,
};

use crate::app::App;

/// Main draw call — invoked once per tick from the event loop.
pub fn draw(frame: &mut Frame, app: &App) {
    let area = frame.area();

    // Outer vertical split: body + status + keys.
    let [body_area, status_area, keys_area] = Layout::vertical([
        Constraint::Min(0),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .areas(area);

    // Horizontal split for body: list + optional detail panel.
    let (list_area, detail_area) = if app.show_detail {
        let split = Layout::horizontal([Constraint::Percentage(45), Constraint::Percentage(55)])
            .split(body_area);
        (split[0], Some(split[1]))
    } else {
        (body_area, None)
    };

    connection_list::render(frame, list_area, app);

    if let Some(area) = detail_area {
        detail_panel::render(frame, area, app);
    }

    status_bar::render(frame, status_area, app);
    render_key_hints(frame, keys_area, app);

    if app.show_help {
        render_help_overlay(frame, area);
    }

    if let Some(prompt) = &app.password_prompt {
        password_prompt::render(frame, area, prompt);
    }

    #[cfg(feature = "mobile")]
    if let Some(prompt) = &app.pin_unlock_prompt {
        pin_prompt::render(frame, area, prompt);
    }

    if let Some(prompt) = &app.hidden_network_prompt {
        hidden_network_prompt::render(frame, area, prompt);
    }

    if let Some(menu) = &app.add_connection_menu {
        add_connection_menu::render(frame, area, menu);
    }

    if let Some(menu) = &app.vpn_add_menu {
        vpn_add_menu::render(frame, area, menu);
    }

    if let Some(prompt) = &app.vpn_import_prompt {
        vpn_import_prompt::render(frame, area, prompt);
    }

    if let Some(editor) = &app.connection_editor {
        connection_editor::render(frame, area, editor);
    }

    if let Some(prompt) = &app.delete_confirm_prompt {
        delete_confirm_prompt::render(frame, area, prompt);
    }
}

// ── Key hints bar ─────────────────────────────────────────────────────────────

const KEY_HINTS: &[(&str, &str)] = &[
    ("↑↓/jk", "Navigate"),
    ("Enter", "Connect"),
    ("d", "Disconnect"),
    ("D", "Delete"),
    ("e", "Edit"),
    ("a", "Add"),
    ("r", "Scan"),
    ("n", "Net"),
    ("w", "Wi-Fi"),
    ("Tab", "Detail"),
    ("?", "Help"),
    ("q", "Quit"),
];

fn render_key_hints(frame: &mut Frame, area: Rect, app: &App) {
    let tag = app.demo_mode.then_some("[DEMO]");
    frame.render_widget(Paragraph::new(hints::hint_bar(KEY_HINTS, tag)), area);
}

// ── Help overlay ──────────────────────────────────────────────────────────────

const HELP: Help = Help {
    heading: "netman — Help",
    sections: &[
        (
            "Navigation",
            &[
                ("↑ / k", "Move selection up"),
                ("↓ / j", "Move selection down"),
            ],
        ),
        (
            "Connection",
            &[
                ("Enter", "Connect to selected network"),
                ("d / Del", "Disconnect selected network"),
                ("D", "Delete selected saved profile"),
                ("e", "Edit selected saved profile"),
                ("a", "Add new connection"),
                ("r / F5", "Scan for Wi-Fi networks"),
                ("n", "Toggle networking on/off"),
                ("w", "Toggle Wi-Fi radio on/off"),
            ],
        ),
        (
            "View",
            &[
                ("Tab / p", "Toggle detail panel"),
                ("?", "Toggle this help"),
                ("Esc", "Close overlay"),
            ],
        ),
        ("General", &[("q", "Quit netman"), ("Ctrl+C", "Force quit")]),
    ],
};

fn render_help_overlay(frame: &mut Frame, area: Rect) {
    frame.render_widget(HELP, area);
}
