use std::time::Duration;

use rats_widgets_core::{
    Chord, Event, EventContext, EventHost, EventResponse, Key, KeyState, Modifiers, PointerAction,
    PointerButton, PointerEvent, Widget, WidgetId, WidgetNode, WidgetProperties,
    components::{
        Anchor, Dialog, DialogAction, Dropdown, MenuAction, MenuItem, Modal, ModalStack,
        NotificationAction, Notifications, OverlayAction, Popover, Tone, Tooltip,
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

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
}

struct Host {
    parents: Vec<(WidgetId, Option<WidgetId>)>,
}

impl EventHost for Host {
    type Action = ();

    fn node(&self, widget: WidgetId) -> Option<WidgetNode<'_>> {
        self.parents
            .iter()
            .find(|(id, _)| *id == widget)
            .map(|(_, parent)| WidgetNode {
                parent: *parent,
                properties: WidgetProperties::default(),
            })
    }

    fn focus_order(&self) -> &[WidgetId] {
        &[]
    }

    fn handle_event(
        &mut self,
        _widget: WidgetId,
        _event: Event<'_>,
        _context: &mut EventContext,
    ) -> EventResponse<()> {
        EventResponse::Ignored
    }
}

#[test]
fn modal_stack_restricts_to_the_top_layer() {
    let host = Host {
        parents: vec![
            (id(1), None),
            (id(2), Some(id(1))),
            (id(10), None),
            (id(11), Some(id(10))),
            (id(20), None),
        ],
    };
    let mut stack = ModalStack::new();
    assert!(stack.allows(&host, id(2)));
    stack.push(id(10), Some(id(2)));
    assert!(stack.allows(&host, id(11)));
    assert!(!stack.allows(&host, id(2)));
    stack.push(id(20), Some(id(11)));
    assert!(!stack.allows(&host, id(11)));
    assert_eq!(stack.pop().unwrap().restore, Some(id(11)));
    assert_eq!(stack.remove(id(10)).unwrap().restore, Some(id(2)));
    assert!(stack.is_empty());
}

#[test]
fn dialog_moves_between_buttons_and_closes_on_choice() {
    let mut dialog = Dialog::new(
        id(1),
        "Salvar alterações?",
        "O arquivo foi modificado.",
        strings(&["Salvar", "Descartar", "Cancelar"]),
    );
    assert!(!dialog.properties().visible);
    assert!(matches!(
        dialog.handle_event(key(Key::Enter)),
        EventResponse::Ignored
    ));
    dialog.set_cancel(Some(2));
    dialog.open();
    let _ = dialog.handle_event(key(Key::Right));
    assert_eq!(
        action(dialog.handle_event(key(Key::Enter))),
        Some(DialogAction::Chosen(1))
    );
    assert!(!dialog.is_open());
    dialog.open();
    assert_eq!(dialog.view().cursor, 0);
    assert_eq!(action(dialog.handle_event(Event::Text("x"))), None);
    assert_eq!(
        action(dialog.handle_event(key(Key::Escape))),
        Some(DialogAction::Chosen(2))
    );
    dialog.set_cancel(None);
    dialog.open();
    dialog.set_button_row(2.0, 5.0, 1.0, vec![10.0, 13.0, 12.0], 2.0);
    assert_eq!(action(dialog.handle_event(press(3.0, 4.0))), None);
    assert_eq!(
        action(dialog.handle_event(press(15.0, 5.5))),
        Some(DialogAction::Chosen(1))
    );
    dialog.open();
    assert_eq!(
        action(dialog.handle_event(key(Key::Escape))),
        Some(DialogAction::Dismissed)
    );
}

#[test]
fn modal_and_popover_handle_escape() {
    let mut modal = Modal::new(id(2), Some("Preferências".into()));
    assert!(matches!(
        modal.handle_event(key(Key::Escape)),
        EventResponse::Ignored
    ));
    modal.set_open(true);
    assert_eq!(
        action(modal.handle_event(key(Key::Escape))),
        Some(OverlayAction::CloseRequested)
    );
    assert!(modal.is_open());
    modal.set_dismissible(false);
    assert!(matches!(
        modal.handle_event(key(Key::Escape)),
        EventResponse::Ignored
    ));
    let mut popover = Popover::new(id(3), None, 20.0, 5.0);
    popover.open_at(Anchor::new(4.0, 2.0, 6.0, 1.0));
    assert!(popover.properties().visible);
    assert_eq!(
        action(popover.handle_event(key(Key::Escape))),
        Some(OverlayAction::CloseRequested)
    );
    assert!(!popover.is_open());
}

#[test]
fn tooltip_appears_after_delay_and_hides_on_keys() {
    let mut tip = Tooltip::new(id(4), "Salvar (Ctrl+S)");
    tip.set_delay(Duration::from_millis(500));
    assert!(!tip.advance(Duration::from_secs(1)));
    tip.hover(Anchor::new(1.0, 1.0, 3.0, 1.0));
    assert!(!tip.advance(Duration::from_millis(300)));
    assert!(tip.view().anchor.is_none());
    assert!(tip.advance(Duration::from_millis(300)));
    assert!(tip.is_visible());
    assert!(!tip.advance(Duration::from_millis(300)));
    let _ = tip.handle_event(key(Key::Char('a')));
    assert!(!tip.is_visible());
    tip.hover(Anchor::new(1.0, 1.0, 3.0, 1.0));
    tip.leave();
    assert!(!tip.advance(Duration::from_secs(1)));
}

#[test]
fn dropdown_opens_menu_and_closes_after_choice() {
    let mut dropdown = Dropdown::new(
        id(5),
        "Codificação",
        vec![MenuItem::new("UTF-8"), MenuItem::new("Latin-1")],
    );
    assert_eq!(action(dropdown.handle_event(key(Key::Down))), None);
    assert!(dropdown.is_open());
    let _ = dropdown.handle_event(key(Key::Down));
    assert_eq!(
        action(dropdown.handle_event(key(Key::Enter))),
        Some(MenuAction::Activated(vec![1]))
    );
    assert!(!dropdown.is_open());
    let _ = dropdown.handle_event(press(1.0, 0.5));
    assert!(dropdown.is_open());
    assert_eq!(
        action(dropdown.handle_event(press(1.0, 1.5))),
        Some(MenuAction::Activated(vec![0]))
    );
    let _ = dropdown.handle_event(press(1.0, 0.5));
    let _ = dropdown.handle_event(press(1.0, 0.5));
    assert!(!dropdown.is_open());
    let _ = dropdown.handle_event(key(Key::Enter));
    let _ = dropdown.handle_event(Event::FocusChanged(false));
    assert!(!dropdown.is_open());
}

#[test]
fn notifications_stack_expire_and_dismiss() {
    let mut area = Notifications::new(id(6), "Notificações");
    assert!(!area.properties().focusable);
    let first = area.push(
        "Salvo",
        "lib.rs",
        Tone::Success,
        Some(Duration::from_secs(3)),
    );
    let second = area.push("Erro", "falha na compilação", Tone::Error, None);
    assert_eq!(area.items()[0].id, second);
    assert_eq!(area.advance(Duration::from_secs(2)), Vec::<u64>::new());
    assert_eq!(area.advance(Duration::from_secs(1)), vec![first]);
    assert_eq!(area.items().len(), 1);
    let _ = area.handle_event(Event::FocusChanged(true));
    let third = area.push("Info", "", Tone::Info, Some(Duration::from_secs(1)));
    assert!(area.advance(Duration::from_secs(5)).is_empty());
    let _ = area.handle_event(key(Key::Down));
    assert_eq!(
        action(area.handle_event(key(Key::Delete))),
        Some(NotificationAction::Dismissed(second))
    );
    assert_eq!(
        action(area.handle_event(press(2.0, 1.0))),
        Some(NotificationAction::Dismissed(third))
    );
    area.set_limit(2);
    for index in 0..4 {
        area.push(format!("n{index}"), "", Tone::Neutral, None);
    }
    assert_eq!(area.items().len(), 2);
    assert_eq!(area.items()[0].title, "n3");
}
