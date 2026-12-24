//! Desenha diálogo sobre fundo escurecido, popover, dica, menu suspenso e
//! notificações com o tema oficial e imprime o quadro com cores ANSI.
//!
//! Execute com `cargo run --example tui_overlays`. A profundidade de cor segue
//! `COLORTERM` e `TERM`.

use std::time::Duration;

use ratatui::{buffer::Buffer, layout::Rect};
use rats_theme::Theme;
use rats_widgets::{
    ColorDepth, Draw,
    core::{
        Event, Widget, WidgetId,
        components::{
            Anchor, Dialog, Dropdown, Label, MenuItem, Notifications, Popover, Tone, Tooltip,
        },
    },
    overlays::{centered, dialog_button_row, dialog_size, dim, overlay_inner, popover_area},
    tui::theme::widget_theme,
    write_ansi,
};

fn id(value: u64) -> WidgetId {
    WidgetId::new(value).expect("identificador diferente de zero")
}

fn main() -> std::fmt::Result {
    let theme = widget_theme(&Theme::original());
    let screen = Rect::new(0, 0, 64, 16);
    let mut buffer = Buffer::empty(screen);

    let encoding = Dropdown::new(
        id(1),
        "UTF-8",
        vec![
            MenuItem::new("UTF-8").with_checked(true),
            MenuItem::new("Latin-1"),
        ],
    );
    encoding.draw(Rect::new(0, 0, 12, 1), &mut buffer, &theme);
    for (line, text) in ["fn main() {", "    println!(\"olá\");", "}"]
        .iter()
        .enumerate()
    {
        Label::new(id(10 + line as u64), *text).draw(
            Rect::new(0, 2 + line as u16, 24, 1),
            &mut buffer,
            &theme,
        );
    }

    let mut tip = Tooltip::new(id(2), "Codificação do arquivo");
    tip.set_delay(Duration::ZERO);
    tip.hover(Anchor::new(0.0, 0.0, 9.0, 1.0));
    tip.draw(screen, &mut buffer, &theme);

    let mut popover = Popover::new(id(3), Some("Ir para linha".into()), 22.0, 3.0);
    popover.open_at(Anchor::new(4.0, 4.0, 6.0, 1.0));
    popover.draw(screen, &mut buffer, &theme);
    if let Some(area) = popover_area(screen, &popover) {
        Label::new(id(4), " 42").draw(overlay_inner(area), &mut buffer, &theme);
    }

    let mut toasts = Notifications::new(id(5), "Avisos");
    toasts.push("Salvo", "main.rs gravado", Tone::Success, None);
    toasts.push("Compilação", "2 avisos", Tone::Warning, None);
    toasts.draw(screen, &mut buffer, &theme);

    dim(&mut buffer, screen);
    let mut dialog = Dialog::new(
        id(6),
        "Sair",
        "Há alterações não salvas. Deseja salvar antes de sair?",
        vec!["Salvar".into(), "Descartar".into(), "Cancelar".into()],
    );
    dialog.set_cancel(Some(2));
    dialog.set_tone(Tone::Warning);
    dialog.open();
    // O roteador entrega o foco; aqui o exemplo o atribui diretamente.
    let _ = dialog.handle_event(Event::FocusChanged(true));
    let (width, height) = dialog_size(&dialog.view(), 44);
    let area = centered(screen, width, height);
    let (x, y, row_height, widths, gap) = dialog_button_row(&dialog.view(), area);
    dialog.set_button_row(x, y, row_height, widths, gap);
    dialog.draw(area, &mut buffer, &theme);

    let colorterm = std::env::var("COLORTERM").ok();
    let term = std::env::var("TERM").ok();
    ColorDepth::detect(colorterm.as_deref(), term.as_deref()).adapt_buffer(&mut buffer);
    let mut output = String::new();
    write_ansi(&buffer, &mut output)?;
    print!("{output}");
    Ok(())
}
