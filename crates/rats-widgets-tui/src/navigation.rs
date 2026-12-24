//! Desenho TUI de abas, menus, trilha, barra lateral e barra de ferramentas.
//!
//! Abas, trilha e barra de ferramentas recebem cliques pela posição
//! horizontal: as funções `*_widths` devolvem as larguras em células que o
//! hospedeiro entrega a `set_item_widths` depois de mudar o conteúdo.

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Style,
    text::{Line, Span},
    widgets::{Clear, Widget as _},
};
use rats_widgets_core::{
    Widget, WidgetView,
    components::{
        Breadcrumb, BreadcrumbView, ContextMenu, Menu, MenuItem, MenuView, Sidebar, Tabs, TabsView,
        Toolbar, ToolbarView,
    },
    theme::{StyleClass, VisualState, WidgetTheme},
};
use unicode_width::UnicodeWidthStr;

use crate::components::Draw;
use crate::data::{CURSOR_MARK, fit};
use crate::theme::to_style;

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

fn paint(buffer: &mut Buffer, area: Rect, content: Line<'_>, style: Style) {
    Clear.render(area, buffer);
    buffer.set_style(area, style);
    buffer.set_line(area.x, area.y, &content, area.width);
}

/// Separador desenhado entre abas.
pub const TAB_DIVIDER: &str = "│";
/// Marca de fechar das abas fecháveis.
pub const TAB_CLOSE: &str = "×";

fn tab_text(title: &str, closable: bool) -> String {
    if closable {
        format!(" {title} {TAB_CLOSE} ")
    } else {
        format!(" {title} ")
    }
}

/// Larguras das abas em células e o espaço do separador.
pub fn tab_widths(view: &TabsView<'_>) -> (Vec<f64>, f64) {
    let widths = view
        .titles
        .iter()
        .map(|title| tab_text(title, view.closable).width() as f64)
        .collect();
    (widths, TAB_DIVIDER.width() as f64)
}

impl Draw for Tabs {
    fn draw(&self, area: Rect, buffer: &mut Buffer, theme: &WidgetTheme) {
        let view = self.render_view();
        let Some(area) = prepare(&view, area, buffer) else {
            return;
        };
        let group = visual(&view);
        let divider = style(theme, "tabs.divider", unfocused(group));
        let mut spans = Vec::new();
        for (index, title) in view.content.titles.iter().enumerate() {
            if index > 0 {
                spans.push(Span::styled(TAB_DIVIDER, divider));
            }
            let active = index == view.content.selected;
            let state = VisualState {
                selected: active,
                focused: group.focused && active,
                ..group
            };
            spans.push(Span::styled(
                tab_text(title, view.content.closable),
                style(theme, "tabs.item", state),
            ));
        }
        paint(
            buffer,
            Rect { height: 1, ..area },
            Line::from(spans),
            style(theme, "tabs", unfocused(group)),
        );
    }
}

fn item_state(group: VisualState, item: &MenuItem, highlighted: bool) -> VisualState {
    VisualState {
        disabled: group.disabled || !item.enabled,
        focused: group.focused && highlighted,
        selected: highlighted,
        hovered: false,
        pressed: false,
        ..group
    }
}

fn menu_line(item: &MenuItem, width: usize) -> String {
    if item.separator {
        return "─".repeat(width);
    }
    let mark = match item.checked {
        Some(true) => "✓ ",
        Some(false) | None => "  ",
    };
    let right = match (&item.shortcut, item.has_submenu()) {
        (_, true) => " ▸".to_owned(),
        (Some(shortcut), false) => format!("  {shortcut}"),
        (None, false) => String::new(),
    };
    let label_width = width.saturating_sub(mark.width() + right.width() + 1);
    let label = fit(&item.label, label_width);
    let padding = label_width.saturating_sub(label.width());
    format!("{mark}{label}{}{right} ", " ".repeat(padding))
}

/// Tamanho em células de um nível de menu: a maior linha e uma linha por item.
pub fn menu_size(items: &[MenuItem]) -> (u16, u16) {
    let width = items
        .iter()
        .filter(|item| !item.separator)
        .map(|item| {
            let right = match (&item.shortcut, item.has_submenu()) {
                (_, true) => 2,
                (Some(shortcut), false) => shortcut.width() + 2,
                (None, false) => 0,
            };
            item.label.width() + right + 3
        })
        .max()
        .unwrap_or(4);
    (
        width.min(u16::MAX as usize) as u16,
        items.len().min(u16::MAX as usize) as u16,
    )
}

/// Posiciona um retângulo perto da âncora sem sair dos limites.
pub fn place(bounds: Rect, anchor: (u16, u16), size: (u16, u16)) -> Rect {
    let width = bounds.width.min(size.0);
    let height = bounds.height.min(size.1);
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

fn draw_level(
    area: Rect,
    buffer: &mut Buffer,
    theme: &WidgetTheme,
    group: VisualState,
    items: &[MenuItem],
    highlighted: Option<usize>,
    keyboard: bool,
) {
    let base = style(theme, "menu", unfocused(group));
    Clear.render(area, buffer);
    buffer.set_style(area, base);
    for (line, item) in items.iter().enumerate().take(area.height as usize) {
        let active = highlighted == Some(line);
        let mut state = item_state(group, item, active);
        state.focused &= keyboard;
        let class = if item.separator {
            "menu.separator"
        } else {
            "menu.item"
        };
        let target = Rect::new(area.x, area.y + line as u16, area.width, 1);
        let item_style = style(theme, class, state);
        paint(
            buffer,
            target,
            Line::from(menu_line(item, area.width as usize)),
            item_style,
        );
    }
}

fn draw_menu(
    area: Rect,
    bounds: Rect,
    buffer: &mut Buffer,
    theme: &WidgetTheme,
    group: VisualState,
    menu: &MenuView<'_>,
) {
    let mut level_area = area;
    let deepest = menu.path.len().saturating_sub(1);
    for depth in 0..menu.path.len() {
        let items = menu.level(depth);
        if depth > 0 {
            let parent = menu.path[depth - 1] as u16;
            let anchor = (level_area.right(), level_area.y + parent);
            level_area = place(bounds, anchor, menu_size(items));
        }
        draw_level(
            level_area,
            buffer,
            theme,
            group,
            items,
            menu.path.get(depth).copied(),
            depth == deepest,
        );
    }
}

impl Draw for Menu {
    /// Desenha o primeiro nível na área e os submenus abertos à direita, dentro do buffer.
    fn draw(&self, area: Rect, buffer: &mut Buffer, theme: &WidgetTheme) {
        let view = self.render_view();
        let Some(area) = prepare(&view, area, buffer) else {
            return;
        };
        let bounds = buffer.area;
        draw_menu(area, bounds, buffer, theme, visual(&view), &view.content);
    }
}

impl Draw for ContextMenu {
    /// `area` são os limites da sobreposição. O menu aparece na âncora, em
    /// células, ajustado para caber.
    fn draw(&self, area: Rect, buffer: &mut Buffer, theme: &WidgetTheme) {
        let view = self.render_view();
        let Some(bounds) = prepare(&view, area, buffer) else {
            return;
        };
        let Some((x, y)) = view.content.anchor else {
            return;
        };
        let anchor = (
            x.max(0.0).min(u16::MAX as f64) as u16,
            y.max(0.0).min(u16::MAX as f64) as u16,
        );
        let menu = view.content.menu;
        let area = place(bounds, anchor, menu_size(menu.items));
        draw_menu(area, bounds, buffer, theme, visual(&view), &menu);
    }
}

/// Separador desenhado entre segmentos da trilha.
pub const BREADCRUMB_SEPARATOR: &str = " › ";

/// Larguras dos segmentos em células e o espaço do separador.
pub fn breadcrumb_widths(view: &BreadcrumbView<'_>) -> (Vec<f64>, f64) {
    let widths = view
        .segments
        .iter()
        .map(|segment| segment.width() as f64)
        .collect();
    (widths, BREADCRUMB_SEPARATOR.width() as f64)
}

impl Draw for Breadcrumb {
    fn draw(&self, area: Rect, buffer: &mut Buffer, theme: &WidgetTheme) {
        let view = self.render_view();
        let Some(area) = prepare(&view, area, buffer) else {
            return;
        };
        let group = visual(&view);
        let segments = view.content.segments;
        let separator = style(theme, "breadcrumb.separator", unfocused(group));
        let mut spans = Vec::new();
        for (index, segment) in segments.iter().enumerate() {
            if index > 0 {
                spans.push(Span::styled(BREADCRUMB_SEPARATOR, separator));
            }
            let state = VisualState {
                focused: group.focused && index == view.content.cursor,
                ..unfocused(group)
            };
            let class = if index + 1 == segments.len() {
                "breadcrumb.current"
            } else {
                "breadcrumb.item"
            };
            spans.push(Span::styled(segment.as_str(), style(theme, class, state)));
        }
        paint(
            buffer,
            Rect { height: 1, ..area },
            Line::from(spans),
            style(theme, "breadcrumb", unfocused(group)),
        );
    }
}

impl Draw for Sidebar {
    fn draw(&self, area: Rect, buffer: &mut Buffer, theme: &WidgetTheme) {
        let view = self.render_view();
        let Some(area) = prepare(&view, area, buffer) else {
            return;
        };
        let group = visual(&view);
        let sidebar = view.content;
        let base = style(theme, "sidebar", unfocused(group));
        Clear.render(area, buffer);
        buffer.set_style(area, base);
        let width = area.width as usize;
        for (line, index) in sidebar.rows.visible(area.height as usize).enumerate() {
            let item = &sidebar.items[index];
            let at_cursor = index == sidebar.rows.cursor;
            let state = VisualState {
                focused: group.focused && at_cursor,
                selected: sidebar.active == Some(index),
                ..unfocused(group)
            };
            let item_style = style(theme, "sidebar.item", state);
            let target = Rect::new(area.x, area.y + line as u16, area.width, 1);
            let content = if sidebar.collapsed {
                let pad = width.saturating_sub(item.glyph.width()) / 2;
                Line::from(format!("{}{}", " ".repeat(pad), item.glyph))
            } else {
                let mark = if state.focused { CURSOR_MARK } else { " " };
                let badge = item.badge.as_deref().map(|badge| format!(" {badge} "));
                let badge_width = badge.as_deref().map_or(0, UnicodeWidthStr::width);
                let fixed = mark.width() + item.glyph.width() + 2 + badge_width;
                let label = fit(&item.label, width.saturating_sub(fixed));
                let padding = width.saturating_sub(fixed + label.width());
                let mut spans = vec![
                    Span::raw(mark),
                    Span::raw(item.glyph.as_str()),
                    Span::raw(" "),
                    Span::raw(label.into_owned()),
                    Span::raw(" ".repeat(padding + 1)),
                ];
                if let Some(badge) = badge {
                    spans.push(Span::styled(
                        badge,
                        style(theme, "sidebar.badge", state.selected(true)),
                    ));
                }
                Line::from(spans)
            };
            paint(buffer, target, content, item_style);
        }
    }
}

/// Separador desenhado no lugar de um item separador da barra de ferramentas.
pub const TOOLBAR_SEPARATOR: &str = "│";

fn tool_text(glyph: &str, label: &str, show_labels: bool) -> String {
    if show_labels && !label.is_empty() {
        format!(" {glyph} {label} ")
    } else {
        format!(" {glyph} ")
    }
}

/// Larguras dos itens da barra em células; os itens ficam colados.
pub fn toolbar_widths(view: &ToolbarView<'_>) -> (Vec<f64>, f64) {
    let widths = view
        .items
        .iter()
        .map(|item| {
            if item.separator {
                TOOLBAR_SEPARATOR.width() as f64
            } else {
                tool_text(&item.glyph, &item.label, view.show_labels).width() as f64
            }
        })
        .collect();
    (widths, 0.0)
}

impl Draw for Toolbar {
    fn draw(&self, area: Rect, buffer: &mut Buffer, theme: &WidgetTheme) {
        let view = self.render_view();
        let Some(area) = prepare(&view, area, buffer) else {
            return;
        };
        let group = visual(&view);
        let bar = view.content;
        let mut spans = Vec::new();
        for (index, item) in bar.items.iter().enumerate() {
            if item.separator {
                spans.push(Span::styled(
                    TOOLBAR_SEPARATOR,
                    style(theme, "toolbar.separator", unfocused(group)),
                ));
                continue;
            }
            let state = VisualState {
                disabled: group.disabled || !item.enabled,
                focused: group.focused && index == bar.cursor,
                selected: item.toggled == Some(true),
                ..unfocused(group)
            };
            spans.push(Span::styled(
                tool_text(&item.glyph, &item.label, bar.show_labels),
                style(theme, "toolbar.item", state),
            ));
        }
        paint(
            buffer,
            Rect { height: 1, ..area },
            Line::from(spans),
            style(theme, "toolbar", unfocused(group)),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{to_tui_color, widget_theme};
    use rats_theme::Theme;
    use rats_widgets_core::{
        Chord, Event, Key, KeyState, Modifiers, WidgetId,
        components::{SidebarItem, ToolItem},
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
    fn tabs_draw_dividers_selection_and_widths() {
        let theme = theme();
        let area = Rect::new(0, 0, 24, 1);
        let mut buffer = Buffer::empty(area);
        let mut tabs = Tabs::new(id(1), "Abas", strings(&["a.rs", "b.rs"]));
        tabs.set_closable(true);
        tabs.select(1);
        tabs.draw(area, &mut buffer, &theme);
        assert_eq!(text(&buffer, 0), " a.rs × │ b.rs ×");
        assert_eq!(buffer[(11, 0)].bg, color(&theme, Token::Selection));
        assert_eq!(buffer[(2, 0)].bg, color(&theme, Token::Background));
        assert_eq!(tab_widths(&tabs.view()), (vec![8.0, 8.0], 1.0));
    }

    #[test]
    fn menu_draws_marks_shortcuts_and_submenu() {
        let theme = theme();
        let area = Rect::new(0, 0, 30, 4);
        let mut buffer = Buffer::empty(area);
        let items = vec![
            MenuItem::new("Abrir").with_shortcut("Ctrl+O"),
            MenuItem::separator(),
            MenuItem::new("Mapa").with_checked(true).disabled(),
            MenuItem::submenu("Exportar", vec![MenuItem::new("PDF")]),
        ];
        assert_eq!(menu_size(&items), (16, 4));
        let mut menu = Menu::new(id(2), "Arquivo", items);
        let _ = menu.handle_event(Event::FocusChanged(true));
        let _ = menu.handle_event(key(Key::Down));
        let _ = menu.handle_event(key(Key::Right));
        menu.draw(Rect::new(0, 0, 16, 4), &mut buffer, &theme);
        assert_eq!(text(&buffer, 0), "  Abrir  Ctrl+O");
        assert_eq!(text(&buffer, 1), "────────────────");
        assert_eq!(text(&buffer, 2), "✓ Mapa");
        assert_eq!(text(&buffer, 3), "  Exportar    ▸   PDF");
        assert_eq!(buffer[(3, 2)].fg, color(&theme, Token::Muted));
        assert_eq!(buffer[(3, 3)].bg, color(&theme, Token::Selection));
        assert_eq!(buffer[(19, 3)].fg, color(&theme, Token::Focus));
    }

    #[test]
    fn context_menu_is_placed_inside_bounds() {
        let theme = theme();
        let area = Rect::new(0, 0, 12, 3);
        let mut buffer = Buffer::empty(area);
        let mut context = ContextMenu::new(id(3), "Contexto", vec![MenuItem::new("Copiar")]);
        context.draw(area, &mut buffer, &theme);
        assert_eq!(buffer, Buffer::empty(area));
        context.open_at(10.0, 2.0);
        context.draw(area, &mut buffer, &theme);
        assert_eq!(text(&buffer, 2), "     Copiar");
        assert_eq!(place(area, (10, 2), (9, 1)), Rect::new(3, 2, 9, 1));
    }

    #[test]
    fn breadcrumb_draws_separators_and_current() {
        let theme = theme();
        let area = Rect::new(0, 0, 24, 1);
        let mut buffer = Buffer::empty(area);
        let trail = Breadcrumb::new(id(4), "Caminho", strings(&["home", "rats"]));
        trail.draw(area, &mut buffer, &theme);
        assert_eq!(text(&buffer, 0), "home › rats");
        assert!(
            buffer[(7, 0)]
                .modifier
                .contains(ratatui::style::Modifier::BOLD)
        );
        assert_eq!(breadcrumb_widths(&trail.view()), (vec![4.0, 4.0], 3.0));
    }

    #[test]
    fn sidebar_draws_badges_and_compact_mode() {
        let theme = theme();
        let area = Rect::new(0, 0, 14, 2);
        let mut buffer = Buffer::empty(area);
        let mut sidebar = Sidebar::new(
            id(5),
            "Seções",
            vec![
                SidebarItem::new("F", "Arquivos"),
                SidebarItem::new("B", "Busca").with_badge("3"),
            ],
        );
        sidebar.set_active(Some(1));
        sidebar.draw(area, &mut buffer, &theme);
        assert_eq!(text(&buffer, 0), " F Arquivos");
        assert_eq!(text(&buffer, 1), " B Busca    3");
        assert_eq!(buffer[(4, 1)].bg, color(&theme, Token::Selection));
        sidebar.set_collapsed(true);
        sidebar.draw(Rect::new(0, 0, 3, 2), &mut buffer, &theme);
        assert_eq!(buffer[(1, 0)].symbol(), "F");
    }

    #[test]
    fn toolbar_draws_items_separator_and_toggle() {
        let theme = theme();
        let area = Rect::new(0, 0, 20, 1);
        let mut buffer = Buffer::empty(area);
        let toolbar = Toolbar::new(
            id(6),
            "Formatação",
            vec![
                ToolItem::toggle("B", "Negrito", true),
                ToolItem::separator(),
                ToolItem::new("U", "Desfazer").disabled(),
            ],
        );
        toolbar.draw(area, &mut buffer, &theme);
        assert_eq!(text(&buffer, 0), " B │ U");
        assert_eq!(buffer[(1, 0)].bg, color(&theme, Token::Selection));
        assert_eq!(buffer[(5, 0)].fg, color(&theme, Token::Muted));
        assert_eq!(toolbar_widths(&toolbar.view()), (vec![3.0, 1.0, 3.0], 0.0));
    }
}
