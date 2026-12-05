// SPDX-License-Identifier: GPL-3.0-only

//! Wi-Fi password modal overlay.

use netman_tui_ui::{
    atoms::{field, hints},
    molecules::dialog::Dialog,
};
use ratatui::text::{Line, Span};

use crate::screens::connections::PasswordPrompt;

/// The password prompt overlay, for a screen `screen_width` columns wide.
pub fn props(prompt: &PasswordPrompt, screen_width: u16) -> Dialog<'static> {
    let width = 54u16.min(screen_width.saturating_sub(4));
    let mut lines = vec![
        field::labelled("Network: ", Span::raw(prompt.ssid.clone())),
        field::labelled("Security: ", Span::raw(prompt.security.label())),
        Line::raw(""),
        field::note("Password"),
        prompt.input.render_line(prompt.show_password, width),
    ];
    if let Some(err) = &prompt.error {
        lines.push(Line::raw(""));
        lines.push(field::error(err));
    }
    lines.push(Line::raw(""));
    lines.push(hints::key_hints(&[
        ("Enter", "connect"),
        ("Esc", "cancel"),
        ("Ctrl-H", "show/hide"),
    ]));
    Dialog::new("Connect to Wi-Fi", 54, 11, lines)
}

#[cfg(test)]
mod tests;
