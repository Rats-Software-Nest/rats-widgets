use ratatui::{
    buffer::Buffer,
    layout::Rect,
    widgets::{Block, Clear, Paragraph, Widget, Wrap},
};
use rats_input::{Chord, Event, Key, KeyState, Modifiers};
use rats_theme::Theme;

/// A reusable confirmation prompt whose initial selection is Cancel.
#[derive(Clone, Copy, Debug, Default)]
pub struct Confirm {
    yes: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Confirmation {
    Changed,
    Confirmed,
    Cancelled,
}

impl Confirm {
    pub fn input(&mut self, event: &Event) -> Option<Confirmation> {
        let Event::Key(Chord { key, modifiers }, KeyState::Press) = event else {
            return None;
        };
        if *modifiers != Modifiers::default() {
            return None;
        }
        match key {
            Key::Left => self.yes = true,
            Key::Right => self.yes = false,
            Key::Tab => self.yes = !self.yes,
            Key::Escape => return Some(Confirmation::Cancelled),
            Key::Enter if self.yes => return Some(Confirmation::Confirmed),
            Key::Enter => return Some(Confirmation::Cancelled),
            _ => return None,
        }
        Some(Confirmation::Changed)
    }

    pub fn render(
        &self,
        title: &str,
        message: &str,
        area: Rect,
        buffer: &mut Buffer,
        theme: &Theme,
    ) {
        if area.is_empty() {
            return;
        }
        let block = Block::bordered().title(title).style(theme.base_style());
        let inner = block.inner(area);
        Clear.render(area, buffer);
        block.render(area, buffer);
        if inner.is_empty() {
            return;
        }
        let style = theme.base_style();
        let options = if self.yes {
            "[ Confirmar ]   Cancelar"
        } else {
            "Confirmar   [ Cancelar ]"
        };
        let last = inner.y + inner.height - 1;
        Paragraph::new(options)
            .style(style)
            .centered()
            .render(Rect::new(inner.x, last, inner.width, 1), buffer);
        if inner.height > 1 {
            Paragraph::new(message)
                .style(style)
                .wrap(Wrap { trim: true })
                .render(
                    Rect::new(inner.x, inner.y, inner.width, inner.height - 1),
                    buffer,
                );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enter_only_confirms_after_selecting_confirm() {
        let mut dialog = Confirm::default();
        let press = |key| {
            Event::Key(
                Chord {
                    key,
                    modifiers: Modifiers::default(),
                },
                KeyState::Press,
            )
        };
        assert_eq!(
            dialog.input(&press(Key::Enter)),
            Some(Confirmation::Cancelled)
        );
        assert_eq!(dialog.input(&press(Key::Left)), Some(Confirmation::Changed));
        assert_eq!(
            dialog.input(&press(Key::Enter)),
            Some(Confirmation::Confirmed)
        );
        assert_eq!(
            dialog.input(&press(Key::Escape)),
            Some(Confirmation::Cancelled)
        );
    }
}
