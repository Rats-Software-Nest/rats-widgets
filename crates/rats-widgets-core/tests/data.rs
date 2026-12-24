use rats_widgets_core::{
    Chord, Event, EventResponse, Key, KeyState, Modifiers, PointerAction, PointerButton,
    PointerEvent, Widget, WidgetId,
    components::{
        Column, ColumnWidth, DataGrid, GridAction, List, ListAction, SelectionMode, Sort, Table,
        TableAction, Tree, TreeAction, TreeNode, VirtualList, layout_columns,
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

fn press(x: f64, y: f64, modifiers: Modifiers) -> Event<'static> {
    Event::Pointer(PointerEvent {
        x,
        y,
        action: PointerAction::Press(PointerButton::Left),
        modifiers,
    })
}

fn wheel(vertical: f64) -> Event<'static> {
    Event::Pointer(PointerEvent {
        x: 0.0,
        y: 0.0,
        action: PointerAction::Scroll {
            horizontal: 0.0,
            vertical,
        },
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
fn list_navigates_selects_and_scrolls_its_window() {
    let names = strings(&["Ana", "Bia", "Caio", "Davi", "Edu", "Fábio"]);
    let mut list = List::new(id(1), "Pessoas", names);
    list.set_height(3.0);
    assert_eq!(
        action(list.handle_event(key(Key::Down))),
        Some(ListAction::CursorMoved(1))
    );
    let _ = list.handle_event(key(Key::End));
    assert_eq!((list.cursor(), list.offset()), (5, 3));
    let _ = list.handle_event(key(Key::PageUp));
    assert_eq!((list.cursor(), list.offset()), (2, 2));
    assert_eq!(
        action(list.handle_event(key(Key::Char(' ')))),
        Some(ListAction::SelectionChanged)
    );
    assert_eq!(list.selected().collect::<Vec<_>>(), vec![2]);
    assert_eq!(
        action(list.handle_event(key(Key::Enter))),
        Some(ListAction::Activated(2))
    );
    assert_eq!(
        action(list.handle_event(Event::Text("f"))),
        Some(ListAction::CursorMoved(5))
    );
    let _ = list.handle_event(wheel(-2.0));
    assert_eq!((list.cursor(), list.offset()), (5, 1));
    let _ = list.handle_event(press(1.0, 1.5, Modifiers::default()));
    assert_eq!(list.cursor(), 2);
    list.set_items(strings(&["só"]));
    assert_eq!((list.cursor(), list.offset()), (0, 0));
    assert!(list.selected().next().is_none());
}

#[test]
fn multiple_selection_extends_toggles_and_selects_all() {
    let mut list = VirtualList::new(id(2), "Arquivos", 10);
    list.set_selection_mode(SelectionMode::Multiple);
    let _ = list.handle_event(key(Key::Char(' ')));
    let _ = list.handle_event(chord(Key::Down, shift()));
    let _ = list.handle_event(chord(Key::Down, shift()));
    assert_eq!(list.selected().collect::<Vec<_>>(), vec![0, 1, 2]);
    let _ = list.handle_event(press(0.0, 5.0, control()));
    assert_eq!(list.selected().collect::<Vec<_>>(), vec![0, 1, 2, 5]);
    let _ = list.handle_event(press(0.0, 1.0, control()));
    assert_eq!(list.selected().collect::<Vec<_>>(), vec![0, 2, 5]);
    let _ = list.handle_event(chord(Key::Char('a'), control()));
    assert_eq!(list.selected().count(), 10);
    list.set_selection_mode(SelectionMode::Single);
    assert_eq!(list.selected().collect::<Vec<_>>(), vec![0]);
    list.set_len(0);
    assert!(!list.properties().focusable);
    assert!(matches!(
        list.handle_event(key(Key::Down)),
        EventResponse::Ignored
    ));
}

#[test]
fn columns_share_space_after_fixed_widths() {
    let columns = vec![
        Column::new("Nome", ColumnWidth::Flex(2.0)),
        Column::new("Tam", ColumnWidth::Fixed(6.0)),
        Column::new("Tipo", ColumnWidth::Flex(1.0)),
    ];
    assert_eq!(
        layout_columns(&columns, 32.0, 1.0),
        vec![(0.0, 16.0), (17.0, 6.0), (24.0, 8.0)]
    );
    assert_eq!(layout_columns(&columns, 4.0, 1.0)[1], (1.0, 2.0));
}

fn table() -> Table {
    let columns = vec![
        Column::new("Nome", ColumnWidth::Flex(1.0)),
        Column::new("Tam", ColumnWidth::Fixed(5.0)),
    ];
    let rows = vec![
        strings(&["b.rs", "20"]),
        strings(&["a.rs", "10"]),
        strings(&["c.rs", "30"]),
    ];
    let mut table = Table::new(id(3), "Arquivos", columns, rows);
    table.set_size(16.0, 3.0);
    table
}

#[test]
fn table_header_click_requests_sort_and_rows_follow_list_navigation() {
    let mut table = table();
    assert_eq!(
        action(table.handle_event(press(2.0, 0.5, Modifiers::default()))),
        Some(TableAction::SortRequested(Sort {
            column: 0,
            descending: false
        }))
    );
    assert_eq!(
        action(table.handle_event(press(2.0, 0.5, Modifiers::default()))),
        Some(TableAction::SortRequested(Sort {
            column: 0,
            descending: true
        }))
    );
    assert_eq!(
        action(table.handle_event(press(13.0, 0.2, Modifiers::default()))),
        Some(TableAction::SortRequested(Sort {
            column: 1,
            descending: false
        }))
    );
    assert_eq!(
        action(table.handle_event(press(10.5, 0.2, Modifiers::default()))),
        None
    );
    let _ = table.handle_event(press(3.0, 2.5, Modifiers::default()));
    assert_eq!(table.cursor(), 1);
    assert_eq!(table.selected().collect::<Vec<_>>(), vec![1]);
    let _ = table.handle_event(key(Key::Down));
    assert_eq!((table.cursor(), table.offset()), (2, 1));
    assert_eq!(table.view().window.visible(2), 1..3);
    assert_eq!(
        action(table.handle_event(key(Key::Enter))),
        Some(TableAction::Row(ListAction::Activated(2)))
    );
}

#[test]
fn data_grid_moves_columns_and_edits_cells() {
    let mut grid = DataGrid::new(
        id(4),
        "Planilha",
        table().columns().to_vec(),
        table().rows().to_vec(),
    );
    assert_eq!(
        action(grid.handle_event(key(Key::Right))),
        Some(GridAction::ColumnMoved(1))
    );
    let _ = grid.handle_event(key(Key::Enter));
    assert!(grid.is_editing());
    assert_eq!(grid.view().editing.unwrap().text(), "20");
    let _ = grid.handle_event(key(Key::Backspace));
    let _ = grid.handle_event(Event::Text("5"));
    assert_eq!(
        action(grid.handle_event(key(Key::Enter))),
        Some(GridAction::CellEdited { row: 0, column: 1 })
    );
    assert_eq!(grid.table().rows()[0][1], "25");
    let _ = grid.handle_event(key(Key::Function(2)));
    let _ = grid.handle_event(Event::Text("0"));
    let _ = grid.handle_event(key(Key::Escape));
    assert_eq!(grid.table().rows()[0][1], "25");
    let _ = grid.handle_event(key(Key::Enter));
    let _ = grid.handle_event(Event::Text("!"));
    assert_eq!(
        action(grid.handle_event(Event::FocusChanged(false))),
        Some(GridAction::CellEdited { row: 0, column: 1 })
    );
    grid.set_editable(false);
    assert_eq!(
        action(grid.handle_event(key(Key::Enter))),
        Some(GridAction::CellActivated { row: 0, column: 1 })
    );
}

fn tree() -> Tree {
    Tree::new(
        id(5),
        "Projeto",
        vec![
            TreeNode::branch(
                "src",
                vec![TreeNode::leaf("lib.rs"), TreeNode::lazy("components")],
            ),
            TreeNode::leaf("Cargo.toml"),
        ],
    )
}

#[test]
fn tree_expands_collapses_and_walks_parents() {
    let mut tree = tree();
    assert_eq!(tree.view().rows.len(), 2);
    assert_eq!(
        action(tree.handle_event(key(Key::Right))),
        Some(TreeAction::Expanded(vec![0]))
    );
    assert_eq!(tree.view().rows.len(), 4);
    assert_eq!(
        action(tree.handle_event(key(Key::Right))),
        Some(TreeAction::CursorMoved(vec![0, 0]))
    );
    let _ = tree.handle_event(key(Key::Down));
    assert_eq!(
        action(tree.handle_event(key(Key::Right))),
        Some(TreeAction::Expanded(vec![0, 1]))
    );
    tree.node_mut(&[0, 1])
        .unwrap()
        .children
        .push(TreeNode::leaf("list.rs"));
    tree.refresh();
    let view = tree.view();
    assert_eq!(view.label(&view.rows[3]), "list.rs");
    assert_eq!(view.rows[3].depth, 2);
    assert_eq!(
        action(tree.handle_event(key(Key::Left))),
        Some(TreeAction::Collapsed(vec![0, 1]))
    );
    assert_eq!(
        action(tree.handle_event(key(Key::Left))),
        Some(TreeAction::CursorMoved(vec![0]))
    );
    assert_eq!(
        action(tree.handle_event(key(Key::Char(' ')))),
        Some(TreeAction::Selected(vec![0]))
    );
    assert_eq!(
        action(tree.handle_event(key(Key::Enter))),
        Some(TreeAction::Activated(vec![0]))
    );
    assert_eq!(
        action(tree.handle_event(key(Key::Left))),
        Some(TreeAction::Collapsed(vec![0]))
    );
    assert_eq!(action(tree.handle_event(key(Key::Left))), None);
}

#[test]
fn tree_clicks_toggle_on_the_marker_and_select_on_the_label() {
    let mut tree = tree();
    assert_eq!(
        action(tree.handle_event(press(1.0, 0.5, Modifiers::default()))),
        Some(TreeAction::Expanded(vec![0]))
    );
    assert_eq!(
        action(tree.handle_event(press(6.0, 1.5, Modifiers::default()))),
        Some(TreeAction::Selected(vec![0, 0]))
    );
    assert_eq!(tree.cursor_path(), Some(&vec![0, 0]));
    let mut collapsed = Tree::new(
        id(6),
        "Outro",
        vec![TreeNode::branch(
            "a",
            vec![TreeNode::branch("b", vec![TreeNode::leaf("c")])],
        )],
    );
    collapsed.select(Some(vec![0, 0, 0]));
    assert_eq!(collapsed.view().rows.len(), 3);
    assert_eq!(collapsed.cursor_path(), Some(&vec![0, 0, 0]));
    collapsed.node_mut(&[0]).unwrap().children.clear();
    collapsed.refresh();
    assert_eq!(collapsed.selected(), None);
}
