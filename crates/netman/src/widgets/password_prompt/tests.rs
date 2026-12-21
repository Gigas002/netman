use netman_core::connection::WifiSecurity;

use super::props;
use crate::screens::connections::PasswordPrompt;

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
fn the_password_is_masked_until_shown() {
    let mut prompt = PasswordPrompt::new("Cafe".into(), WifiSecurity::Wpa2);
    prompt.input.insert_str("pw");
    let dialog = props(&prompt, 80);
    assert_eq!(dialog.title, "Connect to Wi-Fi");
    assert!(text(&dialog.lines).contains("  ••"));
    prompt.show_password = true;
    assert!(text(&props(&prompt, 80).lines).contains("  pw"));
}

#[test]
fn an_error_shows_above_the_keys() {
    let mut prompt = PasswordPrompt::new("Cafe".into(), WifiSecurity::Wpa2);
    prompt.error = Some("wrong password".into());
    let shown = text(&props(&prompt, 80).lines);
    assert!(
        shown.contains("  wrong password\n\n  Enter connect"),
        "{shown}"
    );
}
