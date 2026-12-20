use std::convert::Infallible;

use rats_widgets_core::{
    Chord, Event, EventResponse, Key, KeyState, LifecycleEvent, Modifiers, PointerAction,
    PointerButton, PointerEvent, Renderer, Widget, WidgetId, WidgetProperties, WidgetState,
    WidgetView,
};

struct Control {
    id: WidgetId,
    name: String,
    mounted: bool,
    state: WidgetState,
}

#[derive(Debug, PartialEq, Eq)]
enum Action {
    Activate,
}

impl Widget for Control {
    type Action = Action;
    type View<'a> = &'a str;

    fn id(&self) -> WidgetId {
        self.id
    }

    fn properties(&self) -> WidgetProperties<'_> {
        WidgetProperties {
            focusable: true,
            accessible_name: Some(&self.name),
            ..WidgetProperties::default()
        }
    }

    fn state(&self) -> WidgetState {
        self.state
    }

    fn on_lifecycle(&mut self, event: LifecycleEvent) {
        self.mounted = event == LifecycleEvent::Mount;
    }

    fn handle_event(&mut self, event: Event<'_>) -> EventResponse<Self::Action> {
        if !self.mounted {
            return EventResponse::Ignored;
        }
        match event {
            Event::FocusChanged(focused) => {
                self.state.focused = focused;
                EventResponse::Handled {
                    action: None,
                    redraw: true,
                }
            }
            Event::Key {
                chord: Chord {
                    key: Key::Enter, ..
                },
                state: KeyState::Press,
            }
            | Event::Pointer(PointerEvent {
                action: PointerAction::Press(PointerButton::Left),
                ..
            }) if self.state.focused => EventResponse::Handled {
                action: Some(Action::Activate),
                redraw: false,
            },
            _ => EventResponse::Ignored,
        }
    }

    fn view(&self) -> Self::View<'_> {
        &self.name
    }
}

#[derive(Default)]
struct RecordingRenderer {
    rendered: Option<(WidgetId, String, WidgetState)>,
}

impl Renderer<&str> for RecordingRenderer {
    type Error = Infallible;

    fn render(&mut self, view: WidgetView<'_, &str>) -> Result<(), Self::Error> {
        self.rendered = Some((view.id, view.content.to_owned(), view.state));
        Ok(())
    }
}

#[test]
fn a_backend_free_widget_can_receive_an_event_emit_an_action_and_render() {
    let id = WidgetId::new(1).unwrap();
    let mut control = Control {
        id,
        name: "Salvar".into(),
        mounted: false,
        state: WidgetState::default(),
    };
    let enter = Event::Key {
        chord: rats_input::Chord {
            key: Key::Enter,
            modifiers: Modifiers::default(),
        },
        state: KeyState::Press,
    };

    assert_eq!(control.handle_event(enter), EventResponse::Ignored);
    control.on_lifecycle(LifecycleEvent::Mount);
    assert_eq!(
        control.handle_event(Event::FocusChanged(true)),
        EventResponse::Handled {
            action: None,
            redraw: true,
        }
    );
    let activation = EventResponse::Handled {
        action: Some(Action::Activate),
        redraw: false,
    };
    assert_eq!(control.handle_event(enter), activation);

    let click = Event::Pointer(PointerEvent {
        x: 0.25,
        y: 1.5,
        action: PointerAction::Press(PointerButton::Left),
        modifiers: Modifiers::default(),
    });
    assert_eq!(control.handle_event(click), activation);
    assert_eq!(
        control.handle_event(Event::Composition {
            text: "á",
            cursor: Some((0, 2)),
        }),
        EventResponse::Ignored
    );

    let view = control.render_view();
    assert_eq!(view.properties.accessible_name, Some("Salvar"));
    assert!(view.properties.focusable);
    let mut renderer = RecordingRenderer::default();
    renderer.render(view).unwrap();
    assert_eq!(
        renderer.rendered,
        Some((id, "Salvar".into(), control.state))
    );

    control.on_lifecycle(LifecycleEvent::Unmount);
    assert_eq!(control.handle_event(enter), EventResponse::Ignored);
}

#[test]
fn identifiers_and_default_properties_are_explicit() {
    assert_eq!(WidgetId::new(0), None);
    assert_eq!(WidgetId::new(u64::MAX).unwrap().get(), u64::MAX);
    assert_ne!(WidgetId::new(1), WidgetId::new(2));

    let properties = WidgetProperties::default();
    assert!(properties.visible);
    assert!(properties.enabled);
    assert!(!properties.focusable);
    assert!(properties.accessible_name.is_none());
    assert_eq!(
        WidgetState::default(),
        WidgetState {
            focused: false,
            hovered: false,
            pressed: false,
        }
    );
}
