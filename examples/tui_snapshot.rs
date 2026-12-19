//! Desenha componentes TUI em um buffer e imprime o quadro com cores ANSI.
//!
//! Execute com `cargo run --example tui_snapshot`. A profundidade de cor segue
//! `COLORTERM` e `TERM`; use `COLORTERM=truecolor` para as cores originais.

use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};
use rats_theme::Theme;
use rats_widgets::{
    Button, ColorDepth, Command, CommandPalette, Confirm, TextField, TextRenderer,
    core::{Renderer, WidgetId, WidgetProperties, WidgetState, WidgetView},
    tui::theme::widget_theme,
    write_ansi,
};

fn main() -> std::fmt::Result {
    let theme = Theme::original();
    let widgets = widget_theme(&theme);
    let screen = Rect::new(0, 0, 48, 16);
    let mut buffer = Buffer::empty(screen);
    buffer.set_style(screen, theme.base_style());

    Button {
        label: "Salvar",
        theme: &theme,
        focused: true,
    }
    .render(Rect::new(0, 0, 16, 1), &mut buffer);
    Button {
        label: "Cancelar",
        theme: &theme,
        focused: false,
    }
    .render(Rect::new(16, 0, 16, 1), &mut buffer);

    let disabled = WidgetView {
        id: WidgetId::new(1).expect("identificador diferente de zero"),
        properties: WidgetProperties {
            enabled: false,
            ..WidgetProperties::default()
        },
        state: WidgetState::default(),
        content: "Exportar",
    };
    let _ = TextRenderer::new(&mut buffer, Rect::new(32, 0, 16, 1), &widgets)
        .class("button")
        .render(disabled);

    let mut field = TextField::default();
    field.input(&rats_input::Event::Text("rats-widgets".into()));
    field.render_focused(Rect::new(0, 2, 48, 1), &mut buffer, &theme);

    let commands = [
        Command {
            id: "open",
            label: "Abrir arquivo",
        },
        Command {
            id: "theme",
            label: "Trocar tema",
        },
    ];
    CommandPalette::default().render(&commands, Rect::new(0, 4, 24, 6), &mut buffer, &theme);
    Confirm::default().render(
        "Sair",
        "Descartar alterações?",
        Rect::new(24, 4, 24, 6),
        &mut buffer,
        &theme,
    );

    let colorterm = std::env::var("COLORTERM").ok();
    let term = std::env::var("TERM").ok();
    ColorDepth::detect(colorterm.as_deref(), term.as_deref()).adapt_buffer(&mut buffer);

    let mut output = String::new();
    write_ansi(&buffer, &mut output)?;
    print!("{output}");
    Ok(())
}
