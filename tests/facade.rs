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
