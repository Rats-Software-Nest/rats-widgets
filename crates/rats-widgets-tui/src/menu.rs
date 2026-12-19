use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Modifier,
    widgets::{Block, List, ListState, StatefulWidget},
};
use rats_input::{Event, Key, KeyState};
use rats_theme::Theme;

/// Estado do seletor. O índice retornado se refere à lista que a aplicação forneceu.
#[derive(Clone, Debug, Default)]
pub struct Menu {
    state: ListState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuAction {
    Moved,
    Selected(usize),
    Cancelled,
}

impl Menu {
    /// Navega por teclado e confirma por Enter. A lista vazia aceita Escape.
    pub fn input(&mut self, event: &Event, len: usize) -> Option<MenuAction> {
        let Event::Key(chord, KeyState::Press | KeyState::Repeat) = event else {
            return None;
        };
        if chord.modifiers.control || chord.modifiers.alt || chord.modifiers.super_key {
            return None;
        }
        if chord.key == Key::Escape {
            return Some(MenuAction::Cancelled);
        }
        if len == 0 {
            self.state.select(None);
            return None;
        }

        let current = self.state.selected().unwrap_or(0).min(len - 1);
        let next = match chord.key {
            Key::Up => current.saturating_sub(1),
            Key::Down => (current + 1).min(len - 1),
            Key::Home => 0,
            Key::End => len - 1,
            Key::Enter => return Some(MenuAction::Selected(current)),
            _ => return None,
        };
        self.state.select(Some(next));
        Some(MenuAction::Moved)
    }

    /// Posiciona um menu contextual perto da âncora, mantendo-o dentro da tela.
    pub fn context_area(bounds: Rect, anchor: (u16, u16), width: u16, height: u16) -> Rect {
        let width = bounds.width.min(width);
        let height = bounds.height.min(height);
        Rect::new(
            anchor
                .0
                .clamp(bounds.x, bounds.right().saturating_sub(width).max(bounds.x)),
            anchor.1.clamp(
                bounds.y,
                bounds.bottom().saturating_sub(height).max(bounds.y),
            ),
            width,
            height,
        )
    }

    /// Renderiza a lista com sua seleção e preserva a rolagem entre quadros.
    pub fn render(
        &mut self,
        title: &str,
        labels: &[&str],
        area: Rect,
        buffer: &mut Buffer,
        theme: &Theme,
    ) {
        let current = self.state.selected().unwrap_or(0);
        self.state
            .select((!labels.is_empty()).then(|| current.min(labels.len() - 1)));
        let mut selected = theme.base_style().add_modifier(Modifier::REVERSED);
        if let Some(color) = theme.ui("selection") {
            selected = theme.base_style().bg(color).add_modifier(Modifier::BOLD);
        }
        List::new(labels.iter().copied())
            .block(Block::bordered().title(title))
            .style(theme.base_style())
            .highlight_style(selected)
            .render(area, buffer, &mut self.state);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rats_input::Chord;

    #[test]
    fn selects_only_an_existing_item_after_the_list_changes() {
        let event = |key| {
            Event::Key(
                Chord {
                    key,
                    modifiers: Default::default(),
                },
                KeyState::Press,
            )
        };
        let mut menu = Menu::default();
        assert_eq!(menu.input(&event(Key::End), 3), Some(MenuAction::Moved));
        assert_eq!(
            menu.input(&event(Key::Enter), 1),
            Some(MenuAction::Selected(0))
        );
        assert_eq!(menu.input(&event(Key::Enter), 0), None);
        assert_eq!(
            menu.input(&event(Key::Escape), 0),
            Some(MenuAction::Cancelled)
        );
    }
}
