//! Desenha os componentes básicos do núcleo com o tema oficial e imprime o
//! quadro com cores ANSI.
//!
//! Execute com `cargo run --example tui_components`. A profundidade de cor
//! segue `COLORTERM` e `TERM`.

use ratatui::{buffer::Buffer, layout::Rect};
use rats_theme::Theme;
use rats_widgets::{
    ColorDepth, Draw,
    core::{
        Event, Widget, WidgetId,
        components::{
            Badge, Checkbox, Label, NumberInput, Panel, ProgressBar, RadioGroup, Range, Slider,
            Spinner, Switch, Tone,
        },
    },
    tui::{components::panel_inner, theme::widget_theme},
    write_ansi,
};

fn id(value: u64) -> WidgetId {
    WidgetId::new(value).expect("identificador diferente de zero")
}

fn main() -> std::fmt::Result {
    let theme = widget_theme(&Theme::original());
    let screen = Rect::new(0, 0, 44, 14);
    let mut buffer = Buffer::empty(screen);

    Panel::new(id(1), Some("Preferências".into())).draw(screen, &mut buffer, &theme);
    let inner = panel_inner(screen);
    let row = |offset: u16, height: u16| Rect::new(inner.x, inner.y + offset, inner.width, height);

    let mut wrap = Checkbox::new(id(2), "Quebra de linha");
    wrap.set_on(true);
    // O roteador entrega o foco; aqui o exemplo o atribui diretamente.
    let _ = wrap.handle_event(Event::FocusChanged(true));
    wrap.draw(row(0, 1), &mut buffer, &theme);
    Switch::new(id(3), "Minimapa").draw(row(1, 1), &mut buffer, &theme);

    let mut size = RadioGroup::new(
        id(4),
        "Densidade",
        vec!["Compacta".into(), "Normal".into(), "Ampla".into()],
    );
    size.set_selected(Some(1));
    size.draw(row(2, 3), &mut buffer, &theme);

    let mut volume = Slider::new(
        id(5),
        "Volume",
        Range::new(0.0, 100.0, 5.0).expect("faixa válida"),
    );
    volume.set_value(65.0);
    volume.draw(row(5, 1), &mut buffer, &theme);

    let mut font = NumberInput::new(
        id(6),
        "Fonte",
        Range::new(6.0, 72.0, 0.5).expect("faixa válida"),
    );
    font.set_value(14.0);
    font.draw(row(6, 1), &mut buffer, &theme);

    let mut progress = ProgressBar::new(id(7), "Índice");
    progress.set_fraction(Some(0.42));
    progress.draw(row(7, 1), &mut buffer, &theme);

    let mut spinner = Spinner::new(id(8), "Sincronizando");
    spinner.tick();
    spinner.draw(row(8, 1), &mut buffer, &theme);

    Badge::new(id(9), "beta", Tone::Accent).draw(row(9, 1), &mut buffer, &theme);
    Label::new(id(10), "Alterações salvas").draw(row(10, 1), &mut buffer, &theme);

    let colorterm = std::env::var("COLORTERM").ok();
    let term = std::env::var("TERM").ok();
    ColorDepth::detect(colorterm.as_deref(), term.as_deref()).adapt_buffer(&mut buffer);
    let mut output = String::new();
    write_ansi(&buffer, &mut output)?;
    print!("{output}");
    Ok(())
}
