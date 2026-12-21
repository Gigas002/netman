//! A menu's entry.

use ratatui::style::Style;
use ratatui::text::{Line, Span};

use crate::tokens::theme;

#[cfg(test)]
mod tests;

/// An entry: marked with `>` and reversed in the accent when it has the focus.
pub fn menu_entry(label: &str, focused: bool) -> Line<'static> {
    let (mark, style) = if focused {
        (">", theme::focused_entry())
    } else {
        (" ", Style::default())
    };
    Line::from(Span::styled(format!("  {mark} {label}"), style))
}
