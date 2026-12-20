//! Desenho TUI dos componentes básicos do núcleo.
//!
//! Cada componente de [`rats_widgets_core::components`] implementa [`Draw`].
//! Os estilos vêm do [`WidgetTheme`] e dos estados visuais do componente. Os
//! glifos usam apenas caracteres Unicode comuns, sem depender de ícones da
//! fonte.

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Style,
    text::{Line, Span},
    widgets::{Block, Clear, Paragraph, Widget as _},
};
use rats_widgets_core::{
    Widget, WidgetView,
    components::{
        Badge, Checkbox, Label, NumberInput, Panel, ProgressBar, RadioGroup, Slider, Spinner,
        Switch, Tone,
    },
    theme::{StyleClass, Token, VisualState, WidgetTheme},
};
use unicode_width::UnicodeWidthStr;

use crate::theme::{border_style, to_style, to_tui_color};

/// Desenha um componente do núcleo em uma área de células.
pub trait Draw {
    fn draw(&self, area: Rect, buffer: &mut Buffer, theme: &WidgetTheme);
}

/// Quadros do indicador de atividade.
pub const SPINNER_FRAMES: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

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

fn line(area: Rect, buffer: &mut Buffer, content: Line<'_>, base: Style) {
    let area = Rect::new(area.x, area.y, area.width, 1);
    Clear.render(area, buffer);
    Paragraph::new(content)
        .style(base)
        .render(Rect::new(area.x, area.y, area.width, 1), buffer);
}

macro_rules! draw_toggle {
    ($name:ident, $class:literal, $on:literal, $off:literal) => {
        impl Draw for $name {
            fn draw(&self, area: Rect, buffer: &mut Buffer, theme: &WidgetTheme) {
                let view = self.render_view();
                let Some(area) = prepare(&view, area, buffer) else {
                    return;
                };
                let state = visual(&view).selected(view.content.on);
                let mark = if view.content.on { $on } else { $off };
                let base = style(theme, $class, visual(&view));
                let content = Line::from(vec![
                    Span::styled(mark, style(theme, concat!($class, ".mark"), state)),
                    Span::raw(" "),
                    Span::raw(view.content.label),
                ]);
                line(area, buffer, content, base);
            }
        }
    };
}

draw_toggle!(Checkbox, "checkbox", "[x]", "[ ]");
draw_toggle!(Switch, "switch", "[━●]", "[●━]");

impl Draw for RadioGroup {
    fn draw(&self, area: Rect, buffer: &mut Buffer, theme: &WidgetTheme) {
        let view = self.render_view();
        let Some(area) = prepare(&view, area, buffer) else {
            return;
        };
        let group = visual(&view);
        let base = style(
            theme,
            "radio",
            VisualState {
                focused: false,
                ..group
            },
        );
        for (index, option) in view
            .content
            .options
            .iter()
            .enumerate()
            .take(area.height as usize)
        {
            let at_cursor = index == view.content.cursor;
            let state = VisualState {
                focused: group.focused && at_cursor,
                hovered: false,
                pressed: group.pressed && at_cursor,
                selected: view.content.selected == Some(index),
                ..group
            };
            let mark = if state.selected { "(•)" } else { "( )" };
            let row = Rect::new(area.x, area.y + index as u16, area.width, 1);
            let content = Line::from(vec![
                Span::styled(mark, style(theme, "radio.mark", state)),
                Span::raw(" "),
                Span::styled(option.as_str(), style(theme, "radio.item", state)),
            ]);
            line(row, buffer, content, base);
        }
    }
}

impl Draw for Slider {
    fn draw(&self, area: Rect, buffer: &mut Buffer, theme: &WidgetTheme) {
        let view = self.render_view();
        let Some(area) = prepare(&view, area, buffer) else {
            return;
        };
        let state = visual(&view);
        let base = style(theme, "slider", state);
        let value = format_number(view.content.value, view.content.range.step());
        let label = view.content.label;
        let fixed = label.width() + value.width() + 2;
        let track = (area.width as usize).saturating_sub(fixed).max(1);
        let knob =
            (view.content.range.fraction(view.content.value) * (track - 1) as f64).round() as usize;
        let filled = style(theme, "slider.fill", state.selected(true));
        let content = Line::from(vec![
            Span::raw(label),
            Span::raw(" "),
            Span::styled("━".repeat(knob), filled),
            Span::styled("●", style(theme, "slider.knob", state)),
            Span::styled(
                "─".repeat(track - 1 - knob),
                style(theme, "slider.track", state),
            ),
            Span::raw(" "),
            Span::raw(value),
        ]);
        line(area, buffer, content, base);
    }
}

fn format_number(value: f64, step: f64) -> String {
    let precision = (0..=6)
        .find(|&digits| {
            let scaled = step * 10f64.powi(digits);
            (scaled - scaled.round()).abs() < 1e-9
        })
        .unwrap_or(6) as usize;
    format!("{value:.precision$}")
}

impl Draw for NumberInput {
    fn draw(&self, area: Rect, buffer: &mut Buffer, theme: &WidgetTheme) {
        let view = self.render_view();
        let Some(area) = prepare(&view, area, buffer) else {
            return;
        };
        let state = visual(&view);
        let base = style(
            theme,
            "input",
            VisualState {
                focused: false,
                ..state
            },
        );
        let field = style(theme, "input.field", state);
        let mut spans = vec![
            Span::raw(view.content.label),
            Span::raw(" "),
            Span::styled("[ ", field),
            Span::styled(view.content.text, field),
        ];
        if view.content.editing && state.focused {
            spans.push(Span::styled(
                " ",
                style(theme, "input.cursor", state.selected(true)),
            ));
        }
        spans.push(Span::styled(" ]", field));
        line(area, buffer, Line::from(spans), base);
    }
}

impl Draw for Label {
    fn draw(&self, area: Rect, buffer: &mut Buffer, theme: &WidgetTheme) {
        let view = self.render_view();
        let Some(area) = prepare(&view, area, buffer) else {
            return;
        };
        Clear.render(area, buffer);
        Paragraph::new(view.content)
            .style(style(theme, "label", visual(&view)))
            .render(area, buffer);
    }
}

/// Papel associado a cada tom de selo.
pub fn tone_token(tone: Tone) -> Token {
    match tone {
        Tone::Neutral => Token::Muted,
        Tone::Info => Token::Info,
        Tone::Success => Token::Success,
        Tone::Warning => Token::Warning,
        Tone::Error => Token::Error,
        Tone::Accent => Token::BrandAccent,
    }
}

impl Draw for Badge {
    fn draw(&self, area: Rect, buffer: &mut Buffer, theme: &WidgetTheme) {
        let view = self.render_view();
        let Some(area) = prepare(&view, area, buffer) else {
            return;
        };
        let resolved = theme.resolve(StyleClass::new("badge").as_ref(), visual(&view));
        let badge = to_style(resolved)
            .fg(to_tui_color(resolved.background))
            .bg(to_tui_color(
                theme.palette.color(tone_token(view.content.tone)),
            ));
        let content = Line::from(Span::styled(format!(" {} ", view.content.text), badge));
        line(area, buffer, content, to_style(resolved));
    }
}

impl Draw for ProgressBar {
    fn draw(&self, area: Rect, buffer: &mut Buffer, theme: &WidgetTheme) {
        let view = self.render_view();
        let Some(area) = prepare(&view, area, buffer) else {
            return;
        };
        let state = visual(&view);
        let base = style(theme, "progress", state);
        let suffix = match view.content.fraction {
            Some(fraction) => format!("{:>4.0}%", fraction * 100.0),
            None => " …".to_owned(),
        };
        let label = view.content.label;
        let fixed = label.width() + suffix.width() + 1;
        let bar = (area.width as usize).saturating_sub(fixed).max(1);
        let fill = style(theme, "progress.fill", state.selected(true));
        let rest = style(theme, "progress.track", state);
        let mut spans = vec![Span::raw(label), Span::raw(" ")];
        match view.content.fraction {
            Some(fraction) => {
                let done = (fraction * bar as f64).round() as usize;
                spans.push(Span::styled("█".repeat(done), fill));
                spans.push(Span::styled("░".repeat(bar - done), rest));
            }
            None => spans.push(Span::styled("╱".repeat(bar), rest)),
        }
        spans.push(Span::raw(suffix));
        line(area, buffer, Line::from(spans), base);
    }
}

impl Draw for Spinner {
    fn draw(&self, area: Rect, buffer: &mut Buffer, theme: &WidgetTheme) {
        let view = self.render_view();
        let Some(area) = prepare(&view, area, buffer) else {
            return;
        };
        let state = visual(&view);
        let mut spans = Vec::new();
        if view.content.active {
            let frame = SPINNER_FRAMES[view.content.frame % SPINNER_FRAMES.len()];
            spans.push(Span::styled(
                frame,
                style(theme, "spinner.mark", state.selected(true)),
            ));
            spans.push(Span::raw(" "));
        }
        spans.push(Span::raw(view.content.label));
        line(
            area,
            buffer,
            Line::from(spans),
            style(theme, "spinner", state),
        );
    }
}

/// Área interna do painel, onde o hospedeiro posiciona os filhos.
pub fn panel_inner(area: Rect) -> Rect {
    Block::bordered().inner(area)
}

impl Draw for Panel {
    fn draw(&self, area: Rect, buffer: &mut Buffer, theme: &WidgetTheme) {
        let view = self.render_view();
        let Some(area) = prepare(&view, area, buffer) else {
            return;
        };
        let resolved = theme.resolve(StyleClass::new("panel").as_ref(), visual(&view));
        let mut block = Block::bordered()
            .style(to_style(resolved))
            .border_style(border_style(resolved));
        if let Some(title) = view.content.title {
            block = block.title(title);
        }
        Clear.render(area, buffer);
        block.render(area, buffer);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::widget_theme;
    use rats_theme::Theme;
    use rats_widgets_core::{Chord, Event, Key, KeyState, Modifiers, WidgetId, components::Range};

    fn id(value: u64) -> WidgetId {
        WidgetId::new(value).unwrap()
    }

    fn theme() -> WidgetTheme {
        widget_theme(&Theme::original())
    }

    fn row(buffer: &Buffer, y: u16) -> String {
        (buffer.area.x..buffer.area.right())
            .map(|x| buffer[(x, y)].symbol())
            .collect::<String>()
            .trim_end()
            .to_owned()
    }

    fn color(theme: &WidgetTheme, token: Token) -> ratatui::style::Color {
        to_tui_color(theme.palette.color(token))
    }

    fn press(key: Key) -> Event<'static> {
        Event::Key {
            chord: Chord {
                key,
                modifiers: Modifiers::default(),
            },
            state: KeyState::Press,
        }
    }

    #[test]
    fn toggles_show_their_value_and_state() {
        let theme = theme();
        let area = Rect::new(0, 0, 20, 2);
        let mut buffer = Buffer::empty(area);
        let mut checkbox = Checkbox::new(id(1), "Quebra");
        checkbox.set_on(true);
        checkbox.draw(Rect::new(0, 0, 20, 1), &mut buffer, &theme);
        let mut switch = Switch::new(id(2), "Mapa");
        switch.interaction_mut().set_enabled(false);
        switch.draw(Rect::new(0, 1, 20, 1), &mut buffer, &theme);
        assert_eq!(row(&buffer, 0), "[x] Quebra");
        assert_eq!(row(&buffer, 1), "[●━] Mapa");
        assert_eq!(buffer[(1, 0)].fg, color(&theme, Token::PrimaryAction));
        assert_eq!(buffer[(5, 1)].fg, color(&theme, Token::Muted));
    }

    #[test]
    fn radio_rows_mark_selection_and_focused_cursor() {
        let theme = theme();
        let area = Rect::new(0, 0, 12, 3);
        let mut buffer = Buffer::empty(area);
        let mut radio = RadioGroup::new(id(3), "Tamanho", vec!["P".into(), "M".into(), "G".into()]);
        let _ = radio.handle_event(Event::FocusChanged(true));
        let _ = radio.handle_event(press(Key::Down));
        radio.draw(area, &mut buffer, &theme);
        assert_eq!(row(&buffer, 0), "( ) P");
        assert_eq!(row(&buffer, 1), "(•) M");
        assert_eq!(buffer[(4, 1)].fg, color(&theme, Token::Focus));
        assert_eq!(buffer[(4, 0)].fg, color(&theme, Token::Foreground));
        let mut small = Buffer::empty(Rect::new(0, 0, 12, 1));
        radio.draw(Rect::new(0, 0, 12, 3), &mut small, &theme);
        assert_eq!(row(&small, 0), "( ) P");
    }

    #[test]
    fn slider_and_progress_fill_their_track() {
        let theme = theme();
        let area = Rect::new(0, 0, 20, 3);
        let mut buffer = Buffer::empty(area);
        let mut slider = Slider::new(id(4), "Vol", Range::new(0.0, 10.0, 1.0).unwrap());
        slider.set_value(5.0);
        slider.draw(Rect::new(0, 0, 20, 1), &mut buffer, &theme);
        assert_eq!(row(&buffer, 0), "Vol ━━━━━━━●────── 5");
        let mut progress = ProgressBar::new(id(5), "Job");
        progress.set_fraction(Some(0.5));
        progress.draw(Rect::new(0, 1, 20, 1), &mut buffer, &theme);
        assert_eq!(row(&buffer, 1), "Job ██████░░░░░  50%");
        progress.set_fraction(None);
        progress.draw(Rect::new(0, 2, 20, 1), &mut buffer, &theme);
        assert!(row(&buffer, 2).ends_with("╱ …"));
        assert_eq!(buffer[(4, 1)].fg, color(&theme, Token::PrimaryAction));
    }

    #[test]
    fn number_input_shows_the_edit_and_cursor() {
        let theme = theme();
        let area = Rect::new(0, 0, 20, 1);
        let mut buffer = Buffer::empty(area);
        let mut input = NumberInput::new(id(6), "Fonte", Range::new(6.0, 72.0, 1.0).unwrap());
        let _ = input.handle_event(Event::FocusChanged(true));
        let _ = input.handle_event(Event::Text("14"));
        input.draw(area, &mut buffer, &theme);
        assert_eq!(row(&buffer, 0), "Fonte [ 14  ]");
        assert_eq!(buffer[(10, 0)].bg, color(&theme, Token::Selection));
    }

    #[test]
    fn presentation_components_use_semantic_roles() {
        let theme = theme();
        let area = Rect::new(0, 0, 16, 3);
        let mut buffer = Buffer::empty(area);
        Label::new(id(7), "Pronto").draw(Rect::new(0, 0, 16, 1), &mut buffer, &theme);
        Badge::new(id(8), "3", Tone::Error).draw(Rect::new(0, 1, 16, 1), &mut buffer, &theme);
        let mut spinner = Spinner::new(id(9), "Lendo");
        spinner.tick();
        spinner.draw(Rect::new(0, 2, 16, 1), &mut buffer, &theme);
        assert_eq!(row(&buffer, 0), "Pronto");
        assert_eq!(row(&buffer, 1), " 3");
        assert_eq!(buffer[(1, 1)].bg, color(&theme, Token::Error));
        assert_eq!(buffer[(1, 1)].fg, color(&theme, Token::Background));
        assert_eq!(row(&buffer, 2), "⠙ Lendo");
        spinner.set_active(false);
        spinner.draw(Rect::new(0, 2, 16, 1), &mut buffer, &theme);
        assert_eq!(row(&buffer, 2), "Lendo");
    }

    #[test]
    fn panel_draws_border_title_and_inner_area() {
        let theme = theme();
        let area = Rect::new(0, 0, 12, 4);
        let mut buffer = Buffer::empty(area);
        Panel::new(id(10), Some("Projeto".into())).draw(area, &mut buffer, &theme);
        assert_eq!(row(&buffer, 0), "┌Projeto───┐");
        assert_eq!(buffer[(0, 1)].fg, color(&theme, Token::Border));
        assert_eq!(panel_inner(area), Rect::new(1, 1, 10, 2));
    }

    #[test]
    fn hidden_components_and_empty_areas_draw_nothing() {
        let theme = theme();
        let area = Rect::new(0, 0, 8, 1);
        let mut buffer = Buffer::empty(area);
        let mut label = Label::new(id(11), "Oculto");
        label.set_visible(false);
        label.draw(area, &mut buffer, &theme);
        Checkbox::new(id(12), "Fora").draw(Rect::new(20, 20, 5, 1), &mut buffer, &theme);
        assert_eq!(buffer, Buffer::empty(area));
    }
}
