use netman_tui_ui::molecules::dialog::Tone;

use super::props;
use crate::screens::connections::DeleteConfirmPrompt;

#[test]
fn deleting_is_a_warning() {
    let dialog = props(&DeleteConfirmPrompt::new("u".into(), "Home".into()));
    assert_eq!(dialog.tone, Tone::Warn);
    let line: String = dialog.lines[1]
        .spans
        .iter()
        .map(|s| s.content.as_ref())
        .collect();
    assert_eq!(line, "  Delete Home?");
}
