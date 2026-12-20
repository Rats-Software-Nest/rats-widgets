use rats_widgets_core::{
    Chord, Event, EventResponse, Key, KeyState, Modifiers, PointerAction, PointerButton,
    PointerEvent, Widget, WidgetId,
    components::{
        Badge, Checkbox, Label, NumberAction, NumberInput, Panel, ProgressBar, RadioAction,
        RadioGroup, Range, Slider, SliderAction, Spinner, Switch, ToggleAction, Tone,
    },
};

fn id(value: u64) -> WidgetId {
    WidgetId::new(value).unwrap()
}

fn key(key: Key) -> Event<'static> {
    Event::Key {
        chord: Chord {
            key,
            modifiers: Modifiers::default(),
        },
        state: KeyState::Press,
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

#[test]
fn checkbox_toggles_by_keyboard_and_click() {
    let mut checkbox = Checkbox::new(id(1), "Quebra de linha");
    assert!(checkbox.properties().focusable);
    assert_eq!(
        checkbox.properties().accessible_name,
        Some("Quebra de linha")
    );
    assert_eq!(
        action(checkbox.handle_event(key(Key::Char(' ')))),
        Some(ToggleAction::Toggled(true))
    );
    assert_eq!(
        action(checkbox.handle_event(key(Key::Enter))),
        Some(ToggleAction::Toggled(false))
    );
    let press = checkbox.handle_event(pointer(PointerAction::Press(PointerButton::Left), 1.0, 0.5));
    assert_eq!(action(press), None);
    assert!(checkbox.state().pressed);
    assert_eq!(
        action(checkbox.handle_event(pointer(
            PointerAction::Release(PointerButton::Left),
            1.0,
            0.5
        ))),
        Some(ToggleAction::Toggled(true))
    );
    assert!(checkbox.is_on() && !checkbox.state().pressed);
}

#[test]
fn release_outside_the_known_size_cancels_the_click() {
    let mut switch = Switch::new(id(2), "Modo escuro");
    switch.interaction_mut().set_size(10.0, 1.0);
    let _ = switch.handle_event(pointer(PointerAction::Press(PointerButton::Left), 2.0, 0.5));
    let response = switch.handle_event(pointer(
        PointerAction::Release(PointerButton::Left),
        12.0,
        0.5,
    ));
    assert_eq!(action(response), None);
    assert!(!switch.is_on());
    // Soltura sem pressionamento anterior não ativa.
    let response = switch.handle_event(pointer(
        PointerAction::Release(PointerButton::Left),
        2.0,
        0.5,
    ));
    assert_eq!(response, EventResponse::Ignored);
}

#[test]
fn disabled_controls_ignore_input_but_track_focus() {
    let mut checkbox = Checkbox::new(id(3), "Bloqueado");
    checkbox.interaction_mut().set_enabled(false);
    assert!(!checkbox.properties().enabled);
    assert_eq!(
        checkbox.handle_event(key(Key::Enter)),
        EventResponse::Ignored
    );
    assert!(matches!(
        checkbox.handle_event(Event::FocusChanged(true)),
        EventResponse::Handled { .. }
    ));
    assert!(checkbox.state().focused);
    let modified = Event::Key {
        chord: Chord {
            key: Key::Enter,
            modifiers: Modifiers {
                control: true,
                ..Modifiers::default()
            },
        },
        state: KeyState::Press,
    };
    checkbox.interaction_mut().set_enabled(true);
    assert_eq!(checkbox.handle_event(modified), EventResponse::Ignored);
}

#[test]
fn radio_group_selects_with_arrows_and_clicks() {
    let options = vec![
        "Pequeno".to_owned(),
        "Médio".to_owned(),
        "Grande".to_owned(),
    ];
    let mut radio = RadioGroup::new(id(4), "Tamanho", options);
    assert_eq!(radio.selected(), None);
    assert_eq!(
        action(radio.handle_event(key(Key::Down))),
        Some(RadioAction::Selected(1))
    );
    assert_eq!(
        action(radio.handle_event(key(Key::End))),
        Some(RadioAction::Selected(2))
    );
    assert_eq!(action(radio.handle_event(key(Key::Down))), None);
    radio.set_row_height(2.0);
    let _ = radio.handle_event(pointer(PointerAction::Press(PointerButton::Left), 0.0, 0.5));
    assert_eq!(
        action(radio.handle_event(pointer(
            PointerAction::Release(PointerButton::Left),
            0.0,
            1.5
        ))),
        Some(RadioAction::Selected(0))
    );
    radio.set_selected(Some(9));
    assert_eq!(radio.selected(), None);
    assert_eq!(radio.view().cursor, 0);
    let empty = RadioGroup::new(id(5), "Vazio", Vec::new());
    assert!(!empty.properties().focusable);
}

#[test]
fn ranges_snap_to_steps_and_limits() {
    assert!(Range::new(1.0, 1.0, 1.0).is_none());
    assert!(Range::new(0.0, 1.0, 0.0).is_none());
    assert!(Range::new(0.0, f64::INFINITY, 1.0).is_none());
    let range = Range::new(0.0, 1.0, 0.25).unwrap();
    assert_eq!(range.snap(0.3), 0.25);
    assert_eq!(range.snap(0.4), 0.5);
    assert_eq!(range.snap(-3.0), 0.0);
    assert_eq!(range.snap(f64::NAN), 0.0);
    assert_eq!(range.fraction(0.5), 0.5);
}

#[test]
fn slider_moves_by_keys_and_pointer() {
    let mut slider = Slider::new(id(6), "Volume", Range::new(0.0, 100.0, 5.0).unwrap());
    assert_eq!(
        action(slider.handle_event(key(Key::Right))),
        Some(SliderAction::Changed(5.0))
    );
    assert_eq!(
        action(slider.handle_event(key(Key::PageUp))),
        Some(SliderAction::Changed(55.0))
    );
    assert_eq!(
        action(slider.handle_event(key(Key::End))),
        Some(SliderAction::Changed(100.0))
    );
    assert_eq!(action(slider.handle_event(key(Key::Up))), None);
    slider.set_size(20.0, 1.0);
    assert_eq!(
        action(slider.handle_event(pointer(PointerAction::Press(PointerButton::Left), 5.0, 0.5))),
        Some(SliderAction::Changed(25.0))
    );
    assert_eq!(
        action(slider.handle_event(pointer(PointerAction::Move, 40.0, 0.5))),
        Some(SliderAction::Changed(100.0))
    );
    let _ = slider.handle_event(pointer(
        PointerAction::Release(PointerButton::Left),
        40.0,
        0.5,
    ));
    assert_eq!(
        slider.handle_event(pointer(PointerAction::Move, 0.0, 0.5)),
        EventResponse::Ignored
    );
    slider.set_value(42.0);
    assert_eq!(slider.value(), 40.0);
}

#[test]
fn number_input_edits_commits_and_cancels() {
    let mut input = NumberInput::new(
        id(7),
        "Tamanho da fonte",
        Range::new(6.0, 72.0, 0.5).unwrap(),
    );
    assert_eq!(input.view().text, "6.0");
    let _ = input.handle_event(Event::Text("1"));
    let _ = input.handle_event(Event::Text("4,5"));
    assert!(input.view().editing);
    assert_eq!(input.view().text, "14,5");
    assert_eq!(
        action(input.handle_event(key(Key::Enter))),
        Some(NumberAction::Changed(14.5))
    );
    assert_eq!(input.view().text, "14.5");
    assert_eq!(
        action(input.handle_event(key(Key::Up))),
        Some(NumberAction::Changed(15.0))
    );
    let _ = input.handle_event(Event::Text("999"));
    assert_eq!(
        action(input.handle_event(Event::FocusChanged(false))),
        Some(NumberAction::Changed(72.0))
    );
    let _ = input.handle_event(Event::Text("1"));
    let _ = input.handle_event(key(Key::Escape));
    assert_eq!(input.value(), 72.0);
    assert_eq!(input.view().text, "72.0");
    let _ = input.handle_event(Event::Text("-"));
    assert_eq!(action(input.handle_event(key(Key::Enter))), None);
    assert_eq!(input.view().text, "72.0");
    assert_eq!(
        input.handle_event(Event::Text("abc")),
        EventResponse::Ignored
    );
    let _ = input.handle_event(Event::Text("12"));
    let _ = input.handle_event(key(Key::Backspace));
    assert_eq!(input.view().text, "1");
}

#[test]
fn passive_components_expose_views_and_are_not_focusable() {
    let mut label = Label::new(id(8), "Pronto");
    label.set_text("Salvo");
    assert_eq!(label.view(), "Salvo");
    assert!(!label.properties().focusable);
    label.set_visible(false);
    assert!(!label.properties().visible);

    let badge = Badge::new(id(9), "3", Tone::Warning);
    assert_eq!(badge.view().tone, Tone::Warning);

    let mut progress = ProgressBar::new(id(10), "Indexando");
    assert_eq!(progress.view().fraction, None);
    progress.set_fraction(Some(1.5));
    assert_eq!(progress.fraction(), Some(1.0));
    progress.set_fraction(Some(f64::NAN));
    assert_eq!(progress.fraction(), None);

    let mut spinner = Spinner::new(id(11), "Carregando");
    assert!(spinner.tick());
    assert_eq!(spinner.view().frame, 1);
    spinner.set_active(false);
    assert!(!spinner.tick());
    assert_eq!(spinner.view().frame, 1);
    assert_eq!(
        spinner.handle_event(key(Key::Enter)),
        EventResponse::Ignored
    );

    let panel = Panel::new(id(12), Some("Projeto".into()));
    assert_eq!(panel.view().title, Some("Projeto"));
    assert_eq!(panel.properties().accessible_name, Some("Projeto"));
}
