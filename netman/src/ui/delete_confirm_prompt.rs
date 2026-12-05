// SPDX-License-Identifier: GPL-3.0-only

//! Delete-connection confirmation modal.

use netman_tui_ui::{
    atoms::{field, hints},
    molecules::dialog::{Dialog, Tone},
    tokens::theme,
};
use ratatui::{
    Frame,
    layout::Rect,
    text::{Line, Span},
};

use crate::app::DeleteConfirmPrompt;

/// Render the delete-confirmation overlay when active.
pub fn render(frame: &mut Frame, area: Rect, prompt: &DeleteConfirmPrompt) {
    let mut lines = vec![
        Line::raw(""),
        Line::from(vec![
            Span::styled("  Delete ", theme::warn()),
            Span::styled(prompt.label.clone(), theme::alert()),
            Span::raw("?"),
        ]),
        Line::raw(""),
        field::note("This removes the saved profile permanently."),
    ];
    if let Some(err) = &prompt.error {
        lines.push(Line::raw(""));
        lines.push(field::error(err));
    }
    lines.push(Line::raw(""));
    lines.push(hints::key_hints(&[("Enter", "delete"), ("Esc", "cancel")]));
    let mut dialog = Dialog::new("Confirm delete", 54, 11, lines);
    dialog.tone = Tone::Warn;
    frame.render_widget(dialog, area);
}
