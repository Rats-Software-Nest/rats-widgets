#![cfg(feature = "tui")]

use rats_widgets::{Button, tui};

#[test]
fn existing_button_import_is_the_backend_type() {
    fn assert_same_type(button: Button<'_>) -> tui::Button<'_> {
        button
    }

    let _: for<'a> fn(Button<'a>) -> tui::Button<'a> = assert_same_type;
}
