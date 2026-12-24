use rats_widgets_core::{
    Chord, Event, EventResponse, Key, KeyState, Modifiers, PointerAction, PointerButton,
    PointerEvent, Widget, WidgetId,
    components::{
        Breadcrumb, BreadcrumbAction, ContextMenu, Menu, MenuAction, MenuItem, Sidebar,
        SidebarAction, SidebarItem, Tabs, TabsAction, ToolItem, Toolbar, ToolbarAction,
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

#[test]
fn tabs_cycle_close_and_click() {
    let mut tabs = Tabs::new(id(1), "Arquivos", strings(&["a.rs", "b.rs", "c.rs"]));
    assert_eq!(
        action(tabs.handle_event(key(Key::Left))),
        Some(TabsAction::Selected(2))
    );
    assert_eq!(
        action(tabs.handle_event(key(Key::Right))),
        Some(TabsAction::Selected(0))
    );
    assert!(matches!(
        tabs.handle_event(key(Key::Delete)),
        EventResponse::Ignored
    ));
    tabs.set_closable(true);
    assert_eq!(
        action(tabs.handle_event(key(Key::Delete))),
        Some(TabsAction::CloseRequested(0))
    );
    tabs.set_item_widths(vec![8.0, 8.0, 8.0], 1.0);
    assert_eq!(
        action(tabs.handle_event(press(10.0, 0.0))),
        Some(TabsAction::Selected(1))
    );
    assert_eq!(
        action(tabs.handle_event(press(24.5, 0.0))),
        Some(TabsAction::CloseRequested(2))
    );
    assert_eq!(action(tabs.handle_event(press(8.5, 0.0))), None);
    tabs.set_titles(strings(&["só"]));
    assert_eq!(tabs.selected(), 0);
}

fn menu_items() -> Vec<MenuItem> {
    vec![
        MenuItem::new("Abrir").with_shortcut("Ctrl+O"),
        MenuItem::separator(),
        MenuItem::new("Salvar").disabled(),
        MenuItem::new("Quebra de linha").with_checked(false),
        MenuItem::submenu(
            "Exportar",
            vec![MenuItem::new("PDF"), MenuItem::new("HTML")],
        ),
    ]
}

#[test]
fn menu_skips_separators_opens_submenus_and_toggles() {
    let mut menu = Menu::new(id(2), "Arquivo", menu_items());
    assert_eq!(menu.path(), &[0]);
    let _ = menu.handle_event(key(Key::Down));
    assert_eq!(menu.path(), &[3]);
    assert_eq!(
        action(menu.handle_event(key(Key::Enter))),
        Some(MenuAction::Activated(vec![3]))
    );
    assert_eq!(menu.items()[3].checked, Some(true));
    let _ = menu.handle_event(key(Key::Down));
    let _ = menu.handle_event(key(Key::Right));
    assert_eq!(menu.path(), &[4, 0]);
    assert_eq!(menu.view().level(1)[0].label, "PDF");
    let _ = menu.handle_event(key(Key::Down));
    assert_eq!(
        action(menu.handle_event(key(Key::Char(' ')))),
        Some(MenuAction::Activated(vec![4, 1]))
    );
    let _ = menu.handle_event(key(Key::Escape));
    assert_eq!(menu.path(), &[4]);
    let _ = menu.handle_event(key(Key::Down));
    assert_eq!(menu.path(), &[0]);
    let _ = menu.handle_event(key(Key::Up));
    assert_eq!(menu.path(), &[4]);
    let _ = menu.handle_event(Event::Text("q"));
    assert_eq!(menu.path(), &[3]);
    assert_eq!(
        action(menu.handle_event(key(Key::Escape))),
        Some(MenuAction::Dismissed)
    );
    assert_eq!(action(menu.handle_event(press(1.0, 2.5))), None);
    assert_eq!(
        action(menu.handle_event(press(1.0, 0.5))),
        Some(MenuAction::Activated(vec![0]))
    );
}

#[test]
fn context_menu_opens_at_anchor_and_closes_after_use() {
    let mut context = ContextMenu::new(id(3), "Contexto", menu_items());
    assert!(!context.properties().visible);
    assert!(matches!(
        context.handle_event(key(Key::Enter)),
        EventResponse::Ignored
    ));
    context.open_at(12.0, 4.0);
    assert_eq!(context.view().anchor, Some((12.0, 4.0)));
    assert!(context.properties().focusable);
    assert_eq!(
        action(context.handle_event(key(Key::Enter))),
        Some(MenuAction::Activated(vec![0]))
    );
    assert!(!context.is_open());
    context.open_at(1.0, 1.0);
    let _ = context.handle_event(key(Key::Escape));
    assert!(!context.is_open());
    context.open_at(1.0, 1.0);
    let _ = context.handle_event(Event::FocusChanged(false));
    assert!(!context.is_open());
}

#[test]
fn breadcrumb_moves_focus_and_navigates() {
    let mut trail = Breadcrumb::new(id(4), "Caminho", strings(&["home", "rats", "widgets"]));
    assert_eq!(trail.view().cursor, 2);
    let _ = trail.handle_event(key(Key::Left));
    assert_eq!(
        action(trail.handle_event(key(Key::Enter))),
        Some(BreadcrumbAction::Navigate(1))
    );
    trail.set_item_widths(vec![4.0, 4.0, 7.0], 3.0);
    assert_eq!(
        action(trail.handle_event(press(1.0, 0.0))),
        Some(BreadcrumbAction::Navigate(0))
    );
    assert_eq!(action(trail.handle_event(press(5.0, 0.0))), None);
    trail.set_segments(strings(&["/"]));
    assert_eq!(trail.view().cursor, 0);
}

#[test]
fn sidebar_chooses_sections_and_collapses() {
    let mut sidebar = Sidebar::new(
        id(5),
        "Seções",
        vec![
            SidebarItem::new("", "Arquivos"),
            SidebarItem::new("", "Busca").with_badge("3"),
            SidebarItem::new("", "Git"),
        ],
    );
    let _ = sidebar.handle_event(key(Key::Down));
    assert_eq!(sidebar.active(), None);
    assert_eq!(
        action(sidebar.handle_event(key(Key::Enter))),
        Some(SidebarAction::Selected(1))
    );
    assert_eq!(
        action(sidebar.handle_event(press(0.0, 2.2))),
        Some(SidebarAction::Selected(2))
    );
    assert_eq!(action(sidebar.handle_event(key(Key::Char(' ')))), None);
    sidebar.set_collapsed(true);
    assert!(sidebar.view().collapsed);
    sidebar.set_items(vec![SidebarItem::new("", "Arquivos")]);
    assert_eq!(sidebar.active(), None);
}

#[test]
fn toolbar_roves_over_enabled_items_and_toggles() {
    let mut toolbar = Toolbar::new(
        id(6),
        "Formatação",
        vec![
            ToolItem::new("B", "Negrito").disabled(),
            ToolItem::toggle("I", "Itálico", false),
            ToolItem::separator(),
            ToolItem::new("↶", "Desfazer"),
        ],
    );
    assert_eq!(toolbar.view().cursor, 1);
    assert_eq!(
        action(toolbar.handle_event(key(Key::Enter))),
        Some(ToolbarAction::Toggled(1, true))
    );
    let _ = toolbar.handle_event(key(Key::Right));
    assert_eq!(toolbar.view().cursor, 3);
    let _ = toolbar.handle_event(key(Key::Right));
    assert_eq!(toolbar.view().cursor, 1);
    let _ = toolbar.handle_event(key(Key::Left));
    assert_eq!(toolbar.view().cursor, 3);
    let _ = toolbar.handle_event(key(Key::Home));
    assert_eq!(toolbar.view().cursor, 1);
    toolbar.set_item_widths(vec![3.0, 3.0, 1.0, 3.0], 0.0);
    assert_eq!(
        action(toolbar.handle_event(press(7.5, 0.0))),
        Some(ToolbarAction::Activated(3))
    );
    assert_eq!(action(toolbar.handle_event(press(1.0, 0.0))), None);
    toolbar.item_mut(1).unwrap().enabled = false;
    toolbar.item_mut(3).unwrap().enabled = false;
    assert!(!toolbar.properties().focusable);
}
