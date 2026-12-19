//! Integração do backend TUI com o ciclo do rats-runtime.

use std::{cell::RefCell, num::NonZeroUsize, time::Duration};

use ratatui::{Frame, Terminal, backend::TestBackend, layout::Rect};
use rats_core::{AppInfo, Application, Update};
use rats_input::{Button, Chord, Event as InputEvent, Key, KeyState, Modifiers, Mouse};
use rats_runtime::{Event, Runtime, View};
use rats_theme::Theme;
use rats_widgets_core::theme::{Token, WidgetTheme};
use rats_widgets_core::{
    Event as CoreEvent, EventContext, EventHost, EventResponse, EventRouter, PointerAction,
    Renderer, Widget, WidgetId, WidgetNode, WidgetProperties, WidgetState,
};
use rats_widgets_tui::{
    CellInput, HitRegions, TextRenderer,
    theme::{to_tui_color, widget_theme},
};

struct Toggle {
    id: WidgetId,
    label: &'static str,
    state: WidgetState,
    on: bool,
}

impl Widget for Toggle {
    type Action = WidgetId;
    type View<'a> = String;

    fn id(&self) -> WidgetId {
        self.id
    }

    fn properties(&self) -> WidgetProperties<'_> {
        WidgetProperties {
            focusable: true,
            accessible_name: Some(self.label),
            ..WidgetProperties::default()
        }
    }

    fn state(&self) -> WidgetState {
        self.state
    }

    fn handle_event(&mut self, event: CoreEvent<'_>) -> EventResponse<WidgetId> {
        let activate = match event {
            CoreEvent::FocusChanged(focused) => {
                self.state.focused = focused;
                return EventResponse::Handled {
                    action: None,
                    redraw: true,
                };
            }
            CoreEvent::Key { chord, state } => chord.key == Key::Enter && state == KeyState::Press,
            CoreEvent::Pointer(pointer) => {
                matches!(pointer.action, PointerAction::Release(Button::Left))
            }
            _ => false,
        };
        if !activate {
            return EventResponse::Ignored;
        }
        self.on = !self.on;
        EventResponse::Handled {
            action: Some(self.id),
            redraw: true,
        }
    }

    fn view(&self) -> String {
        format!("{} {}", if self.on { "[x]" } else { "[ ]" }, self.label)
    }
}

struct Widgets {
    toggles: Vec<Toggle>,
    order: Vec<WidgetId>,
    regions: RefCell<HitRegions>,
}

impl EventHost for Widgets {
    type Action = WidgetId;

    fn node(&self, widget: WidgetId) -> Option<WidgetNode<'_>> {
        let toggle = self.toggles.iter().find(|toggle| toggle.id == widget)?;
        Some(WidgetNode {
            parent: None,
            properties: toggle.properties(),
        })
    }

    fn focus_order(&self) -> &[WidgetId] {
        &self.order
    }

    fn hit_test(&self, x: f64, y: f64) -> Option<WidgetId> {
        self.regions.borrow().hit_test(x, y)
    }

    fn to_local(&self, widget: WidgetId, x: f64, y: f64) -> Option<(f64, f64)> {
        self.regions.borrow().to_local(widget, x, y)
    }

    fn handle_event(
        &mut self,
        widget: WidgetId,
        event: CoreEvent<'_>,
        context: &mut EventContext,
    ) -> EventResponse<WidgetId> {
        let toggle = self.toggles.iter_mut().find(|toggle| toggle.id == widget);
        match toggle {
            Some(toggle) => toggle.handle_routed_event(event, context),
            None => EventResponse::Ignored,
        }
    }
}

struct App {
    widgets: Widgets,
    router: EventRouter,
    input: CellInput,
    theme: WidgetTheme,
    activated: Vec<WidgetId>,
}

impl Application for App {
    type Event = Event<()>;

    fn info(&self) -> AppInfo {
        AppInfo {
            id: "rats-widgets-runtime-test",
            name: "Teste",
            version: "0",
        }
    }

    fn update(&mut self, event: Self::Event) -> Update {
        let Event::Input(input) = event else {
            return Update::Idle;
        };
        if input == InputEvent::Close {
            return Update::Exit;
        }
        let Some(core_event) = self.input.translate(&input) else {
            return Update::Idle;
        };
        let result = self.router.route(&mut self.widgets, core_event);
        self.activated
            .extend(result.actions.into_iter().map(|routed| routed.action));
        if result.redraw {
            Update::Draw
        } else {
            Update::Idle
        }
    }
}

impl View<()> for App {
    fn draw(&self, frame: &mut Frame<'_>) {
        let screen = frame.area();
        let mut regions = self.widgets.regions.borrow_mut();
        regions.clear();
        for (row, toggle) in self.widgets.toggles.iter().enumerate() {
            let area = Rect::new(0, row as u16, screen.width, 1);
            regions.push(toggle.id, area, screen);
            TextRenderer::new(frame.buffer_mut(), area, &self.theme)
                .class("button")
                .render(toggle.render_view())
                .unwrap();
        }
    }
}

fn id(value: u64) -> WidgetId {
    WidgetId::new(value).unwrap()
}

fn press(key: Key, modifiers: Modifiers) -> InputEvent {
    InputEvent::Key(Chord { key, modifiers }, KeyState::Press)
}

fn app() -> App {
    let toggles = vec![
        Toggle {
            id: id(1),
            label: "Wrap",
            state: WidgetState::default(),
            on: false,
        },
        Toggle {
            id: id(2),
            label: "Mapa",
            state: WidgetState::default(),
            on: false,
        },
    ];
    App {
        widgets: Widgets {
            toggles,
            order: vec![id(1), id(2)],
            regions: RefCell::new(HitRegions::default()),
        },
        router: EventRouter::default(),
        input: CellInput::default(),
        theme: widget_theme(&Theme::original()),
        activated: Vec::new(),
    }
}

#[test]
fn keyboard_focus_and_mouse_reach_widgets_through_the_runtime() {
    let (mut runtime, _sender) = Runtime::new(app(), Duration::from_secs(1), NonZeroUsize::MIN);
    let mut terminal = Terminal::new(TestBackend::new(12, 2)).unwrap();
    runtime.draw(&mut terminal).unwrap();
    assert_eq!(terminal.backend().buffer()[(0, 0)].symbol(), "[");

    runtime.dispatch(Event::Input(press(Key::Tab, Modifiers::default())));
    runtime.dispatch(Event::Input(press(Key::Enter, Modifiers::default())));
    assert!(runtime.needs_draw());
    runtime.draw(&mut terminal).unwrap();
    let theme = widget_theme(&Theme::original());
    let buffer = terminal.backend().buffer().clone();
    assert_eq!(buffer[(1, 0)].symbol(), "x");
    assert_eq!(
        buffer[(1, 0)].fg,
        to_tui_color(theme.palette.color(Token::Focus))
    );
    assert_eq!(
        buffer[(1, 1)].fg,
        to_tui_color(theme.palette.color(Token::PrimaryAction))
    );

    for action in [Mouse::Press(Button::Left), Mouse::Release(Button::Left)] {
        runtime.dispatch(Event::Input(InputEvent::Mouse {
            action,
            column: 3,
            row: 1,
            modifiers: Modifiers::default(),
        }));
    }
    runtime.draw(&mut terminal).unwrap();
    assert_eq!(terminal.backend().buffer()[(1, 1)].symbol(), "x");

    runtime.dispatch(Event::Input(InputEvent::Resize {
        columns: 20,
        rows: 4,
    }));
    runtime.dispatch(Event::Input(InputEvent::Close));
    assert!(runtime.exiting());
}

#[test]
fn routed_actions_identify_the_widget() {
    let mut app = app();
    let shift = Modifiers {
        shift: true,
        ..Modifiers::default()
    };
    for event in [
        press(Key::Tab, Modifiers::default()),
        press(Key::Tab, Modifiers::default()),
        press(Key::Enter, Modifiers::default()),
        press(Key::Tab, shift),
        press(Key::Enter, Modifiers::default()),
    ] {
        app.update(Event::Input(event));
    }
    assert_eq!(app.activated, [id(2), id(1)]);
}
