// SPDX-License-Identifier: GPL-3.0-only

//! SIM PIN unlock modal overlay.

use netman_tui_ui::{
    atoms::{field, hints},
    molecules::dialog::Dialog,
};
use ratatui::{
    Frame,
    layout::Rect,
    text::{Line, Span},
};

use crate::app::PinUnlockPrompt;

/// Render the SIM PIN unlock overlay when active.
pub fn render(frame: &mut Frame, area: Rect, prompt: &PinUnlockPrompt) {
    let width = 54u16.min(area.width.saturating_sub(4));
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
    frame.render_widget(Dialog::new("Unlock SIM", 54, 11, lines), area);
}
