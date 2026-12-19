//! Componentes pequenos sobre widgets nativos do Ratatui.

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Modifier,
    widgets::{Paragraph, Widget},
};
use rats_theme::Theme;

/// Botão visual. A aplicação controla foco e ativação por meio do backend de entrada.
pub struct Button<'a> {
    pub label: &'a str,
    pub theme: &'a Theme,
    pub focused: bool,
}

impl Widget for Button<'_> {
    fn render(self, area: Rect, buffer: &mut Buffer) {
        let mut style = self.theme.base_style().add_modifier(Modifier::BOLD);
        let role = if self.focused {
            "focus"
        } else {
            "primary_action"
        };
        if let Some(color) = self.theme.ui(role) {
            style = style.fg(color);
        }
        Paragraph::new(format!("[ {} ]", self.label))
            .style(style)
            .centered()
            .render(area, buffer);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn focused_button_uses_the_theme_focus_color() {
        let area = Rect::new(0, 0, 6, 1);
        let mut buffer = Buffer::empty(area);
        let theme = Theme::original();
        Button {
            label: "OK",
            theme: &theme,
            focused: true,
        }
        .render(area, &mut buffer);
        assert_eq!(buffer[(0, 0)].symbol(), "[");
        assert_eq!(Some(buffer[(0, 0)].fg), theme.ui("focus"));
    }
}

mod raster;
pub use raster::Raster;
mod text;
pub use text::{TextArea, TextField};
