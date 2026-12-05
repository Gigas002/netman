// SPDX-License-Identifier: GPL-3.0-only

//! Hidden Wi-Fi network connection modal (SSID, security, password).

use netman_tui_ui::{
    atoms::{field, hints},
    molecules::dialog::Dialog,
};
use ratatui::text::Line;

use crate::screens::connections::{HiddenNetworkPrompt, HiddenPromptField};

/// The hidden-network overlay, for a screen `screen_width` columns wide.
pub fn props(prompt: &HiddenNetworkPrompt, screen_width: u16) -> Dialog<'static> {
    let width = 54u16.min(screen_width.saturating_sub(4));
    let mut lines = vec![
        Line::raw(""),
        field::label("SSID", prompt.focused == HiddenPromptField::Ssid),
        prompt.ssid.render_line(true, width),
        Line::raw(""),
        field::label("Security", prompt.focused == HiddenPromptField::Security),
        field::cycler(prompt.security.label()),
        Line::raw(""),
    ];
    if prompt.security.needs_password() {
        lines.push(field::label(
            "Password",
            prompt.focused == HiddenPromptField::Password,
        ));
        lines.push(prompt.password.render_line(prompt.show_password, width));
    } else {
        lines.push(field::note("No password"));
    }
    if let Some(err) = &prompt.error {
        lines.push(Line::raw(""));
        lines.push(field::error(err));
    }
    lines.push(Line::raw(""));
    lines.push(hints::key_hints(&[
        ("Tab", "next field"),
        ("←/→", "security"),
        ("Enter", "connect"),
    ]));
    lines.push(hints::key_hints(&[
        ("Esc", "cancel"),
        ("Ctrl-H", "show/hide password"),
    ]));
    Dialog::new("Hidden Wi-Fi", 54, 16, lines)
}

#[cfg(test)]
mod tests;
