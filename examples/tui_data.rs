//! Desenha lista, tabela, árvore e lista virtual com o tema oficial e imprime
//! o quadro com cores ANSI.
//!
//! Execute com `cargo run --example tui_data`. A profundidade de cor segue
//! `COLORTERM` e `TERM`.

use std::borrow::Cow;

use ratatui::{buffer::Buffer, layout::Rect};
use rats_theme::Theme;
use rats_widgets::{
    ColorDepth, Draw,
    catalog::{card_inner, split_areas},
    core::{
        Event, Widget, WidgetId,
        components::{
            Card, Column, ColumnWidth, List, Orientation, Sort, SplitPane, Table, Tree, TreeNode,
            VirtualList,
        },
    },
    data::draw_virtual,
    tui::theme::widget_theme,
    write_ansi,
};

fn id(value: u64) -> WidgetId {
    WidgetId::new(value).expect("identificador diferente de zero")
}

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
}

fn main() -> std::fmt::Result {
    let theme = widget_theme(&Theme::original());
    let screen = Rect::new(0, 0, 60, 16);
    let mut buffer = Buffer::empty(screen);

    Card::new(id(1), Some("Explorador".into())).draw(screen, &mut buffer, &theme);
    let inner = card_inner(screen);
    let mut split = SplitPane::new(id(2), "Divisão", Orientation::Horizontal);
    split.set_ratio(0.35);
    let (left, _, right) = split_areas(inner, &split.view());
    split.draw(inner, &mut buffer, &theme);

    let mut tree = Tree::new(
        id(3),
        "Projeto",
        vec![
            TreeNode::branch(
                "crates",
                vec![
                    TreeNode::branch("core", vec![TreeNode::leaf("lib.rs")]),
                    TreeNode::lazy("tui"),
                ],
            ),
            TreeNode::lazy("docs"),
            TreeNode::leaf("Cargo.toml"),
        ],
    );
    tree.select(Some(vec![0, 0, 0]));
    // O roteador entrega o foco; aqui o exemplo o atribui diretamente.
    let _ = tree.handle_event(Event::FocusChanged(true));
    tree.set_height(f64::from(left.height / 2));
    tree.draw(
        Rect {
            height: left.height / 2,
            ..left
        },
        &mut buffer,
        &theme,
    );

    let mut recent = List::new(
        id(4),
        "Recentes",
        strings(&["README.md", "CHANGELOG.md", "AGENTS.md"]),
    );
    recent.set_selected([1]);
    recent.draw(
        Rect::new(left.x, left.y + left.height / 2 + 1, left.width, 3),
        &mut buffer,
        &theme,
    );

    let mut table = Table::new(
        id(5),
        "Arquivos",
        vec![
            Column::new("Nome", ColumnWidth::Flex(1.0)),
            Column::new("Linhas", ColumnWidth::Fixed(8.0)),
        ],
        vec![
            strings(&["catalog.rs", "640"]),
            strings(&["components.rs", "470"]),
            strings(&["data.rs", "430"]),
        ],
    );
    table.set_sort(Some(Sort {
        column: 1,
        descending: true,
    }));
    table.set_selected([2]);
    table.draw(Rect { height: 5, ..right }, &mut buffer, &theme);

    let mut log = VirtualList::new(id(6), "Registro", 100_000);
    let log_area = Rect::new(right.x, right.y + 6, right.width, right.height - 6);
    log.set_height(f64::from(log_area.height));
    log.set_cursor(99_999);
    draw_virtual(&log, log_area, &mut buffer, &theme, |index| {
        Cow::Owned(format!("evento {index:>6}"))
    });

    let colorterm = std::env::var("COLORTERM").ok();
    let term = std::env::var("TERM").ok();
    ColorDepth::detect(colorterm.as_deref(), term.as_deref()).adapt_buffer(&mut buffer);
    let mut output = String::new();
    write_ansi(&buffer, &mut output)?;
    print!("{output}");
    Ok(())
}
