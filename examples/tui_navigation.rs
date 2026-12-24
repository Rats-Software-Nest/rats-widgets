//! Desenha abas, trilha, barra de ferramentas, barra lateral e menu com
//! submenu usando o tema oficial e imprime o quadro com cores ANSI.
//!
//! Execute com `cargo run --example tui_navigation`. A profundidade de cor
//! segue `COLORTERM` e `TERM`.

use ratatui::{buffer::Buffer, layout::Rect};
use rats_theme::Theme;
use rats_widgets::{
    ColorDepth, Draw,
    core::{
        Event, Key, Widget, WidgetId,
        components::{Breadcrumb, Menu, MenuItem, Sidebar, SidebarItem, Tabs, ToolItem, Toolbar},
    },
    navigation::{menu_size, tab_widths},
    tui::theme::widget_theme,
    write_ansi,
};

fn id(value: u64) -> WidgetId {
    WidgetId::new(value).expect("identificador diferente de zero")
}

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
}

fn press(key: Key) -> Event<'static> {
    Event::Key {
        chord: rats_widgets::core::Chord {
            key,
            modifiers: Default::default(),
        },
        state: rats_widgets::core::KeyState::Press,
    }
}

fn main() -> std::fmt::Result {
    let theme = widget_theme(&Theme::original());
    let screen = Rect::new(0, 0, 60, 12);
    let mut buffer = Buffer::empty(screen);

    let mut toolbar = Toolbar::new(
        id(1),
        "Ferramentas",
        vec![
            ToolItem::new("☰", "Menu"),
            ToolItem::separator(),
            ToolItem::toggle("B", "Negrito", true),
            ToolItem::toggle("I", "Itálico", false),
            ToolItem::separator(),
            ToolItem::new("↶", "Desfazer").disabled(),
        ],
    );
    toolbar.set_show_labels(true);
    toolbar.draw(Rect::new(0, 0, 60, 1), &mut buffer, &theme);

    let mut tabs = Tabs::new(
        id(2),
        "Arquivos",
        strings(&["lib.rs", "data.rs", "README.md"]),
    );
    tabs.set_closable(true);
    tabs.select(1);
    let (widths, gap) = tab_widths(&tabs.view());
    tabs.set_item_widths(widths, gap);
    tabs.draw(Rect::new(14, 1, 46, 1), &mut buffer, &theme);

    Breadcrumb::new(
        id(3),
        "Caminho",
        strings(&["rats-widgets", "crates", "tui", "data.rs"]),
    )
    .draw(Rect::new(14, 2, 46, 1), &mut buffer, &theme);

    let mut sidebar = Sidebar::new(
        id(4),
        "Seções",
        vec![
            SidebarItem::new("▤", "Arquivos"),
            SidebarItem::new("⌕", "Busca").with_badge("12"),
            SidebarItem::new("⎇", "Git").with_badge("3"),
            SidebarItem::new("⚙", "Ajustes"),
        ],
    );
    sidebar.set_active(Some(0));
    sidebar.draw(Rect::new(0, 1, 13, 11), &mut buffer, &theme);

    let mut menu = Menu::new(
        id(5),
        "Arquivo",
        vec![
            MenuItem::new("Abrir…").with_shortcut("Ctrl+O"),
            MenuItem::new("Salvar").with_shortcut("Ctrl+S"),
            MenuItem::separator(),
            MenuItem::new("Quebra de linha").with_checked(true),
            MenuItem::submenu(
                "Exportar",
                vec![MenuItem::new("PDF"), MenuItem::new("HTML")],
            ),
        ],
    );
    // O roteador entrega o foco; aqui o exemplo o atribui diretamente.
    let _ = menu.handle_event(Event::FocusChanged(true));
    let _ = menu.handle_event(press(Key::Up));
    let _ = menu.handle_event(press(Key::Right));
    let (width, height) = menu_size(menu.items());
    menu.draw(Rect::new(16, 4, width, height), &mut buffer, &theme);

    let colorterm = std::env::var("COLORTERM").ok();
    let term = std::env::var("TERM").ok();
    ColorDepth::detect(colorterm.as_deref(), term.as_deref()).adapt_buffer(&mut buffer);
    let mut output = String::new();
    write_ansi(&buffer, &mut output)?;
    print!("{output}");
    Ok(())
}
