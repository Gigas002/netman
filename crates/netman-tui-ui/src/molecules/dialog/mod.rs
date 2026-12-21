//! A dialog: a bordered box of lines in the middle of the screen, over what's there.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders, Clear, Paragraph, Widget};

use crate::tokens::theme;

#[cfg(test)]
mod tests;

/// The border's color: what kind of dialog it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// A question or a form: the accent.
    Accent,
    /// Something that can't be undone: the warning color.
    Warn,
}

/// What a dialog shows, and how big it wants to be.
#[derive(Debug, Clone, PartialEq)]
pub struct Dialog<'a> {
    /// In the top border.
    pub title: String,
    /// The border's color.
    pub tone: Tone,
    /// The width wanted, borders included; it leaves at least 4 columns of the screen.
    pub width: u16,
    /// The height wanted, borders included; it leaves at least `margin` lines of the screen.
    pub height: u16,
    /// The screen's lines a dialog leaves at least.
    pub margin: u16,
    /// The content.
    pub lines: Vec<Line<'a>>,
}

impl<'a> Dialog<'a> {
    /// A dialog in the accent, `width` by `height`, leaving 4 lines of the screen.
    pub fn new(title: impl Into<String>, width: u16, height: u16, lines: Vec<Line<'a>>) -> Self {
        Self {
            title: title.into(),
            tone: Tone::Accent,
            width,
            height,
            margin: 4,
            lines,
        }
    }

    /// Where it goes on `screen`.
    pub fn area(&self, screen: Rect) -> Rect {
        let width = self.width.min(screen.width.saturating_sub(4));
        let height = self.height.min(screen.height.saturating_sub(self.margin));
        let x = screen.x + (screen.width.saturating_sub(width)) / 2;
        let y = screen.y + (screen.height.saturating_sub(height)) / 2;
        Rect::new(x, y, width, height)
    }
}

/// Drawn on the whole screen: `area` is the screen, the dialog takes its middle.
impl Widget for Dialog<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let overlay = self.area(area);
        let color = match self.tone {
            Tone::Accent => theme::ACCENT,
            Tone::Warn => theme::WARN,
        };
        Clear.render(overlay, buf);
        Paragraph::new(self.lines)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(format!(" {} ", self.title))
                    .border_style(Style::default().fg(color)),
            )
            .render(overlay, buf);
    }
}
