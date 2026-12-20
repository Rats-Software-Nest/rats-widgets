//! Renderização de visões do núcleo em buffers Ratatui e saída ANSI.

use std::{convert::Infallible, fmt};

use unicode_width::UnicodeWidthStr;

use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Rect},
    style::{Color, Modifier},
    widgets::{Block, Paragraph, Widget},
};
use rats_widgets_core::{
    Renderer, WidgetView,
    theme::{StyleClass, VisualState, WidgetTheme},
};

use crate::theme::{border_style, to_style};

/// Desenha visões textuais com os estilos resolvidos pelo [`WidgetTheme`].
///
/// O estado visual vem das propriedades e do estado do widget. Widgets
/// invisíveis não são desenhados. A borda aparece quando a regra resolvida
/// define uma cor de borda e a área tem ao menos três linhas.
pub struct TextRenderer<'a> {
    buffer: &'a mut Buffer,
    area: Rect,
    theme: &'a WidgetTheme,
    class: Option<StyleClass>,
    alignment: Alignment,
    selected: bool,
    error: bool,
}

impl<'a> TextRenderer<'a> {
    pub fn new(buffer: &'a mut Buffer, area: Rect, theme: &'a WidgetTheme) -> Self {
        Self {
            buffer,
            area,
            theme,
            class: None,
            alignment: Alignment::Left,
            selected: false,
            error: false,
        }
    }

    /// Classe de estilo, como `button` ou `menu.item`. Nomes inválidos usam as regras padrão.
    pub fn class(mut self, class: &str) -> Self {
        self.class = StyleClass::new(class);
        self
    }

    pub fn alignment(mut self, alignment: Alignment) -> Self {
        self.alignment = alignment;
        self
    }

    /// Estados que dependem dos dados do componente.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn error(mut self, error: bool) -> Self {
        self.error = error;
        self
    }
}

impl<V: AsRef<str>> Renderer<V> for TextRenderer<'_> {
    type Error = Infallible;

    fn render(&mut self, view: WidgetView<'_, V>) -> Result<(), Self::Error> {
        let area = self.area.intersection(self.buffer.area);
        if !view.properties.visible || area.is_empty() {
            return Ok(());
        }
        let state = VisualState::from_widget(&view.properties, view.state)
            .selected(self.selected)
            .error(self.error);
        let resolved = self.theme.resolve(self.class.as_ref(), state);
        let mut paragraph = Paragraph::new(view.content.as_ref())
            .style(to_style(resolved))
            .alignment(self.alignment);
        if resolved.border.is_some() && area.height >= 3 {
            paragraph = paragraph.block(Block::bordered().border_style(border_style(resolved)));
        }
        paragraph.render(area, self.buffer);
        Ok(())
    }
}

/// Escreve o buffer como texto com sequências SGR, uma linha por linha do buffer.
///
/// Útil para saídas não interativas, exemplos e diagnóstico. Cada linha termina
/// restaurando o estilo padrão do terminal.
pub fn write_ansi(buffer: &Buffer, output: &mut impl fmt::Write) -> fmt::Result {
    let area = buffer.area;
    for y in area.top()..area.bottom() {
        let mut current: Option<(Color, Color, Modifier)> = None;
        let mut covered = 0;
        for x in area.left()..area.right() {
            if covered > 0 {
                covered -= 1;
                continue;
            }
            let cell = &buffer[(x, y)];
            let style = (cell.fg, cell.bg, cell.modifier);
            if current != Some(style) {
                output.write_str("\x1b[0")?;
                write_modifiers(cell.modifier, output)?;
                write_color(cell.fg, false, output)?;
                write_color(cell.bg, true, output)?;
                output.write_char('m')?;
                current = Some(style);
            }
            output.write_str(cell.symbol())?;
            covered = cell.symbol().width().saturating_sub(1);
        }
        output.write_str("\x1b[0m\n")?;
    }
    Ok(())
}

fn write_modifiers(modifier: Modifier, output: &mut impl fmt::Write) -> fmt::Result {
    for (flag, code) in [
        (Modifier::BOLD, 1),
        (Modifier::DIM, 2),
        (Modifier::ITALIC, 3),
        (Modifier::UNDERLINED, 4),
        (Modifier::REVERSED, 7),
        (Modifier::CROSSED_OUT, 9),
    ] {
        if modifier.contains(flag) {
            write!(output, ";{code}")?;
        }
    }
    Ok(())
}

fn write_color(color: Color, background: bool, output: &mut impl fmt::Write) -> fmt::Result {
    let offset = if background { 10 } else { 0 };
    let basic = |index: u8| -> u8 {
        if index < 8 {
            30 + index + offset
        } else {
            90 + (index - 8) + offset
        }
    };
    match color {
        Color::Reset => Ok(()),
        Color::Rgb(r, g, b) => write!(output, ";{};2;{r};{g};{b}", 38 + offset),
        Color::Indexed(index) => write!(output, ";{};5;{index}", 38 + offset),
        Color::Black => write!(output, ";{}", basic(0)),
        Color::Red => write!(output, ";{}", basic(1)),
        Color::Green => write!(output, ";{}", basic(2)),
        Color::Yellow => write!(output, ";{}", basic(3)),
        Color::Blue => write!(output, ";{}", basic(4)),
        Color::Magenta => write!(output, ";{}", basic(5)),
        Color::Cyan => write!(output, ";{}", basic(6)),
        Color::Gray => write!(output, ";{}", basic(7)),
        Color::DarkGray => write!(output, ";{}", basic(8)),
        Color::LightRed => write!(output, ";{}", basic(9)),
        Color::LightGreen => write!(output, ";{}", basic(10)),
        Color::LightYellow => write!(output, ";{}", basic(11)),
        Color::LightBlue => write!(output, ";{}", basic(12)),
        Color::LightMagenta => write!(output, ";{}", basic(13)),
        Color::LightCyan => write!(output, ";{}", basic(14)),
        Color::White => write!(output, ";{}", basic(15)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{to_tui_color, widget_theme};
    use rats_theme::Theme;
    use rats_widgets_core::{WidgetId, WidgetProperties, WidgetState, theme::Token};

    fn view(properties: WidgetProperties<'_>, state: WidgetState) -> WidgetView<'_, &str> {
        WidgetView {
            id: WidgetId::new(1).unwrap(),
            properties,
            state,
            content: "Salvar",
        }
    }

    #[test]
    fn renders_the_resolved_state_style() {
        let theme = widget_theme(&Theme::original());
        let area = Rect::new(0, 0, 10, 1);
        let mut buffer = Buffer::empty(area);
        let focused = WidgetState {
            focused: true,
            ..WidgetState::default()
        };
        TextRenderer::new(&mut buffer, area, &theme)
            .class("button")
            .alignment(Alignment::Center)
            .render(view(WidgetProperties::default(), focused))
            .unwrap();
        assert_eq!(buffer[(2, 0)].symbol(), "S");
        assert_eq!(
            buffer[(2, 0)].fg,
            to_tui_color(theme.palette.color(Token::Focus))
        );
        assert!(buffer[(2, 0)].modifier.contains(Modifier::BOLD));

        let disabled = WidgetProperties {
            enabled: false,
            ..WidgetProperties::default()
        };
        TextRenderer::new(&mut buffer, area, &theme)
            .class("button")
            .render(view(disabled, focused))
            .unwrap();
        assert_eq!(
            buffer[(0, 0)].fg,
            to_tui_color(theme.palette.color(Token::Muted))
        );
    }

    #[test]
    fn hidden_widgets_and_empty_areas_are_skipped() {
        let theme = WidgetTheme::default();
        let area = Rect::new(0, 0, 4, 1);
        let mut buffer = Buffer::empty(area);
        let hidden = WidgetProperties {
            visible: false,
            ..WidgetProperties::default()
        };
        TextRenderer::new(&mut buffer, area, &theme)
            .render(view(hidden, WidgetState::default()))
            .unwrap();
        assert_eq!(buffer, Buffer::empty(area));
        TextRenderer::new(&mut buffer, Rect::new(10, 10, 3, 3), &theme)
            .render(view(WidgetProperties::default(), WidgetState::default()))
            .unwrap();
        assert_eq!(buffer, Buffer::empty(area));
    }

    #[test]
    fn panels_with_room_get_a_border() {
        let theme = widget_theme(&Theme::original());
        let area = Rect::new(0, 0, 10, 3);
        let mut buffer = Buffer::empty(area);
        TextRenderer::new(&mut buffer, area, &theme)
            .class("panel")
            .error(true)
            .render(view(WidgetProperties::default(), WidgetState::default()))
            .unwrap();
        assert_eq!(buffer[(0, 0)].symbol(), "┌");
        assert_eq!(
            buffer[(0, 0)].fg,
            to_tui_color(theme.palette.color(Token::Error))
        );
        assert_eq!(buffer[(1, 1)].symbol(), "S");
    }

    #[test]
    fn writes_ansi_with_style_changes_only() {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 3, 1));
        buffer[(0, 0)]
            .set_symbol("a")
            .set_fg(Color::Rgb(1, 2, 3))
            .set_style(Modifier::BOLD);
        buffer[(1, 0)]
            .set_symbol("b")
            .set_fg(Color::Rgb(1, 2, 3))
            .set_style(Modifier::BOLD);
        buffer[(2, 0)].set_symbol("c").set_bg(Color::Indexed(4));
        let mut output = String::new();
        write_ansi(&buffer, &mut output).unwrap();
        assert_eq!(output, "\x1b[0;1;38;2;1;2;3mab\x1b[0;48;5;4mc\x1b[0m\n");
        let mut wide = Buffer::empty(Rect::new(0, 0, 3, 1));
        wide.set_string(0, 0, "界a", ratatui::style::Style::default());
        let mut output = String::new();
        write_ansi(&wide, &mut output).unwrap();
        assert_eq!(output, "\x1b[0m界a\x1b[0m\n");
        let mut basic = Buffer::empty(Rect::new(0, 0, 1, 1));
        basic[(0, 0)].set_fg(Color::LightRed).set_bg(Color::Black);
        let mut output = String::new();
        write_ansi(&basic, &mut output).unwrap();
        assert_eq!(output, "\x1b[0;91;40m \x1b[0m\n");
    }
}
