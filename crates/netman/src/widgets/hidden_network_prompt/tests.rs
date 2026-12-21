use netman_core::connection::WifiSecurity;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::widgets::Widget;

use super::props;
use crate::screens::connections::HiddenNetworkPrompt;

fn draw(prompt: &HiddenNetworkPrompt) -> String {
    let mut buf = Buffer::empty(Rect::new(0, 0, 80, 30));
    props(prompt, 80).render(buf.area, &mut buf);
    buf.content().iter().map(|cell| cell.symbol()).collect()
}

#[test]
fn hidden_prompt_shows_security_and_every_line() {
    let mut prompt = HiddenNetworkPrompt::new();
    prompt.error = Some("WPA2 needs a password".into());
    let text = draw(&prompt);
    assert!(text.contains("Security"));
    assert!(text.contains("WPA2"));
    assert!(text.contains("Password"));
    // The last hint line fits inside the box with an error showing.
    assert!(text.contains("show/hide password"));

    prompt.security = WifiSecurity::Owe;
    let text = draw(&prompt);
    assert!(text.contains("OWE"));
    assert!(text.contains("No password"));
}
