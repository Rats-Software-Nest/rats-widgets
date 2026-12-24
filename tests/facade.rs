#[cfg(feature = "tui")]
use rats_widgets::{Button, tui};

#[cfg(feature = "tui")]
#[test]
fn existing_button_import_is_the_backend_type() {
    fn assert_same_type(button: Button<'_>) -> tui::Button<'_> {
        button
    }

    let _: for<'a> fn(Button<'a>) -> tui::Button<'a> = assert_same_type;
}

#[test]
fn core_contracts_are_available_through_the_facade() {
    let id: rats_widgets_core::WidgetId = rats_widgets::core::WidgetId::new(7).unwrap();
    assert_eq!(id.get(), 7);
}

#[cfg(feature = "layout")]
#[test]
fn layout_is_available_through_the_facade() {
    let bounds = rats_widgets::layout::Rect::new(0.0, 0.0, 12.0, 4.0).unwrap();
    assert_eq!(bounds.size().width(), 12.0);
}

#[test]
fn theme_contracts_are_available_without_a_backend() {
    use rats_widgets::core::theme::{Token, VisualState, WidgetTheme};

    let theme = WidgetTheme::default();
    let style = theme.resolve_named("button", VisualState::default());
    assert_eq!(style.foreground, theme.palette.color(Token::PrimaryAction));
}

#[cfg(feature = "tui")]
#[test]
fn tui_theme_adapter_reads_the_rats_theme() {
    let theme = rats_widgets::tui::theme::family("rats-original").unwrap();
    assert_eq!(theme.id, "rats-original");
    assert!(theme.palette.missing_tokens().is_empty());
}

#[cfg(feature = "tui")]
#[test]
fn basic_components_draw_through_the_facade() {
    use rats_widgets::{Draw, core::components::Checkbox};

    let theme = rats_widgets::core::theme::WidgetTheme::default();
    let area = ratatui::layout::Rect::new(0, 0, 8, 1);
    let mut buffer = ratatui::buffer::Buffer::empty(area);
    let mut checkbox = Checkbox::new(rats_widgets::core::WidgetId::new(1).unwrap(), "Ok");
    checkbox.set_on(true);
    checkbox.draw(area, &mut buffer, &theme);
    assert_eq!(buffer[(1, 0)].symbol(), "x");
}

#[cfg(feature = "tui")]
#[test]
fn catalog_components_draw_through_the_facade() {
    use rats_widgets::{Draw, catalog::split_areas, core::Widget, core::components::*};

    let theme = rats_widgets::core::theme::WidgetTheme::default();
    let area = ratatui::layout::Rect::new(0, 0, 12, 1);
    let mut buffer = ratatui::buffer::Buffer::empty(area);
    let mut input = TextInput::new(rats_widgets::core::WidgetId::new(1).unwrap(), "");
    input.set_text("ok");
    input.draw(area, &mut buffer, &theme);
    assert_eq!(buffer[(2, 0)].symbol(), "o");
    let split = SplitPane::new(
        rats_widgets::core::WidgetId::new(2).unwrap(),
        "Divisão",
        Orientation::Vertical,
    );
    assert_eq!(split_areas(area, &split.view()).1.height, 1);
}

#[cfg(feature = "tui")]
#[test]
fn data_components_draw_through_the_facade() {
    use rats_widgets::{Draw, core::components::List, data::fit};

    let theme = rats_widgets::core::theme::WidgetTheme::default();
    let area = ratatui::layout::Rect::new(0, 0, 10, 2);
    let mut buffer = ratatui::buffer::Buffer::empty(area);
    let list = List::new(
        rats_widgets::core::WidgetId::new(1).unwrap(),
        "Itens",
        vec!["a".into(), "b".into()],
    );
    list.draw(area, &mut buffer, &theme);
    assert_eq!(buffer[(2, 1)].symbol(), "b");
    assert_eq!(fit("abcdef", 4), "abc…");
}

#[cfg(feature = "tui")]
#[test]
fn navigation_components_draw_through_the_facade() {
    use rats_widgets::{Draw, core::Widget, core::components::Tabs, navigation::tab_widths};

    let theme = rats_widgets::core::theme::WidgetTheme::default();
    let area = ratatui::layout::Rect::new(0, 0, 12, 1);
    let mut buffer = ratatui::buffer::Buffer::empty(area);
    let tabs = Tabs::new(
        rats_widgets::core::WidgetId::new(1).unwrap(),
        "Abas",
        vec!["a".into(), "b".into()],
    );
    tabs.draw(area, &mut buffer, &theme);
    assert_eq!(buffer[(1, 0)].symbol(), "a");
    assert_eq!(tab_widths(&tabs.view()).0, vec![3.0, 3.0]);
}

#[cfg(feature = "tui")]
#[test]
fn overlays_draw_through_the_facade() {
    use rats_widgets::{
        Draw,
        core::Widget,
        core::components::Dialog,
        overlays::{centered, dialog_size},
    };

    let theme = rats_widgets::core::theme::WidgetTheme::default();
    let bounds = ratatui::layout::Rect::new(0, 0, 30, 8);
    let mut buffer = ratatui::buffer::Buffer::empty(bounds);
    let mut dialog = Dialog::new(
        rats_widgets::core::WidgetId::new(1).unwrap(),
        "Ok?",
        "Continuar",
        vec!["Sim".into()],
    );
    dialog.open();
    let (width, height) = dialog_size(&dialog.view(), 30);
    let area = centered(bounds, width, height);
    dialog.draw(area, &mut buffer, &theme);
    assert_eq!(buffer[(area.x, area.y)].symbol(), "╭");
}

#[cfg(feature = "tui")]
#[test]
fn specialized_components_draw_through_the_facade() {
    use rats_widgets::{
        Draw,
        core::components::{OutputBuffer, Tone},
    };

    let theme = rats_widgets::core::theme::WidgetTheme::default();
    let area = ratatui::layout::Rect::new(0, 0, 10, 1);
    let mut buffer = ratatui::buffer::Buffer::empty(area);
    let mut output = OutputBuffer::new(rats_widgets::core::WidgetId::new(1).unwrap(), "Saída");
    output.append("ok\n", Tone::Success);
    output.draw(area, &mut buffer, &theme);
    assert_eq!(buffer[(0, 0)].symbol(), "o");
}
