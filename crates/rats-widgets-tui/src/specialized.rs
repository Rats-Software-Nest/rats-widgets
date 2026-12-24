//! Desenho TUI da linha de comando, resultados, inspetor e saída.

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Clear, Widget as _},
};
use rats_widgets_core::{
    Widget, WidgetView,
    components::{CommandInput, Inspector, OutputBuffer, ResultList},
    theme::{StyleClass, VisualState, WidgetTheme},
};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

use crate::components::{Draw, tone_token};
use crate::data::{CURSOR_MARK, fit};
use crate::theme::{to_style, to_tui_color};

fn visual<V>(view: &WidgetView<'_, V>) -> VisualState {
    VisualState::from_widget(&view.properties, view.state)
}

fn style(theme: &WidgetTheme, class: &str, state: VisualState) -> Style {
    to_style(theme.resolve(StyleClass::new(class).as_ref(), state))
}

fn prepare<V>(view: &WidgetView<'_, V>, area: Rect, buffer: &Buffer) -> Option<Rect> {
    let area = area.intersection(buffer.area);
    (view.properties.visible && !area.is_empty()).then_some(area)
}

fn unfocused(state: VisualState) -> VisualState {
    VisualState {
        focused: false,
        ..state
    }
}

fn base(buffer: &mut Buffer, area: Rect, style: Style) {
    Clear.render(area, buffer);
    buffer.set_style(area, style);
}

impl Draw for CommandInput {
    /// Prompt, texto, cursor e o restante da sugestão apagado. O texto longo
    /// rola para manter o cursor visível.
    fn draw(&self, area: Rect, buffer: &mut Buffer, theme: &WidgetTheme) {
        let view = self.render_view();
        let Some(area) = prepare(&view, area, buffer) else {
            return;
        };
        let state = visual(&view);
        let command = view.content;
        let row = Rect { height: 1, ..area };
        let field = style(theme, "command", unfocused(state));
        base(buffer, row, field);
        let prompt = style(theme, "command.prompt", unfocused(state));
        let width = (row.width as usize).saturating_sub(command.prompt.width());
        let text = command.edit.text();
        let cursor = command.edit.cursor();
        let graphemes: Vec<(usize, &str)> = text.grapheme_indices(true).collect();
        let at = graphemes
            .iter()
            .position(|&(index, _)| index >= cursor)
            .unwrap_or(graphemes.len());
        let mut start = 0;
        while start < at
            && graphemes[start..at]
                .iter()
                .map(|(_, g)| g.width())
                .sum::<usize>()
                + 1
                > width
        {
            start += 1;
        }
        let mut spans = vec![Span::styled(command.prompt, prompt)];
        let mut used = 0;
        let cursor_style = style(theme, "input.cursor", state.selected(true));
        for (position, &(_, grapheme)) in graphemes.iter().enumerate().skip(start) {
            if used + grapheme.width() > width {
                break;
            }
            used += grapheme.width();
            let cell = if position == at && state.focused {
                cursor_style
            } else {
                field
            };
            spans.push(Span::styled(grapheme, cell));
        }
        if at == graphemes.len() {
            if state.focused && used < width {
                spans.push(Span::styled(" ", cursor_style));
                used += 1;
            }
            if let Some(ghost) = command.ghost {
                let ghost_style = style(theme, "command.ghost", unfocused(state));
                let rest = fit(ghost, width.saturating_sub(used));
                spans.push(Span::styled(rest.into_owned(), ghost_style));
            }
        }
        buffer.set_line(row.x, row.y, &Line::from(spans), row.width);
    }
}

fn title_spans<'a>(
    title: &'a str,
    matches: &[(usize, usize)],
    normal: Style,
    hit: Style,
) -> Vec<Span<'a>> {
    let mut spans = Vec::new();
    let mut at = 0;
    for &(start, end) in matches {
        if start > at {
            spans.push(Span::styled(&title[at..start], normal));
        }
        spans.push(Span::styled(&title[start..end], hit));
        at = end;
    }
    if at < title.len() {
        spans.push(Span::styled(&title[at..], normal));
    }
    spans
}

impl Draw for ResultList {
    /// Uma linha por resultado: marcador do cursor, título com trechos em
    /// destaque, detalhe apagado e dica à direita.
    fn draw(&self, area: Rect, buffer: &mut Buffer, theme: &WidgetTheme) {
        let view = self.render_view();
        let Some(area) = prepare(&view, area, buffer) else {
            return;
        };
        let group = visual(&view);
        let results = view.content;
        base(buffer, area, style(theme, "results", unfocused(group)));
        if results.items.is_empty() {
            buffer.set_stringn(
                area.x + 2,
                area.y,
                fit(results.empty, area.width.saturating_sub(2) as usize),
                area.width as usize,
                style(theme, "results.empty", unfocused(group)),
            );
            return;
        }
        for (line, index) in results.rows.visible(area.height as usize).enumerate() {
            let item = &results.items[index];
            let at_cursor = index == results.rows.cursor;
            let state = VisualState {
                selected: at_cursor,
                focused: group.focused && at_cursor,
                ..unfocused(group)
            };
            let row_style = style(theme, "results.item", state);
            let hit = row_style
                .fg(to_tui_color(
                    theme
                        .palette
                        .color(rats_widgets_core::theme::Token::PrimaryAction),
                ))
                .add_modifier(Modifier::BOLD);
            let detail_style = style(theme, "results.detail", unfocused(state));
            let target = Rect::new(area.x, area.y + line as u16, area.width, 1);
            base(buffer, target, row_style);
            let hint = item.hint.as_deref().map(|hint| format!(" {hint} "));
            let hint_width = hint.as_deref().map_or(0, UnicodeWidthStr::width);
            let available = (area.width as usize).saturating_sub(2 + hint_width);
            let mark = if state.focused { CURSOR_MARK } else { " " };
            let mut spans = vec![Span::styled(format!("{mark} "), row_style)];
            if item.title.width() <= available {
                spans.extend(title_spans(&item.title, &item.matches, row_style, hit));
                let rest = available - item.title.width();
                if let Some(detail) = item.detail.as_deref().filter(|_| rest > 3) {
                    spans.push(Span::styled(
                        format!("  {}", fit(detail, rest - 2)),
                        detail_style.bg(row_style.bg.unwrap_or_default()),
                    ));
                }
            } else {
                spans.push(Span::styled(
                    fit(&item.title, available).into_owned(),
                    row_style,
                ));
            }
            buffer.set_line(target.x, target.y, &Line::from(spans), target.width);
            if let Some(hint) = hint {
                let x = target.right().saturating_sub(hint_width as u16);
                buffer.set_stringn(
                    x,
                    target.y,
                    hint,
                    hint_width,
                    detail_style.bg(row_style.bg.unwrap_or_default()),
                );
            }
        }
    }
}

/// Largura da coluna de nomes do inspetor: o maior nome, até metade da área.
pub fn inspector_name_width(inspector: &Inspector, width: u16) -> u16 {
    let longest = inspector
        .properties()
        .iter()
        .filter(|property| !property.section)
        .map(|property| property.name.width())
        .max()
        .unwrap_or(0);
    (longest as u16 + 2).min(width / 2)
}

impl Draw for Inspector {
    /// Seções em negrito e propriedades em duas colunas, nome e valor. A
    /// edição mostra o texto e o cursor no lugar do valor.
    fn draw(&self, area: Rect, buffer: &mut Buffer, theme: &WidgetTheme) {
        let view = self.render_view();
        let Some(area) = prepare(&view, area, buffer) else {
            return;
        };
        let group = visual(&view);
        let inspector = view.content;
        base(buffer, area, style(theme, "inspector", unfocused(group)));
        let names = inspector_name_width(self, area.width);
        for (line, index) in inspector.rows.visible(area.height as usize).enumerate() {
            let property = &inspector.properties[index];
            let y = area.y + line as u16;
            let target = Rect::new(area.x, y, area.width, 1);
            if property.section {
                let section = style(theme, "inspector.section", unfocused(group));
                base(buffer, target, section);
                buffer.set_stringn(
                    target.x,
                    y,
                    fit(&property.name, area.width as usize),
                    area.width as usize,
                    section,
                );
                continue;
            }
            let at_cursor = index == inspector.rows.cursor;
            let state = VisualState {
                selected: at_cursor,
                focused: group.focused && at_cursor,
                ..unfocused(group)
            };
            let row_style = style(theme, "inspector.item", state);
            base(buffer, target, row_style);
            let name_style = style(theme, "inspector.name", unfocused(state))
                .bg(row_style.bg.unwrap_or_default());
            buffer.set_stringn(
                target.x + 1,
                y,
                fit(&property.name, names.saturating_sub(2) as usize),
                names as usize,
                name_style,
            );
            let value_x = target.x + names;
            let value_width = area.width.saturating_sub(names) as usize;
            match inspector.editing.filter(|_| at_cursor) {
                Some(edit) => {
                    let text = fit(edit.text(), value_width.saturating_sub(1));
                    buffer.set_stringn(value_x, y, &text, value_width, row_style);
                    let cursor_x = value_x + text.width() as u16;
                    if cursor_x < target.right() {
                        buffer[(cursor_x, y)].set_symbol(" ").set_style(style(
                            theme,
                            "input.cursor",
                            state.selected(true),
                        ));
                    }
                }
                None => {
                    buffer.set_stringn(
                        value_x,
                        y,
                        fit(&property.value, value_width),
                        value_width,
                        row_style,
                    );
                }
            }
        }
    }
}

impl Draw for OutputBuffer {
    /// Linhas visíveis a partir do deslocamento, na cor do tom; o tom neutro
    /// usa o texto comum. Uma marca `↓` no canto indica o acompanhamento
    /// desligado.
    fn draw(&self, area: Rect, buffer: &mut Buffer, theme: &WidgetTheme) {
        let view = self.render_view();
        let Some(area) = prepare(&view, area, buffer) else {
            return;
        };
        let group = visual(&view);
        let output = view.content;
        let normal = style(theme, "output", unfocused(group));
        base(buffer, area, normal);
        let start = output.offset.min(output.lines.len());
        for (line, item) in output.lines[start..]
            .iter()
            .take(area.height as usize)
            .enumerate()
        {
            let line_style = match item.tone {
                rats_widgets_core::components::Tone::Neutral => normal,
                tone => normal.fg(to_tui_color(theme.palette.color(tone_token(tone)))),
            };
            buffer.set_stringn(
                area.x,
                area.y + line as u16,
                fit(&item.text, area.width as usize),
                area.width as usize,
                line_style,
            );
        }
        if !output.follow {
            let mark = style(theme, "output.paused", group.selected(true));
            buffer[(area.right() - 1, area.bottom() - 1)]
                .set_symbol("↓")
                .set_style(mark);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::widget_theme;
    use rats_theme::Theme;
    use rats_widgets_core::{
        Chord, Event, Key, KeyState, Modifiers, WidgetId,
        components::{Property, ResultItem, Tone},
        theme::Token,
    };

    fn id(value: u64) -> WidgetId {
        WidgetId::new(value).unwrap()
    }

    fn theme() -> WidgetTheme {
        widget_theme(&Theme::original())
    }

    fn text(buffer: &Buffer, y: u16) -> String {
        let mut line = String::new();
        let mut skip = 0;
        for x in buffer.area.x..buffer.area.right() {
            if skip > 0 {
                skip -= 1;
                continue;
            }
            let symbol = buffer[(x, y)].symbol();
            skip = symbol.width().saturating_sub(1);
            line.push_str(symbol);
        }
        line.trim_end().to_owned()
    }

    fn color(theme: &WidgetTheme, token: Token) -> ratatui::style::Color {
        to_tui_color(theme.palette.color(token))
    }

    fn key(key: Key) -> Event<'static> {
        Event::Key {
            chord: Chord {
                key,
                modifiers: Modifiers::default(),
            },
            state: KeyState::Press,
        }
    }

    #[test]
    fn command_input_draws_prompt_cursor_and_ghost() {
        let theme = theme();
        let area = Rect::new(0, 0, 20, 1);
        let mut buffer = Buffer::empty(area);
        let mut command = CommandInput::new(id(1), "Comando", "› ");
        let _ = command.handle_event(Event::FocusChanged(true));
        let _ = command.handle_event(Event::Text("ca"));
        command.set_suggestion(Some("cargo test".into()));
        command.draw(area, &mut buffer, &theme);
        assert_eq!(text(&buffer, 0), "› ca rgo test");
        assert_eq!(buffer[(4, 0)].bg, color(&theme, Token::Selection));
        assert_eq!(buffer[(6, 0)].fg, color(&theme, Token::Muted));
        let mut long = Buffer::empty(Rect::new(0, 0, 8, 1));
        command.set_text("abcdefghij");
        command.draw(Rect::new(0, 0, 8, 1), &mut long, &theme);
        assert_eq!(text(&long, 0), "› fghij");
    }

    #[test]
    fn result_list_highlights_matches_and_hints() {
        let theme = theme();
        let area = Rect::new(0, 0, 30, 2);
        let mut buffer = Buffer::empty(area);
        let mut results = ResultList::new(id(2), "Resultados");
        results.draw(area, &mut buffer, &theme);
        assert_eq!(text(&buffer, 0), "  Nenhum resultado");
        results.set_items(vec![
            ResultItem::new("Abrir arquivo")
                .with_matches(vec![(0, 2)])
                .with_hint("Ctrl+O"),
            ResultItem::new("Abrir pasta").with_detail("~/rats"),
        ]);
        results.draw(area, &mut buffer, &theme);
        assert_eq!(text(&buffer, 0), "  Abrir arquivo        Ctrl+O");
        assert_eq!(text(&buffer, 1), "  Abrir pasta  ~/rats");
        assert_eq!(buffer[(2, 0)].fg, color(&theme, Token::PrimaryAction));
        assert_eq!(buffer[(5, 0)].bg, color(&theme, Token::Selection));
    }

    #[test]
    fn inspector_draws_sections_columns_and_edit() {
        let theme = theme();
        let area = Rect::new(0, 0, 20, 3);
        let mut buffer = Buffer::empty(area);
        let mut inspector = Inspector::new(
            id(3),
            "Propriedades",
            vec![
                Property::section("Geral"),
                Property::new("Nome", "lib.rs").editable(),
                Property::new("Linhas", "120"),
            ],
        );
        inspector.draw(area, &mut buffer, &theme);
        assert_eq!(text(&buffer, 0), "Geral");
        assert_eq!(text(&buffer, 1), " Nome   lib.rs");
        assert_eq!(text(&buffer, 2), " Linhas 120");
        assert!(buffer[(0, 0)].modifier.contains(Modifier::BOLD));
        let _ = inspector.handle_event(Event::FocusChanged(true));
        let _ = inspector.handle_event(key(Key::Enter));
        let _ = inspector.handle_event(Event::Text("x"));
        inspector.draw(area, &mut buffer, &theme);
        assert_eq!(text(&buffer, 1), " Nome   lib.rsx");
    }

    #[test]
    fn output_draws_tones_and_paused_mark() {
        let theme = theme();
        let area = Rect::new(0, 0, 12, 2);
        let mut buffer = Buffer::empty(area);
        let mut output = OutputBuffer::new(id(4), "Saída");
        output.set_height(2.0);
        output.append("um\ndois\n", Tone::Neutral);
        output.append("erro\n", Tone::Error);
        output.draw(area, &mut buffer, &theme);
        assert_eq!(text(&buffer, 0), "dois");
        assert_eq!(text(&buffer, 1), "erro");
        assert_eq!(buffer[(0, 1)].fg, color(&theme, Token::Error));
        let _ = output.handle_event(key(Key::Up));
        output.draw(area, &mut buffer, &theme);
        assert_eq!(text(&buffer, 0), "um");
        assert_eq!(buffer[(11, 1)].symbol(), "↓");
    }
}
