use netman_core::connection::{ConnectionProfile, EthernetProfile, Ipv4Profile, Ipv6Profile};

use super::props;
use crate::screens::connections::ConnectionEditor;

fn editor() -> ConnectionEditor {
    let profile = ConnectionProfile::Ethernet(EthernetProfile {
        name: "Wired".into(),
        autoconnect: true,
        vpn_secondary: None,
        ipv4: Ipv4Profile::default(),
        ipv6: Ipv6Profile::default(),
        mtu: String::new(),
        cloned_mac: String::new(),
    });
    ConnectionEditor::edit("u".into(), "Wired".into(), profile, Vec::new())
}

#[test]
fn the_title_says_edit_or_add_and_the_height_follows_the_fields() {
    let editor = editor();
    let dialog = props(&editor, 100);
    assert_eq!(dialog.title, "Edit: Wired");
    assert_eq!(usize::from(dialog.height), editor.fields.len() * 2 + 10);
}

#[test]
fn each_field_has_a_label_and_a_value_line() {
    let editor = editor();
    let dialog = props(&editor, 100);
    // A blank line, two per field, then the keys.
    assert_eq!(dialog.lines.len(), 1 + editor.fields.len() * 2 + 3);
}
