use ratatui::{buffer::Buffer, layout::Rect, style::Modifier, widgets::Widget};
use rats_theme::Theme;
use rats_widgets_tui::Button;

#[test]
fn button_centers_the_label_and_uses_the_primary_action_style() {
    let area = Rect::new(2, 1, 10, 1);
    let mut buffer = Buffer::empty(Rect::new(0, 0, 14, 3));
    let theme = Theme::original();
    let button: Button<'_> = Button {
        label: "OK",
        theme: &theme,
        focused: false,
    };

    button.render(area, &mut buffer);

    let label: String = (area.x..area.right())
        .map(|x| buffer[(x, area.y)].symbol())
        .collect();
    assert_eq!(label, "  [ OK ]  ");
    assert_eq!(Some(buffer[(4, 1)].fg), theme.ui("primary_action"));
    assert!(buffer[(4, 1)].modifier.contains(Modifier::BOLD));
    assert_eq!(buffer[(1, 1)], ratatui::buffer::Cell::default());
}

#[test]
fn button_uses_base_foreground_if_the_theme_has_no_action_role() {
    let theme = Theme::parse(
        r##"
[theme]
id = "teste"
name = "teste"
[palette]
paper = "#ffffff"
ink = "#000000"
[ui]
foreground = "ink"
background = "paper"
"##,
    )
    .unwrap();
    let area = Rect::new(0, 0, 5, 1);
    let mut buffer = Buffer::empty(area);

    Button {
        label: "A",
        theme: &theme,
        focused: true,
    }
    .render(area, &mut buffer);

    assert_eq!(Some(buffer[(0, 0)].fg), theme.ui("foreground"));
    assert_eq!(Some(buffer[(0, 0)].bg), theme.ui("background"));
}
