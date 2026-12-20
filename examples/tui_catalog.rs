//! Desenha campos, listas de escolha e containers do catálogo com o tema
//! oficial e imprime o quadro com cores ANSI.
//!
//! Execute com `cargo run --example tui_catalog`. A profundidade de cor segue
//! `COLORTERM` e `TERM`.

use ratatui::{buffer::Buffer, layout::Rect};
use rats_theme::Theme;
use rats_widgets::{
    ColorDepth, Draw,
    catalog::{card_inner, scroll_viewport, split_areas},
    core::{
        Event, Widget, WidgetId,
        components::{
            Autocomplete, Card, Icon, IconButton, Label, Orientation, ScrollArea, SearchInput,
            Select, SplitPane, TextInput,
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
    let screen = Rect::new(0, 0, 52, 18);
    let mut buffer = Buffer::empty(screen);

    let mut card = Card::new(id(1), Some("Projeto".into()));
    card.set_footer(Some("rats-widgets".into()));
    card.draw(screen, &mut buffer, &theme);
    let inner = card_inner(screen);
    let row = |offset: u16, height: u16| Rect::new(inner.x, inner.y + offset, inner.width, height);

    let mut search = SearchInput::new(id(2), "");
    search.input_mut().set_text("widgets");
    search.draw(row(0, 1), &mut buffer, &theme);

    let mut token = TextInput::new(id(3), "Token");
    token.set_masked(true);
    token.set_text("segredo");
    token.draw(row(1, 1), &mut buffer, &theme);

    let mut name = Autocomplete::new(id(4), "Crate");
    // O roteador entrega o foco; aqui o exemplo o atribui diretamente.
    let _ = name.handle_event(Event::FocusChanged(true));
    let _ = name.handle_event(Event::Text("rats-w"));
    name.set_suggestions(vec!["rats-widgets".into(), "rats-wgpu".into()]);
    name.draw(row(2, 3), &mut buffer, &theme);

    let mut select = Select::new(
        id(5),
        "Backend",
        vec!["TUI".into(), "GUI".into(), "Ambos".into()],
    );
    select.set_selected(Some(0));
    select.draw(row(5, 1), &mut buffer, &theme);

    let mut save = IconButton::new(id(6), "✔", "Salvar");
    save.set_show_label(true);
    save.draw(Rect::new(inner.x, inner.y + 6, 10, 1), &mut buffer, &theme);
    Icon::new(id(7), "★", Some("Favorito".into())).draw(
        Rect::new(inner.x + 11, inner.y + 6, 1, 1),
        &mut buffer,
        &theme,
    );

    let mut split = SplitPane::new(id(8), "Divisão", Orientation::Horizontal);
    split.set_ratio(0.4);
    let body = row(8, inner.height - 8);
    let (left, _, right) = split_areas(body, &split.view());
    split.draw(body, &mut buffer, &theme);

    Label::new(id(9), "Arquivos").draw(left, &mut buffer, &theme);
    let mut log = ScrollArea::new(id(10), "Registro");
    log.set_content_size(f64::from(right.width), 20.0);
    log.set_viewport_size(f64::from(right.width), f64::from(right.height));
    log.scroll_to(0.0, 6.0);
    let viewport = scroll_viewport(right, &log.view());
    for (line, number) in (0..viewport.height).zip(6..) {
        Label::new(id(100 + number), format!("linha {number}")).draw(
            Rect::new(viewport.x, viewport.y + line, viewport.width, 1),
            &mut buffer,
            &theme,
        );
    }
    log.draw(right, &mut buffer, &theme);

    let colorterm = std::env::var("COLORTERM").ok();
    let term = std::env::var("TERM").ok();
    ColorDepth::detect(colorterm.as_deref(), term.as_deref()).adapt_buffer(&mut buffer);
    let mut output = String::new();
    write_ansi(&buffer, &mut output)?;
    print!("{output}");
    Ok(())
}
