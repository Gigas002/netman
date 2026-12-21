//! Headings: a list's group rule, a panel's title, a section's name.

use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};

use crate::tokens::theme;

#[cfg(test)]
mod tests;

/// A group's heading in a list `width` columns wide: its name, bold, then a dim rule to the
/// edge. The name is dim instead of in the heading color when the group is switched off.
pub fn group_rule(name: &str, width: u16, switched_off: bool) -> Line<'static> {
    let label = format!(" {name} ");
    let color = if switched_off {
        theme::DIM
    } else {
        theme::HEADER
    };
    let used = u16::try_from(label.chars().count()).unwrap_or(u16::MAX);
    Line::from(vec![
        Span::styled(
            label,
            Style::default().fg(color).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            "─".repeat(usize::from(width.saturating_sub(used))),
            theme::dim(),
        ),
    ])
}

/// A title inside a panel or dialog: bold, in the accent.
pub fn title(text: &str) -> Line<'static> {
    Line::from(Span::styled(
        format!("  {text}"),
        theme::accent().add_modifier(Modifier::BOLD),
    ))
}

/// A section's name, underlined.
pub fn section(text: &str) -> Line<'static> {
    Line::from(Span::styled(
        format!("  {text}"),
        Style::default().add_modifier(Modifier::UNDERLINED),
    ))
}

/// A section's name, underlined in the accent.
pub fn accent_section(text: &str) -> Line<'static> {
    Line::from(Span::styled(
        format!("  {text}"),
        theme::accent().add_modifier(Modifier::UNDERLINED),
    ))
}
