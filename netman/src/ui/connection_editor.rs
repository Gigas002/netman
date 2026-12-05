// SPDX-License-Identifier: GPL-3.0-only

//! Connection profile editor modal (multi-field form).

use netman_tui_ui::{
    atoms::{field, hints},
    molecules::dialog::Dialog,
};
use ratatui::{Frame, layout::Rect, text::Line};

use crate::app::{ConnectionEditor, EditorFieldId};

/// Render the connection editor overlay when active.
pub fn render(frame: &mut Frame, area: Rect, editor: &ConnectionEditor) {
    let field_count = u16::try_from(editor.fields.len()).unwrap_or(u16::MAX);
    let width = 58u16.min(area.width.saturating_sub(4));
    let mut lines = vec![Line::raw("")];
    for (idx, id) in editor.fields.iter().enumerate() {
        let focused = idx == editor.focused;
        lines.push(field::label(id.label(), focused));
        lines.push(field_value(editor, *id, focused, width));
    }
    if let Some(err) = &editor.error {
        lines.push(Line::raw(""));
        lines.push(field::error(err));
    }
    lines.push(Line::raw(""));
    lines.push(hints::key_hints(&[
        ("Tab", "next"),
        ("Enter", "save"),
        ("Esc", "cancel"),
    ]));
    lines.push(hints::key_hints(&[
        ("←/→", "change choice"),
        ("Ctrl-H", "show/hide secret"),
    ]));
    let title = format!(
        "{}: {}",
        if editor.is_new() { "Add" } else { "Edit" },
        editor.title
    );
    let height = field_count.saturating_mul(2).saturating_add(10);
    frame.render_widget(Dialog::new(title, 58, height, lines), area);
}

fn field_value(
    editor: &ConnectionEditor,
    id: EditorFieldId,
    focused: bool,
    width: u16,
) -> Line<'static> {
    if id.is_text()
        && let Some(input) = editor.inputs.get(&id)
    {
        return input.render_line(!id.is_secret() || editor.show_secrets, width);
    }
    field::choice(&editor.display_value(id), focused)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::editor_fields_for;
    use libnetman::connection::{
        ConnectionProfile, Ipv4Profile, Ipv6Profile, WifiProfile, WifiSecurity,
    };

    #[test]
    fn wifi_editor_has_expected_fields() {
        let profile = ConnectionProfile::Wifi(WifiProfile {
            ssid: "x".into(),
            security: WifiSecurity::Wpa2,
            psk: String::new(),
            hidden: false,
            autoconnect: true,
            vpn_secondary: None,
            ipv4: Ipv4Profile::default(),
            ipv6: Ipv6Profile::default(),
        });
        let fields = editor_fields_for(&profile, false);
        assert!(fields.contains(&EditorFieldId::Ssid));
        assert!(fields.contains(&EditorFieldId::IpMethod));
        assert!(fields.contains(&EditorFieldId::Ip6Method));
        assert!(fields.contains(&EditorFieldId::Autoconnect));
    }
}
