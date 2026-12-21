use netman_core::vpn_plugins::VpnPluginInfo;

use super::props;
use crate::screens::connections::VpnImportPrompt;

fn text(lines: &[ratatui::text::Line]) -> String {
    lines
        .iter()
        .map(|l| {
            l.spans
                .iter()
                .map(|s| s.content.as_ref())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn the_selected_plugin_and_the_switch_show() {
    let plugin = VpnPluginInfo {
        name: "openvpn".into(),
        service_type: "org.freedesktop.NetworkManager.openvpn".into(),
        label: "OpenVPN".into(),
    };
    let mut prompt = VpnImportPrompt::new(vec![plugin]);
    let shown = text(&props(&prompt, 80).lines);
    assert!(shown.contains("  Plugin (←/→): OpenVPN"), "{shown}");
    prompt.activate_on_save = false;
    assert!(text(&props(&prompt, 80).lines).contains("Activate after import: no"));
}

#[test]
fn no_plugin_shows_a_question_mark() {
    let shown = text(&props(&VpnImportPrompt::new(Vec::new()), 80).lines);
    assert!(shown.contains("  Plugin (←/→): ?"), "{shown}");
}
