//! Componentes especializados: linha de comando, resultados, inspetor e saída.

use super::{
    Interaction, TextEdit, Tone,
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

fn plain(modifiers: crate::Modifiers) -> bool {
    modifiers == crate::Modifiers::default()
}

fn common<A>(interaction: &mut Interaction, event: &Event<'_>) -> Option<EventResponse<A>> {
    if let Event::FocusChanged(_) = event {
        let _ = interaction.handle(event, None);
        return Some(handled(None));
    }
    (!interaction.enabled()).then_some(EventResponse::Ignored)
}

macro_rules! special_widget {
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

/// Ação da linha de comando.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandAction {
    /// O texto mudou. A aplicação pode atualizar a sugestão.
    Changed,
    /// Enter confirmou o comando, já registrado no histórico.
    Submitted(String),
}

/// Dados de apresentação da linha de comando.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommandView<'a> {
    pub prompt: &'a str,
    pub edit: &'a TextEdit,
    /// Restante da sugestão depois do texto digitado, exibido apagado.
    pub ghost: Option<&'a str>,
}

/// Linha de comando com prompt, histórico e sugestão em linha.
///
/// Edita como o campo de texto. Cima e Baixo percorrem o histórico, guardando o
/// rascunho. Com o cursor no fim, Direita ou End aceitam a sugestão definida
/// pela aplicação. Enter emite o comando, guarda no histórico (sem repetir o
/// último) e limpa a linha. Escape limpa a linha.
#[derive(Clone, Debug, PartialEq)]
pub struct CommandInput {
    interaction: Interaction,
    label: String,
    prompt: String,
    edit: TextEdit,
    history: Vec<String>,
    position: Option<usize>,
    draft: String,
    suggestion: Option<String>,
    limit: usize,
}

impl CommandInput {
    pub fn new(id: WidgetId, label: impl Into<String>, prompt: impl Into<String>) -> Self {
        Self {
            interaction: Interaction::new(id),
            label: label.into(),
            prompt: prompt.into(),
            edit: TextEdit::default(),
            history: Vec::new(),
            position: None,
            draft: String::new(),
            suggestion: None,
            limit: 500,
        }
    }

    pub fn text(&self) -> &str {
        self.edit.text()
    }

    pub fn set_text(&mut self, text: impl Into<String>) {
        self.edit.set_text(text);
        self.position = None;
    }

    pub fn history(&self) -> &[String] {
        &self.history
    }

    /// Carrega um histórico salvo, do mais antigo para o mais recente.
    pub fn set_history(&mut self, history: Vec<String>) {
        self.history = history;
        let excess = self.history.len().saturating_sub(self.limit);
        self.history.drain(..excess);
        self.position = None;
    }

    /// Quantidade máxima de comandos guardados, pelo menos um.
    pub fn set_history_limit(&mut self, limit: usize) {
        self.limit = limit.max(1);
        let excess = self.history.len().saturating_sub(self.limit);
        self.history.drain(..excess);
    }

    /// Sugestão completa para o texto atual. Só aparece se começar pelo texto.
    pub fn set_suggestion(&mut self, suggestion: Option<String>) {
        self.suggestion = suggestion;
    }

    fn ghost(&self) -> Option<&str> {
        let text = self.edit.text();
        self.suggestion
            .as_deref()
            .filter(|suggestion| !text.is_empty() && suggestion.len() > text.len())
            .and_then(|suggestion| suggestion.strip_prefix(text))
    }

    fn recall(&mut self, older: bool) -> EventResponse<CommandAction> {
        if self.history.is_empty() {
            return handled(None);
        }
        let last = self.history.len() - 1;
        let next = match (self.position, older) {
            (None, true) => {
                self.draft = self.edit.text().to_owned();
                Some(last)
            }
            (None, false) => return handled(None),
            (Some(index), true) => Some(index.saturating_sub(1)),
            (Some(index), false) if index < last => Some(index + 1),
            (Some(_), false) => None,
        };
        self.position = next;
        let text = match next {
            Some(index) => self.history[index].clone(),
            None => std::mem::take(&mut self.draft),
        };
        self.edit.set_text(text);
        handled(Some(CommandAction::Changed))
    }

    fn submit(&mut self) -> EventResponse<CommandAction> {
        let command = self.edit.text().to_owned();
        if !command.trim().is_empty() && self.history.last() != Some(&command) {
            self.history.push(command.clone());
            let excess = self.history.len().saturating_sub(self.limit);
            self.history.drain(..excess);
        }
        self.edit.set_text("");
        self.position = None;
        self.suggestion = None;
        handled(Some(CommandAction::Submitted(command)))
    }

    fn handle(
        &mut self,
        event: Event<'_>,
        _context: Option<&mut EventContext>,
    ) -> EventResponse<CommandAction> {
        if let Some(response) = common(&mut self.interaction, &event) {
            return response;
        }
        match event {
            Event::Text(text) | Event::Paste(text) => {
                let changed = self.edit.insert(text);
                self.position = None;
                handled(changed.then_some(CommandAction::Changed))
            }
            Event::Key {
                chord,
                state: KeyState::Press | KeyState::Repeat,
            } => {
                let at_end = self.edit.cursor() == self.edit.text().len();
                if plain(chord.modifiers) {
                    match chord.key {
                        Key::Up => return self.recall(true),
                        Key::Down => return self.recall(false),
                        Key::Enter => return self.submit(),
                        Key::Escape if !self.edit.text().is_empty() => {
                            self.edit.set_text("");
                            self.position = None;
                            return handled(Some(CommandAction::Changed));
                        }
                        Key::Right | Key::End if at_end => {
                            if let Some(ghost) = self.ghost().map(str::to_owned) {
                                self.edit.insert(&ghost);
                                return handled(Some(CommandAction::Changed));
                            }
                        }
                        _ => {}
                    }
                }
                match self.edit.handle_key(chord.key, chord.modifiers) {
                    Some(changed) => {
                        if changed {
                            self.position = None;
                        }
                        handled(changed.then_some(CommandAction::Changed))
                    }
                    None => EventResponse::Ignored,
                }
            }
            _ => EventResponse::Ignored,
        }
    }

    fn make_view(&self) -> CommandView<'_> {
        CommandView {
            prompt: &self.prompt,
            edit: &self.edit,
            ghost: self.ghost(),
        }
    }
}

special_widget!(CommandInput, CommandAction, CommandView<'a>, |_this| true);

/// Resultado de busca ou de comando.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResultItem {
    pub title: String,
    pub detail: Option<String>,
    /// Trechos do título que casaram com a busca, em bytes, crescentes.
    pub matches: Vec<(usize, usize)>,
    /// Texto curto à direita, como um atalho ou uma categoria.
    pub hint: Option<String>,
}

impl ResultItem {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            detail: None,
            matches: Vec::new(),
            hint: None,
        }
    }

    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn with_hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// Trechos casados. Intervalos inválidos ou fora de fronteiras de caractere
    /// são descartados, e os demais ficam em ordem sem sobreposição.
    pub fn with_matches(mut self, mut matches: Vec<(usize, usize)>) -> Self {
        matches.retain(|&(start, end)| {
            start < end
                && end <= self.title.len()
                && self.title.is_char_boundary(start)
                && self.title.is_char_boundary(end)
        });
        matches.sort_unstable();
        let mut merged: Vec<(usize, usize)> = Vec::with_capacity(matches.len());
        for (start, end) in matches {
            match merged.last_mut() {
                Some(last) if start <= last.1 => last.1 = last.1.max(end),
                _ => merged.push((start, end)),
            }
        }
        self.matches = merged;
        self
    }
}

/// Dados de apresentação da lista de resultados.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResultListView<'a> {
    pub items: &'a [ResultItem],
    pub rows: RowsView<'a>,
    /// Texto exibido quando não há resultados.
    pub empty: &'a str,
}

/// Ação da lista de resultados.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResultAction {
    CursorMoved(usize),
    Activated(usize),
}

/// Lista de resultados com trechos destacados, detalhe e dica.
///
/// Usa a navegação das listas, sem seleção: Enter ou clique ativam. Pensada
/// para ficar abaixo de um campo de busca ou de uma [`CommandInput`]; o campo
/// pode repassar Cima, Baixo e Enter a ela.
#[derive(Clone, Debug, PartialEq)]
pub struct ResultList {
    interaction: Interaction,
    label: String,
    items: Vec<ResultItem>,
    rows: Rows,
    empty: String,
}

impl ResultList {
    pub fn new(id: WidgetId, label: impl Into<String>) -> Self {
        let mut rows = Rows::new(0);
        rows.set_mode(SelectionMode::None);
        Self {
            interaction: Interaction::new(id),
            label: label.into(),
            items: Vec::new(),
            rows,
            empty: "Nenhum resultado".to_owned(),
        }
    }

    /// Troca os resultados e volta o cursor ao primeiro.
    pub fn set_items(&mut self, items: Vec<ResultItem>) {
        self.rows.set_len(items.len());
        self.rows.set_cursor(0);
        self.items = items;
    }

    pub fn items(&self) -> &[ResultItem] {
        &self.items
    }

    pub fn cursor(&self) -> usize {
        self.rows.cursor
    }

    pub fn set_empty_text(&mut self, text: impl Into<String>) {
        self.empty = text.into();
    }

    pub fn set_height(&mut self, height: f64) {
        self.rows.set_height(height);
    }

    pub fn set_row_height(&mut self, height: f64) {
        self.rows.set_row_height(height);
    }

    fn handle(
        &mut self,
        event: Event<'_>,
        _context: Option<&mut EventContext>,
    ) -> EventResponse<ResultAction> {
        if let Some(response) = common(&mut self.interaction, &event) {
            return response;
        }
        if let Event::Pointer(pointer) = event
            && pointer.action == crate::PointerAction::Press(crate::PointerButton::Left)
        {
            let line = (pointer.y / self.rows.row_height).floor();
            let row = self.rows.offset + line.max(0.0) as usize;
            if line < 0.0 || row >= self.items.len() {
                return handled(None);
            }
            self.rows.set_cursor(row);
            return handled(Some(ResultAction::Activated(row)));
        }
        match self.rows.handle(&event) {
            Some(RowOutcome::Activated(index)) => handled(Some(ResultAction::Activated(index))),
            Some(RowOutcome::Moved(index)) => handled(Some(ResultAction::CursorMoved(index))),
            Some(_) => handled(None),
            None => EventResponse::Ignored,
        }
    }

    fn make_view(&self) -> ResultListView<'_> {
        ResultListView {
            items: &self.items,
            rows: self.rows.view(),
            empty: &self.empty,
        }
    }
}

special_widget!(ResultList, ResultAction, ResultListView<'a>, |this| !this
    .items
    .is_empty());

/// Linha do inspetor: uma seção ou uma propriedade.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Property {
    pub name: String,
    pub value: String,
    pub editable: bool,
    /// Cabeçalho de seção, sem valor.
    pub section: bool,
}

impl Property {
    pub fn new(name: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            value: value.into(),
            editable: false,
            section: false,
        }
    }

    pub fn editable(mut self) -> Self {
        self.editable = true;
        self
    }

    pub fn section(name: impl Into<String>) -> Self {
        Self {
            section: true,
            ..Self::new(name, "")
        }
    }
}

/// Ação do inspetor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InspectorAction {
    CursorMoved(usize),
    /// O valor da propriedade foi editado e confirmado.
    Edited(usize),
    /// Enter em uma propriedade não editável.
    Activated(usize),
}

/// Dados de apresentação do inspetor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InspectorView<'a> {
    pub properties: &'a [Property],
    pub rows: RowsView<'a>,
    pub editing: Option<&'a TextEdit>,
}

/// Grade de propriedades nome e valor, com seções e edição em linha.
///
/// A navegação é a das listas e pula cabeçalhos de seção. Enter ou F2 editam
/// uma propriedade editável; Enter confirma e Escape descarta. A perda de
/// foco confirma.
#[derive(Clone, Debug, PartialEq)]
pub struct Inspector {
    interaction: Interaction,
    label: String,
    properties: Vec<Property>,
    rows: Rows,
    editing: Option<TextEdit>,
}

impl Inspector {
    pub fn new(id: WidgetId, label: impl Into<String>, properties: Vec<Property>) -> Self {
        let mut rows = Rows::new(properties.len());
        rows.set_mode(SelectionMode::None);
        let mut inspector = Self {
            interaction: Interaction::new(id),
            label: label.into(),
            properties,
            rows,
            editing: None,
        };
        inspector.skip_sections(true);
        inspector
    }

    pub fn properties(&self) -> &[Property] {
        &self.properties
    }

    /// Troca as propriedades e cancela a edição.
    pub fn set_properties(&mut self, properties: Vec<Property>) {
        self.rows.set_len(properties.len());
        self.properties = properties;
        self.editing = None;
        self.skip_sections(true);
    }

    pub fn cursor(&self) -> usize {
        self.rows.cursor
    }

    pub fn is_editing(&self) -> bool {
        self.editing.is_some()
    }

    pub fn set_height(&mut self, height: f64) {
        self.rows.set_height(height);
    }

    /// Tira o cursor de um cabeçalho de seção, na direção do movimento ou,
    /// sem propriedade nessa direção, na oposta.
    fn skip_sections(&mut self, forward: bool) {
        let cursor = self.rows.cursor;
        let properties = &self.properties;
        if properties
            .get(cursor)
            .is_none_or(|property| !property.section)
        {
            return;
        }
        let after = (cursor + 1..properties.len()).find(|&i| !properties[i].section);
        let before = (0..cursor).rev().find(|&i| !properties[i].section);
        let target = if forward {
            after.or(before)
        } else {
            before.or(after)
        };
        if let Some(target) = target {
            self.rows.set_cursor(target);
        }
    }

    fn commit(&mut self) -> Option<InspectorAction> {
        let edit = self.editing.take()?;
        let index = self.rows.cursor;
        let property = self.properties.get_mut(index)?;
        if property.value == edit.text() {
            return None;
        }
        property.value = edit.text().to_owned();
        Some(InspectorAction::Edited(index))
    }

    fn handle(
        &mut self,
        event: Event<'_>,
        _context: Option<&mut EventContext>,
    ) -> EventResponse<InspectorAction> {
        if let Event::FocusChanged(false) = event {
            let action = self.commit();
            let _ = self.interaction.handle(&event, None);
            return handled(action);
        }
        if let Some(response) = common(&mut self.interaction, &event) {
            return response;
        }
        if let Some(edit) = self.editing.as_mut() {
            return match event {
                Event::Text(text) | Event::Paste(text) => {
                    edit.insert(text);
                    handled(None)
                }
                Event::Key {
                    chord,
                    state: KeyState::Press | KeyState::Repeat,
                } => match chord.key {
                    Key::Enter if plain(chord.modifiers) => handled(self.commit()),
                    Key::Escape if plain(chord.modifiers) => {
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
        if let Event::Key {
            chord,
            state: KeyState::Press | KeyState::Repeat,
        } = event
            && plain(chord.modifiers)
            && matches!(chord.key, Key::Enter | Key::Function(2))
        {
            let index = self.rows.cursor;
            return match self.properties.get(index) {
                Some(property) if property.editable && !property.section => {
                    self.editing = Some(TextEdit::new(property.value.clone()));
                    handled(None)
                }
                Some(property) if !property.section => {
                    handled(Some(InspectorAction::Activated(index)))
                }
                _ => handled(None),
            };
        }
        let before = self.rows.cursor;
        let forward = !matches!(event, Event::Key { chord, .. } if matches!(chord.key, Key::Up | Key::PageUp | Key::Home));
        match self.rows.handle(&event) {
            Some(_) => {
                self.skip_sections(forward);
                let moved = self.rows.cursor != before;
                handled(moved.then_some(InspectorAction::CursorMoved(self.rows.cursor)))
            }
            None => EventResponse::Ignored,
        }
    }

    fn make_view(&self) -> InspectorView<'_> {
        InspectorView {
            properties: &self.properties,
            rows: self.rows.view(),
            editing: self.editing.as_ref(),
        }
    }
}

special_widget!(Inspector, InspectorAction, InspectorView<'a>, |this| this
    .properties
    .iter()
    .any(|property| !property.section));

/// Linha da saída.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutputLine {
    pub text: String,
    pub tone: Tone,
}

/// Ação da saída.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutputAction {
    /// O acompanhamento do fim foi ligado ou desligado pela rolagem.
    FollowChanged(bool),
}

/// Dados de apresentação da saída.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OutputView<'a> {
    pub lines: &'a [OutputLine],
    /// Primeira linha visível.
    pub offset: usize,
    /// Mostra sempre as últimas linhas.
    pub follow: bool,
}

/// Saída somente de acréscimo, como um registro ou a saída de um processo.
///
/// Acompanha o fim por padrão. Rolar para cima desliga o acompanhamento; End
/// ou rolar até o fim o religam. Guarda no máximo [`OutputBuffer::set_limit`]
/// linhas, descartando as mais antigas.
#[derive(Clone, Debug, PartialEq)]
pub struct OutputBuffer {
    interaction: Interaction,
    label: String,
    lines: Vec<OutputLine>,
    partial: bool,
    offset: usize,
    viewport: usize,
    follow: bool,
    limit: usize,
    row_height: f64,
}

impl OutputBuffer {
    pub fn new(id: WidgetId, label: impl Into<String>) -> Self {
        Self {
            interaction: Interaction::new(id),
            label: label.into(),
            lines: Vec::new(),
            partial: false,
            offset: 0,
            viewport: 0,
            follow: true,
            limit: 10_000,
            row_height: 1.0,
        }
    }

    pub fn lines(&self) -> &[OutputLine] {
        &self.lines
    }

    pub fn is_following(&self) -> bool {
        self.follow
    }

    /// Quantidade máxima de linhas, pelo menos uma.
    pub fn set_limit(&mut self, limit: usize) {
        self.limit = limit.max(1);
        self.trim();
        self.settle();
    }

    pub fn set_height(&mut self, height: f64) {
        self.viewport = if height.is_finite() && height > 0.0 {
            (height / self.row_height).floor() as usize
        } else {
            0
        };
        self.settle();
    }

    pub fn set_row_height(&mut self, height: f64) {
        if height.is_finite() && height > 0.0 {
            self.row_height = height;
        }
    }

    /// Acrescenta texto com o tom. Quebras de linha iniciam linhas novas; um
    /// trecho sem quebra final continua na próxima chamada com o mesmo tom.
    pub fn append(&mut self, text: &str, tone: Tone) {
        for (index, piece) in text.split('\n').enumerate() {
            let piece = piece.strip_suffix('\r').unwrap_or(piece);
            let continues = index == 0 && self.partial;
            match self.lines.last_mut() {
                Some(last) if continues => last.text.push_str(piece),
                _ => self.lines.push(OutputLine {
                    text: piece.to_owned(),
                    tone,
                }),
            }
        }
        self.partial = !text.ends_with('\n');
        if !self.partial
            && let Some(last) = self.lines.last()
            && last.text.is_empty()
        {
            self.lines.pop();
        }
        self.trim();
        self.settle();
    }

    pub fn clear(&mut self) {
        self.lines.clear();
        self.partial = false;
        self.offset = 0;
        self.follow = true;
    }

    fn trim(&mut self) {
        let excess = self.lines.len().saturating_sub(self.limit);
        if excess > 0 {
            self.lines.drain(..excess);
            self.offset = self.offset.saturating_sub(excess);
        }
    }

    fn max_offset(&self) -> usize {
        self.lines.len().saturating_sub(self.viewport.max(1))
    }

    fn settle(&mut self) {
        if self.follow {
            self.offset = self.max_offset();
        } else {
            self.offset = self.offset.min(self.max_offset());
        }
    }

    fn scroll_to(&mut self, offset: usize) -> EventResponse<OutputAction> {
        let offset = offset.min(self.max_offset());
        self.offset = offset;
        let follow = offset == self.max_offset();
        if follow == self.follow {
            return handled(None);
        }
        self.follow = follow;
        handled(Some(OutputAction::FollowChanged(follow)))
    }

    fn handle(
        &mut self,
        event: Event<'_>,
        _context: Option<&mut EventContext>,
    ) -> EventResponse<OutputAction> {
        if let Some(response) = common(&mut self.interaction, &event) {
            return response;
        }
        let page = self.viewport.max(1);
        match event {
            Event::Key {
                chord,
                state: KeyState::Press | KeyState::Repeat,
            } if plain(chord.modifiers) => {
                let target = match chord.key {
                    Key::Up => self.offset.saturating_sub(1),
                    Key::Down => self.offset + 1,
                    Key::PageUp => self.offset.saturating_sub(page),
                    Key::PageDown => self.offset + page,
                    Key::Home => 0,
                    Key::End => self.max_offset(),
                    _ => return EventResponse::Ignored,
                };
                self.scroll_to(target)
            }
            Event::Pointer(pointer) => match pointer.action {
                crate::PointerAction::Scroll { vertical, .. } if vertical != 0.0 => {
                    let lines = (vertical / self.row_height).round() as isize;
                    let lines = if lines == 0 {
                        vertical.signum() as isize
                    } else {
                        lines
                    };
                    self.scroll_to(self.offset.saturating_add_signed(lines))
                }
                _ => EventResponse::Ignored,
            },
            _ => EventResponse::Ignored,
        }
    }

    fn make_view(&self) -> OutputView<'_> {
        OutputView {
            lines: &self.lines,
            offset: self.offset,
            follow: self.follow,
        }
    }
}

special_widget!(OutputBuffer, OutputAction, OutputView<'a>, |_this| true);
