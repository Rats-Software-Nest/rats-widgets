use rats_widgets_core::{
    Chord, Event, EventContext, EventHost, EventResponse, EventRouter, Key, KeyState, Modifiers,
    PointerAction, PointerButton, PointerCapture, PointerEvent, RoutedAction, WidgetId, WidgetNode,
    WidgetProperties,
};

const ROOT: WidgetId = id(1);
const FIRST: WidgetId = id(2);
const CHILD: WidgetId = id(3);
const SECOND: WidgetId = id(4);

const fn id(value: u64) -> WidgetId {
    WidgetId::new(value).unwrap()
}

#[derive(Debug, PartialEq, Eq)]
enum Action {
    Focused,
    Activate,
    Text(String),
    Paste(String),
    Composition(String, Option<(usize, usize)>),
    CancelDrag,
}

struct Host {
    nodes: [Option<WidgetNode<'static>>; 4],
    order: Vec<WidgetId>,
    events: Vec<(WidgetId, Event<'static>)>,
    hit: Option<WidgetId>,
    unprojectable: Option<WidgetId>,
    ignore_press: bool,
    release_on_move: Option<WidgetId>,
}

impl Host {
    fn new() -> Self {
        let node = |parent, focusable| {
            Some(WidgetNode {
                parent,
                properties: WidgetProperties {
                    focusable,
                    ..WidgetProperties::default()
                },
            })
        };
        Self {
            nodes: [
                node(None, false),
                node(Some(ROOT), true),
                node(Some(FIRST), false),
                node(Some(ROOT), true),
            ],
            order: vec![FIRST, CHILD, SECOND],
            events: Vec::new(),
            hit: Some(CHILD),
            unprojectable: None,
            ignore_press: false,
            release_on_move: None,
        }
    }

    fn node_mut(&mut self, widget: WidgetId) -> &mut WidgetNode<'static> {
        self.nodes[widget.get() as usize - 1].as_mut().unwrap()
    }
}

impl EventHost for Host {
    type Action = Action;

    fn node(&self, widget: WidgetId) -> Option<WidgetNode<'_>> {
        self.nodes.get(widget.get() as usize - 1).copied().flatten()
    }

    fn focus_order(&self) -> &[WidgetId] {
        &self.order
    }

    fn hit_test(&self, _x: f64, _y: f64) -> Option<WidgetId> {
        self.hit
    }

    fn to_local(&self, widget: WidgetId, x: f64, y: f64) -> Option<(f64, f64)> {
        (self.unprojectable != Some(widget)).then(|| (x - widget.get() as f64, y - 2.0))
    }

    fn handle_event(
        &mut self,
        widget: WidgetId,
        event: Event<'_>,
        context: &mut EventContext,
    ) -> EventResponse<Action> {
        let action = match event {
            Event::Text(text) if widget == ROOT => Some(Action::Text(text.to_owned())),
            Event::Paste(text) if widget == ROOT => Some(Action::Paste(text.to_owned())),
            Event::Composition { text, cursor } if widget == ROOT => {
                Some(Action::Composition(text.to_owned(), cursor))
            }
            Event::Text(_) | Event::Paste(_) | Event::Composition { .. } => {
                return EventResponse::Ignored;
            }
            _ => {
                self.events.push((widget, event_without_text(event)));
                match event {
                    Event::FocusChanged(true) => Some(Action::Focused),
                    Event::PointerCaptureLost(_) => Some(Action::CancelDrag),
                    Event::Pointer(PointerEvent {
                        action: PointerAction::Press(_),
                        ..
                    }) if widget == FIRST => {
                        context.capture_pointer();
                        if self.ignore_press {
                            return EventResponse::Ignored;
                        }
                        Some(Action::Activate)
                    }
                    Event::Pointer(PointerEvent {
                        action: PointerAction::Move,
                        ..
                    }) if self.release_on_move == Some(widget) => {
                        context.release_pointer();
                        None
                    }
                    Event::Key {
                        chord:
                            Chord {
                                key: Key::Enter, ..
                            },
                        state: KeyState::Press,
                    } if widget == FIRST => Some(Action::Activate),
                    _ => return EventResponse::Ignored,
                }
            }
        };
        EventResponse::Handled {
            action,
            redraw: false,
        }
    }
}

fn event_without_text(event: Event<'_>) -> Event<'static> {
    match event {
        Event::Key { chord, state } => Event::Key { chord, state },
        Event::FocusChanged(focused) => Event::FocusChanged(focused),
        Event::Pointer(pointer) => Event::Pointer(pointer),
        Event::PointerCaptureLost(button) => Event::PointerCaptureLost(button),
        _ => unreachable!(),
    }
}

fn pointer(x: f64, y: f64, action: PointerAction) -> Event<'static> {
    Event::Pointer(PointerEvent {
        x,
        y,
        action,
        modifiers: Modifiers::default(),
    })
}

fn key(key: Key, state: KeyState, modifiers: Modifiers) -> Event<'static> {
    Event::Key {
        chord: Chord { key, modifiers },
        state,
    }
}

fn tab(reverse: bool) -> Event<'static> {
    key(
        Key::Tab,
        KeyState::Press,
        Modifiers {
            shift: reverse,
            ..Modifiers::default()
        },
    )
}

fn action(widget: WidgetId, action: Action) -> RoutedAction<Action> {
    RoutedAction { widget, action }
}

fn left_press() -> Event<'static> {
    pointer(10.5, 6.0, PointerAction::Press(PointerButton::Left))
}

#[test]
fn primary_press_focuses_an_ancestor_and_projects_pointer_at_each_recipient() {
    let (mut router, mut host) = (EventRouter::default(), Host::new());
    let _ = router.focus(&mut host, Some(SECOND));
    host.events.clear();

    let result = router.route(&mut host, left_press());
    let press = PointerAction::Press(PointerButton::Left);
    assert_eq!(
        host.events,
        [
            (SECOND, Event::FocusChanged(false)),
            (FIRST, Event::FocusChanged(true)),
            (CHILD, pointer(7.5, 4.0, press)),
            (FIRST, pointer(8.5, 4.0, press)),
        ]
    );
    assert_eq!(router.focused(), Some(FIRST));
    assert!(result.consumed && result.redraw);
    assert_eq!(
        result.actions,
        [
            action(FIRST, Action::Focused),
            action(FIRST, Action::Activate)
        ]
    );
    assert_eq!(
        router.pointer_capture(),
        Some(PointerCapture {
            widget: FIRST,
            button: PointerButton::Left
        })
    );
}

#[test]
fn tab_wraps_skips_inactive_paths_and_preserves_modified_keys() {
    let (mut router, mut host) = (EventRouter::default(), Host::new());
    host.node_mut(CHILD).properties.focusable = true;
    host.node_mut(FIRST).properties.enabled = false;
    assert!(router.route(&mut host, tab(true)).consumed);
    assert!(router.route(&mut host, tab(false)).consumed);
    assert_eq!(host.events, [(SECOND, Event::FocusChanged(true))]);

    host.node_mut(FIRST).properties.enabled = true;
    host.node_mut(CHILD).properties.visible = false;
    assert!(router.route(&mut host, tab(false)).consumed);
    assert_eq!(router.focused(), Some(FIRST));
    assert!(router.route(&mut host, tab(true)).consumed);
    assert_eq!(router.focused(), Some(SECOND));
    assert_eq!(
        host.events[1..],
        [
            (SECOND, Event::FocusChanged(false)),
            (FIRST, Event::FocusChanged(true)),
            (FIRST, Event::FocusChanged(false)),
            (SECOND, Event::FocusChanged(true)),
        ]
    );

    for event in [
        key(
            Key::Tab,
            KeyState::Press,
            Modifiers {
                control: true,
                ..Modifiers::default()
            },
        ),
        key(Key::Tab, KeyState::Release, Modifiers::default()),
    ] {
        assert!(!router.route(&mut host, event).consumed);
        assert_eq!(router.focused(), Some(SECOND));
        assert_eq!(
            host.events[host.events.len() - 2..],
            [(SECOND, event), (ROOT, event)]
        );
    }
    assert!(
        router
            .route(
                &mut host,
                key(Key::Tab, KeyState::Repeat, Modifiers::default())
            )
            .consumed
    );
    assert_eq!(router.focused(), Some(FIRST));
}

#[test]
fn keys_activate_the_focused_widget_and_text_events_bubble_to_its_parent() {
    let (mut router, mut host) = (EventRouter::default(), Host::new());
    let enter = key(Key::Enter, KeyState::Press, Modifiers::default());
    assert!(!router.route(&mut host, enter).consumed);
    let _ = router.focus(&mut host, Some(FIRST));
    let _ = router.focus(&mut host, Some(CHILD));
    assert_eq!(router.focused(), Some(FIRST));
    host.events.clear();

    let result = router.route(&mut host, enter);
    assert!(result.consumed);
    assert_eq!(result.actions, [action(FIRST, Action::Activate)]);
    assert_eq!(host.events, [(FIRST, enter)]);
    let text = String::from("ação");
    let result = router.route(&mut host, Event::Text(&text));
    assert!(result.consumed);
    assert_eq!(result.actions, [action(ROOT, Action::Text(text.clone()))]);
    let result = router.route(&mut host, Event::Paste(&text));
    assert!(result.consumed);
    assert_eq!(result.actions, [action(ROOT, Action::Paste(text.clone()))]);
    let cursor = Some((1, 3));
    let result = router.route(
        &mut host,
        Event::Composition {
            text: &text,
            cursor,
        },
    );
    assert!(result.consumed);
    assert_eq!(
        result.actions,
        [action(ROOT, Action::Composition(text, cursor))]
    );
}

#[test]
fn capture_routes_outside_the_hit_and_lasts_until_the_initiating_button_is_released() {
    let (mut router, mut host) = (EventRouter::default(), Host::new());
    assert!(router.route(&mut host, left_press()).consumed);
    host.hit = Some(SECOND);
    host.events.clear();

    for action in [
        PointerAction::Move,
        PointerAction::Release(PointerButton::Right),
    ] {
        assert!(
            !router
                .route(&mut host, pointer(-20.0, 1.0, action))
                .consumed
        );
        assert_eq!(router.pointer_capture().unwrap().widget, FIRST);
        assert_eq!(
            host.events,
            [
                (FIRST, pointer(-22.0, -1.0, action)),
                (ROOT, pointer(-21.0, -1.0, action)),
            ]
        );
        host.events.clear();
    }

    let release = PointerAction::Release(PointerButton::Left);
    assert!(
        !router
            .route(&mut host, pointer(-20.0, 1.0, release))
            .consumed
    );
    assert_eq!(router.pointer_capture(), None);
    assert_eq!(
        host.events,
        [
            (FIRST, pointer(-22.0, -1.0, release)),
            (ROOT, pointer(-21.0, -1.0, release)),
        ]
    );
    host.events.clear();
    let _ = router.route(&mut host, pointer(20.0, 7.0, PointerAction::Move));
    assert_eq!(
        host.events[0],
        (SECOND, pointer(16.0, 5.0, PointerAction::Move))
    );
}

#[test]
fn only_handled_presses_capture_and_only_the_owner_can_release_early() {
    let (mut router, mut host) = (EventRouter::default(), Host::new());
    host.ignore_press = true;
    let result = router.route(&mut host, left_press());
    assert!(!result.consumed);
    assert_eq!(result.actions, [action(FIRST, Action::Focused)]);
    assert_eq!(router.pointer_capture(), None);

    host.ignore_press = false;
    let _ = router.route(&mut host, left_press());
    host.release_on_move = Some(ROOT);
    let move_pointer = pointer(10.5, 6.0, PointerAction::Move);
    assert!(router.route(&mut host, move_pointer).consumed);
    assert_eq!(router.pointer_capture().unwrap().widget, FIRST);

    host.release_on_move = Some(FIRST);
    let result = router.route(&mut host, move_pointer);
    assert!(result.consumed && result.redraw);
    assert_eq!(result.actions, [action(FIRST, Action::CancelDrag)]);
    assert_eq!(router.pointer_capture(), None);
}

#[test]
fn capture_and_focus_are_invalidated_when_an_ancestor_is_hidden_or_removed() {
    let (mut router, mut host) = (EventRouter::default(), Host::new());
    let _ = router.route(&mut host, left_press());
    host.events.clear();
    host.node_mut(ROOT).properties.visible = false;

    let result = router.route(&mut host, left_press());
    assert!(!result.consumed && result.redraw);
    assert_eq!(result.actions, [action(FIRST, Action::CancelDrag)]);
    assert_eq!(router.focused(), None);
    assert_eq!(router.pointer_capture(), None);
    assert_eq!(
        host.events,
        [
            (FIRST, Event::PointerCaptureLost(PointerButton::Left)),
            (FIRST, Event::FocusChanged(false)),
        ]
    );

    host.node_mut(ROOT).properties.visible = true;
    let _ = router.route(&mut host, left_press());
    host.events.clear();
    host.nodes[FIRST.get() as usize - 1] = None;
    assert!(router.refresh(&mut host).redraw);
    assert_eq!(router.focused(), None);
    assert_eq!(router.pointer_capture(), None);
    assert!(host.events.is_empty());
}

#[test]
fn unprojectable_capture_falls_back_to_hit_testing_and_window_blur_clears_state() {
    let (mut router, mut host) = (EventRouter::default(), Host::new());
    let _ = router.route(&mut host, left_press());
    host.events.clear();
    host.unprojectable = Some(FIRST);
    host.hit = Some(SECOND);

    let result = router.route(&mut host, pointer(20.0, 7.0, PointerAction::Move));
    assert_eq!(result.actions, [action(FIRST, Action::CancelDrag)]);
    assert_eq!(
        host.events,
        [
            (FIRST, Event::PointerCaptureLost(PointerButton::Left)),
            (SECOND, pointer(16.0, 5.0, PointerAction::Move)),
            (ROOT, pointer(19.0, 5.0, PointerAction::Move)),
        ]
    );
    assert_eq!(router.focused(), Some(FIRST));
    assert_eq!(router.pointer_capture(), None);

    host.unprojectable = None;
    host.hit = Some(CHILD);
    let _ = router.route(&mut host, left_press());
    host.events.clear();
    let result = router.route(&mut host, Event::FocusChanged(false));
    assert!(!result.consumed && result.redraw);
    assert_eq!(router.focused(), None);
    assert_eq!(router.pointer_capture(), None);
    assert_eq!(
        host.events,
        [
            (FIRST, Event::PointerCaptureLost(PointerButton::Left)),
            (FIRST, Event::FocusChanged(false)),
        ]
    );
}

#[test]
fn invalid_parent_cycles_do_not_receive_input() {
    let (mut router, mut host) = (EventRouter::default(), Host::new());
    host.node_mut(FIRST).parent = Some(CHILD);
    host.order = vec![FIRST, CHILD];
    let _ = router.focus(&mut host, Some(FIRST));
    assert!(!router.route(&mut host, tab(false)).consumed);
    assert!(!router.route(&mut host, left_press()).consumed);
    assert_eq!(router.focused(), None);
    assert!(host.events.is_empty());
}

#[test]
fn backend_capture_loss_only_cancels_the_matching_button() {
    let (mut router, mut host) = (EventRouter::default(), Host::new());
    let _ = router.route(&mut host, left_press());
    host.events.clear();

    let result = router.route(&mut host, Event::PointerCaptureLost(PointerButton::Right));
    assert!(!result.redraw);
    assert!(host.events.is_empty());
    assert!(router.pointer_capture().is_some());

    let result = router.route(&mut host, Event::PointerCaptureLost(PointerButton::Left));
    assert!(result.redraw);
    assert_eq!(
        host.events,
        [(FIRST, Event::PointerCaptureLost(PointerButton::Left))]
    );
    assert_eq!(router.pointer_capture(), None);
    assert_eq!(router.focused(), Some(FIRST));
}
