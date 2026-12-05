// SPDX-License-Identifier: GPL-3.0-only

//! Wi-Fi password modal overlay.

use netman_tui_ui::{
    atoms::{field, hints},
    molecules::dialog::Dialog,
};
use ratatui::{
    Frame,
    layout::Rect,
    text::{Line, Span},
};

use crate::app::PasswordPrompt;

/// Render the password prompt overlay when active.
pub fn render(frame: &mut Frame, area: Rect, prompt: &PasswordPrompt) {
    let width = 54u16.min(area.width.saturating_sub(4));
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
    frame.render_widget(Dialog::new("Connect to Wi-Fi", 54, 11, lines), area);
}
