// SPDX-License-Identifier: GPL-3.0-only

//! Single-line text input with cursor movement and editing.

use ratatui::crossterm::event::{KeyCode, KeyModifiers};

/// Editable single-line text field.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TextInput {
    text: String,
    cursor: usize,
}

impl TextInput {
    /// An empty field.
    pub fn new() -> Self {
        Self::default()
    }

    /// What was typed.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The cursor's byte offset into the text.
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// The cursor's position in characters, for drawing.
    pub fn cursor_char_index(&self) -> usize {
        self.text[..self.cursor].chars().count()
    }

    /// Whether nothing was typed.
    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    /// Inserts `s` at the cursor and moves the cursor past it.
    pub fn insert_str(&mut self, s: &str) {
        if s.is_empty() {
            return;
        }
        self.text.insert_str(self.cursor, s);
        self.cursor += s.len();
    }

    /// Render text, masking characters when `revealed` is false.
    pub fn display_text(&self, revealed: bool) -> String {
        if revealed {
            self.text.clone()
        } else {
            "•".repeat(self.text.chars().count())
        }
    }

    /// The field's line in a dialog `width` columns wide, masked unless `revealed`.
    pub fn render_line(&self, revealed: bool, width: u16) -> ratatui::text::Line<'static> {
        netman_tui_ui::atoms::field::text_field(
            &self.display_text(revealed),
            self.cursor_char_index(),
            width,
        )
    }

    /// Handle a key event. Returns `true` if the key was consumed.
    pub fn handle_key(&mut self, code: KeyCode, modifiers: KeyModifiers) -> bool {
        if modifiers.contains(KeyModifiers::CONTROL) {
            return false;
        }

        match code {
            KeyCode::Char(ch) => {
                self.text.insert(self.cursor, ch);
                self.cursor += ch.len_utf8();
                true
            }
            KeyCode::Backspace => {
                if self.cursor == 0 {
                    return true;
                }
                let prev = prev_char_boundary(&self.text, self.cursor);
                self.text.replace_range(prev..self.cursor, "");
                self.cursor = prev;
                true
            }
            KeyCode::Delete => {
                if self.cursor >= self.text.len() {
                    return true;
                }
                let next = next_char_boundary(&self.text, self.cursor);
                self.text.replace_range(self.cursor..next, "");
                true
            }
            KeyCode::Left => {
                if self.cursor > 0 {
                    self.cursor = prev_char_boundary(&self.text, self.cursor);
                }
                true
            }
            KeyCode::Right => {
                if self.cursor < self.text.len() {
                    self.cursor = next_char_boundary(&self.text, self.cursor);
                }
                true
            }
            KeyCode::Home => {
                self.cursor = 0;
                true
            }
            KeyCode::End => {
                self.cursor = self.text.len();
                true
            }
            _ => false,
        }
    }
}

fn prev_char_boundary(text: &str, cursor: usize) -> usize {
    text[..cursor]
        .char_indices()
        .next_back()
        .map(|(idx, _)| idx)
        .unwrap_or(0)
}

fn next_char_boundary(text: &str, cursor: usize) -> usize {
    text[cursor..]
        .char_indices()
        .nth(1)
        .map(|(offset, _)| cursor + offset)
        .unwrap_or(text.len())
}

#[cfg(test)]
mod tests;
