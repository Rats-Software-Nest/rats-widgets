//! Desenha linha de comando com sugestão, resultados, inspetor e saída com o
//! tema oficial e imprime o quadro com cores ANSI.
//!
//! Execute com `cargo run --example tui_specialized`. A profundidade de cor
//! segue `COLORTERM` e `TERM`.

use ratatui::{buffer::Buffer, layout::Rect};
use rats_theme::Theme;
use rats_widgets::{
    ColorDepth, Draw,
    core::{
        Event, WidgetId,
        components::{
            CommandInput, Inspector, OutputBuffer, Property, ResultItem, ResultList, Tone,
        },
    },
    tui::theme::widget_theme,
    write_ansi,
};

fn id(value: u64) -> WidgetId {
    WidgetId::new(value).expect("identificador diferente de zero")
}

fn main() -> std::fmt::Result {
    let theme = widget_theme(&Theme::original());
    let screen = Rect::new(0, 0, 64, 14);
    let mut buffer = Buffer::empty(screen);

    let mut command = CommandInput::new(id(1), "Comando", "› ");
    // O roteador entrega o foco; aqui o exemplo o atribui diretamente.
    let _ = rats_widgets::core::Widget::handle_event(&mut command, Event::FocusChanged(true));
    let _ = rats_widgets::core::Widget::handle_event(&mut command, Event::Text("abr"));
    command.set_suggestion(Some("abrir arquivo".into()));
    command.draw(Rect::new(0, 0, 36, 1), &mut buffer, &theme);

    let mut results = ResultList::new(id(2), "Resultados");
    results.set_items(vec![
        ResultItem::new("Abrir arquivo")
            .with_matches(vec![(0, 3)])
            .with_hint("Ctrl+O"),
        ResultItem::new("Abrir pasta")
            .with_matches(vec![(0, 3)])
            .with_detail("~/rats"),
        ResultItem::new("Abrir recente").with_matches(vec![(0, 3)]),
    ]);
    results.draw(Rect::new(0, 1, 36, 3), &mut buffer, &theme);

    let inspector = Inspector::new(
        id(3),
        "Propriedades",
        vec![
            Property::section("Arquivo"),
            Property::new("Nome", "data.rs").editable(),
            Property::new("Linhas", "430"),
            Property::section("Git"),
            Property::new("Ramo", "feat/widgets-fase-9").editable(),
        ],
    );
    inspector.draw(Rect::new(38, 0, 26, 5), &mut buffer, &theme);

    let mut output = OutputBuffer::new(id(4), "Saída");
    output.set_height(8.0);
    output.append("   Compiling rats-widgets v0.1.0\n", Tone::Neutral);
    output.append("warning: variável não usada\n", Tone::Warning);
    output.append("    Finished `dev` profile in 2.4s\n", Tone::Success);
    output.append("     Running tests (94 passed)\n", Tone::Info);
    output.draw(Rect::new(0, 6, 64, 8), &mut buffer, &theme);

    let colorterm = std::env::var("COLORTERM").ok();
    let term = std::env::var("TERM").ok();
    ColorDepth::detect(colorterm.as_deref(), term.as_deref()).adapt_buffer(&mut buffer);
    let mut output = String::new();
    write_ansi(&buffer, &mut output)?;
    print!("{output}");
    Ok(())
}
