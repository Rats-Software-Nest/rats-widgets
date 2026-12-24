//! Desenho TUI das sobreposições.
//!
//! As sobreposições limpam as células que ocupam. Desenhe-as por último, e use
//! [`dim`] para escurecer o fundo de um modal. As funções de posição mantêm a
//! sobreposição dentro dos limites recebidos.

use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Clear, Paragraph, Widget as _, Wrap},
};
use rats_widgets_core::{
    Widget, WidgetView,
    components::{
        Anchor, Dialog, DialogView, Dropdown, Modal, Notifications, Placement, Popover, Tooltip,
    },
    theme::{StyleClass, VisualState, WidgetTheme},
};
use unicode_width::UnicodeWidthStr;

use crate::components::{Draw, tone_token};
use crate::data::fit;
use crate::navigation::{menu_size, place};
use crate::theme::{border_style, to_style, to_tui_color};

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

fn frame<'a>(
    theme: &WidgetTheme,
    class: &str,
    state: VisualState,
    title: Option<&'a str>,
) -> Block<'a> {
    let resolved = theme.resolve(StyleClass::new(class).as_ref(), state);
    let mut block = Block::bordered()
        .border_type(BorderType::Rounded)
        .style(to_style(resolved))
        .border_style(border_style(resolved));
    if let Some(title) = title {
        block = block.title(
            Line::from(format!(" {title} ")).style(Style::new().add_modifier(Modifier::BOLD)),
        );
    }
    block
}

/// Escurece as células da área, como fundo de um modal.
pub fn dim(buffer: &mut Buffer, area: Rect) {
    let area = area.intersection(buffer.area);
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            let cell = &mut buffer[(x, y)];
            cell.set_style(cell.style().add_modifier(Modifier::DIM));
        }
    }
}

/// Centraliza um tamanho dentro dos limites.
pub fn centered(bounds: Rect, width: u16, height: u16) -> Rect {
    let width = width.min(bounds.width);
    let height = height.min(bounds.height);
    Rect::new(
        bounds.x + (bounds.width - width) / 2,
        bounds.y + (bounds.height - height) / 2,
        width,
        height,
    )
}

/// Área interna de modais, popovers e diálogos com borda.
pub fn overlay_inner(area: Rect) -> Rect {
    Block::bordered().inner(area)
}

fn button_text(label: &str) -> String {
    format!("[ {label} ]")
}

/// Espaço entre os botões do diálogo.
pub const DIALOG_BUTTON_GAP: u16 = 2;

fn wrapped_lines(message: &str, width: usize) -> usize {
    if width == 0 {
        return 0;
    }
    message
        .lines()
        .map(|line| line.width().div_ceil(width).max(1))
        .sum::<usize>()
        .max(1)
}

/// Tamanho do diálogo para caber em `max_width` colunas.
pub fn dialog_size(view: &DialogView<'_>, max_width: u16) -> (u16, u16) {
    let buttons: usize = view
        .buttons
        .iter()
        .map(|label| button_text(label).width())
        .sum::<usize>()
        + DIALOG_BUTTON_GAP as usize * view.buttons.len().saturating_sub(1);
    let message = view
        .message
        .lines()
        .map(UnicodeWidthStr::width)
        .max()
        .unwrap_or(0);
    let content = buttons
        .max(message)
        .max(view.title.width() + 2)
        .min(max_width.saturating_sub(4) as usize)
        .max(1);
    let lines = wrapped_lines(view.message, content);
    ((content + 4) as u16, (lines + 4) as u16)
}

/// Posição dos botões em coordenadas locais do diálogo, para `set_button_row`.
pub fn dialog_button_row(view: &DialogView<'_>, area: Rect) -> (f64, f64, f64, Vec<f64>, f64) {
    let inner = overlay_inner(area);
    let widths: Vec<f64> = view
        .buttons
        .iter()
        .map(|label| button_text(label).width() as f64)
        .collect();
    let total = widths.iter().sum::<f64>()
        + f64::from(DIALOG_BUTTON_GAP) * widths.len().saturating_sub(1) as f64;
    let x = f64::from(inner.x - area.x)
        + 1.0
        + (f64::from(inner.width.saturating_sub(2)) - total).max(0.0);
    let y = f64::from(inner.bottom().saturating_sub(1) - area.y);
    (x, y, 1.0, widths, f64::from(DIALOG_BUTTON_GAP))
}

impl Draw for Dialog {
    /// Desenha o diálogo na área recebida. Use [`dialog_size`] e [`centered`].
    fn draw(&self, area: Rect, buffer: &mut Buffer, theme: &WidgetTheme) {
        let view = self.render_view();
        let Some(area) = prepare(&view, area, buffer) else {
            return;
        };
        let group = visual(&view);
        let dialog = view.content;
        let mut block = frame(theme, "dialog", unfocused(group), Some(dialog.title));
        if dialog.tone != rats_widgets_core::components::Tone::Neutral {
            block = block.border_style(
                Style::new().fg(to_tui_color(theme.palette.color(tone_token(dialog.tone)))),
            );
        }
        Clear.render(area, buffer);
        let inner = block.inner(area);
        block.render(area, buffer);
        let message_area = Rect {
            x: inner.x + 1,
            width: inner.width.saturating_sub(2),
            height: inner.height.saturating_sub(2),
            ..inner
        };
        Paragraph::new(dialog.message)
            .wrap(Wrap { trim: false })
            .render(message_area, buffer);
        let (x, y, _, widths, gap) = dialog_button_row(&dialog, area);
        let mut column = area.x + x as u16;
        for (index, (label, width)) in dialog.buttons.iter().zip(widths).enumerate() {
            let state = VisualState {
                focused: group.focused && index == dialog.cursor,
                selected: index == dialog.cursor,
                ..unfocused(group)
            };
            buffer.set_stringn(
                column,
                area.y + y as u16,
                button_text(label),
                width as usize,
                style(theme, "dialog.button", state),
            );
            column += width as u16 + gap as u16;
        }
    }
}

impl Draw for Modal {
    /// Desenha a moldura na área. O conteúdo vai em [`overlay_inner`].
    fn draw(&self, area: Rect, buffer: &mut Buffer, theme: &WidgetTheme) {
        let view = self.render_view();
        let Some(area) = prepare(&view, area, buffer) else {
            return;
        };
        let block = frame(theme, "modal", visual(&view), view.content.title);
        Clear.render(area, buffer);
        block.render(area, buffer);
    }
}

fn clamp_cell(value: f64) -> u16 {
    value.round().clamp(0.0, f64::from(u16::MAX)) as u16
}

/// Lugar de uma sobreposição junto à âncora, trocando para o lado oposto
/// quando falta espaço no preferido.
pub fn anchored(bounds: Rect, anchor: Anchor, size: (u16, u16), placement: Placement) -> Rect {
    let (x, y) = (clamp_cell(anchor.x), clamp_cell(anchor.y));
    let (right, bottom) = (
        clamp_cell(anchor.x + anchor.width),
        clamp_cell(anchor.y + anchor.height),
    );
    let (width, height) = size;
    let below = bounds.bottom().saturating_sub(bottom);
    let above = y.saturating_sub(bounds.y);
    let after = bounds.right().saturating_sub(right);
    let before = x.saturating_sub(bounds.x);
    let vertical = |prefer_below: bool| {
        let fits_below = below >= height;
        let fits_above = above >= height;
        let use_below = if prefer_below {
            fits_below || (!fits_above && below >= above)
        } else {
            !fits_above && (fits_below || below > above)
        };
        if use_below {
            (x, bottom)
        } else {
            (x, y.saturating_sub(height))
        }
    };
    let horizontal = |prefer_after: bool| {
        let fits_after = after >= width;
        let fits_before = before >= width;
        let use_after = if prefer_after {
            fits_after || (!fits_before && after >= before)
        } else {
            !fits_before && (fits_after || after > before)
        };
        if use_after {
            (right, y)
        } else {
            (x.saturating_sub(width), y)
        }
    };
    let point = match placement {
        Placement::Below => vertical(true),
        Placement::Above => vertical(false),
        Placement::Right => horizontal(true),
        Placement::Left => horizontal(false),
    };
    place(bounds, point, size)
}

/// Área ocupada pelo popover aberto dentro dos limites.
pub fn popover_area(bounds: Rect, popover: &Popover) -> Option<Rect> {
    let view = popover.view();
    let anchor = view.anchor?;
    let size = (clamp_cell(view.size.0), clamp_cell(view.size.1));
    Some(anchored(bounds, anchor, size, view.placement))
}

impl Draw for Popover {
    /// `area` são os limites. A moldura vai junto à âncora; o conteúdo, em
    /// [`overlay_inner`] da [`popover_area`].
    fn draw(&self, area: Rect, buffer: &mut Buffer, theme: &WidgetTheme) {
        let view = self.render_view();
        let Some(bounds) = prepare(&view, area, buffer) else {
            return;
        };
        let Some(area) = popover_area(bounds, self) else {
            return;
        };
        let block = frame(theme, "popover", visual(&view), view.content.title);
        Clear.render(area, buffer);
        block.render(area, buffer);
    }
}

impl Draw for Tooltip {
    /// `area` são os limites. A dica ocupa uma linha abaixo da âncora, ou acima
    /// quando falta espaço.
    fn draw(&self, area: Rect, buffer: &mut Buffer, theme: &WidgetTheme) {
        let view = self.render_view();
        let Some(bounds) = prepare(&view, area, buffer) else {
            return;
        };
        let Some(anchor) = view.content.anchor else {
            return;
        };
        let text = fit(view.content.text, bounds.width.saturating_sub(2) as usize);
        let size = ((text.width() + 2) as u16, 1);
        let area = anchored(bounds, anchor, size, Placement::Below);
        let tip = style(theme, "tooltip", visual(&view));
        Clear.render(area, buffer);
        buffer.set_style(area, tip);
        buffer.set_stringn(area.x + 1, area.y, &text, area.width as usize, tip);
    }
}

/// Marcas do botão do menu suspenso fechado e aberto.
pub const DROPDOWN_MARKS: (&str, &str) = ("▾", "▴");

impl Draw for Dropdown {
    /// Desenha o botão na primeira linha da área e, aberto, o menu logo abaixo,
    /// dentro do buffer.
    fn draw(&self, area: Rect, buffer: &mut Buffer, theme: &WidgetTheme) {
        let view = self.render_view();
        let Some(area) = prepare(&view, area, buffer) else {
            return;
        };
        let state = visual(&view);
        let dropdown = view.content;
        let mark = if dropdown.open {
            DROPDOWN_MARKS.1
        } else {
            DROPDOWN_MARKS.0
        };
        let button = Rect { height: 1, ..area };
        Clear.render(button, buffer);
        buffer.set_style(button, style(theme, "button", unfocused(state)));
        buffer.set_line(
            button.x,
            button.y,
            &Line::from(Span::styled(
                format!(" {} {mark} ", dropdown.label),
                style(theme, "button", state),
            )),
            button.width,
        );
        if dropdown.open {
            let size = menu_size(dropdown.menu.items);
            let menu_area = place(buffer.area, (button.x, button.y + 1), size);
            draw_level_menu(menu_area, buffer, theme, state, &dropdown);
        }
    }
}

fn draw_level_menu(
    area: Rect,
    buffer: &mut Buffer,
    theme: &WidgetTheme,
    state: VisualState,
    dropdown: &rats_widgets_core::components::DropdownView<'_>,
) {
    let base = style(theme, "menu", unfocused(state));
    Clear.render(area, buffer);
    buffer.set_style(area, base);
    let items = dropdown.menu.items;
    for (line, item) in items.iter().enumerate().take(area.height as usize) {
        let active = dropdown.menu.path.first() == Some(&line);
        let item_state = VisualState {
            disabled: state.disabled || !item.enabled,
            focused: state.focused && active,
            selected: active,
            hovered: false,
            pressed: false,
            ..state
        };
        let class = if item.separator {
            "menu.separator"
        } else {
            "menu.item"
        };
        let item_style = style(theme, class, item_state);
        let target = Rect::new(area.x, area.y + line as u16, area.width, 1);
        let text = if item.separator {
            "─".repeat(area.width as usize)
        } else {
            let mark = if item.checked == Some(true) {
                "✓ "
            } else {
                "  "
            };
            format!(
                "{mark}{}",
                fit(&item.label, (area.width as usize).saturating_sub(3))
            )
        };
        buffer.set_style(target, item_style);
        buffer.set_stringn(target.x, target.y, text, target.width as usize, item_style);
    }
}

/// Largura padrão das notificações em colunas.
pub const NOTIFICATION_WIDTH: u16 = 40;

impl Draw for Notifications {
    /// `area` são os limites. As notificações empilham no canto superior
    /// direito, três linhas cada, da mais recente para a mais antiga.
    fn draw(&self, area: Rect, buffer: &mut Buffer, theme: &WidgetTheme) {
        let view = self.render_view();
        let Some(bounds) = prepare(&view, area, buffer) else {
            return;
        };
        let group = visual(&view);
        let width = NOTIFICATION_WIDTH.min(bounds.width);
        let x = bounds.right() - width;
        for (index, item) in view.content.items.iter().enumerate() {
            let y = bounds.y + index as u16 * 3;
            if y + 3 > bounds.bottom() {
                break;
            }
            let state = VisualState {
                focused: group.focused && index == view.content.cursor,
                ..unfocused(group)
            };
            let area = Rect::new(x, y, width, 3);
            let tone = to_tui_color(theme.palette.color(tone_token(item.tone)));
            let mut block = frame(theme, "notification", state, Some(&item.title));
            if !state.focused {
                block = block.border_style(Style::new().fg(tone));
            }
            Clear.render(area, buffer);
            let inner = block.inner(area);
            block.render(area, buffer);
            let body = fit(&item.body, inner.width.saturating_sub(2) as usize);
            Paragraph::new(Line::from(format!(" {body}")))
                .alignment(Alignment::Left)
                .render(inner, buffer);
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
        components::{MenuItem, Tone},
        theme::Token,
    };
    use std::time::Duration;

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
    fn dialog_sizes_draws_and_reports_button_row() {
        let theme = theme();
        let bounds = Rect::new(0, 0, 40, 10);
        let mut buffer = Buffer::empty(bounds);
        let mut dialog = Dialog::new(
            id(1),
            "Sair",
            "Descartar alterações?",
            vec!["Sim".into(), "Não".into()],
        );
        dialog.set_tone(Tone::Warning);
        dialog.open();
        let _ = dialog.handle_event(Event::FocusChanged(true));
        let _ = dialog.handle_event(key(Key::Right));
        let (width, height) = dialog_size(&dialog.view(), 40);
        assert_eq!((width, height), (25, 5));
        let area = centered(bounds, width, height);
        assert_eq!(area, Rect::new(7, 2, 25, 5));
        dialog.draw(area, &mut buffer, &theme);
        assert_eq!(text(&buffer, 2), "       ╭ Sair ─────────────────╮");
        assert_eq!(text(&buffer, 3), "       │ Descartar alterações? │");
        assert_eq!(text(&buffer, 5), "       │      [ Sim ]  [ Não ] │");
        assert_eq!(buffer[(7, 3)].fg, color(&theme, Token::Warning));
        assert_eq!(buffer[(25, 5)].fg, color(&theme, Token::Focus));
        let (x, y, _, widths, gap) = dialog_button_row(&dialog.view(), area);
        assert_eq!((x, y, widths, gap), (7.0, 3.0, vec![7.0, 7.0], 2.0));
    }

    #[test]
    fn modal_dims_background_and_popover_flips_when_needed() {
        let theme = theme();
        let bounds = Rect::new(0, 0, 20, 8);
        let mut buffer = Buffer::empty(bounds);
        dim(&mut buffer, bounds);
        assert!(buffer[(0, 0)].modifier.contains(Modifier::DIM));
        let mut modal = Modal::new(id(2), Some("Ajustes".into()));
        modal.draw(bounds, &mut buffer, &theme);
        assert_eq!(text(&buffer, 0), "");
        modal.set_open(true);
        modal.draw(Rect::new(2, 1, 16, 4), &mut buffer, &theme);
        assert_eq!(text(&buffer, 1), "  ╭ Ajustes ─────╮");
        assert_eq!(
            overlay_inner(Rect::new(2, 1, 16, 4)),
            Rect::new(3, 2, 14, 2)
        );
        let mut popover = Popover::new(id(3), None, 10.0, 3.0);
        popover.open_at(Anchor::new(2.0, 6.0, 4.0, 1.0));
        assert_eq!(popover_area(bounds, &popover), Some(Rect::new(2, 3, 10, 3)));
        popover.set_placement(Placement::Above);
        popover.open_at(Anchor::new(15.0, 0.0, 4.0, 1.0));
        assert_eq!(
            popover_area(bounds, &popover),
            Some(Rect::new(10, 1, 10, 3))
        );
        popover.draw(bounds, &mut buffer, &theme);
        assert_eq!(buffer[(10, 1)].symbol(), "╭");
    }

    #[test]
    fn tooltip_draws_near_anchor_only_when_visible() {
        let theme = theme();
        let bounds = Rect::new(0, 0, 20, 3);
        let mut buffer = Buffer::empty(bounds);
        let mut tip = Tooltip::new(id(4), "Salvar");
        tip.set_delay(Duration::ZERO);
        tip.draw(bounds, &mut buffer, &theme);
        assert_eq!(buffer, Buffer::empty(bounds));
        tip.hover(Anchor::new(16.0, 2.0, 2.0, 1.0));
        tip.draw(bounds, &mut buffer, &theme);
        assert_eq!(text(&buffer, 1), "             Salvar");
    }

    #[test]
    fn dropdown_draws_button_and_open_menu() {
        let theme = theme();
        let bounds = Rect::new(0, 0, 16, 3);
        let mut buffer = Buffer::empty(bounds);
        let mut dropdown = Dropdown::new(
            id(5),
            "Modo",
            vec![MenuItem::new("Claro"), MenuItem::new("Escuro")],
        );
        dropdown.draw(Rect::new(0, 0, 16, 1), &mut buffer, &theme);
        assert_eq!(text(&buffer, 0), " Modo ▾");
        let _ = dropdown.handle_event(key(Key::Enter));
        dropdown.draw(Rect::new(0, 0, 16, 1), &mut buffer, &theme);
        assert_eq!(text(&buffer, 0), " Modo ▴");
        assert_eq!(text(&buffer, 1), "  Claro");
        assert_eq!(buffer[(3, 1)].bg, color(&theme, Token::Selection));
    }

    #[test]
    fn notifications_stack_at_top_right_with_tone_borders() {
        let theme = theme();
        let bounds = Rect::new(0, 0, 30, 7);
        let mut buffer = Buffer::empty(bounds);
        let mut area = Notifications::new(id(6), "Avisos");
        area.push("Salvo", "lib.rs gravado", Tone::Success, None);
        area.push("Erro", "falhou", Tone::Error, None);
        area.draw(bounds, &mut buffer, &theme);
        assert_eq!(text(&buffer, 0), "╭ Erro ──────────────────────╮");
        assert_eq!(text(&buffer, 1), "│ falhou                     │");
        assert_eq!(text(&buffer, 4), "│ lib.rs gravado             │");
        assert_eq!(buffer[(0, 1)].fg, color(&theme, Token::Error));
        assert_eq!(buffer[(0, 4)].fg, color(&theme, Token::Success));
    }
}
