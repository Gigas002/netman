// SPDX-License-Identifier: GPL-3.0-only

//! VPN configuration file import modal.

use netman_tui_ui::{
    atoms::{field, hints},
    molecules::dialog::Dialog,
    tokens::theme,
};
use ratatui::{
    Frame,
    layout::Rect,
    text::{Line, Span},
};

use crate::app::VpnImportPrompt;

/// Render the VPN import overlay when active.
pub fn render(frame: &mut Frame, area: Rect, prompt: &VpnImportPrompt) {
    let width = 58u16.min(area.width.saturating_sub(4));
    let plugin = prompt
        .plugins
        .get(prompt.selected_plugin)
        .map(|p| p.label.clone())
        .unwrap_or_else(|| "?".into());
    let activate = if prompt.activate_on_save { "yes" } else { "no" };

    let mut lines = vec![
        Line::raw(""),
        field::labelled("Plugin (←/→): ", Span::styled(plugin, theme::accent())),
        Line::raw(""),
        field::note("File path"),
        prompt.path.render_line(true, width),
        Line::raw(""),
        field::labelled("Activate after import: ", Span::raw(activate)),
    ];
    if let Some(err) = &prompt.error {
        lines.push(Line::raw(""));
        lines.push(field::error(err));
    }
    lines.push(Line::raw(""));
    lines.push(hints::key_hints(&[("←/→", "plugin"), ("Enter", "import")]));
    lines.push(hints::key_hints(&[
        ("Space", "toggle activate"),
        ("Esc", "cancel"),
    ]));
    frame.render_widget(Dialog::new("Import VPN", 58, 14, lines), area);
}
