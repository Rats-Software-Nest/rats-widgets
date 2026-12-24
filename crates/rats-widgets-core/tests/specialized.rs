use rats_widgets_core::{
    Chord, Event, EventResponse, Key, KeyState, Modifiers, PointerAction, PointerButton,
    PointerEvent, Widget, WidgetId,
    components::{
        CommandAction, CommandInput, Inspector, InspectorAction, OutputAction, OutputBuffer,
        Property, ResultAction, ResultItem, ResultList, Tone,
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

fn press(x: f64, y: f64) -> Event<'static> {
    Event::Pointer(PointerEvent {
        x,
        y,
        action: PointerAction::Press(PointerButton::Left),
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
fn command_input_recalls_history_and_accepts_suggestion() {
    let mut command = CommandInput::new(id(1), "Comando", "› ");
    command.set_history(vec!["build".into(), "test".into()]);
    let _ = command.handle_event(Event::Text("ru"));
    assert_eq!(
        action(command.handle_event(key(Key::Up))),
        Some(CommandAction::Changed)
    );
    assert_eq!(command.text(), "test");
    let _ = command.handle_event(key(Key::Up));
    let _ = command.handle_event(key(Key::Up));
    assert_eq!(command.text(), "build");
    let _ = command.handle_event(key(Key::Down));
    let _ = command.handle_event(key(Key::Down));
    assert_eq!(command.text(), "ru");
    command.set_suggestion(Some("run --release".into()));
    assert_eq!(command.view().ghost, Some("n --release"));
    let _ = command.handle_event(key(Key::Right));
    assert_eq!(command.text(), "run --release");
    assert_eq!(
        action(command.handle_event(key(Key::Enter))),
        Some(CommandAction::Submitted("run --release".into()))
    );
    assert_eq!(command.text(), "");
    assert_eq!(command.history().last().unwrap(), "run --release");
    let _ = command.handle_event(key(Key::Up));
    let _ = command.handle_event(key(Key::Enter));
    assert_eq!(command.history().len(), 3);
    let _ = command.handle_event(Event::Text("x"));
    assert_eq!(
        action(command.handle_event(key(Key::Escape))),
        Some(CommandAction::Changed)
    );
    command.set_history_limit(2);
    assert_eq!(
        command.history(),
        &["test".to_owned(), "run --release".to_owned()]
    );
}

#[test]
fn result_list_merges_matches_and_activates() {
    let item = ResultItem::new("rats-widgets").with_matches(vec![(5, 8), (0, 2), (1, 4), (9, 99)]);
    assert_eq!(item.matches, vec![(0, 4), (5, 8)]);
    let mut results = ResultList::new(id(2), "Resultados");
    assert!(!results.properties().focusable);
    results.set_items(vec![
        ResultItem::new("Abrir arquivo").with_hint("Ctrl+O"),
        ResultItem::new("Abrir pasta").with_detail("~/rats"),
    ]);
    assert_eq!(
        action(results.handle_event(key(Key::Down))),
        Some(ResultAction::CursorMoved(1))
    );
    assert_eq!(
        action(results.handle_event(key(Key::Enter))),
        Some(ResultAction::Activated(1))
    );
    assert_eq!(
        action(results.handle_event(press(2.0, 0.4))),
        Some(ResultAction::Activated(0))
    );
    assert_eq!(action(results.handle_event(press(2.0, 4.0))), None);
    results.set_items(Vec::new());
    assert!(matches!(
        results.handle_event(key(Key::Down)),
        EventResponse::Ignored
    ));
}

#[test]
fn inspector_skips_sections_and_edits_values() {
    let mut inspector = Inspector::new(
        id(3),
        "Propriedades",
        vec![
            Property::section("Geral"),
            Property::new("Nome", "lib.rs").editable(),
            Property::new("Tamanho", "4 KB"),
            Property::section("Git"),
            Property::new("Ramo", "develop").editable(),
        ],
    );
    assert_eq!(inspector.cursor(), 1);
    let _ = inspector.handle_event(key(Key::Down));
    assert_eq!(
        action(inspector.handle_event(key(Key::Down))),
        Some(InspectorAction::CursorMoved(4))
    );
    let _ = inspector.handle_event(key(Key::Up));
    assert_eq!(inspector.cursor(), 2);
    assert_eq!(
        action(inspector.handle_event(key(Key::Enter))),
        Some(InspectorAction::Activated(2))
    );
    let _ = inspector.handle_event(key(Key::Home));
    assert_eq!(inspector.cursor(), 1);
    let _ = inspector.handle_event(key(Key::Enter));
    assert!(inspector.is_editing());
    let _ = inspector.handle_event(key(Key::Backspace));
    let _ = inspector.handle_event(key(Key::Backspace));
    let _ = inspector.handle_event(Event::Text("md"));
    assert_eq!(
        action(inspector.handle_event(key(Key::Enter))),
        Some(InspectorAction::Edited(1))
    );
    assert_eq!(inspector.properties()[1].value, "lib.md");
    let _ = inspector.handle_event(key(Key::Function(2)));
    let _ = inspector.handle_event(Event::Text("!"));
    let _ = inspector.handle_event(key(Key::Escape));
    assert_eq!(inspector.properties()[1].value, "lib.md");
}

#[test]
fn output_buffer_follows_appends_and_trims() {
    let mut output = OutputBuffer::new(id(4), "Saída");
    output.set_height(3.0);
    output.append("compilando", Tone::Neutral);
    output.append(" rats\nok\n", Tone::Neutral);
    assert_eq!(output.lines().len(), 2);
    assert_eq!(output.lines()[0].text, "compilando rats");
    output.append("a\nb\nc\r\nerro\n", Tone::Error);
    assert_eq!(output.lines().len(), 6);
    assert_eq!(output.view().offset, 3);
    assert_eq!(
        action(output.handle_event(key(Key::Up))),
        Some(OutputAction::FollowChanged(false))
    );
    output.append("mais\n", Tone::Neutral);
    assert_eq!(output.view().offset, 2);
    assert_eq!(output.lines()[4].text, "c");
    assert_eq!(output.lines()[5].tone, Tone::Error);
    assert_eq!(
        action(output.handle_event(key(Key::End))),
        Some(OutputAction::FollowChanged(true))
    );
    assert_eq!(output.view().offset, 4);
    output.set_limit(3);
    assert_eq!(output.lines()[0].text, "c");
    assert_eq!(output.view().offset, 0);
    output.clear();
    assert!(output.lines().is_empty() && output.is_following());
}
