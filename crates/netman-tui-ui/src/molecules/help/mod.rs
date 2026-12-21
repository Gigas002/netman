//! The help overlay: every key, by section, in a dialog.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::Widget;

use crate::atoms::heading;
use crate::molecules::dialog::Dialog;

#[cfg(test)]
mod tests;

/// A section: its name and its keys, each with what it does.
pub type Section<'a> = (&'a str, &'a [(&'a str, &'a str)]);

/// What the help shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Help<'a> {
    /// The first line, in the accent.
    pub heading: &'a str,
    /// The sections, in order.
    pub sections: &'a [Section<'a>],
}

impl Help<'_> {
    /// The lines: the heading, then each section's name and keys, a blank line between.
    pub fn lines(&self) -> Vec<Line<'static>> {
        let mut lines = vec![heading::title(self.heading), Line::raw("")];
        for (i, (name, keys)) in self.sections.iter().enumerate() {
            if i > 0 {
                lines.push(Line::raw(""));
            }
            lines.push(heading::section(name));
            lines.extend(
                keys.iter()
                    .map(|(key, does)| Line::raw(format!("  {key:<12}{does}"))),
            );
        }
        lines
    }
}

/// Drawn on the whole screen, in its middle: 52 columns wide, as tall as its lines when
/// the screen leaves two more.
impl Widget for Help<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let lines = self.lines();
        let height = u16::try_from(lines.len() + 2).unwrap_or(u16::MAX);
        let mut dialog = Dialog::new("Help", 52, height, lines);
        dialog.margin = 2;
        dialog.render(area, buf);
    }
}
