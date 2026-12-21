// SPDX-License-Identifier: GPL-3.0-only

//! SIM PIN unlock modal overlay.

use netman_tui_ui::{
    atoms::{field, hints},
    molecules::dialog::Dialog,
};
use ratatui::text::{Line, Span};

use crate::screens::connections::PinUnlockPrompt;

/// The SIM PIN unlock overlay, for a screen `screen_width` columns wide.
pub fn props(prompt: &PinUnlockPrompt, screen_width: u16) -> Dialog<'static> {
    let width = 54u16.min(screen_width.saturating_sub(4));
    let mut lines = vec![
        field::labelled("Modem: ", Span::raw(prompt.label.clone())),
        Line::raw(""),
        field::note("SIM PIN"),
        prompt.input.render_line(false, width),
    ];
    if let Some(err) = &prompt.error {
        lines.push(Line::raw(""));
        lines.push(field::error(err));
    }
    lines.push(Line::raw(""));
    lines.push(hints::key_hints(&[("Enter", "unlock"), ("Esc", "cancel")]));
    Dialog::new("Unlock SIM", 54, 11, lines)
}

#[cfg(test)]
mod tests;
