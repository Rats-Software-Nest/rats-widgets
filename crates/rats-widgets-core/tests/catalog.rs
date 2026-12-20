use rats_widgets_core::{
    Chord, Event, EventResponse, Key, KeyState, Modifiers, PointerAction, PointerButton,
    PointerEvent, Widget, WidgetId,
    components::{
        Autocomplete, AutocompleteAction, ButtonAction, Card, Icon, IconButton, Orientation,
        ScrollAction, ScrollArea, SearchInput, Select, SelectAction, SplitAction, SplitPane,
        TextAction, TextInput,
    },
};

fn id(value: u64) -> WidgetId {
    WidgetId::new(value).unwrap()
}

fn chord(key: Key, modifiers: Modifiers) -> Event<'static> {
    Event::Key {
        chord: Chord { key, modifiers },
        state: KeyState::Press,
    }
}

fn key(key: Key) -> Event<'static> {
    chord(key, Modifiers::default())
}

fn shift() -> Modifiers {
    Modifiers {
        shift: true,
        ..Modifiers::default()
    }
}

fn control() -> Modifiers {
    Modifiers {
        control: true,
        ..Modifiers::default()
    }
}

fn pointer(action: PointerAction, x: f64, y: f64) -> Event<'static> {
    Event::Pointer(PointerEvent {
        x,
        y,
        action,
        modifiers: Modifiers::default(),
    })
}

fn action<A>(response: EventResponse<A>) -> Option<A> {
    match response {
        EventResponse::Handled { action, .. } => action,
        EventResponse::Ignored => None,
    }
}

fn options(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
}

#[test]
fn text_input_edits_by_grapheme_with_selection_and_words() {
    let mut input = TextInput::new(id(1), "Nome");
    let _ = input.handle_event(Event::FocusChanged(true));
    assert_eq!(
        action(input.handle_event(Event::Text("olá 👍🏽 mundo"))),
        Some(TextAction::Changed)
    );
    let _ = input.handle_event(chord(Key::Left, control()));
    assert_eq!(input.edit().cursor(), "olá 👍🏽 ".len());
    let _ = input.handle_event(key(Key::Left));
    let _ = input.handle_event(key(Key::Backspace));
    assert_eq!(input.text(), "olá  mundo");
    let _ = input.handle_event(key(Key::Home));
    let _ = input.handle_event(chord(Key::Right, shift()));
    let _ = input.handle_event(chord(Key::Right, shift()));
    assert_eq!(input.edit().selection(), Some((0, 2)));
    let _ = input.handle_event(Event::Text("e"));
    assert_eq!(input.text(), "eá  mundo");
    let _ = input.handle_event(chord(Key::Char('a'), control()));
    assert_eq!(input.edit().selection(), Some((0, input.text().len())));
    let _ = input.handle_event(Event::Paste("linha 1\r\nlinha\t2\u{7}"));
    assert_eq!(input.text(), "linha 1 linha 2");
    let _ = input.handle_event(chord(Key::Backspace, control()));
    assert_eq!(input.text(), "linha 1 linha ");
    assert_eq!(
        action(input.handle_event(key(Key::Enter))),
        Some(TextAction::Submitted)
    );
    assert!(matches!(
        input.handle_event(key(Key::Tab)),
        EventResponse::Ignored
    ));
}

#[test]
fn text_input_shows_composition_mask_and_respects_disabled() {
    let mut input = TextInput::new(id(2), "Senha");
    input.set_masked(true);
    input.set_placeholder("obrigatória");
    let _ = input.handle_event(Event::FocusChanged(true));
    let _ = input.handle_event(Event::Composition {
        text: "にほ",
        cursor: Some((0, 99)),
    });
    let view = input.view();
    assert!(view.masked);
    assert_eq!(view.placeholder, "obrigatória");
    let composition = view.composition.unwrap();
    assert_eq!(composition.text, "にほ");
    assert_eq!(composition.cursor, None);
    assert!(matches!(
        input.handle_event(key(Key::Backspace)),
        EventResponse::Ignored
    ));
    let _ = input.handle_event(Event::Text("日本"));
    assert_eq!(input.text(), "日本");
    assert!(input.view().composition.is_none());
    input.interaction_mut().set_enabled(false);
    assert!(matches!(
        input.handle_event(Event::Text("x")),
        EventResponse::Ignored
    ));
    let _ = input.handle_event(Event::FocusChanged(false));
    assert!(!input.state().focused);
}

#[test]
fn search_input_escape_clears_then_releases() {
    let mut search = SearchInput::new(id(3), "Buscar");
    let _ = search.handle_event(Event::Text("rats"));
    assert_eq!(
        action(search.handle_event(key(Key::Escape))),
        Some(TextAction::Changed)
    );
    assert_eq!(search.text(), "");
    assert!(matches!(
        search.handle_event(key(Key::Escape)),
        EventResponse::Ignored
    ));
}

#[test]
fn autocomplete_highlights_and_accepts_suggestions() {
    let mut field = Autocomplete::new(id(4), "Linguagem");
    let _ = field.handle_event(Event::FocusChanged(true));
    assert_eq!(
        action(field.handle_event(Event::Text("ru"))),
        Some(AutocompleteAction::Changed)
    );
    field.set_suggestions(options(&["Ruby", "Rust"]));
    assert!(field.view().open);
    let _ = field.handle_event(key(Key::Down));
    let _ = field.handle_event(key(Key::Down));
    assert_eq!(field.view().highlighted, Some(1));
    assert_eq!(
        action(field.handle_event(key(Key::Enter))),
        Some(AutocompleteAction::Accepted(1))
    );
    assert_eq!(field.text(), "Rust");
    assert!(!field.view().open);
    assert_eq!(
        action(field.handle_event(key(Key::Enter))),
        Some(AutocompleteAction::Submitted)
    );
    field.set_suggestions(options(&["Rust", "Rustdoc"]));
    let _ = field.handle_event(key(Key::Escape));
    assert!(!field.is_open());
    field.set_suggestions(options(&["Rust", "Rustdoc"]));
    assert_eq!(
        action(field.handle_event(pointer(PointerAction::Press(PointerButton::Left), 2.0, 2.5))),
        Some(AutocompleteAction::Accepted(1))
    );
    assert_eq!(field.text(), "Rustdoc");
    field.set_suggestions(options(&["x"]));
    let _ = field.handle_event(Event::FocusChanged(false));
    assert!(!field.is_open());
}

#[test]
fn select_opens_highlights_and_chooses() {
    let mut select = Select::new(id(5), "Tema", options(&["Claro", "Escuro", "Sistema"]));
    assert_eq!(
        action(select.handle_event(key(Key::Down))),
        Some(SelectAction::Selected(0))
    );
    assert_eq!(
        action(select.handle_event(key(Key::Down))),
        Some(SelectAction::Selected(1))
    );
    assert_eq!(action(select.handle_event(key(Key::Enter))), None);
    assert!(select.is_open());
    assert_eq!(select.view().highlighted, 1);
    let _ = select.handle_event(key(Key::End));
    let _ = select.handle_event(key(Key::Escape));
    assert!(!select.is_open());
    assert_eq!(select.selected_text(), Some("Escuro"));
    let _ = select.handle_event(key(Key::Char(' ')));
    let _ = select.handle_event(key(Key::Up));
    assert_eq!(
        action(select.handle_event(key(Key::Enter))),
        Some(SelectAction::Selected(0))
    );
    let _ = select.handle_event(key(Key::Enter));
    let _ = select.handle_event(pointer(PointerAction::Press(PointerButton::Left), 1.0, 3.2));
    assert_eq!(
        action(select.handle_event(pointer(
            PointerAction::Release(PointerButton::Left),
            1.0,
            3.2
        ))),
        Some(SelectAction::Selected(2))
    );
    let _ = select.handle_event(key(Key::Enter));
    let _ = select.handle_event(Event::FocusChanged(false));
    assert!(!select.is_open());
    select.set_options(options(&["Único"]));
    assert_eq!(select.selected(), None);
}

#[test]
fn icon_button_activates_and_icons_are_passive() {
    let mut button = IconButton::new(id(6), "", "Salvar");
    assert_eq!(button.properties().accessible_name, Some("Salvar"));
    assert_eq!(
        action(button.handle_event(key(Key::Enter))),
        Some(ButtonAction::Activated)
    );
    let mut icon = Icon::new(id(7), "", None);
    assert!(!icon.properties().focusable);
    assert_eq!(icon.properties().accessible_name, None);
    assert!(matches!(
        icon.handle_event(key(Key::Enter)),
        EventResponse::Ignored
    ));
    let mut card = Card::new(id(8), Some("Resumo".into()));
    card.set_footer(Some("3 itens".into()));
    assert_eq!(card.view().footer, Some("3 itens"));
    assert!(matches!(
        card.handle_event(key(Key::Enter)),
        EventResponse::Ignored
    ));
}

#[test]
fn scroll_area_scrolls_within_content() {
    let mut scroll = ScrollArea::new(id(9), "Log");
    scroll.set_content_size(40.0, 100.0);
    scroll.set_viewport_size(20.0, 10.0);
    assert_eq!(
        action(scroll.handle_event(key(Key::Down))),
        Some(ScrollAction::Scrolled { x: 0.0, y: 1.0 })
    );
    let _ = scroll.handle_event(key(Key::PageDown));
    assert_eq!(scroll.offset(), (0.0, 10.0));
    let _ = scroll.handle_event(key(Key::End));
    assert_eq!(scroll.offset(), (0.0, 90.0));
    assert_eq!(action(scroll.handle_event(key(Key::Down))), None);
    let _ = scroll.handle_event(pointer(
        PointerAction::Scroll {
            horizontal: 5.0,
            vertical: -30.0,
        },
        1.0,
        1.0,
    ));
    assert_eq!(scroll.offset(), (5.0, 60.0));
    assert!(scroll.scroll_into_view(75.0, 2.0));
    assert_eq!(scroll.offset(), (5.0, 67.0));
    assert!(!scroll.scroll_into_view(70.0, 2.0));
    scroll.set_content_size(10.0, 5.0);
    assert_eq!(scroll.offset(), (0.0, 0.0));
    assert!(matches!(
        scroll.handle_event(pointer(
            PointerAction::Scroll {
                horizontal: 0.0,
                vertical: 3.0,
            },
            1.0,
            1.0,
        )),
        EventResponse::Ignored
    ));
}

#[test]
fn split_pane_resizes_by_keyboard_and_drag() {
    let mut split = SplitPane::new(id(10), "Editor", Orientation::Horizontal);
    split.set_size(100.0, 20.0);
    assert_eq!(
        action(split.handle_event(key(Key::Right))),
        Some(SplitAction::Resized(0.55))
    );
    assert!(matches!(
        split.handle_event(key(Key::Down)),
        EventResponse::Ignored
    ));
    let _ = split.handle_event(key(Key::Home));
    assert_eq!(split.ratio(), 0.1);
    assert!(matches!(
        split.handle_event(pointer(
            PointerAction::Press(PointerButton::Left),
            50.0,
            5.0
        )),
        EventResponse::Ignored
    ));
    let _ = split.handle_event(pointer(
        PointerAction::Press(PointerButton::Left),
        10.5,
        5.0,
    ));
    assert_eq!(
        action(split.handle_event(pointer(PointerAction::Move, 30.0, 5.0))),
        Some(SplitAction::Resized(0.3))
    );
    let _ = split.handle_event(pointer(PointerAction::Move, 99.0, 5.0));
    assert_eq!(split.ratio(), 0.9);
    let _ = split.handle_event(pointer(
        PointerAction::Release(PointerButton::Left),
        99.0,
        5.0,
    ));
    assert_eq!(
        action(split.handle_event(pointer(PointerAction::Move, 40.0, 5.0))),
        None
    );
    let mut vertical = SplitPane::new(id(11), "Terminal", Orientation::Vertical);
    vertical.set_limits(0.2, 0.8);
    vertical.set_ratio(0.95);
    assert_eq!(vertical.ratio(), 0.8);
    assert_eq!(
        action(vertical.handle_event(key(Key::Up))),
        Some(SplitAction::Resized(0.75))
    );
}
