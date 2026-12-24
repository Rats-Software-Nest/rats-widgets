//! Componentes de dados: listas, tabelas, grade editável e árvore.

use super::{
    Interaction, TextEdit,
    rows::{RowOutcome, Rows, RowsView, SelectionMode},
};
use crate::{
    Event, EventContext, EventResponse, Key, KeyState, Widget, WidgetId, WidgetProperties,
    WidgetState,
};

fn handled<A>(action: Option<A>) -> EventResponse<A> {
    EventResponse::Handled {
        action,
        redraw: true,
    }
}

/// Ação de listas e tabelas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListAction {
    /// O cursor foi para a linha.
    CursorMoved(usize),
    /// A seleção mudou. Leia-a com `selected()`.
    SelectionChanged,
    /// Enter na linha do cursor.
    Activated(usize),
}

impl ListAction {
    fn from_rows(outcome: RowOutcome) -> Option<Self> {
        match outcome {
            RowOutcome::Moved(row) => Some(Self::CursorMoved(row)),
            RowOutcome::Selection => Some(Self::SelectionChanged),
            RowOutcome::Activated(row) => Some(Self::Activated(row)),
            RowOutcome::Consumed | RowOutcome::HeaderClicked(_) => None,
        }
    }
}

macro_rules! rows_accessors {
    ($($field:ident).+) => {
        /// Modo de seleção. Trocar o modo ajusta a seleção atual.
        pub fn set_selection_mode(&mut self, mode: SelectionMode) {
            self.$($field).+.set_mode(mode);
        }

        /// Linhas selecionadas, em ordem crescente.
        pub fn selected(&self) -> impl Iterator<Item = usize> + '_ {
            self.$($field).+.selected.iter().copied()
        }

        /// Seleciona linhas sem emitir ação. Índices inválidos são ignorados.
        pub fn set_selected(&mut self, rows: impl IntoIterator<Item = usize>) {
            self.$($field).+.set_selected(rows);
        }

        pub fn cursor(&self) -> usize {
            self.$($field).+.cursor
        }

        /// Move o cursor sem emitir ação e rola até ele.
        pub fn set_cursor(&mut self, row: usize) {
            self.$($field).+.set_cursor(row);
        }

        /// Primeira linha visível.
        pub fn offset(&self) -> usize {
            self.$($field).+.offset
        }

        /// Altura lógica de cada linha. Valores não positivos são ignorados.
        pub fn set_row_height(&mut self, height: f64) {
            self.$($field).+.set_row_height(height);
        }

        pub fn interaction(&self) -> &Interaction {
            &self.interaction
        }

        pub fn interaction_mut(&mut self) -> &mut Interaction {
            &mut self.interaction
        }
    };
}

macro_rules! data_widget {
    ($name:ident, $action:ty, $view:ty, $len:expr) => {
        impl Widget for $name {
            type Action = $action;
            type View<'a> = $view;

            fn id(&self) -> WidgetId {
                self.interaction.id()
            }

            fn properties(&self) -> WidgetProperties<'_> {
                let mut properties = self.interaction.properties(Some(&self.label));
                let len: fn(&Self) -> usize = $len;
                properties.focusable = len(self) > 0;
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
    };
}

/// Trata foco e desabilitação comuns. Retorna `Some` quando o evento terminou aqui.
fn common<A>(interaction: &mut Interaction, event: &Event<'_>) -> Option<EventResponse<A>> {
    if let Event::FocusChanged(_) = event {
        let _ = interaction.handle(event, None);
        return Some(handled(None));
    }
    (!interaction.enabled()).then_some(EventResponse::Ignored)
}

fn rows_response<A>(
    outcome: Option<RowOutcome>,
    map: impl FnOnce(RowOutcome) -> Option<A>,
) -> EventResponse<A> {
    match outcome {
        Some(outcome) => handled(map(outcome)),
        None => EventResponse::Ignored,
    }
}

/// Próximo índice, depois de `from` e circular, cujo texto começa com `prefix`.
fn typeahead<'a>(
    len: usize,
    from: usize,
    prefix: &str,
    text: impl Fn(usize) -> &'a str,
) -> Option<usize> {
    let prefix = prefix.to_lowercase();
    (1..=len)
        .map(|step| (from + step) % len)
        .find(|&index| text(index).to_lowercase().starts_with(&prefix))
}

/// Dados de apresentação da lista.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListView<'a> {
    pub items: &'a [String],
    pub rows: RowsView<'a>,
}

/// Lista de textos com cursor, seleção e rolagem.
///
/// Setas, PageUp, PageDown, Home e End movem o cursor; Espaço seleciona;
/// Enter ativa. No modo múltiplo, Shift estende, Ctrl alterna no clique e
/// Ctrl+A seleciona tudo. Digitar uma letra leva à próxima linha que começa
/// com ela. A roda do mouse rola sem mover o cursor.
#[derive(Clone, Debug, PartialEq)]
pub struct List {
    interaction: Interaction,
    label: String,
    items: Vec<String>,
    rows: Rows,
}

impl List {
    pub fn new(id: WidgetId, label: impl Into<String>, items: Vec<String>) -> Self {
        Self {
            interaction: Interaction::new(id),
            label: label.into(),
            rows: Rows::new(items.len()),
            items,
        }
    }

    pub fn items(&self) -> &[String] {
        &self.items
    }

    /// Troca os itens, mantendo cursor e seleção dentro da nova lista.
    pub fn set_items(&mut self, items: Vec<String>) {
        self.rows.set_len(items.len());
        self.items = items;
    }

    /// Altura lógica visível, usada para rolar e paginar.
    pub fn set_height(&mut self, height: f64) {
        self.rows.set_height(height);
    }

    rows_accessors!(rows);

    fn handle(
        &mut self,
        event: Event<'_>,
        _context: Option<&mut EventContext>,
    ) -> EventResponse<ListAction> {
        if let Some(response) = common(&mut self.interaction, &event) {
            return response;
        }
        if let Event::Text(text) = event
            && !text.trim().is_empty()
            && !self.items.is_empty()
        {
            let items = &self.items;
            return match typeahead(items.len(), self.rows.cursor, text, |i| items[i].as_str()) {
                Some(row) => {
                    self.rows.set_cursor(row);
                    handled(Some(ListAction::CursorMoved(row)))
                }
                None => handled(None),
            };
        }
        rows_response(self.rows.handle(&event), ListAction::from_rows)
    }

    fn make_view(&self) -> ListView<'_> {
        ListView {
            items: &self.items,
            rows: self.rows.view(),
        }
    }
}

data_widget!(List, ListAction, ListView<'a>, |this| this.items.len());

/// Lista virtual: o componente conhece só a quantidade de linhas, e o
/// hospedeiro fornece o conteúdo da janela visível ao desenhar.
///
/// Tem a mesma navegação de [`List`], sem a busca por letra.
#[derive(Clone, Debug, PartialEq)]
pub struct VirtualList {
    interaction: Interaction,
    label: String,
    rows: Rows,
}

impl VirtualList {
    pub fn new(id: WidgetId, label: impl Into<String>, len: usize) -> Self {
        Self {
            interaction: Interaction::new(id),
            label: label.into(),
            rows: Rows::new(len),
        }
    }

    pub fn len(&self) -> usize {
        self.rows.len
    }

    pub fn is_empty(&self) -> bool {
        self.rows.len == 0
    }

    /// Troca a quantidade de linhas, mantendo cursor e seleção válidos.
    pub fn set_len(&mut self, len: usize) {
        self.rows.set_len(len);
    }

    pub fn set_height(&mut self, height: f64) {
        self.rows.set_height(height);
    }

    rows_accessors!(rows);

    fn handle(
        &mut self,
        event: Event<'_>,
        _context: Option<&mut EventContext>,
    ) -> EventResponse<ListAction> {
        if let Some(response) = common(&mut self.interaction, &event) {
            return response;
        }
        rows_response(self.rows.handle(&event), ListAction::from_rows)
    }

    fn make_view(&self) -> RowsView<'_> {
        self.rows.view()
    }
}

data_widget!(VirtualList, ListAction, RowsView<'a>, |this| this.rows.len);

/// Largura de uma coluna.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ColumnWidth {
    /// Largura lógica fixa.
    Fixed(f64),
    /// Parte proporcional do espaço que sobra depois das fixas.
    Flex(f64),
}

/// Coluna de tabela.
#[derive(Clone, Debug, PartialEq)]
pub struct Column {
    pub title: String,
    pub width: ColumnWidth,
}

impl Column {
    pub fn new(title: impl Into<String>, width: ColumnWidth) -> Self {
        Self {
            title: title.into(),
            width,
        }
    }
}

/// Início e largura de cada coluna em `total` unidades, com `gap` entre colunas.
///
/// As fixas recebem sua largura, limitada ao que sobra; as flexíveis dividem o
/// restante na proporção dos pesos.
pub fn layout_columns(columns: &[Column], total: f64, gap: f64) -> Vec<(f64, f64)> {
    let total = if total.is_finite() {
        total.max(0.0)
    } else {
        0.0
    };
    let gap = if gap.is_finite() { gap.max(0.0) } else { 0.0 };
    let gaps = gap * columns.len().saturating_sub(1) as f64;
    let mut free = (total - gaps).max(0.0);
    let clean = |value: f64| {
        if value.is_finite() {
            value.max(0.0)
        } else {
            0.0
        }
    };
    let fixed: Vec<f64> = columns
        .iter()
        .map(|column| match column.width {
            ColumnWidth::Fixed(width) => {
                let width = clean(width).min(free);
                free -= width;
                width
            }
            ColumnWidth::Flex(_) => 0.0,
        })
        .collect();
    let weights: f64 = columns
        .iter()
        .map(|column| match column.width {
            ColumnWidth::Flex(weight) => clean(weight),
            ColumnWidth::Fixed(_) => 0.0,
        })
        .sum();
    let mut x = 0.0;
    columns
        .iter()
        .zip(fixed)
        .map(|(column, fixed)| {
            let width = match column.width {
                ColumnWidth::Fixed(_) => fixed,
                ColumnWidth::Flex(weight) if weights > 0.0 => free * clean(weight) / weights,
                ColumnWidth::Flex(_) => 0.0,
            };
            let bounds = (x, width);
            x += width + gap;
            bounds
        })
        .collect()
}

fn column_at(columns: &[Column], width: Option<f64>, gap: f64, x: f64) -> Option<usize> {
    layout_columns(columns, width?, gap)
        .into_iter()
        .position(|(start, width)| x >= start && x < start + width)
}

/// Ordenação pedida para uma coluna.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sort {
    pub column: usize,
    pub descending: bool,
}

/// Ação da tabela.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableAction {
    Row(ListAction),
    /// Clique no cabeçalho. A aplicação ordena as linhas e chama `set_rows`.
    SortRequested(Sort),
}

/// Dados de apresentação da tabela.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TableView<'a> {
    pub columns: &'a [Column],
    pub rows: &'a [Vec<String>],
    pub sort: Option<Sort>,
    pub window: RowsView<'a>,
    /// Coluna do cursor, presente na grade editável.
    pub column: Option<usize>,
    /// Edição em andamento na célula do cursor.
    pub editing: Option<&'a TextEdit>,
}

/// Tabela com cabeçalho, linhas de texto, seleção e ordenação pedida à aplicação.
///
/// A navegação é a de [`List`]. O cabeçalho ocupa a primeira linha lógica;
/// um clique nele pede a ordenação da coluna, alternando a direção quando a
/// coluna já está ordenada. Para o clique, o hospedeiro informa o tamanho com
/// [`Table::set_size`]; as colunas seguem [`layout_columns`] com o espaçamento
/// de [`Table::set_column_gap`].
#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    interaction: Interaction,
    label: String,
    columns: Vec<Column>,
    rows: Vec<Vec<String>>,
    window: Rows,
    sort: Option<Sort>,
    width: Option<f64>,
    gap: f64,
}

impl Table {
    pub fn new(
        id: WidgetId,
        label: impl Into<String>,
        columns: Vec<Column>,
        rows: Vec<Vec<String>>,
    ) -> Self {
        let mut window = Rows::new(rows.len());
        window.header = 1;
        Self {
            interaction: Interaction::new(id),
            label: label.into(),
            columns,
            rows,
            window,
            sort: None,
            width: None,
            gap: 1.0,
        }
    }

    pub fn columns(&self) -> &[Column] {
        &self.columns
    }

    pub fn rows(&self) -> &[Vec<String>] {
        &self.rows
    }

    /// Troca as linhas, mantendo cursor e seleção dentro da nova quantidade.
    pub fn set_rows(&mut self, rows: Vec<Vec<String>>) {
        self.window.set_len(rows.len());
        self.rows = rows;
    }

    pub fn sort(&self) -> Option<Sort> {
        self.sort
    }

    /// Registra a ordenação exibida no cabeçalho, sem emitir ação.
    pub fn set_sort(&mut self, sort: Option<Sort>) {
        self.sort = sort.filter(|sort| sort.column < self.columns.len());
    }

    /// Pede a ordenação de uma coluna como um clique no cabeçalho, para
    /// comandos de teclado da aplicação.
    pub fn request_sort(&mut self, column: usize) -> Option<Sort> {
        (column < self.columns.len()).then(|| {
            let descending = self
                .sort
                .is_some_and(|sort| sort.column == column && !sort.descending);
            let sort = Sort { column, descending };
            self.sort = Some(sort);
            sort
        })
    }

    /// Tamanho lógico total, com o cabeçalho.
    pub fn set_size(&mut self, width: f64, height: f64) {
        self.width = (width.is_finite() && width > 0.0).then_some(width);
        self.window.set_height(height);
    }

    /// Espaço lógico entre colunas. Valores negativos são ignorados.
    pub fn set_column_gap(&mut self, gap: f64) {
        if gap.is_finite() && gap >= 0.0 {
            self.gap = gap;
        }
    }

    rows_accessors!(window);

    fn handle(
        &mut self,
        event: Event<'_>,
        _context: Option<&mut EventContext>,
    ) -> EventResponse<TableAction> {
        if let Some(response) = common(&mut self.interaction, &event) {
            return response;
        }
        match self.window.handle(&event) {
            Some(RowOutcome::HeaderClicked(x)) => {
                let sort = column_at(&self.columns, self.width, self.gap, x)
                    .and_then(|column| self.request_sort(column));
                handled(sort.map(TableAction::SortRequested))
            }
            outcome => rows_response(outcome, |outcome| {
                ListAction::from_rows(outcome).map(TableAction::Row)
            }),
        }
    }

    fn make_view(&self) -> TableView<'_> {
        TableView {
            columns: &self.columns,
            rows: &self.rows,
            sort: self.sort,
            window: self.window.view(),
            column: None,
            editing: None,
        }
    }
}

data_widget!(Table, TableAction, TableView<'a>, |this| this.rows.len());

/// Ação da grade editável.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GridAction {
    Table(TableAction),
    /// O cursor foi para a coluna.
    ColumnMoved(usize),
    /// Enter em uma célula não editável.
    CellActivated {
        row: usize,
        column: usize,
    },
    /// A edição da célula foi confirmada e o valor já está na grade.
    CellEdited {
        row: usize,
        column: usize,
    },
}

/// Tabela com cursor de célula e edição em linha.
///
/// Esquerda e Direita movem a coluna. Enter ou F2 editam a célula quando a
/// grade é editável; durante a edição, Enter confirma e Escape descarta. A
/// perda de foco confirma. Sem edição, Enter emite `CellActivated`.
#[derive(Clone, Debug, PartialEq)]
pub struct DataGrid {
    table: Table,
    column: usize,
    editable: bool,
    editing: Option<TextEdit>,
}

impl DataGrid {
    pub fn new(
        id: WidgetId,
        label: impl Into<String>,
        columns: Vec<Column>,
        rows: Vec<Vec<String>>,
    ) -> Self {
        Self {
            table: Table::new(id, label, columns, rows),
            column: 0,
            editable: true,
            editing: None,
        }
    }

    pub fn table(&self) -> &Table {
        &self.table
    }

    /// Acesso à tabela. Trocar as linhas cancela a edição em andamento.
    pub fn table_mut(&mut self) -> &mut Table {
        self.editing = None;
        &mut self.table
    }

    pub fn column(&self) -> usize {
        self.column
    }

    pub fn set_editable(&mut self, editable: bool) {
        self.editable = editable;
        if !editable {
            self.editing = None;
        }
    }

    pub fn is_editing(&self) -> bool {
        self.editing.is_some()
    }

    fn cell(&self) -> Option<&String> {
        self.table
            .rows
            .get(self.table.window.cursor)
            .and_then(|row| row.get(self.column))
    }

    fn commit(&mut self) -> Option<GridAction> {
        let edit = self.editing.take()?;
        let (row, column) = (self.table.window.cursor, self.column);
        let cells = self.table.rows.get_mut(row)?;
        if cells.len() <= column {
            cells.resize(column + 1, String::new());
        }
        if cells[column] == edit.text() {
            return None;
        }
        cells[column] = edit.text().to_owned();
        Some(GridAction::CellEdited { row, column })
    }

    fn handle(
        &mut self,
        event: Event<'_>,
        context: Option<&mut EventContext>,
    ) -> EventResponse<GridAction> {
        if let Event::FocusChanged(false) = event {
            let action = self.commit();
            let _ = self.table.interaction.handle(&event, None);
            return handled(action);
        }
        if let Some(edit) = self.editing.as_mut() {
            if !self.table.interaction.enabled() {
                self.editing = None;
                return EventResponse::Ignored;
            }
            return match event {
                Event::Text(text) | Event::Paste(text) => {
                    edit.insert(text);
                    handled(None)
                }
                Event::Key {
                    chord,
                    state: KeyState::Press | KeyState::Repeat,
                } => match chord.key {
                    Key::Enter if chord.modifiers == crate::Modifiers::default() => {
                        handled(self.commit())
                    }
                    Key::Escape if chord.modifiers == crate::Modifiers::default() => {
                        self.editing = None;
                        handled(None)
                    }
                    key => match edit.handle_key(key, chord.modifiers) {
                        Some(_) => handled(None),
                        None => EventResponse::Ignored,
                    },
                },
                _ => EventResponse::Ignored,
            };
        }
        let columns = self.table.columns.len();
        if self.table.interaction.enabled()
            && !self.table.rows.is_empty()
            && columns > 0
            && let Event::Key {
                chord,
                state: KeyState::Press | KeyState::Repeat,
            } = event
            && chord.modifiers == crate::Modifiers::default()
        {
            self.column = self.column.min(columns - 1);
            let target = match chord.key {
                Key::Left => Some(self.column.saturating_sub(1)),
                Key::Right => Some((self.column + 1).min(columns - 1)),
                Key::Enter | Key::Function(2) => {
                    let row = self.table.window.cursor;
                    if self.editable {
                        self.editing =
                            Some(TextEdit::new(self.cell().cloned().unwrap_or_default()));
                        return handled(None);
                    }
                    return handled(Some(GridAction::CellActivated {
                        row,
                        column: self.column,
                    }));
                }
                _ => None,
            };
            if let Some(target) = target {
                let moved = target != self.column;
                self.column = target;
                return handled(moved.then_some(GridAction::ColumnMoved(target)));
            }
        }
        if let Event::Pointer(pointer) = event
            && pointer.action == crate::PointerAction::Press(crate::PointerButton::Left)
            && pointer.y >= self.table.window.row_height
            && let Some(column) = column_at(
                &self.table.columns,
                self.table.width,
                self.table.gap,
                pointer.x,
            )
        {
            self.column = column;
        }
        match self.table.handle(event, context) {
            EventResponse::Ignored => EventResponse::Ignored,
            EventResponse::Handled { action, redraw } => EventResponse::Handled {
                action: action.map(GridAction::Table),
                redraw,
            },
        }
    }

    fn make_view(&self) -> TableView<'_> {
        let mut view = self.table.make_view();
        view.column = Some(self.column.min(self.table.columns.len().saturating_sub(1)));
        view.editing = self.editing.as_ref();
        view
    }
}

impl Widget for DataGrid {
    type Action = GridAction;
    type View<'a> = TableView<'a>;

    fn id(&self) -> WidgetId {
        self.table.id()
    }

    fn properties(&self) -> WidgetProperties<'_> {
        self.table.properties()
    }

    fn state(&self) -> WidgetState {
        self.table.state()
    }

    fn handle_event(&mut self, event: Event<'_>) -> EventResponse<GridAction> {
        self.handle(event, None)
    }

    fn handle_routed_event(
        &mut self,
        event: Event<'_>,
        context: &mut EventContext,
    ) -> EventResponse<GridAction> {
        self.handle(event, Some(context))
    }

    fn view(&self) -> TableView<'_> {
        self.make_view()
    }
}

/// Nó de árvore.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeNode {
    pub label: String,
    pub children: Vec<TreeNode>,
    pub expanded: bool,
    /// Mostra o nó como expansível mesmo sem filhos, para carga sob demanda.
    pub lazy: bool,
}

impl TreeNode {
    pub fn leaf(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            children: Vec::new(),
            expanded: false,
            lazy: false,
        }
    }

    pub fn branch(label: impl Into<String>, children: Vec<TreeNode>) -> Self {
        Self {
            children,
            ..Self::leaf(label)
        }
    }

    /// Nó cujos filhos a aplicação carrega ao receber `Expanded`.
    pub fn lazy(label: impl Into<String>) -> Self {
        Self {
            lazy: true,
            ..Self::leaf(label)
        }
    }

    pub fn expandable(&self) -> bool {
        self.lazy || !self.children.is_empty()
    }
}

/// Caminho de índices da raiz até um nó.
pub type TreePath = Vec<usize>;

/// Linha visível da árvore.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeRow {
    pub path: TreePath,
    pub depth: usize,
    pub expandable: bool,
    pub expanded: bool,
}

/// Ação da árvore.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TreeAction {
    CursorMoved(TreePath),
    Selected(TreePath),
    Expanded(TreePath),
    Collapsed(TreePath),
    Activated(TreePath),
}

/// Dados de apresentação da árvore.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TreeView<'a> {
    pub roots: &'a [TreeNode],
    pub rows: &'a [TreeRow],
    pub window: RowsView<'a>,
}

impl<'a> TreeView<'a> {
    /// Rótulo do nó de uma linha visível.
    pub fn label(&self, row: &TreeRow) -> &'a str {
        node(self.roots, &row.path).map_or("", |node| node.label.as_str())
    }
}

fn node<'a>(roots: &'a [TreeNode], path: &[usize]) -> Option<&'a TreeNode> {
    let (first, rest) = path.split_first()?;
    rest.iter()
        .try_fold(roots.get(*first)?, |node, &index| node.children.get(index))
}

fn node_mut<'a>(roots: &'a mut [TreeNode], path: &[usize]) -> Option<&'a mut TreeNode> {
    let (first, rest) = path.split_first()?;
    rest.iter()
        .try_fold(roots.get_mut(*first)?, |node, &index| {
            node.children.get_mut(index)
        })
}

fn flatten(nodes: &[TreeNode], prefix: &mut TreePath, rows: &mut Vec<TreeRow>) {
    for (index, child) in nodes.iter().enumerate() {
        prefix.push(index);
        rows.push(TreeRow {
            path: prefix.clone(),
            depth: prefix.len() - 1,
            expandable: child.expandable(),
            expanded: child.expanded && child.expandable(),
        });
        if child.expanded {
            flatten(&child.children, prefix, rows);
        }
        prefix.pop();
    }
}

/// Árvore com expansão, seleção única e carga sob demanda.
///
/// Cima e Baixo percorrem as linhas visíveis. Direita expande o nó ou vai ao
/// primeiro filho; Esquerda recolhe o nó ou vai ao pai. Espaço seleciona e
/// Enter ativa. Um clique na área do recuo e do marcador alterna a expansão;
/// no rótulo, seleciona. O recuo por nível vem de [`Tree::set_indent`].
#[derive(Clone, Debug, PartialEq)]
pub struct Tree {
    interaction: Interaction,
    label: String,
    roots: Vec<TreeNode>,
    rows: Vec<TreeRow>,
    window: Rows,
    selected: Option<TreePath>,
    indent: f64,
}

impl Tree {
    pub fn new(id: WidgetId, label: impl Into<String>, roots: Vec<TreeNode>) -> Self {
        let mut tree = Self {
            interaction: Interaction::new(id),
            label: label.into(),
            roots,
            rows: Vec::new(),
            window: Rows::new(0),
            selected: None,
            indent: 2.0,
        };
        tree.window.set_mode(SelectionMode::None);
        tree.refresh();
        tree
    }

    pub fn roots(&self) -> &[TreeNode] {
        &self.roots
    }

    /// Nó no caminho, para leitura.
    pub fn node(&self, path: &[usize]) -> Option<&TreeNode> {
        node(&self.roots, path)
    }

    /// Nó no caminho, para a aplicação trocar filhos. Chame [`Tree::refresh`] depois.
    pub fn node_mut(&mut self, path: &[usize]) -> Option<&mut TreeNode> {
        node_mut(&mut self.roots, path)
    }

    /// Recalcula as linhas visíveis, mantendo o cursor no mesmo nó quando ele continua visível.
    pub fn refresh(&mut self) {
        let current = self
            .rows
            .get(self.window.cursor)
            .map(|row| row.path.clone());
        self.rows.clear();
        flatten(&self.roots, &mut Vec::new(), &mut self.rows);
        self.window.set_len(self.rows.len());
        if let Some(path) = current
            && let Some(index) = self.position(&path)
        {
            self.window.set_cursor(index);
        }
        if self
            .selected
            .as_ref()
            .is_some_and(|path| node(&self.roots, path).is_none())
        {
            self.selected = None;
        }
    }

    fn position(&self, path: &[usize]) -> Option<usize> {
        self.rows.iter().position(|row| row.path == path)
    }

    pub fn cursor_path(&self) -> Option<&TreePath> {
        self.rows.get(self.window.cursor).map(|row| &row.path)
    }

    pub fn selected(&self) -> Option<&TreePath> {
        self.selected.as_ref()
    }

    /// Seleciona sem emitir ação e expande os ancestrais para o nó aparecer.
    pub fn select(&mut self, path: Option<TreePath>) {
        let Some(path) = path.filter(|path| node(&self.roots, path).is_some()) else {
            self.selected = None;
            return;
        };
        for depth in 1..path.len() {
            if let Some(ancestor) = node_mut(&mut self.roots, &path[..depth]) {
                ancestor.expanded = true;
            }
        }
        self.refresh();
        if let Some(index) = self.position(&path) {
            self.window.set_cursor(index);
        }
        self.selected = Some(path);
    }

    pub fn set_height(&mut self, height: f64) {
        self.window.set_height(height);
    }

    pub fn set_row_height(&mut self, height: f64) {
        self.window.set_row_height(height);
    }

    /// Largura lógica do recuo por nível. Valores negativos são ignorados.
    pub fn set_indent(&mut self, indent: f64) {
        if indent.is_finite() && indent >= 0.0 {
            self.indent = indent;
        }
    }

    pub fn offset(&self) -> usize {
        self.window.offset
    }

    pub fn interaction(&self) -> &Interaction {
        &self.interaction
    }

    pub fn interaction_mut(&mut self) -> &mut Interaction {
        &mut self.interaction
    }

    fn set_expanded(&mut self, index: usize, expanded: bool) -> Option<TreeAction> {
        let row = self.rows.get(index)?;
        if !row.expandable || row.expanded == expanded {
            return None;
        }
        let path = row.path.clone();
        node_mut(&mut self.roots, &path)?.expanded = expanded;
        self.refresh();
        Some(if expanded {
            TreeAction::Expanded(path)
        } else {
            TreeAction::Collapsed(path)
        })
    }

    fn go(&mut self, index: usize) -> EventResponse<TreeAction> {
        if index == self.window.cursor {
            return handled(None);
        }
        self.window.set_cursor(index);
        handled(Some(TreeAction::CursorMoved(self.rows[index].path.clone())))
    }

    fn select_cursor(&mut self) -> EventResponse<TreeAction> {
        let path = self.rows[self.window.cursor].path.clone();
        if self.selected.as_ref() == Some(&path) {
            return handled(None);
        }
        self.selected = Some(path.clone());
        handled(Some(TreeAction::Selected(path)))
    }

    fn handle(
        &mut self,
        event: Event<'_>,
        _context: Option<&mut EventContext>,
    ) -> EventResponse<TreeAction> {
        if let Some(response) = common(&mut self.interaction, &event) {
            return response;
        }
        if self.rows.is_empty() {
            return EventResponse::Ignored;
        }
        let cursor = self.window.cursor;
        if let Event::Key {
            chord,
            state: KeyState::Press | KeyState::Repeat,
        } = event
            && chord.modifiers == crate::Modifiers::default()
        {
            let row = &self.rows[cursor];
            match chord.key {
                Key::Right if row.expandable && !row.expanded => {
                    return handled(self.set_expanded(cursor, true));
                }
                Key::Right if row.expanded => {
                    let child = cursor + 1;
                    return if self
                        .rows
                        .get(child)
                        .is_some_and(|next| next.depth > row.depth)
                    {
                        self.go(child)
                    } else {
                        handled(None)
                    };
                }
                Key::Right => return handled(None),
                Key::Left if row.expanded => return handled(self.set_expanded(cursor, false)),
                Key::Left => {
                    let parent = row.path[..row.path.len() - 1].to_vec();
                    return match self.position(&parent) {
                        Some(index) if !parent.is_empty() => self.go(index),
                        _ => handled(None),
                    };
                }
                Key::Char(' ') => return self.select_cursor(),
                Key::Enter => {
                    return handled(Some(TreeAction::Activated(row.path.clone())));
                }
                _ => {}
            }
        }
        if let Event::Pointer(pointer) = event
            && pointer.action == crate::PointerAction::Press(crate::PointerButton::Left)
        {
            let index =
                self.window.offset + (pointer.y / self.window.row_height).floor().max(0.0) as usize;
            let Some(row) = self.rows.get(index) else {
                return handled(None);
            };
            let toggle_area = (row.depth + 1) as f64 * self.indent;
            if row.expandable && pointer.x < toggle_area {
                let expanded = !row.expanded;
                self.window.set_cursor(index);
                return handled(self.set_expanded(index, expanded));
            }
            self.window.set_cursor(index);
            return self.select_cursor();
        }
        match self.window.handle(&event) {
            Some(RowOutcome::Moved(index)) => {
                handled(Some(TreeAction::CursorMoved(self.rows[index].path.clone())))
            }
            Some(_) => handled(None),
            None => EventResponse::Ignored,
        }
    }

    fn make_view(&self) -> TreeView<'_> {
        TreeView {
            roots: &self.roots,
            rows: &self.rows,
            window: self.window.view(),
        }
    }
}

data_widget!(Tree, TreeAction, TreeView<'a>, |this| this.rows.len());
