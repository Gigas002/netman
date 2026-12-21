// SPDX-License-Identifier: GPL-3.0-only

//! The keys: the bottom bar's hints and the help overlay.

use netman_tui_ui::{atoms::hints, molecules::help::Help};
use ratatui::text::Line;

#[cfg(test)]
mod tests;

/// The bottom bar's keys.
pub const KEY_HINTS: &[(&str, &str)] = &[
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

/// The bottom bar: the keys, and `[DEMO]` in demo mode.
pub fn hint_bar(demo: bool) -> Line<'static> {
    hints::hint_bar(KEY_HINTS, demo.then_some("[DEMO]"))
}

/// The help overlay.
pub const HELP: Help = Help {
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
