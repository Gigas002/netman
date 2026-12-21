use super::props;
use crate::screens::connections::PinUnlockPrompt;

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
fn the_pin_is_always_masked() {
    let mut prompt = PinUnlockPrompt::new("Modem 1".into());
    prompt.input.insert_str("1234");
    let shown = text(&props(&prompt, 80).lines);
    assert!(shown.contains("  Modem: Modem 1"));
    assert!(shown.contains("  ••••"));
    assert!(!shown.contains("1234"));
}
