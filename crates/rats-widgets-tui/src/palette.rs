use crate::{Menu, MenuAction, TextField};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    widgets::{Block, Paragraph, Widget},
};
use rats_input::{Event, Key, KeyState};
use rats_theme::Theme;

/// A command displayed by a palette. Its ID remains owned by the caller.
pub struct Command<'a> {
    pub id: &'a str,
    pub label: &'a str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaletteAction<'a> {
    Changed,
    Selected(&'a str),
    Cancelled,
}

/// Search and navigation state for a list of named commands.
#[derive(Clone, Default)]
pub struct CommandPalette {
    query: TextField,
    menu: Menu,
}

impl CommandPalette {
    fn matching<'a>(&self, commands: &'a [Command<'a>]) -> Vec<&'a Command<'a>> {
        let query = self.query.text().to_lowercase();
        commands
            .iter()
            .filter(|command| {
                let label = command.label.to_lowercase();
                let id = command.id.to_lowercase();
                query
                    .split_whitespace()
                    .all(|part| label.contains(part) || id.contains(part))
            })
            .collect()
    }

    pub fn input<'a>(
        &mut self,
        event: &Event,
        commands: &'a [Command<'a>],
    ) -> Option<PaletteAction<'a>> {
        if !matches!(event, Event::Key(chord, KeyState::Press | KeyState::Repeat) if matches!(chord.key, Key::Up | Key::Down | Key::Enter | Key::Escape))
            && self.query.input(event)
        {
            self.menu = Menu::default();
            return Some(PaletteAction::Changed);
        }
        let matches = self.matching(commands);
        match self.menu.input(event, matches.len())? {
            MenuAction::Moved => Some(PaletteAction::Changed),
            MenuAction::Selected(index) => Some(PaletteAction::Selected(matches[index].id)),
            MenuAction::Cancelled => Some(PaletteAction::Cancelled),
        }
    }

    pub fn render(
        &mut self,
        commands: &[Command<'_>],
        area: Rect,
        buffer: &mut Buffer,
        theme: &Theme,
    ) {
        if area.is_empty() {
            return;
        }
        let block = Block::bordered()
            .title("Comandos")
            .style(theme.base_style());
        let inner = block.inner(area);
        block.render(area, buffer);
        if inner.is_empty() {
            return;
        }
        self.query
            .render_focused(Rect::new(inner.x, inner.y, inner.width, 1), buffer, theme);
        if inner.height <= 1 {
            return;
        }
        let list = Rect::new(inner.x, inner.y + 1, inner.width, inner.height - 1);
        let labels: Vec<_> = self.matching(commands).iter().map(|c| c.label).collect();
        if labels.is_empty() {
            Paragraph::new("Nenhum comando")
                .style(theme.base_style())
                .render(list, buffer);
        } else {
            self.menu.render("", &labels, list, buffer, theme);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rats_input::Chord;

    #[test]
    fn filters_and_returns_the_stable_command_id() {
        let commands = [
            Command {
                id: "copy",
                label: "Copiar texto",
            },
            Command {
                id: "open",
                label: "Abrir arquivo",
            },
        ];
        let mut palette = CommandPalette::default();
        palette.input(&Event::Text("ARQUIVO".into()), &commands);
        let enter = Event::Key(
            Chord {
                key: Key::Enter,
                modifiers: Default::default(),
            },
            KeyState::Press,
        );
        assert_eq!(
            palette.input(&enter, &commands),
            Some(PaletteAction::Selected("open"))
        );
    }
}
