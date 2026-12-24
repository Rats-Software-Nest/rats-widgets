//! Desenho TUI das listas, tabelas, grade editável e árvore.
//!
//! Cada linha visível recebe o estilo do seu estado: seleção usa `selected` e o
//! cursor recebe `focused` quando o componente tem foco. Quando há mais linhas
//! do que cabem na área, a última coluna mostra uma barra de rolagem.

use std::borrow::Cow;

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Style,
    text::{Line, Span},
    widgets::{Clear, Widget as _},
};
use rats_widgets_core::{
    Widget, WidgetView,
    components::{DataGrid, List, RowsView, Table, TableView, Tree, VirtualList, layout_columns},
    theme::{StyleClass, VisualState, WidgetTheme},
};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

use crate::catalog::thumb;
use crate::components::Draw;
use crate::theme::to_style;

/// Marcador da linha do cursor quando o componente tem foco.
pub const CURSOR_MARK: &str = "›";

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

/// Corta o texto em `width` colunas por grafemas, terminando com `…` quando falta espaço.
pub fn fit(text: &str, width: usize) -> Cow<'_, str> {
    if text.width() <= width {
        return Cow::Borrowed(text);
    }
    if width == 0 {
        return Cow::Borrowed("");
    }
    let mut out = String::new();
    for grapheme in text.graphemes(true) {
        if out.width() + grapheme.width() + 1 > width {
            break;
        }
        out.push_str(grapheme);
    }
    out.push('…');
    Cow::Owned(out)
}

fn row_state(group: VisualState, rows: &RowsView<'_>, index: usize) -> VisualState {
    let at_cursor = index == rows.cursor;
    VisualState {
        focused: group.focused && at_cursor,
        hovered: false,
        pressed: false,
        selected: rows.is_selected(index),
        ..group
    }
}

fn unfocused(state: VisualState) -> VisualState {
    VisualState {
        focused: false,
        ..state
    }
}

fn paint(buffer: &mut Buffer, area: Rect, content: Line<'_>, style: Style) {
    Clear.render(area, buffer);
    buffer.set_style(area, style);
    buffer.set_line(area.x, area.y, &content, area.width);
}

/// Reserva a coluna da barra quando as linhas não cabem e a desenha.
fn scrollbar(
    area: Rect,
    buffer: &mut Buffer,
    theme: &WidgetTheme,
    state: VisualState,
    rows: &RowsView<'_>,
) -> Rect {
    let height = area.height as usize;
    if rows.len <= height || area.width < 2 {
        return area;
    }
    let x = area.right() - 1;
    let (start, size) = thumb(
        area.height,
        rows.offset as f64,
        rows.len as f64,
        height as f64,
    );
    let track = style(theme, "scroll.track", unfocused(state));
    let grip = style(theme, "scroll.thumb", state);
    for offset in 0..area.height {
        let inside = offset >= start && offset < start + size;
        buffer[(x, area.y + offset)]
            .set_symbol(if inside { "┃" } else { "│" })
            .set_style(if inside { grip } else { track });
    }
    Rect {
        width: area.width - 1,
        ..area
    }
}

fn draw_rows<'t>(
    area: Rect,
    buffer: &mut Buffer,
    theme: &WidgetTheme,
    group: VisualState,
    rows: &RowsView<'_>,
    content: impl Fn(usize) -> Cow<'t, str>,
) {
    let base = style(theme, "list", unfocused(group));
    Clear.render(area, buffer);
    buffer.set_style(area, base);
    let area = scrollbar(area, buffer, theme, group, rows);
    let width = (area.width as usize).saturating_sub(2);
    for (line, index) in rows.visible(area.height as usize).enumerate() {
        let state = row_state(group, rows, index);
        let item = style(theme, "list.item", state);
        let mark = if state.focused { CURSOR_MARK } else { " " };
        let text = content(index);
        let target = Rect::new(area.x, area.y + line as u16, area.width, 1);
        paint(
            buffer,
            target,
            Line::from(vec![
                Span::raw(mark),
                Span::raw(" "),
                Span::raw(fit(&text, width).into_owned()),
            ]),
            item,
        );
    }
}

impl Draw for List {
    fn draw(&self, area: Rect, buffer: &mut Buffer, theme: &WidgetTheme) {
        let view = self.render_view();
        let Some(area) = prepare(&view, area, buffer) else {
            return;
        };
        let items = view.content.items;
        draw_rows(
            area,
            buffer,
            theme,
            visual(&view),
            &view.content.rows,
            |index| Cow::Borrowed(items[index].as_str()),
        );
    }
}

/// Desenha uma lista virtual pedindo ao hospedeiro só o texto das linhas visíveis.
pub fn draw_virtual<'t>(
    list: &VirtualList,
    area: Rect,
    buffer: &mut Buffer,
    theme: &WidgetTheme,
    content: impl Fn(usize) -> Cow<'t, str>,
) {
    let view = list.render_view();
    let Some(area) = prepare(&view, area, buffer) else {
        return;
    };
    draw_rows(area, buffer, theme, visual(&view), &view.content, content);
}

fn draw_table(
    area: Rect,
    buffer: &mut Buffer,
    theme: &WidgetTheme,
    group: VisualState,
    view: &TableView<'_>,
) {
    let base = style(theme, "table", unfocused(group));
    Clear.render(area, buffer);
    buffer.set_style(area, base);
    let header = Rect::new(area.x, area.y, area.width, 1);
    let body = Rect::new(
        area.x,
        area.y + 1,
        area.width,
        area.height.saturating_sub(1),
    );
    let body = scrollbar(body, buffer, theme, group, &view.window);
    let columns = layout_columns(view.columns, f64::from(body.width), 1.0);
    let cell = |x: f64, width: f64| (body.x + x.round() as u16, width.round() as usize);
    let header_style = style(theme, "table.header", unfocused(group));
    buffer.set_style(header, header_style);
    for (index, (column, &(x, width))) in view.columns.iter().zip(&columns).enumerate() {
        let (x, width) = cell(x, width);
        let arrow = match view.sort {
            Some(sort) if sort.column == index && sort.descending => " ▼",
            Some(sort) if sort.column == index => " ▲",
            _ => "",
        };
        let title = format!(
            "{}{arrow}",
            fit(&column.title, width.saturating_sub(arrow.width()))
        );
        buffer.set_stringn(x, header.y, title, width, header_style);
    }
    for (line, index) in view.window.visible(body.height as usize).enumerate() {
        let state = row_state(group, &view.window, index);
        let row_style = style(theme, "table.row", state);
        let y = body.y + line as u16;
        buffer.set_style(Rect::new(body.x, y, body.width, 1), row_style);
        let cells = &view.rows[index];
        for (column, &(x, width)) in columns.iter().enumerate() {
            let (x, width) = cell(x, width);
            let current = view.column == Some(column) && index == view.window.cursor;
            let cell_state = VisualState {
                selected: state.selected || current,
                ..state
            };
            let cell_style = if current {
                style(theme, "grid.cell", cell_state)
            } else {
                row_style
            };
            if current {
                buffer.set_style(Rect::new(x, y, width as u16, 1), cell_style);
            }
            match view.editing.filter(|_| current) {
                Some(edit) => {
                    let text = fit(edit.text(), width.saturating_sub(1));
                    buffer.set_stringn(x, y, &text, width, cell_style);
                    let cursor_x = x + text.width() as u16;
                    if (cursor_x as usize) < x as usize + width {
                        buffer[(cursor_x, y)].set_symbol(" ").set_style(style(
                            theme,
                            "input.cursor",
                            cell_state.selected(true),
                        ));
                    }
                }
                None => {
                    let text = cells.get(column).map_or("", String::as_str);
                    buffer.set_stringn(x, y, fit(text, width), width, cell_style);
                }
            }
        }
    }
}

impl Draw for Table {
    fn draw(&self, area: Rect, buffer: &mut Buffer, theme: &WidgetTheme) {
        let view = self.render_view();
        if let Some(area) = prepare(&view, area, buffer) {
            draw_table(area, buffer, theme, visual(&view), &view.content);
        }
    }
}

impl Draw for DataGrid {
    fn draw(&self, area: Rect, buffer: &mut Buffer, theme: &WidgetTheme) {
        let view = self.render_view();
        if let Some(area) = prepare(&view, area, buffer) {
            draw_table(area, buffer, theme, visual(&view), &view.content);
        }
    }
}

/// Marcadores de nó recolhido e expandido.
pub const TREE_MARKS: (&str, &str) = ("▸", "▾");

impl Draw for Tree {
    fn draw(&self, area: Rect, buffer: &mut Buffer, theme: &WidgetTheme) {
        let view = self.render_view();
        let Some(area) = prepare(&view, area, buffer) else {
            return;
        };
        let group = visual(&view);
        let tree = view.content;
        let base = style(theme, "tree", unfocused(group));
        Clear.render(area, buffer);
        buffer.set_style(area, base);
        let area = scrollbar(area, buffer, theme, group, &tree.window);
        let selected = self.selected();
        for (line, index) in tree.window.visible(area.height as usize).enumerate() {
            let row = &tree.rows[index];
            let state = VisualState {
                selected: selected == Some(&row.path),
                ..row_state(group, &tree.window, index)
            };
            let item = style(theme, "tree.item", state);
            let mark = match (row.expandable, row.expanded) {
                (false, _) => " ",
                (true, false) => TREE_MARKS.0,
                (true, true) => TREE_MARKS.1,
            };
            let indent = "  ".repeat(row.depth);
            let used = indent.width() + 2;
            let label = fit(tree.label(row), (area.width as usize).saturating_sub(used));
            let target = Rect::new(area.x, area.y + line as u16, area.width, 1);
            paint(
                buffer,
                target,
                Line::from(vec![
                    Span::raw(indent),
                    Span::styled(mark, style(theme, "tree.mark", state)),
                    Span::raw(" "),
                    Span::raw(label.into_owned()),
                ]),
                item,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{to_tui_color, widget_theme};
    use rats_theme::Theme;
    use rats_widgets_core::{
        Chord, Event, Key, KeyState, Modifiers, WidgetId,
        components::{Column, ColumnWidth, Sort, TreeNode},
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

    fn strings(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| (*item).to_owned()).collect()
    }

    #[test]
    fn fit_cuts_by_grapheme_with_ellipsis() {
        assert_eq!(fit("curto", 8), "curto");
        assert_eq!(fit("comprido demais", 8), "comprid…");
        assert_eq!(fit("日本語テキスト", 7), "日本語…");
        assert_eq!(fit("x", 0), "");
    }

    #[test]
    fn list_draws_window_cursor_selection_and_scrollbar() {
        let theme = theme();
        let area = Rect::new(0, 0, 12, 3);
        let mut buffer = Buffer::empty(area);
        let mut list = List::new(
            id(1),
            "Itens",
            strings(&["um", "dois", "três", "quatro", "cinco"]),
        );
        list.set_height(3.0);
        let _ = list.handle_event(Event::FocusChanged(true));
        let _ = list.handle_event(key(Key::Char(' ')));
        let _ = list.handle_event(key(Key::End));
        list.draw(area, &mut buffer, &theme);
        assert_eq!(text(&buffer, 0), "  três     │");
        assert_eq!(text(&buffer, 2), "› cinco    ┃");
        assert_eq!(buffer[(2, 2)].fg, color(&theme, Token::Focus));
        let _ = list.handle_event(key(Key::Home));
        list.draw(area, &mut buffer, &theme);
        assert_eq!(buffer[(2, 0)].bg, color(&theme, Token::Selection));
        assert_eq!(buffer[(11, 0)].symbol(), "┃");
    }

    #[test]
    fn virtual_list_asks_only_for_visible_rows() {
        let theme = theme();
        let area = Rect::new(0, 0, 14, 2);
        let mut buffer = Buffer::empty(area);
        let mut list = VirtualList::new(id(2), "Log", 1_000_000);
        list.set_height(2.0);
        list.set_cursor(500_000);
        let asked = std::cell::RefCell::new(Vec::new());
        draw_virtual(&list, area, &mut buffer, &theme, |index| {
            asked.borrow_mut().push(index);
            Cow::Owned(format!("linha {index}"))
        });
        assert_eq!(*asked.borrow(), vec![499_999, 500_000]);
        assert_eq!(text(&buffer, 1), "  linha 5000…┃");
    }

    #[test]
    fn table_draws_header_sort_and_rows() {
        let theme = theme();
        let area = Rect::new(0, 0, 16, 3);
        let mut buffer = Buffer::empty(area);
        let columns = vec![
            Column::new("Nome", ColumnWidth::Flex(1.0)),
            Column::new("Tam", ColumnWidth::Fixed(5.0)),
        ];
        let mut table = Table::new(
            id(3),
            "Arquivos",
            columns,
            vec![
                strings(&["main.rs", "12"]),
                strings(&["um_nome_longo.rs", "3"]),
            ],
        );
        table.set_sort(Some(Sort {
            column: 1,
            descending: true,
        }));
        table.draw(area, &mut buffer, &theme);
        assert_eq!(text(&buffer, 0), "Nome       Tam ▼");
        assert_eq!(text(&buffer, 1), "main.rs    12");
        assert_eq!(text(&buffer, 2), "um_nome_l… 3");
        assert!(
            buffer[(0, 0)]
                .modifier
                .contains(ratatui::style::Modifier::BOLD)
        );
    }

    #[test]
    fn data_grid_highlights_cell_and_shows_edit() {
        let theme = theme();
        let area = Rect::new(0, 0, 16, 2);
        let mut buffer = Buffer::empty(area);
        let columns = vec![
            Column::new("A", ColumnWidth::Flex(1.0)),
            Column::new("B", ColumnWidth::Flex(1.0)),
        ];
        let mut grid = DataGrid::new(id(4), "Grade", columns, vec![strings(&["x", "y"])]);
        let _ = grid.handle_event(Event::FocusChanged(true));
        let _ = grid.handle_event(key(Key::Right));
        grid.draw(area, &mut buffer, &theme);
        assert_eq!(buffer[(9, 1)].bg, color(&theme, Token::Selection));
        assert_ne!(buffer[(1, 1)].bg, color(&theme, Token::Selection));
        let _ = grid.handle_event(key(Key::Enter));
        let _ = grid.handle_event(Event::Text("z"));
        grid.draw(area, &mut buffer, &theme);
        assert_eq!(text(&buffer, 1), "x        yz");
    }

    #[test]
    fn tree_draws_indent_marks_and_selection() {
        let theme = theme();
        let area = Rect::new(0, 0, 14, 3);
        let mut buffer = Buffer::empty(area);
        let mut tree = Tree::new(
            id(5),
            "Projeto",
            vec![
                TreeNode::branch("src", vec![TreeNode::leaf("lib.rs")]),
                TreeNode::lazy("docs"),
            ],
        );
        tree.select(Some(vec![0, 0]));
        tree.draw(area, &mut buffer, &theme);
        assert_eq!(text(&buffer, 0), "▾ src");
        assert_eq!(text(&buffer, 1), "    lib.rs");
        assert_eq!(text(&buffer, 2), "▸ docs");
        assert_eq!(buffer[(4, 1)].bg, color(&theme, Token::Selection));
    }
}
