//! A menu: a question, its entries with the focus on one, and the keys, in a dialog.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::Widget;

use crate::atoms::{entry, field, hints};
use crate::molecules::dialog::Dialog;

#[cfg(test)]
mod tests;

/// What a menu shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Menu<'a> {
    /// In the top border.
    pub title: &'a str,
    /// Above the entries, dim.
    pub prompt: &'a str,
    /// The entries.
    pub entries: Vec<String>,
    /// The entry with the focus.
    pub selected: usize,
    /// The keys, one hint line each.
    pub hints: &'a [&'a [(&'a str, &'a str)]],
    /// The width wanted.
    pub width: u16,
}

impl Menu<'_> {
    /// The lines: the prompt, the entries, the hints, blank lines between.
    pub fn lines(&self) -> Vec<Line<'static>> {
        let mut lines = vec![Line::raw(""), field::note(self.prompt), Line::raw("")];
        lines.extend(
            self.entries
                .iter()
                .enumerate()
                .map(|(i, label)| entry::menu_entry(label, i == self.selected)),
        );
        lines.push(Line::raw(""));
        lines.extend(self.hints.iter().map(|line| hints::key_hints(line)));
        lines
    }
}

/// Drawn on the whole screen, in its middle; tall enough for its entries, the prompt,
/// two hint lines and a spare line.
impl Widget for Menu<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let height = u16::try_from(self.entries.len())
            .unwrap_or(u16::MAX)
            .saturating_add(9);
        Dialog::new(self.title, self.width, height, self.lines()).render(area, buf);
    }
}
