//! A form's lines: labels, values, choices, a text field, an error. Each is indented by two
//! columns, as everything inside a dialog is.

use ratatui::style::Style;
use ratatui::text::{Line, Span};

use crate::tokens::theme;

#[cfg(test)]
mod tests;

/// Dim text: an explanation, or the label of a field without focus.
pub fn note(text: &str) -> Line<'static> {
    Line::from(Span::styled(format!("  {text}"), theme::dim()))
}

/// A field's label: bold, underlined and in the accent when the field has the focus.
pub fn label(text: &str, focused: bool) -> Line<'static> {
    if focused {
        Line::from(Span::styled(format!("  {text}"), theme::focused_label()))
    } else {
        note(text)
    }
}

/// A dim label and its value on one line; the label carries its own separator
/// (`"Network: "`).
pub fn labelled<'a>(label: &str, value: Span<'a>) -> Line<'a> {
    Line::from(vec![
        Span::styled(format!("  {label}"), theme::dim()),
        value,
    ])
}

/// A choice's current value: reversed in the accent when it has the focus.
pub fn choice(value: &str, focused: bool) -> Line<'static> {
    let style = if focused {
        theme::focused_choice()
    } else {
        Style::default()
    };
    Line::from(Span::styled(format!("  {value}"), style))
}

/// A value to cycle with ← and →, between dim arrows.
pub fn cycler(value: &str) -> Line<'static> {
    Line::from(vec![
        Span::styled("  ◀ ", theme::dim()),
        Span::raw(value.to_owned()),
        Span::styled(" ▶", theme::dim()),
    ])
}

/// What went wrong, in the warning color.
pub fn error(text: &str) -> Line<'static> {
    Line::from(Span::styled(format!("  {text}"), theme::warn()))
}

/// A one-line text field in a dialog `width` columns wide: `shown` (the text, or its
/// mask) cut to the room left inside the borders, and the cursor, reversed, at character
/// `cursor` (on the last column when the text runs past it).
pub fn text_field(shown: &str, cursor: usize, width: u16) -> Line<'static> {
    let room = usize::from(width.saturating_sub(6));
    let cursor = cursor.min(room.saturating_sub(1));
    let mut spans = vec![Span::raw("  ")];
    let mut drawn = 0;
    for (idx, ch) in shown.chars().take(room).enumerate() {
        let style = if idx == cursor {
            theme::cursor()
        } else {
            Style::default()
        };
        spans.push(Span::styled(ch.to_string(), style));
        drawn += 1;
    }
    if drawn == 0 {
        spans.push(Span::styled(" ", theme::cursor()));
    }
    Line::from(spans)
}
