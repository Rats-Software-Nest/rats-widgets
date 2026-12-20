use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Modifier,
    widgets::{Paragraph, Widget},
};
use rats_theme::Theme;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

/// Single-line editing state. Cursor offsets are UTF-8 byte offsets aligned to graphemes.
#[derive(Clone, Debug, Default)]
pub struct TextField {
    text: String,
    cursor: usize,
    anchor: usize,
}

impl TextField {
    pub fn new(text: &str) -> Self {
        let mut field = Self::default();
        field.insert(text);
        field
    }

    pub fn text(&self) -> &str {
        &self.text
    }
    pub fn cursor(&self) -> usize {
        self.cursor
    }
    pub fn selection(&self) -> std::ops::Range<usize> {
        self.anchor.min(self.cursor)..self.anchor.max(self.cursor)
    }

    /// Applies a normalized text or editing event. Returns true when consumed.
    pub fn input(&mut self, event: &rats_input::Event) -> bool {
        use rats_input::{Event, Key, KeyState};
        match event {
            Event::Text(text) | Event::Paste(text) => self.insert(text),
            Event::Key(chord, KeyState::Press | KeyState::Repeat)
                if !chord.modifiers.alt
                    && !chord.modifiers.control
                    && !chord.modifiers.super_key =>
            {
                let extend = chord.modifiers.shift;
                match chord.key {
                    Key::Home => self.move_to(0, extend),
                    Key::End => self.move_to(self.text.len(), extend),
                    Key::Left => self.move_to(
                        if !extend && !self.selection().is_empty() {
                            self.selection().start
                        } else {
                            self.previous()
                        },
                        extend,
                    ),
                    Key::Right => self.move_to(
                        if !extend && !self.selection().is_empty() {
                            self.selection().end
                        } else {
                            self.next()
                        },
                        extend,
                    ),
                    Key::Backspace => self.remove(self.previous()..self.cursor),
                    Key::Delete => self.remove(self.cursor..self.next()),
                    _ => return false,
                }
            }
            _ => return false,
        }
        true
    }

    pub fn insert(&mut self, value: &str) {
        let value: String = value.chars().filter(|ch| !ch.is_control()).collect();
        self.replace_selection(&value);
    }

    fn replace_selection(&mut self, value: &str) {
        let range = self.selection();
        let end = range.start + value.len();
        self.text.replace_range(range, value);
        let boundary = self
            .text
            .grapheme_indices(true)
            .map(|(i, _)| i)
            .find(|i| *i >= end)
            .unwrap_or(self.text.len());
        self.move_to(boundary, false);
    }

    fn remove(&mut self, fallback: std::ops::Range<usize>) {
        let selection = self.selection();
        let range = if selection.is_empty() {
            fallback
        } else {
            selection
        };
        let start = range.start;
        self.text.replace_range(range, "");
        let boundary = start;
        let position = self
            .text
            .grapheme_indices(true)
            .map(|(i, _)| i)
            .take_while(|i| *i <= boundary)
            .last()
            .unwrap_or(0);
        self.move_to(
            if boundary == self.text.len() {
                boundary
            } else {
                position
            },
            false,
        );
    }

    fn previous(&self) -> usize {
        self.text
            .grapheme_indices(true)
            .take_while(|(i, _)| *i < self.cursor)
            .last()
            .map_or(0, |(i, _)| i)
    }

    fn next(&self) -> usize {
        self.text
            .grapheme_indices(true)
            .find(|(i, _)| *i > self.cursor)
            .map_or(self.text.len(), |(i, _)| i)
    }

    fn move_to(&mut self, offset: usize, extend: bool) {
        self.cursor = offset;
        if !extend {
            self.anchor = offset;
        }
    }

    /// Draws the field and a visible cursor even when the backend has no native cursor.
    pub fn render_focused(&self, area: Rect, buffer: &mut Buffer, theme: &Theme) {
        if let Some((x, y)) = self.render(area, buffer, theme) {
            let mut style = ratatui::style::Style::default().add_modifier(Modifier::UNDERLINED);
            if let Some(color) = theme.ui("focus") {
                style = style.fg(color);
            }
            buffer.set_style(Rect::new(x, y, 1, 1), style);
        }
    }

    /// Draws one line and returns the visible cursor position in terminal cells.
    pub fn render(&self, area: Rect, buffer: &mut Buffer, theme: &Theme) -> Option<(u16, u16)> {
        if area.is_empty() {
            return None;
        }
        let mut start = self.cursor;
        let mut column = 0;
        for (offset, grapheme) in self.text[..self.cursor].grapheme_indices(true).rev() {
            let width = grapheme.width();
            if column + width >= usize::from(area.width) {
                break;
            }
            column += width;
            start = offset;
        }
        Paragraph::new(&self.text[start..])
            .style(theme.base_style())
            .render(area, buffer);
        let selection = self.selection();
        if !selection.is_empty() {
            let x = self.text[start..selection.start.max(start)]
                .width()
                .min(usize::from(area.width));
            let width = self.text[selection.start.max(start)..selection.end.max(start)]
                .width()
                .min(usize::from(area.width) - x);
            let mut style = theme.base_style().add_modifier(Modifier::REVERSED);
            if let Some(color) = theme.ui("selection") {
                style = theme.base_style().bg(color);
            }
            buffer.set_style(Rect::new(area.x + x as u16, area.y, width as u16, 1), style);
        }
        Some((area.x + column as u16, area.y))
    }
}

/// Documento de texto curto com seleção, quebras de linha e rolagem vertical.
#[derive(Clone, Debug, Default)]
pub struct TextArea {
    field: TextField,
    top: usize,
    column: Option<usize>,
}

impl TextArea {
    pub fn new(text: &str) -> Self {
        let mut area = Self::default();
        area.insert(text);
        area
    }

    pub fn text(&self) -> &str {
        self.field.text()
    }

    pub fn selection(&self) -> std::ops::Range<usize> {
        self.field.selection()
    }

    pub fn insert(&mut self, value: &str) {
        let value = value
            .replace("\r\n", "\n")
            .replace('\r', "\n")
            .replace('\t', "    ");
        let clean: String = value
            .chars()
            .filter(|c| *c == '\n' || !c.is_control())
            .collect();
        self.field.replace_selection(&clean);
        self.column = None;
    }

    pub fn input(&mut self, event: &rats_input::Event) -> bool {
        use rats_input::{Event, Key, KeyState};
        match event {
            Event::Text(value) | Event::Paste(value) => self.insert(value),
            Event::Key(chord, KeyState::Press | KeyState::Repeat)
                if !chord.modifiers.control
                    && !chord.modifiers.alt
                    && !chord.modifiers.super_key =>
            {
                let shift = chord.modifiers.shift;
                match chord.key {
                    Key::Up | Key::Down => self.vertical(chord.key == Key::Down, shift),
                    Key::Home | Key::End => {
                        let range = self.line();
                        self.field.move_to(
                            if chord.key == Key::Home {
                                range.start
                            } else {
                                range.end
                            },
                            shift,
                        );
                        self.column = None;
                    }
                    Key::Enter => self.insert("\n"),
                    _ => {
                        let handled = self.field.input(event);
                        if handled {
                            self.column = None;
                        }
                        return handled;
                    }
                }
            }
            _ => return false,
        }
        true
    }

    fn line(&self) -> std::ops::Range<usize> {
        let cursor = self.field.cursor;
        let text = self.field.text();
        let start = text[..cursor].rfind('\n').map_or(0, |offset| offset + 1);
        let end = text[cursor..]
            .find('\n')
            .map_or(text.len(), |offset| cursor + offset);
        start..end
    }

    fn vertical(&mut self, down: bool, extend: bool) {
        let line = self.line();
        let text = self.field.text();
        let column = *self
            .column
            .get_or_insert_with(|| text[line.start..self.field.cursor].width());
        let target = if down {
            if line.end == text.len() {
                return;
            }
            let start = line.end + 1;
            start
                ..text[start..]
                    .find('\n')
                    .map_or(text.len(), |offset| start + offset)
        } else {
            if line.start == 0 {
                return;
            }
            let end = line.start - 1;
            text[..end].rfind('\n').map_or(0, |offset| offset + 1)..end
        };
        let mut width = 0;
        let mut cursor = target.start;
        for grapheme in text[target].graphemes(true) {
            width += grapheme.width();
            if width > column {
                break;
            }
            cursor += grapheme.len();
        }
        self.field.move_to(cursor, extend);
    }

    /// Draws the visible portion, keeping the cursor row in view. Long lines scroll horizontally.
    pub fn render(&mut self, area: Rect, buffer: &mut Buffer, theme: &Theme, focused: bool) {
        if area.is_empty() {
            return;
        }
        let active = self.line();
        let cursor_row = self.text()[..active.start]
            .bytes()
            .filter(|b| *b == b'\n')
            .count();
        let rows = usize::from(area.height);
        self.top = self
            .top
            .min(cursor_row)
            .max((cursor_row + 1).saturating_sub(rows));
        let top = self.top;
        Paragraph::new("")
            .style(theme.base_style())
            .render(area, buffer);
        let selection = self.selection();
        let mut offset = 0;
        for (row, line) in self.text().split('\n').enumerate() {
            let start = offset;
            offset += line.len() + 1;
            if row < top {
                continue;
            }
            if row - top >= rows {
                break;
            }
            let clamp = |position: usize| (position.max(start) - start).min(line.len());
            let cursor = if row == cursor_row {
                clamp(self.field.cursor)
            } else {
                0
            };
            let (cursor, anchor) = if row == cursor_row {
                (cursor, clamp(self.field.anchor))
            } else {
                (clamp(selection.start), clamp(selection.end))
            };
            let line_field = TextField {
                text: line.to_owned(),
                cursor,
                anchor,
            };
            let bounds = Rect::new(area.x, area.y + (row - top) as u16, area.width, 1);
            if focused && row == cursor_row {
                line_field.render_focused(bounds, buffer, theme);
            } else {
                line_field.render(bounds, buffer, theme);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rats_input::{Chord, Event, Key, KeyState, Modifiers};

    #[test]
    fn multiline_preserves_newlines_and_moves_by_display_column() {
        let mut field = TextArea::new("A界\r\nb\nlong");
        let key = |key| {
            Event::Key(
                Chord {
                    key,
                    modifiers: Modifiers::default(),
                },
                KeyState::Press,
            )
        };
        field.input(&key(Key::Up));
        field.input(&key(Key::Up));
        field.input(&key(Key::Enter));
        field.input(&Event::Paste("Ç\nD".into()));
        assert_eq!(field.text(), "A界\nÇ\nD\nb\nlong");
        let area = Rect::new(0, 0, 12, 1);
        let mut buffer = Buffer::empty(area);
        field.render(area, &mut buffer, &Theme::original(), true);
        assert_eq!(buffer[(0, 0)].symbol(), "D");
    }

    #[test]
    fn inserts_confirmed_text_once_and_draws_it_in_a_narrow_field() {
        let mut field = TextField::new("界");
        let physical_key = Event::Key(
            Chord {
                key: Key::Char('a'),
                modifiers: Modifiers::default(),
            },
            KeyState::Press,
        );
        assert!(!field.input(&physical_key));
        assert!(field.input(&Event::Text("A".into())));
        assert_eq!(field.text(), "界A");

        let area = Rect::new(3, 2, 2, 1);
        let mut buffer = Buffer::empty(area);
        assert_eq!(
            field.render(area, &mut buffer, &Theme::original()),
            Some((4, 2))
        );
        assert_eq!(buffer[(3, 2)].symbol(), "A");
    }

    #[test]
    fn edits_graphemes_and_replaces_selection() {
        let mut field = TextField::new("A👩‍💻e\u{301}");
        let key = |key, shift| {
            Event::Key(
                Chord {
                    key,
                    modifiers: Modifiers {
                        shift,
                        ..Default::default()
                    },
                },
                KeyState::Press,
            )
        };
        field.input(&key(Key::Left, true));
        field.input(&Event::Text("Ç".into()));
        assert_eq!(field.text(), "A👩‍💻Ç");
        field.input(&key(Key::Left, false));
        field.input(&key(Key::Backspace, false));
        assert_eq!(field.text(), "AÇ");
    }
}
