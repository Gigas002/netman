//! The theme: every color and style netman draws with, in one place.

use ratatui::style::{Color, Modifier, Style};

#[cfg(test)]
mod tests;

/// Up and working: an active connection, a connected state.
pub const ACTIVE: Color = Color::Green;
/// In the back: labels, hints, what's switched off.
pub const DIM: Color = Color::DarkGray;
/// The accent: keys, borders, focus.
pub const ACCENT: Color = Color::Cyan;
/// Needs attention: errors, status messages, switching states.
pub const WARN: Color = Color::Yellow;
/// A group's heading in the list.
pub const HEADER: Color = Color::Blue;
/// The selected row's background.
pub const SELECTED_BG: Color = Color::DarkGray;
/// The terminal's own color: plain text.
pub const PLAIN: Color = Color::Reset;

/// Text in the back.
pub fn dim() -> Style {
    Style::default().fg(DIM)
}

/// Text in the accent.
pub fn accent() -> Style {
    Style::default().fg(ACCENT)
}

/// Text that needs attention.
pub fn warn() -> Style {
    Style::default().fg(WARN)
}

/// Text that needs attention, bold.
pub fn alert() -> Style {
    warn().add_modifier(Modifier::BOLD)
}

/// A key in the hint bar.
pub fn key() -> Style {
    accent().add_modifier(Modifier::BOLD)
}

/// The focused field's label.
pub fn focused_label() -> Style {
    accent().add_modifier(Modifier::BOLD | Modifier::UNDERLINED)
}

/// The focused entry of a menu.
pub fn focused_entry() -> Style {
    accent().add_modifier(Modifier::BOLD | Modifier::REVERSED)
}

/// The focused choice of a form.
pub fn focused_choice() -> Style {
    accent().add_modifier(Modifier::REVERSED)
}

/// The text cursor.
pub fn cursor() -> Style {
    Style::default().add_modifier(Modifier::REVERSED)
}

/// The selected row of a list.
pub fn selected_row() -> Style {
    Style::default()
        .bg(SELECTED_BG)
        .add_modifier(Modifier::BOLD)
}

/// The color of a signal of `percent` (0–100): green when strong, red when weak.
pub fn signal(percent: u8) -> Color {
    match percent {
        75..=100 => Color::Green,
        50..=74 => Color::Yellow,
        25..=49 => Color::LightRed,
        _ => Color::Red,
    }
}
