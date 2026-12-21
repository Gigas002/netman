//! Key hints: what the keys do, in a dialog and on the bottom bar.

use ratatui::text::{Line, Span};

use crate::tokens::theme;

#[cfg(test)]
mod tests;

/// A dialog's line of keys, indented: each key in the accent, then what it does.
pub fn key_hints(hints: &[(&str, &str)]) -> Line<'static> {
    let mut spans = Vec::with_capacity(hints.len() * 2);
    for (i, (key, does)) in hints.iter().enumerate() {
        let key = if i == 0 {
            format!("  {key}")
        } else {
            (*key).to_owned()
        };
        spans.push(Span::styled(key, theme::accent()));
        let gap = if i + 1 < hints.len() { "   " } else { "" };
        spans.push(Span::raw(format!(" {does}{gap}")));
    }
    Line::from(spans)
}

/// The bottom bar: each key bold in the accent, what it does dim; `tag`, if any, last and
/// bold in the warning color.
pub fn hint_bar(hints: &[(&str, &str)], tag: Option<&str>) -> Line<'static> {
    let mut spans: Vec<Span<'static>> = Vec::new();
    for (key, does) in hints {
        if !spans.is_empty() {
            spans.push(Span::raw("  "));
        }
        spans.push(Span::styled((*key).to_owned(), theme::key()));
        spans.push(Span::raw(" "));
        spans.push(Span::styled((*does).to_owned(), theme::dim()));
    }
    if let Some(tag) = tag {
        spans.push(Span::raw("  "));
        spans.push(Span::styled(tag.to_owned(), theme::alert()));
    }
    Line::from(spans)
}
