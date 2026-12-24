//! Desenho TUI dos campos, listas de escolha e containers do catálogo.

use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Clear, Widget as _},
};
use rats_widgets_core::{
    Widget, WidgetView,
    components::{
        Autocomplete, Card, Icon, IconButton, Image, Orientation, ScrollArea, ScrollView,
        SearchInput, Select, SplitPane, SplitView, TextInput, TextView,
    },
    theme::{StyleClass, VisualState, WidgetTheme},
};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

use crate::components::Draw;
use crate::theme::{border_style, to_style};

/// Marcador usado no lugar de cada grafema de um campo mascarado.
pub const MASK: &str = "•";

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

fn row(area: Rect, index: u16) -> Rect {
    Rect::new(area.x, area.y + index, area.width, 1)
}

fn line(area: Rect, buffer: &mut Buffer, content: Line<'_>, base: Style) {
    let area = row(area, 0);
    Clear.render(area, buffer);
    buffer.set_style(area, base);
    buffer.set_line(area.x, area.y, &content, area.width);
}

fn unfocused(state: VisualState) -> VisualState {
    VisualState {
        focused: false,
        ..state
    }
}

/// Célula do texto visível de um campo.
struct Piece<'a> {
    text: &'a str,
    width: usize,
    style: Style,
}

/// Monta os grafemas visíveis do campo com seleção, composição e cursor, e
/// recorta a janela horizontal que mantém o cursor visível.
fn field_spans<'a>(
    view: &TextView<'a>,
    theme: &WidgetTheme,
    state: VisualState,
    width: usize,
) -> Vec<Span<'a>> {
    let field = style(theme, "input.field", state);
    if view.text.is_empty() && view.composition.is_none() && !state.focused {
        return vec![Span::styled(
            view.placeholder,
            style(theme, "input.placeholder", unfocused(state)),
        )];
    }
    let selected = style(theme, "input.selection", state.selected(true));
    let composing = field.add_modifier(Modifier::UNDERLINED);
    let mut pieces = Vec::new();
    let mut cursor_piece = None;
    let push = |pieces: &mut Vec<Piece<'a>>, text: &'a str, style: Style| {
        let shown = if view.masked { MASK } else { text };
        pieces.push(Piece {
            text: shown,
            width: shown.width().max(1),
            style,
        });
    };
    for (index, grapheme) in view.text.grapheme_indices(true) {
        if index == view.cursor {
            if let Some(composition) = view.composition {
                for grapheme in composition.text.graphemes(true) {
                    push(&mut pieces, grapheme, composing);
                }
            }
            cursor_piece = Some(pieces.len());
        }
        let inside = view
            .selection
            .is_some_and(|(start, end)| index >= start && index < end);
        push(&mut pieces, grapheme, if inside { selected } else { field });
    }
    if cursor_piece.is_none() {
        if let Some(composition) = view.composition {
            for grapheme in composition.text.graphemes(true) {
                push(&mut pieces, grapheme, composing);
            }
        }
        cursor_piece = Some(pieces.len());
        pieces.push(Piece {
            text: " ",
            width: 1,
            style: field,
        });
    }
    let cursor = cursor_piece.unwrap_or(0);
    if state.focused && view.selection.is_none() {
        pieces[cursor].style = style(theme, "input.cursor", state.selected(true));
    }
    let mut start = 0;
    while start < cursor
        && pieces[start..=cursor]
            .iter()
            .map(|p| p.width)
            .sum::<usize>()
            > width
    {
        start += 1;
    }
    let mut used = 0;
    pieces[start..]
        .iter()
        .take_while(|piece| {
            used += piece.width;
            used <= width
        })
        .map(|piece| Span::styled(piece.text, piece.style))
        .collect()
}

fn draw_field(
    area: Rect,
    buffer: &mut Buffer,
    theme: &WidgetTheme,
    view: &WidgetView<'_, TextView<'_>>,
    prefix: Option<&str>,
) {
    let state = visual(view);
    let base = style(theme, "input", unfocused(state));
    let frame = style(theme, "input.field", state);
    let label = view.content.label;
    let mut spans = Vec::new();
    let mut fixed = 4;
    if !label.is_empty() {
        spans.push(Span::raw(label));
        spans.push(Span::raw(" "));
        fixed += label.width() + 1;
    }
    spans.push(Span::styled("[ ", frame));
    if let Some(prefix) = prefix {
        spans.push(Span::styled(prefix, style(theme, "input.icon", state)));
        spans.push(Span::styled(" ", frame));
        fixed += prefix.width() + 1;
    }
    let width = (area.width as usize).saturating_sub(fixed).max(1);
    let content = field_spans(&view.content, theme, state, width);
    let shown: usize = content.iter().map(|span| span.content.width()).sum();
    spans.extend(content);
    spans.push(Span::styled(" ".repeat(width.saturating_sub(shown)), frame));
    spans.push(Span::styled(" ]", frame));
    line(area, buffer, Line::from(spans), base);
}

impl Draw for TextInput {
    fn draw(&self, area: Rect, buffer: &mut Buffer, theme: &WidgetTheme) {
        let view = self.render_view();
        if let Some(area) = prepare(&view, area, buffer) {
            draw_field(area, buffer, theme, &view, None);
        }
    }
}

/// Glifo da lupa desenhado no campo de busca.
pub const SEARCH_GLYPH: &str = "⌕";

impl Draw for SearchInput {
    fn draw(&self, area: Rect, buffer: &mut Buffer, theme: &WidgetTheme) {
        let view = self.render_view();
        if let Some(area) = prepare(&view, area, buffer) {
            draw_field(area, buffer, theme, &view, Some(SEARCH_GLYPH));
        }
    }
}

/// Desenha opções nas linhas da área, com destaque e marca de escolha.
fn draw_options(
    area: Rect,
    buffer: &mut Buffer,
    theme: &WidgetTheme,
    options: &[String],
    highlighted: Option<usize>,
    chosen: Option<usize>,
    state: VisualState,
) {
    let base = style(theme, "menu", unfocused(state));
    let first = highlighted.map_or(0, |index| (index + 1).saturating_sub(area.height as usize));
    for (offset, (index, option)) in options
        .iter()
        .enumerate()
        .skip(first)
        .take(area.height as usize)
        .enumerate()
    {
        let item = VisualState {
            focused: state.focused && highlighted == Some(index),
            hovered: false,
            pressed: false,
            selected: highlighted == Some(index),
            ..state
        };
        let mark = if chosen == Some(index) { "✓ " } else { "  " };
        let item_style = style(theme, "menu.item", item);
        let content = Line::from(vec![
            Span::styled(mark, item_style),
            Span::styled(option.as_str(), item_style),
        ]);
        let target = row(area, offset as u16);
        line(target, buffer, content, base);
        buffer.set_style(target, item_style);
    }
}

/// Linhas ocupadas pela lista aberta abaixo do campo, limitadas a `max_rows`.
pub fn list_rows(open: bool, options: usize, max_rows: u16) -> u16 {
    if open {
        (options.min(u16::MAX as usize) as u16).min(max_rows)
    } else {
        0
    }
}

impl Draw for Autocomplete {
    fn draw(&self, area: Rect, buffer: &mut Buffer, theme: &WidgetTheme) {
        let view = self.render_view();
        let Some(area) = prepare(&view, area, buffer) else {
            return;
        };
        let state = visual(&view);
        let field = WidgetView {
            id: view.id,
            properties: view.properties,
            state: view.state,
            content: view.content.input,
        };
        draw_field(row(area, 0), buffer, theme, &field, None);
        let rows = list_rows(
            view.content.open,
            view.content.suggestions.len(),
            area.height - 1,
        );
        if rows > 0 {
            let list = Rect::new(area.x, area.y + 1, area.width, rows);
            draw_options(
                list,
                buffer,
                theme,
                view.content.suggestions,
                view.content.highlighted,
                None,
                state,
            );
        }
    }
}

impl Draw for Select {
    fn draw(&self, area: Rect, buffer: &mut Buffer, theme: &WidgetTheme) {
        let view = self.render_view();
        let Some(area) = prepare(&view, area, buffer) else {
            return;
        };
        let state = visual(&view);
        let content = view.content;
        let base = style(theme, "select", unfocused(state));
        let field = style(theme, "select.field", state);
        let chosen = content
            .selected
            .and_then(|index| content.options.get(index))
            .map_or("—", String::as_str);
        let arrow = if content.open { " ▴ ]" } else { " ▾ ]" };
        let mut spans = Vec::new();
        let mut fixed = 2 + arrow.width();
        if !content.label.is_empty() {
            spans.push(Span::raw(content.label));
            spans.push(Span::raw(" "));
            fixed += content.label.width() + 1;
        }
        let width = (area.width as usize).saturating_sub(fixed);
        let mut text = String::new();
        for grapheme in chosen.graphemes(true) {
            if text.width() + grapheme.width() > width {
                break;
            }
            text.push_str(grapheme);
        }
        let padding = width.saturating_sub(text.width());
        spans.push(Span::styled("[ ", field));
        spans.push(Span::styled(text, field));
        spans.push(Span::styled(" ".repeat(padding), field));
        spans.push(Span::styled(arrow, field));
        line(area, buffer, Line::from(spans), base);
        let rows = list_rows(content.open, content.options.len(), area.height - 1);
        if rows > 0 {
            let list = Rect::new(area.x, area.y + 1, area.width, rows);
            draw_options(
                list,
                buffer,
                theme,
                content.options,
                Some(content.highlighted),
                content.selected,
                state,
            );
        }
    }
}

impl Draw for IconButton {
    fn draw(&self, area: Rect, buffer: &mut Buffer, theme: &WidgetTheme) {
        let view = self.render_view();
        let Some(area) = prepare(&view, area, buffer) else {
            return;
        };
        let state = visual(&view);
        let button = style(theme, "button", state);
        let mut text = format!(" {}", view.content.glyph);
        if view.content.show_label {
            text.push(' ');
            text.push_str(view.content.label);
        }
        text.push(' ');
        line(
            area,
            buffer,
            Line::from(Span::styled(text, button)),
            style(theme, "button", unfocused(state)),
        );
    }
}

impl Draw for Icon {
    fn draw(&self, area: Rect, buffer: &mut Buffer, theme: &WidgetTheme) {
        let view = self.render_view();
        let Some(area) = prepare(&view, area, buffer) else {
            return;
        };
        let icon = style(theme, "icon", visual(&view));
        line(area, buffer, Line::from(view.content.glyph), icon);
    }
}

/// Desenha a imagem em células com meios-blocos, compondo a transparência
/// sobre o fundo do tema. Sem pixels, mostra o texto alternativo centralizado.
///
/// No rats-wgpu, use a camada raster do `rats-widgets-gui` para a imagem em
/// resolução de pixels; este desenho serve de base e de fallback.
impl Draw for Image {
    fn draw(&self, area: Rect, buffer: &mut Buffer, theme: &WidgetTheme) {
        let view = self.render_view();
        let Some(area) = prepare(&view, area, buffer) else {
            return;
        };
        let state = visual(&view);
        let content = view.content;
        let base = style(theme, "image", state);
        Clear.render(area, buffer);
        buffer.set_style(area, base);
        let Some(source) = content.source else {
            if let Some(alt) = content.alt {
                let text = style(theme, "image.alt", state);
                let middle = Rect::new(area.x, area.y + area.height / 2, area.width, 1);
                ratatui::widgets::Paragraph::new(alt)
                    .style(text)
                    .alignment(Alignment::Center)
                    .render(middle, buffer);
            }
            return;
        };
        let background = match base.bg {
            Some(ratatui::style::Color::Rgb(r, g, b)) => [r, g, b],
            _ => [0; 3],
        };
        let (width, height) = source.dimensions();
        if let Some(raster) =
            crate::Raster::new(source.rgba(), width as usize, height as usize, background)
        {
            raster.with_fit(content.fit).render(area, buffer);
        }
    }
}

/// Área interna do cartão, onde o hospedeiro posiciona os filhos.
pub fn card_inner(area: Rect) -> Rect {
    Block::bordered().inner(area)
}

impl Draw for Card {
    fn draw(&self, area: Rect, buffer: &mut Buffer, theme: &WidgetTheme) {
        let view = self.render_view();
        let Some(area) = prepare(&view, area, buffer) else {
            return;
        };
        let resolved = theme.resolve(StyleClass::new("card").as_ref(), visual(&view));
        let mut block = Block::bordered()
            .border_type(BorderType::Rounded)
            .style(to_style(resolved))
            .border_style(border_style(resolved));
        if let Some(title) = view.content.title {
            block = block.title(
                Line::from(format!(" {title} ")).style(Style::new().add_modifier(Modifier::BOLD)),
            );
        }
        if let Some(footer) = view.content.footer {
            block =
                block.title_bottom(Line::from(format!(" {footer} ")).alignment(Alignment::Right));
        }
        Clear.render(area, buffer);
        block.render(area, buffer);
    }
}

/// Área onde o hospedeiro desenha o conteúdo, sem as barras de rolagem.
pub fn scroll_viewport(area: Rect, view: &ScrollView) -> Rect {
    let mut viewport = area;
    if view.vertical_overflow() {
        viewport.width = viewport.width.saturating_sub(1);
    }
    if view.horizontal_overflow() {
        viewport.height = viewport.height.saturating_sub(1);
    }
    viewport
}

/// Início e tamanho do polegar em uma trilha de `track` células.
pub(crate) fn thumb(track: u16, offset: f64, content: f64, viewport: f64) -> (u16, u16) {
    if track == 0 || content <= 0.0 {
        return (0, 0);
    }
    let size = ((viewport / content * f64::from(track)).round() as u16).clamp(1, track);
    let max = (content - viewport).max(0.0);
    let start = if max > 0.0 {
        ((offset / max).clamp(0.0, 1.0) * f64::from(track - size)).round() as u16
    } else {
        0
    };
    (start, size)
}

impl Draw for ScrollArea {
    /// Desenha só as barras de rolagem. O conteúdo é desenhado pelo hospedeiro
    /// em [`scroll_viewport`], deslocado por `offset`.
    fn draw(&self, area: Rect, buffer: &mut Buffer, theme: &WidgetTheme) {
        let view = self.render_view();
        let Some(area) = prepare(&view, area, buffer) else {
            return;
        };
        let state = visual(&view);
        let track = style(theme, "scroll.track", unfocused(state));
        let grip = style(theme, "scroll.thumb", state);
        let content = view.content;
        let viewport = scroll_viewport(area, &content);
        if content.vertical_overflow() {
            let x = area.right() - 1;
            let (start, size) = thumb(
                viewport.height,
                content.offset.1,
                content.content.1,
                content.viewport.1,
            );
            for offset in 0..viewport.height {
                let inside = offset >= start && offset < start + size;
                buffer[(x, area.y + offset)]
                    .set_symbol(if inside { "┃" } else { "│" })
                    .set_style(if inside { grip } else { track });
            }
        }
        if content.horizontal_overflow() {
            let y = area.bottom() - 1;
            let (start, size) = thumb(
                viewport.width,
                content.offset.0,
                content.content.0,
                content.viewport.0,
            );
            for offset in 0..viewport.width {
                let inside = offset >= start && offset < start + size;
                buffer[(area.x + offset, y)]
                    .set_symbol(if inside { "━" } else { "─" })
                    .set_style(if inside { grip } else { track });
            }
        }
    }
}

/// Divide a área em primeiro painel, divisor de uma célula e segundo painel.
pub fn split_areas(area: Rect, view: &SplitView<'_>) -> (Rect, Rect, Rect) {
    match view.orientation {
        Orientation::Horizontal => {
            let available = area.width.saturating_sub(1);
            let first = ((f64::from(available) * view.ratio).round() as u16).min(available);
            let divider = Rect::new(area.x + first, area.y, area.width.min(1), area.height);
            let second_x = divider.right();
            (
                Rect::new(area.x, area.y, first, area.height),
                divider,
                Rect::new(
                    second_x,
                    area.y,
                    area.right().saturating_sub(second_x),
                    area.height,
                ),
            )
        }
        Orientation::Vertical => {
            let available = area.height.saturating_sub(1);
            let first = ((f64::from(available) * view.ratio).round() as u16).min(available);
            let divider = Rect::new(area.x, area.y + first, area.width, area.height.min(1));
            let second_y = divider.bottom();
            (
                Rect::new(area.x, area.y, area.width, first),
                divider,
                Rect::new(
                    area.x,
                    second_y,
                    area.width,
                    area.bottom().saturating_sub(second_y),
                ),
            )
        }
    }
}

impl Draw for SplitPane {
    /// Desenha só o divisor. Os painéis ficam nas áreas de [`split_areas`].
    fn draw(&self, area: Rect, buffer: &mut Buffer, theme: &WidgetTheme) {
        let view = self.render_view();
        let Some(area) = prepare(&view, area, buffer) else {
            return;
        };
        let (_, divider, _) = split_areas(area, &view.content);
        let symbol = match view.content.orientation {
            Orientation::Horizontal => "│",
            Orientation::Vertical => "─",
        };
        let divider_style = style(theme, "split.divider", visual(&view));
        for y in divider.top()..divider.bottom() {
            for x in divider.left()..divider.right() {
                buffer[(x, y)].set_symbol(symbol).set_style(divider_style);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{to_tui_color, widget_theme};
    use rats_theme::Theme;
    use rats_widgets_core::{
        Chord, Event, Key, KeyState, Modifiers, WidgetId, components::Orientation, theme::Token,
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

    #[test]
    fn image_draws_pixels_or_alt_text() {
        use rats_widgets_core::components::{ImageData, ImageFit};
        use std::sync::Arc;
        let theme = theme();
        let area = Rect::new(0, 0, 9, 3);
        let mut buffer = Buffer::empty(area);
        let mut image = Image::new(id(1), None, Some("figura".into()));
        image.draw(area, &mut buffer, &theme);
        assert_eq!(text(&buffer, 1).trim(), "figura");
        assert_eq!(buffer[(2, 1)].fg, color(&theme, Token::Muted));

        // Pixel totalmente transparente vira o fundo do tema.
        let data = ImageData::new(1, 1, Arc::from(vec![255, 0, 0, 0])).unwrap();
        image.set_source(Some(data));
        image.set_fit(ImageFit::Fill);
        let mut buffer = Buffer::empty(area);
        image.draw(area, &mut buffer, &theme);
        assert_eq!(buffer[(4, 1)].symbol(), "▀");
        assert_eq!(buffer[(4, 1)].fg, color(&theme, Token::Background));

        image.set_visible(false);
        let mut hidden = Buffer::empty(area);
        image.draw(area, &mut hidden, &theme);
        assert_eq!(hidden, Buffer::empty(area));
    }

    fn press(key: Key, modifiers: Modifiers) -> Event<'static> {
        Event::Key {
            chord: Chord { key, modifiers },
            state: KeyState::Press,
        }
    }

    #[test]
    fn text_input_shows_placeholder_cursor_selection_and_mask() {
        let theme = theme();
        let area = Rect::new(0, 0, 20, 1);
        let mut buffer = Buffer::empty(area);
        let mut input = TextInput::new(id(1), "Nome");
        input.set_placeholder("digite");
        input.draw(area, &mut buffer, &theme);
        assert_eq!(text(&buffer, 0), "Nome [ digite      ]");
        assert_eq!(buffer[(7, 0)].fg, color(&theme, Token::Muted));
        let _ = input.handle_event(Event::FocusChanged(true));
        let _ = input.handle_event(Event::Text("rats"));
        input.draw(area, &mut buffer, &theme);
        assert_eq!(text(&buffer, 0), "Nome [ rats        ]");
        assert_eq!(buffer[(11, 0)].bg, color(&theme, Token::Selection));
        let shift = Modifiers {
            shift: true,
            ..Modifiers::default()
        };
        let _ = input.handle_event(press(Key::Left, shift));
        input.draw(area, &mut buffer, &theme);
        assert_eq!(buffer[(10, 0)].bg, color(&theme, Token::Selection));
        assert_ne!(buffer[(9, 0)].bg, color(&theme, Token::Selection));
        input.set_masked(true);
        input.draw(area, &mut buffer, &theme);
        assert_eq!(text(&buffer, 0), "Nome [ ••••        ]");
    }

    #[test]
    fn long_text_scrolls_to_keep_the_cursor_visible() {
        let theme = theme();
        let area = Rect::new(0, 0, 12, 1);
        let mut buffer = Buffer::empty(area);
        let mut input = TextInput::new(id(2), "");
        let _ = input.handle_event(Event::FocusChanged(true));
        let _ = input.handle_event(Event::Text("abcdefghij日本"));
        input.draw(area, &mut buffer, &theme);
        assert_eq!(text(&buffer, 0), "[ hij日本  ]");
        let _ = input.handle_event(press(Key::Home, Modifiers::default()));
        input.draw(area, &mut buffer, &theme);
        assert_eq!(text(&buffer, 0), "[ abcdefgh ]");
    }

    #[test]
    fn search_and_autocomplete_draw_their_parts() {
        let theme = theme();
        let area = Rect::new(0, 0, 18, 4);
        let mut buffer = Buffer::empty(area);
        let mut search = SearchInput::new(id(3), "");
        search.input_mut().set_text("log");
        search.draw(row(area, 0), &mut buffer, &theme);
        assert_eq!(text(&buffer, 0), "[ ⌕ log          ]");
        let mut field = Autocomplete::new(id(4), "");
        let _ = field.handle_event(Event::FocusChanged(true));
        let _ = field.handle_event(Event::Text("ru"));
        field.set_suggestions(vec!["Ruby".into(), "Rust".into(), "Rune".into()]);
        let _ = field.handle_event(press(Key::Down, Modifiers::default()));
        field.draw(Rect::new(0, 1, 18, 3), &mut buffer, &theme);
        assert_eq!(text(&buffer, 2), "  Ruby");
        assert_eq!(text(&buffer, 3), "  Rust");
        assert_eq!(buffer[(2, 2)].fg, color(&theme, Token::Focus));
        assert_eq!(list_rows(true, 3, 2), 2);
        assert_eq!(list_rows(false, 3, 2), 0);
    }

    #[test]
    fn select_shows_choice_and_open_list() {
        let theme = theme();
        let area = Rect::new(0, 0, 20, 4);
        let mut buffer = Buffer::empty(area);
        let mut select = Select::new(id(5), "Tema", vec!["Claro".into(), "Escuro".into()]);
        select.draw(row(area, 0), &mut buffer, &theme);
        assert_eq!(text(&buffer, 0), "Tema [ —         ▾ ]");
        select.set_selected(Some(1));
        let _ = select.handle_event(press(Key::Enter, Modifiers::default()));
        select.draw(area, &mut buffer, &theme);
        assert_eq!(text(&buffer, 0), "Tema [ Escuro    ▴ ]");
        assert_eq!(text(&buffer, 1), "  Claro");
        assert_eq!(text(&buffer, 2), "✓ Escuro");
        assert_eq!(buffer[(3, 2)].bg, color(&theme, Token::Selection));
    }

    #[test]
    fn buttons_icons_and_cards() {
        let theme = theme();
        let area = Rect::new(0, 0, 16, 6);
        let mut buffer = Buffer::empty(area);
        let mut button = IconButton::new(id(6), "+", "Novo");
        button.set_show_label(true);
        button.draw(row(area, 0), &mut buffer, &theme);
        assert_eq!(text(&buffer, 0), " + Novo");
        assert_eq!(buffer[(1, 0)].fg, color(&theme, Token::PrimaryAction));
        Icon::new(id(7), "★", None).draw(row(area, 1), &mut buffer, &theme);
        assert_eq!(text(&buffer, 1), "★");
        let mut card = Card::new(id(8), Some("Resumo".into()));
        card.set_footer(Some("2".into()));
        let card_area = Rect::new(0, 2, 16, 4);
        card.draw(card_area, &mut buffer, &theme);
        assert_eq!(text(&buffer, 2), "╭ Resumo ──────╮");
        assert_eq!(text(&buffer, 5), "╰─────────── 2 ╯");
        assert_eq!(buffer[(5, 3)].bg, color(&theme, Token::Surface));
        assert_eq!(card_inner(card_area), Rect::new(1, 3, 14, 2));
    }

    #[test]
    fn scroll_area_draws_proportional_thumbs() {
        let theme = theme();
        let area = Rect::new(0, 0, 10, 5);
        let mut buffer = Buffer::empty(area);
        let mut scroll = ScrollArea::new(id(9), "Log");
        scroll.set_content_size(9.0, 16.0);
        scroll.set_viewport_size(9.0, 4.0);
        scroll.scroll_to(0.0, 12.0);
        let view = scroll.view();
        assert_eq!(scroll_viewport(area, &view), Rect::new(0, 0, 9, 5));
        scroll.draw(area, &mut buffer, &theme);
        let column: String = (0..5).map(|y| buffer[(9, y)].symbol().to_owned()).collect();
        assert_eq!(column, "││││┃");
        assert_eq!(buffer[(9, 0)].fg, color(&theme, Token::Border));
    }

    #[test]
    fn split_pane_divides_and_draws_divider() {
        let theme = theme();
        let area = Rect::new(0, 0, 11, 3);
        let mut buffer = Buffer::empty(area);
        let mut split = SplitPane::new(id(10), "Editor", Orientation::Horizontal);
        split.set_ratio(0.3);
        let (first, divider, second) = split_areas(area, &split.view());
        assert_eq!(first, Rect::new(0, 0, 3, 3));
        assert_eq!(divider, Rect::new(3, 0, 1, 3));
        assert_eq!(second, Rect::new(4, 0, 7, 3));
        let _ = split.handle_event(Event::FocusChanged(true));
        split.draw(area, &mut buffer, &theme);
        assert_eq!(buffer[(3, 1)].symbol(), "│");
        assert_eq!(buffer[(3, 1)].fg, color(&theme, Token::Focus));
        let vertical = SplitPane::new(id(11), "Terminal", Orientation::Vertical);
        let (top, line, bottom) = split_areas(Rect::new(0, 0, 4, 5), &vertical.view());
        assert_eq!((top.height, line.y, bottom.height), (2, 2, 2));
    }
}
