//! Componentes de navegação: abas, menus, trilha, barra lateral e barra de ferramentas.

use super::{
    Interaction,
    rows::{RowOutcome, Rows, RowsView, SelectionMode},
};
use crate::{
    Event, EventContext, EventResponse, Key, KeyState, PointerAction, PointerButton, Widget,
    WidgetId, WidgetProperties, WidgetState,
};

fn handled<A>(action: Option<A>) -> EventResponse<A> {
    EventResponse::Handled {
        action,
        redraw: true,
    }
}

fn plain_key(event: &Event<'_>) -> Option<Key> {
    match event {
        Event::Key {
            chord,
            state: KeyState::Press | KeyState::Repeat,
        } if chord.modifiers == crate::Modifiers::default() => Some(chord.key),
        _ => None,
    }
}

fn left_press(event: &Event<'_>) -> Option<(f64, f64)> {
    match event {
        Event::Pointer(pointer) if pointer.action == PointerAction::Press(PointerButton::Left) => {
            Some((pointer.x, pointer.y))
        }
        _ => None,
    }
}

fn common<A>(interaction: &mut Interaction, event: &Event<'_>) -> Option<EventResponse<A>> {
    if let Event::FocusChanged(_) = event {
        let _ = interaction.handle(event, None);
        return Some(handled(None));
    }
    (!interaction.enabled()).then_some(EventResponse::Ignored)
}

/// Itens dispostos lado a lado, com larguras informadas pelo renderizador.
#[derive(Clone, Debug, Default, PartialEq)]
struct Strip {
    widths: Vec<f64>,
    gap: f64,
}

impl Strip {
    fn hit(&self, x: f64) -> Option<usize> {
        let mut start = 0.0;
        for (index, width) in self.widths.iter().enumerate() {
            if x >= start && x < start + width {
                return Some(index);
            }
            start += width + self.gap;
        }
        None
    }

    fn set(&mut self, widths: Vec<f64>, gap: f64) {
        self.widths = widths
            .into_iter()
            .map(|width| {
                if width.is_finite() {
                    width.max(0.0)
                } else {
                    0.0
                }
            })
            .collect();
        self.gap = if gap.is_finite() { gap.max(0.0) } else { 0.0 };
    }
}

macro_rules! strip_setter {
    () => {
        /// Larguras lógicas dos itens e o espaço entre eles, para o clique.
        /// O renderizador TUI as calcula; outro backend usa as suas medidas.
        pub fn set_item_widths(&mut self, widths: Vec<f64>, gap: f64) {
            self.strip.set(widths, gap);
        }
    };
}

macro_rules! nav_widget {
    ($name:ident, $action:ty, $view:ty, |$this:ident| $focusable:expr) => {
        impl Widget for $name {
            type Action = $action;
            type View<'a> = $view;

            fn id(&self) -> WidgetId {
                self.interaction.id()
            }

            fn properties(&self) -> WidgetProperties<'_> {
                let mut properties = self.interaction.properties(Some(&self.label));
                let $this = self;
                properties.focusable = $focusable;
                properties
            }

            fn state(&self) -> WidgetState {
                self.interaction.state()
            }

            fn handle_event(&mut self, event: Event<'_>) -> EventResponse<$action> {
                self.handle(event, None)
            }

            fn handle_routed_event(
                &mut self,
                event: Event<'_>,
                context: &mut EventContext,
            ) -> EventResponse<$action> {
                self.handle(event, Some(context))
            }

            fn view(&self) -> Self::View<'_> {
                self.make_view()
            }
        }

        impl $name {
            pub fn interaction(&self) -> &Interaction {
                &self.interaction
            }

            pub fn interaction_mut(&mut self) -> &mut Interaction {
                &mut self.interaction
            }
        }
    };
}

/// Ação das abas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabsAction {
    Selected(usize),
    /// Delete na aba ativa ou clique no fechar. A aplicação remove a aba.
    CloseRequested(usize),
}

/// Dados de apresentação das abas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TabsView<'a> {
    pub titles: &'a [String],
    pub selected: usize,
    pub closable: bool,
}

/// Abas com seleção automática.
///
/// Esquerda e Direita trocam a aba, de forma circular; Home e End vão às
/// pontas. Com abas fecháveis, Delete pede o fechamento da aba ativa. Um
/// clique seleciona a aba sob o ponteiro, pelas larguras de
/// [`Tabs::set_item_widths`]; nas abas fecháveis, o último quarto lógico de
/// cada aba pede o fechamento.
#[derive(Clone, Debug, PartialEq)]
pub struct Tabs {
    interaction: Interaction,
    label: String,
    titles: Vec<String>,
    selected: usize,
    closable: bool,
    strip: Strip,
}

impl Tabs {
    pub fn new(id: WidgetId, label: impl Into<String>, titles: Vec<String>) -> Self {
        Self {
            interaction: Interaction::new(id),
            label: label.into(),
            titles,
            selected: 0,
            closable: false,
            strip: Strip::default(),
        }
    }

    pub fn titles(&self) -> &[String] {
        &self.titles
    }

    /// Troca os títulos, mantendo a aba ativa dentro da nova lista.
    pub fn set_titles(&mut self, titles: Vec<String>) {
        self.titles = titles;
        self.selected = self.selected.min(self.titles.len().saturating_sub(1));
    }

    pub fn selected(&self) -> usize {
        self.selected
    }

    /// Seleciona sem emitir ação. Índices inválidos são ignorados.
    pub fn select(&mut self, index: usize) {
        if index < self.titles.len() {
            self.selected = index;
        }
    }

    pub fn set_closable(&mut self, closable: bool) {
        self.closable = closable;
    }

    strip_setter!();

    fn choose(&mut self, index: usize) -> EventResponse<TabsAction> {
        if index == self.selected {
            return handled(None);
        }
        self.selected = index;
        handled(Some(TabsAction::Selected(index)))
    }

    fn handle(
        &mut self,
        event: Event<'_>,
        _context: Option<&mut EventContext>,
    ) -> EventResponse<TabsAction> {
        if let Some(response) = common(&mut self.interaction, &event) {
            return response;
        }
        let len = self.titles.len();
        if len == 0 {
            return EventResponse::Ignored;
        }
        if let Some(key) = plain_key(&event) {
            let target = match key {
                Key::Left => (self.selected + len - 1) % len,
                Key::Right => (self.selected + 1) % len,
                Key::Home => 0,
                Key::End => len - 1,
                Key::Delete if self.closable => {
                    return handled(Some(TabsAction::CloseRequested(self.selected)));
                }
                _ => return EventResponse::Ignored,
            };
            return self.choose(target);
        }
        if let Some((x, _)) = left_press(&event) {
            let Some(index) = self.strip.hit(x).filter(|&index| index < len) else {
                return handled(None);
            };
            if self.closable {
                let start: f64 = self.strip.widths[..index]
                    .iter()
                    .map(|width| width + self.strip.gap)
                    .sum();
                let width = self.strip.widths[index];
                if x >= start + width * 0.75 {
                    return handled(Some(TabsAction::CloseRequested(index)));
                }
            }
            return self.choose(index);
        }
        EventResponse::Ignored
    }

    fn make_view(&self) -> TabsView<'_> {
        TabsView {
            titles: &self.titles,
            selected: self.selected,
            closable: self.closable,
        }
    }
}

nav_widget!(Tabs, TabsAction, TabsView<'a>, |this| !this
    .titles
    .is_empty());

/// Item de menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuItem {
    pub label: String,
    /// Atalho exibido à direita, como "Ctrl+S". O menu não o trata.
    pub shortcut: Option<String>,
    pub enabled: bool,
    /// Estado de marcação, para itens que alternam.
    pub checked: Option<bool>,
    pub separator: bool,
    pub children: Vec<MenuItem>,
}

impl MenuItem {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            shortcut: None,
            enabled: true,
            checked: None,
            separator: false,
            children: Vec::new(),
        }
    }

    pub fn separator() -> Self {
        Self {
            separator: true,
            enabled: false,
            ..Self::new("")
        }
    }

    pub fn submenu(label: impl Into<String>, children: Vec<MenuItem>) -> Self {
        Self {
            children,
            ..Self::new(label)
        }
    }

    pub fn with_shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    pub fn with_checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    pub fn disabled(mut self) -> Self {
        self.enabled = false;
        self
    }

    fn selectable(&self) -> bool {
        self.enabled && !self.separator
    }

    pub fn has_submenu(&self) -> bool {
        !self.children.is_empty()
    }
}

/// Ação do menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MenuAction {
    /// Item ativado, pelo caminho de índices. Itens marcáveis já trocaram o estado.
    Activated(Vec<usize>),
    /// Escape no primeiro nível. O hospedeiro fecha o menu.
    Dismissed,
}

/// Dados de apresentação do menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MenuView<'a> {
    pub items: &'a [MenuItem],
    /// Destaque em cada nível aberto; o último é o nível com o teclado.
    pub path: &'a [usize],
}

impl<'a> MenuView<'a> {
    /// Itens do nível `depth` aberto.
    pub fn level(&self, depth: usize) -> &'a [MenuItem] {
        let mut items = self.items;
        for &index in self.path.iter().take(depth) {
            match items.get(index) {
                Some(item) => items = &item.children,
                None => return &[],
            }
        }
        items
    }
}

/// Menu vertical com submenus, separadores, itens desabilitados e marcáveis.
///
/// Cima e Baixo pulam separadores e itens desabilitados, de forma circular.
/// Direita abre um submenu e Esquerda o fecha. Enter ou Espaço ativam. Escape
/// fecha o submenu ou, no primeiro nível, emite `Dismissed`. Uma letra leva ao
/// próximo item que começa com ela. Um clique em uma linha do primeiro nível,
/// com a altura de [`Menu::set_row_height`], ativa o item ou abre o submenu.
#[derive(Clone, Debug, PartialEq)]
pub struct Menu {
    interaction: Interaction,
    label: String,
    items: Vec<MenuItem>,
    path: Vec<usize>,
    row_height: f64,
}

impl Menu {
    pub fn new(id: WidgetId, label: impl Into<String>, items: Vec<MenuItem>) -> Self {
        let mut menu = Self {
            interaction: Interaction::new(id),
            label: label.into(),
            items,
            path: vec![0],
            row_height: 1.0,
        };
        menu.reset();
        menu
    }

    pub fn items(&self) -> &[MenuItem] {
        &self.items
    }

    /// Troca os itens e volta ao primeiro item selecionável.
    pub fn set_items(&mut self, items: Vec<MenuItem>) {
        self.items = items;
        self.reset();
    }

    /// Fecha os submenus e destaca o primeiro item selecionável.
    pub fn reset(&mut self) {
        let first = self
            .items
            .iter()
            .position(MenuItem::selectable)
            .unwrap_or(0);
        self.path = vec![first];
    }

    pub fn path(&self) -> &[usize] {
        &self.path
    }

    pub fn set_row_height(&mut self, height: f64) {
        if height.is_finite() && height > 0.0 {
            self.row_height = height;
        }
    }

    fn level_items(&self, depth: usize) -> &[MenuItem] {
        MenuView {
            items: &self.items,
            path: &self.path,
        }
        .level(depth)
    }

    fn current(&self) -> Option<&MenuItem> {
        let depth = self.path.len() - 1;
        self.level_items(depth).get(self.path[depth])
    }

    fn step(&mut self, forward: bool) -> EventResponse<MenuAction> {
        let depth = self.path.len() - 1;
        let items = self.level_items(depth);
        let len = items.len();
        let start = self.path[depth];
        let next = (1..=len)
            .map(|step| {
                if forward {
                    (start + step) % len
                } else {
                    (start + len - step % len) % len
                }
            })
            .find(|&index| items[index].selectable());
        if let Some(next) = next {
            self.path[depth] = next;
        }
        handled(None)
    }

    fn activate(&mut self) -> EventResponse<MenuAction> {
        let Some(item) = self.current() else {
            return handled(None);
        };
        if !item.selectable() {
            return handled(None);
        }
        if item.has_submenu() {
            return self.open_submenu();
        }
        let path = self.path.clone();
        if let Some(item) = item_mut(&mut self.items, &path)
            && let Some(checked) = item.checked.as_mut()
        {
            *checked = !*checked;
        }
        handled(Some(MenuAction::Activated(path)))
    }

    fn open_submenu(&mut self) -> EventResponse<MenuAction> {
        let Some(item) = self
            .current()
            .filter(|item| item.selectable() && item.has_submenu())
        else {
            return handled(None);
        };
        let first = item
            .children
            .iter()
            .position(MenuItem::selectable)
            .unwrap_or(0);
        self.path.push(first);
        handled(None)
    }

    fn handle(
        &mut self,
        event: Event<'_>,
        _context: Option<&mut EventContext>,
    ) -> EventResponse<MenuAction> {
        if let Some(response) = common(&mut self.interaction, &event) {
            return response;
        }
        if self.items.is_empty() {
            return match plain_key(&event) {
                Some(Key::Escape) => handled(Some(MenuAction::Dismissed)),
                _ => EventResponse::Ignored,
            };
        }
        if let Event::Text(text) = event
            && let Some(letter) = text.chars().next().filter(|c| !c.is_whitespace())
        {
            let depth = self.path.len() - 1;
            let items = self.level_items(depth);
            let start = self.path[depth];
            let letter = letter.to_lowercase().to_string();
            let found = (1..=items.len())
                .map(|step| (start + step) % items.len())
                .find(|&index| {
                    items[index].selectable()
                        && items[index].label.to_lowercase().starts_with(&letter)
                });
            if let Some(index) = found {
                self.path[depth] = index;
            }
            return handled(None);
        }
        if let Some(key) = plain_key(&event) {
            return match key {
                Key::Up => self.step(false),
                Key::Down => self.step(true),
                Key::Right => self.open_submenu(),
                Key::Left if self.path.len() > 1 => {
                    self.path.pop();
                    handled(None)
                }
                Key::Escape if self.path.len() > 1 => {
                    self.path.pop();
                    handled(None)
                }
                Key::Escape => handled(Some(MenuAction::Dismissed)),
                Key::Enter | Key::Char(' ') => self.activate(),
                _ => EventResponse::Ignored,
            };
        }
        if let Some((_, y)) = left_press(&event) {
            let row = (y / self.row_height).floor();
            if row < 0.0 || row as usize >= self.items.len() {
                return handled(None);
            }
            self.path = vec![row as usize];
            return self.activate();
        }
        EventResponse::Ignored
    }

    fn make_view(&self) -> MenuView<'_> {
        MenuView {
            items: &self.items,
            path: &self.path,
        }
    }
}

fn item_mut<'a>(items: &'a mut [MenuItem], path: &[usize]) -> Option<&'a mut MenuItem> {
    let (first, rest) = path.split_first()?;
    rest.iter()
        .try_fold(items.get_mut(*first)?, |item, &index| {
            item.children.get_mut(index)
        })
}

nav_widget!(Menu, MenuAction, MenuView<'a>, |this| !this
    .items
    .is_empty());

/// Dados de apresentação do menu de contexto.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContextMenuView<'a> {
    pub menu: MenuView<'a>,
    /// Ponto de abertura em coordenadas do hospedeiro, quando aberto.
    pub anchor: Option<(f64, f64)>,
}

/// Menu aberto em um ponto, que fecha ao ativar um item ou ao ser dispensado.
///
/// O hospedeiro chama [`ContextMenu::open_at`] no clique secundário ou na
/// tecla de menu, entrega o foco ao menu e o desenha como sobreposição perto
/// da âncora. Fechado, ignora todos os eventos.
#[derive(Clone, Debug, PartialEq)]
pub struct ContextMenu {
    menu: Menu,
    anchor: Option<(f64, f64)>,
}

impl ContextMenu {
    pub fn new(id: WidgetId, label: impl Into<String>, items: Vec<MenuItem>) -> Self {
        Self {
            menu: Menu::new(id, label, items),
            anchor: None,
        }
    }

    pub fn menu(&self) -> &Menu {
        &self.menu
    }

    pub fn menu_mut(&mut self) -> &mut Menu {
        &mut self.menu
    }

    pub fn is_open(&self) -> bool {
        self.anchor.is_some()
    }

    /// Abre no ponto, com o primeiro item destacado.
    pub fn open_at(&mut self, x: f64, y: f64) {
        if x.is_finite() && y.is_finite() {
            self.menu.reset();
            self.anchor = Some((x, y));
        }
    }

    pub fn close(&mut self) {
        self.anchor = None;
    }

    fn handle(
        &mut self,
        event: Event<'_>,
        context: Option<&mut EventContext>,
    ) -> EventResponse<MenuAction> {
        if let Event::FocusChanged(focused) = event {
            if !focused {
                self.anchor = None;
            }
            return self.menu.handle(event, context);
        }
        if self.anchor.is_none() {
            return EventResponse::Ignored;
        }
        let response = self.menu.handle(event, context);
        if let EventResponse::Handled {
            action: Some(MenuAction::Activated(_) | MenuAction::Dismissed),
            ..
        } = response
        {
            self.anchor = None;
        }
        response
    }
}

impl Widget for ContextMenu {
    type Action = MenuAction;
    type View<'a> = ContextMenuView<'a>;

    fn id(&self) -> WidgetId {
        self.menu.id()
    }

    fn properties(&self) -> WidgetProperties<'_> {
        let mut properties = self.menu.properties();
        properties.visible = self.anchor.is_some();
        properties.focusable &= self.anchor.is_some();
        properties
    }

    fn state(&self) -> WidgetState {
        self.menu.state()
    }

    fn handle_event(&mut self, event: Event<'_>) -> EventResponse<MenuAction> {
        self.handle(event, None)
    }

    fn handle_routed_event(
        &mut self,
        event: Event<'_>,
        context: &mut EventContext,
    ) -> EventResponse<MenuAction> {
        self.handle(event, Some(context))
    }

    fn view(&self) -> ContextMenuView<'_> {
        ContextMenuView {
            menu: self.menu.make_view(),
            anchor: self.anchor,
        }
    }
}

/// Ação da trilha de navegação.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BreadcrumbAction {
    /// Ir ao segmento do índice.
    Navigate(usize),
}

/// Dados de apresentação da trilha.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BreadcrumbView<'a> {
    pub segments: &'a [String],
    /// Segmento com o foco do teclado.
    pub cursor: usize,
}

/// Trilha de navegação, como um caminho de pastas.
///
/// Esquerda e Direita movem o foco entre segmentos, Home e End vão às pontas e
/// Enter navega. O último segmento é o local atual e começa com o foco. Um
/// clique navega pelo segmento sob o ponteiro, pelas larguras de
/// [`Breadcrumb::set_item_widths`].
#[derive(Clone, Debug, PartialEq)]
pub struct Breadcrumb {
    interaction: Interaction,
    label: String,
    segments: Vec<String>,
    cursor: usize,
    strip: Strip,
}

impl Breadcrumb {
    pub fn new(id: WidgetId, label: impl Into<String>, segments: Vec<String>) -> Self {
        let cursor = segments.len().saturating_sub(1);
        Self {
            interaction: Interaction::new(id),
            label: label.into(),
            segments,
            cursor,
            strip: Strip::default(),
        }
    }

    pub fn segments(&self) -> &[String] {
        &self.segments
    }

    /// Troca os segmentos e põe o foco no último.
    pub fn set_segments(&mut self, segments: Vec<String>) {
        self.cursor = segments.len().saturating_sub(1);
        self.segments = segments;
    }

    strip_setter!();

    fn handle(
        &mut self,
        event: Event<'_>,
        _context: Option<&mut EventContext>,
    ) -> EventResponse<BreadcrumbAction> {
        if let Some(response) = common(&mut self.interaction, &event) {
            return response;
        }
        let len = self.segments.len();
        if len == 0 {
            return EventResponse::Ignored;
        }
        if let Some(key) = plain_key(&event) {
            self.cursor = match key {
                Key::Left => self.cursor.saturating_sub(1),
                Key::Right => (self.cursor + 1).min(len - 1),
                Key::Home => 0,
                Key::End => len - 1,
                Key::Enter => return handled(Some(BreadcrumbAction::Navigate(self.cursor))),
                _ => return EventResponse::Ignored,
            };
            return handled(None);
        }
        if let Some((x, _)) = left_press(&event) {
            return match self.strip.hit(x).filter(|&index| index < len) {
                Some(index) => {
                    self.cursor = index;
                    handled(Some(BreadcrumbAction::Navigate(index)))
                }
                None => handled(None),
            };
        }
        EventResponse::Ignored
    }

    fn make_view(&self) -> BreadcrumbView<'_> {
        BreadcrumbView {
            segments: &self.segments,
            cursor: self.cursor.min(self.segments.len().saturating_sub(1)),
        }
    }
}

nav_widget!(Breadcrumb, BreadcrumbAction, BreadcrumbView<'a>, |this| {
    !this.segments.is_empty()
});

/// Entrada da barra lateral.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SidebarItem {
    pub glyph: String,
    pub label: String,
    /// Contagem ou marcador curto exibido à direita.
    pub badge: Option<String>,
}

impl SidebarItem {
    pub fn new(glyph: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            glyph: glyph.into(),
            label: label.into(),
            badge: None,
        }
    }

    pub fn with_badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }
}

/// Ação da barra lateral.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidebarAction {
    /// Seção escolhida por Enter, Espaço ou clique.
    Selected(usize),
}

/// Dados de apresentação da barra lateral.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SidebarView<'a> {
    pub items: &'a [SidebarItem],
    pub rows: RowsView<'a>,
    /// Seção ativa.
    pub active: Option<usize>,
    /// Mostra só os ícones.
    pub collapsed: bool,
}

/// Barra lateral de seções, com modo compacto.
///
/// A navegação é a das listas; Enter, Espaço ou clique escolhem a seção ativa.
/// No modo compacto o renderizador mostra só os ícones, e os rótulos seguem
/// como nomes acessíveis.
#[derive(Clone, Debug, PartialEq)]
pub struct Sidebar {
    interaction: Interaction,
    label: String,
    items: Vec<SidebarItem>,
    rows: Rows,
    active: Option<usize>,
    collapsed: bool,
}

impl Sidebar {
    pub fn new(id: WidgetId, label: impl Into<String>, items: Vec<SidebarItem>) -> Self {
        let mut rows = Rows::new(items.len());
        rows.set_mode(SelectionMode::None);
        Self {
            interaction: Interaction::new(id),
            label: label.into(),
            items,
            rows,
            active: None,
            collapsed: false,
        }
    }

    pub fn items(&self) -> &[SidebarItem] {
        &self.items
    }

    pub fn set_items(&mut self, items: Vec<SidebarItem>) {
        self.rows.set_len(items.len());
        self.active = self.active.filter(|&index| index < items.len());
        self.items = items;
    }

    pub fn active(&self) -> Option<usize> {
        self.active
    }

    /// Define a seção ativa sem emitir ação.
    pub fn set_active(&mut self, active: Option<usize>) {
        self.active = active.filter(|&index| index < self.items.len());
        if let Some(index) = self.active {
            self.rows.set_cursor(index);
        }
    }

    pub fn is_collapsed(&self) -> bool {
        self.collapsed
    }

    pub fn set_collapsed(&mut self, collapsed: bool) {
        self.collapsed = collapsed;
    }

    pub fn set_height(&mut self, height: f64) {
        self.rows.set_height(height);
    }

    pub fn set_row_height(&mut self, height: f64) {
        self.rows.set_row_height(height);
    }

    fn choose(&mut self, index: usize) -> EventResponse<SidebarAction> {
        if self.active == Some(index) {
            return handled(None);
        }
        self.active = Some(index);
        handled(Some(SidebarAction::Selected(index)))
    }

    fn handle(
        &mut self,
        event: Event<'_>,
        _context: Option<&mut EventContext>,
    ) -> EventResponse<SidebarAction> {
        if let Some(response) = common(&mut self.interaction, &event) {
            return response;
        }
        if plain_key(&event) == Some(Key::Char(' ')) && !self.items.is_empty() {
            return self.choose(self.rows.cursor);
        }
        let clicked = left_press(&event).is_some();
        match self.rows.handle(&event) {
            Some(RowOutcome::Activated(index)) => self.choose(index),
            Some(RowOutcome::Moved(index)) if clicked => self.choose(index),
            Some(_) if clicked => self.choose(self.rows.cursor),
            Some(_) => handled(None),
            None => EventResponse::Ignored,
        }
    }

    fn make_view(&self) -> SidebarView<'_> {
        SidebarView {
            items: &self.items,
            rows: self.rows.view(),
            active: self.active,
            collapsed: self.collapsed,
        }
    }
}

nav_widget!(Sidebar, SidebarAction, SidebarView<'a>, |this| !this
    .items
    .is_empty());

/// Item da barra de ferramentas.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolItem {
    pub glyph: String,
    /// Nome acessível e dica do item.
    pub label: String,
    pub enabled: bool,
    /// Estado de itens que alternam.
    pub toggled: Option<bool>,
    pub separator: bool,
}

impl ToolItem {
    pub fn new(glyph: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            glyph: glyph.into(),
            label: label.into(),
            enabled: true,
            toggled: None,
            separator: false,
        }
    }

    pub fn toggle(glyph: impl Into<String>, label: impl Into<String>, on: bool) -> Self {
        Self {
            toggled: Some(on),
            ..Self::new(glyph, label)
        }
    }

    pub fn separator() -> Self {
        Self {
            separator: true,
            enabled: false,
            ..Self::new("", "")
        }
    }

    pub fn disabled(mut self) -> Self {
        self.enabled = false;
        self
    }

    fn selectable(&self) -> bool {
        self.enabled && !self.separator
    }
}

/// Ação da barra de ferramentas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolbarAction {
    Activated(usize),
    /// Item alternável com o novo estado.
    Toggled(usize, bool),
}

/// Dados de apresentação da barra de ferramentas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToolbarView<'a> {
    pub items: &'a [ToolItem],
    /// Item com o foco do teclado.
    pub cursor: usize,
    /// Mostra os rótulos ao lado dos ícones.
    pub show_labels: bool,
}

/// Barra de ferramentas com foco móvel entre os itens.
///
/// A barra é uma única parada de Tab. Esquerda e Direita movem o foco entre os
/// itens habilitados, de forma circular, e Enter ou Espaço ativam. Um clique
/// ativa o item sob o ponteiro, pelas larguras de [`Toolbar::set_item_widths`].
#[derive(Clone, Debug, PartialEq)]
pub struct Toolbar {
    interaction: Interaction,
    label: String,
    items: Vec<ToolItem>,
    cursor: usize,
    show_labels: bool,
    strip: Strip,
}

impl Toolbar {
    pub fn new(id: WidgetId, label: impl Into<String>, items: Vec<ToolItem>) -> Self {
        let cursor = items.iter().position(ToolItem::selectable).unwrap_or(0);
        Self {
            interaction: Interaction::new(id),
            label: label.into(),
            items,
            cursor,
            show_labels: false,
            strip: Strip::default(),
        }
    }

    pub fn items(&self) -> &[ToolItem] {
        &self.items
    }

    /// Item para a aplicação habilitar, desabilitar ou mudar o estado.
    pub fn item_mut(&mut self, index: usize) -> Option<&mut ToolItem> {
        self.items.get_mut(index)
    }

    pub fn set_show_labels(&mut self, show: bool) {
        self.show_labels = show;
    }

    strip_setter!();

    fn activate(&mut self, index: usize) -> EventResponse<ToolbarAction> {
        let Some(item) = self.items.get_mut(index).filter(|item| item.selectable()) else {
            return handled(None);
        };
        self.cursor = index;
        match item.toggled.as_mut() {
            Some(on) => {
                *on = !*on;
                handled(Some(ToolbarAction::Toggled(index, *on)))
            }
            None => handled(Some(ToolbarAction::Activated(index))),
        }
    }

    fn handle(
        &mut self,
        event: Event<'_>,
        _context: Option<&mut EventContext>,
    ) -> EventResponse<ToolbarAction> {
        if let Some(response) = common(&mut self.interaction, &event) {
            return response;
        }
        let len = self.items.len();
        if len == 0 {
            return EventResponse::Ignored;
        }
        if let Some(key) = plain_key(&event) {
            let forward = match key {
                Key::Left => false,
                Key::Right => true,
                Key::Home | Key::End => {
                    let mut indices: Box<dyn Iterator<Item = usize>> = if key == Key::Home {
                        Box::new(0..len)
                    } else {
                        Box::new((0..len).rev())
                    };
                    if let Some(index) = indices.find(|&index| self.items[index].selectable()) {
                        self.cursor = index;
                    }
                    return handled(None);
                }
                Key::Enter | Key::Char(' ') => return self.activate(self.cursor),
                _ => return EventResponse::Ignored,
            };
            let next = (1..=len)
                .map(|step| {
                    if forward {
                        (self.cursor + step) % len
                    } else {
                        (self.cursor + len * 2 - step) % len
                    }
                })
                .find(|&index| self.items[index].selectable());
            if let Some(next) = next {
                self.cursor = next;
            }
            return handled(None);
        }
        if let Some((x, _)) = left_press(&event) {
            return match self.strip.hit(x) {
                Some(index) => self.activate(index),
                None => handled(None),
            };
        }
        EventResponse::Ignored
    }

    fn make_view(&self) -> ToolbarView<'_> {
        ToolbarView {
            items: &self.items,
            cursor: self.cursor,
            show_labels: self.show_labels,
        }
    }
}

nav_widget!(Toolbar, ToolbarAction, ToolbarView<'a>, |this| this
    .items
    .iter()
    .any(ToolItem::selectable));
