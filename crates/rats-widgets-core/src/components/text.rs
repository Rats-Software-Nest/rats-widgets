use unicode_segmentation::UnicodeSegmentation;

use super::Interaction;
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

/// Texto editável em uma linha, com cursor e seleção em fronteiras de grafema.
///
/// Posições são índices de byte UTF-8 sempre alinhados a grafemas.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextEdit {
    text: String,
    cursor: usize,
    anchor: Option<usize>,
}

impl TextEdit {
    pub fn new(text: impl Into<String>) -> Self {
        let text = sanitize(&text.into());
        let cursor = text.len();
        Self {
            text,
            cursor,
            anchor: None,
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// Intervalo selecionado em bytes, em ordem crescente.
    pub fn selection(&self) -> Option<(usize, usize)> {
        let anchor = self.anchor?;
        (anchor != self.cursor).then(|| (anchor.min(self.cursor), anchor.max(self.cursor)))
    }

    /// Substitui o texto e põe o cursor no fim.
    pub fn set_text(&mut self, text: impl Into<String>) {
        *self = Self::new(text);
    }

    pub fn select_all(&mut self) {
        self.anchor = Some(0);
        self.cursor = self.text.len();
    }

    pub fn clear_selection(&mut self) {
        self.anchor = None;
    }

    fn previous(&self, at: usize) -> usize {
        self.text[..at]
            .grapheme_indices(true)
            .next_back()
            .map_or(0, |(index, _)| index)
    }

    fn next(&self, at: usize) -> usize {
        self.text[at..]
            .graphemes(true)
            .next()
            .map_or(at, |grapheme| at + grapheme.len())
    }

    fn previous_word(&self, at: usize) -> usize {
        self.text[..at]
            .split_word_bound_indices()
            .rev()
            .find(|(_, word)| !word.trim().is_empty())
            .map_or(0, |(index, _)| index)
    }

    fn next_word(&self, at: usize) -> usize {
        self.text[at..]
            .split_word_bound_indices()
            .find(|(_, word)| !word.trim().is_empty())
            .map_or(self.text.len(), |(index, word)| at + index + word.len())
    }

    fn move_to(&mut self, target: usize, extend: bool) {
        if extend {
            self.anchor.get_or_insert(self.cursor);
        } else {
            self.anchor = None;
        }
        self.cursor = target;
    }

    fn delete_selection(&mut self) -> bool {
        let Some((start, end)) = self.selection() else {
            self.anchor = None;
            return false;
        };
        self.text.replace_range(start..end, "");
        self.cursor = start;
        self.anchor = None;
        true
    }

    /// Insere texto no cursor, substituindo a seleção. Quebras de linha viram
    /// espaços e outros caracteres de controle são descartados.
    pub fn insert(&mut self, text: &str) -> bool {
        let text = sanitize(text);
        let removed = self.delete_selection();
        if text.is_empty() {
            return removed;
        }
        self.text.insert_str(self.cursor, &text);
        self.cursor += text.len();
        true
    }

    fn delete_range(&mut self, start: usize, end: usize) -> bool {
        if self.delete_selection() {
            return true;
        }
        if start == end {
            return false;
        }
        self.text.replace_range(start..end, "");
        self.cursor = start;
        true
    }

    /// Trata teclas de edição e navegação. Retorna `None` para teclas que não
    /// pertencem ao editor e `Some(alterou_texto)` para as tratadas.
    pub fn handle_key(&mut self, key: Key, modifiers: crate::Modifiers) -> Option<bool> {
        if modifiers.alt || modifiers.super_key {
            return None;
        }
        let word = modifiers.control;
        let extend = modifiers.shift;
        let cursor = self.cursor;
        match key {
            Key::Char('a') | Key::Char('A') if word => {
                self.select_all();
                Some(false)
            }
            Key::Left => {
                let target = match (self.selection(), extend, word) {
                    (Some((start, _)), false, false) => start,
                    (_, _, true) => self.previous_word(cursor),
                    _ => self.previous(cursor),
                };
                self.move_to(target, extend);
                Some(false)
            }
            Key::Right => {
                let target = match (self.selection(), extend, word) {
                    (Some((_, end)), false, false) => end,
                    (_, _, true) => self.next_word(cursor),
                    _ => self.next(cursor),
                };
                self.move_to(target, extend);
                Some(false)
            }
            Key::Home => {
                self.move_to(0, extend);
                Some(false)
            }
            Key::End => {
                self.move_to(self.text.len(), extend);
                Some(false)
            }
            Key::Backspace => {
                let start = if word {
                    self.previous_word(cursor)
                } else {
                    self.previous(cursor)
                };
                Some(self.delete_range(start, cursor))
            }
            Key::Delete => {
                let end = if word {
                    self.next_word(cursor)
                } else {
                    self.next(cursor)
                };
                Some(self.delete_range(cursor, end))
            }
            _ => None,
        }
    }
}

fn sanitize(text: &str) -> String {
    let mut clean = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\r' => {
                if chars.peek() != Some(&'\n') {
                    clean.push(' ');
                }
            }
            '\n' | '\t' => clean.push(' '),
            c if c.is_control() => {}
            c => clean.push(c),
        }
    }
    clean
}

/// Ação de um campo de texto.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextAction {
    /// O texto mudou. Leia o valor com `text()`.
    Changed,
    /// Enter confirmou o texto.
    Submitted,
}

/// Composição IME em andamento, exibida no cursor sem fazer parte do texto.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CompositionView<'a> {
    pub text: &'a str,
    /// Intervalo de seleção da composição, em bytes de `text`.
    pub cursor: Option<(usize, usize)>,
}

/// Dados de apresentação de um campo de texto.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextView<'a> {
    pub label: &'a str,
    pub text: &'a str,
    pub placeholder: &'a str,
    /// Posição do cursor em bytes de `text`.
    pub cursor: usize,
    pub selection: Option<(usize, usize)>,
    pub composition: Option<CompositionView<'a>>,
    /// O renderizador substitui cada grafema por um marcador.
    pub masked: bool,
}

/// Campo de texto de uma linha.
///
/// Edita por grafemas, com seleção por Shift, palavras por Ctrl e Ctrl+A para
/// selecionar tudo. Colagens trocam quebras de linha por espaços. A composição
/// IME aparece no cursor até o backend confirmar o texto com `Event::Text`.
/// Com máscara, a visão pede ao renderizador que oculte os caracteres.
#[derive(Clone, Debug, PartialEq)]
pub struct TextInput {
    interaction: Interaction,
    label: String,
    placeholder: String,
    edit: TextEdit,
    composition: Option<(String, Option<(usize, usize)>)>,
    masked: bool,
}

impl TextInput {
    pub fn new(id: WidgetId, label: impl Into<String>) -> Self {
        Self {
            interaction: Interaction::new(id),
            label: label.into(),
            placeholder: String::new(),
            edit: TextEdit::default(),
            composition: None,
            masked: false,
        }
    }

    pub fn text(&self) -> &str {
        self.edit.text()
    }

    /// Define o texto sem emitir ação.
    pub fn set_text(&mut self, text: impl Into<String>) {
        self.edit.set_text(text);
    }

    pub fn edit(&self) -> &TextEdit {
        &self.edit
    }

    pub fn edit_mut(&mut self) -> &mut TextEdit {
        &mut self.edit
    }

    pub fn set_placeholder(&mut self, placeholder: impl Into<String>) {
        self.placeholder = placeholder.into();
    }

    /// Oculta os caracteres na apresentação, como em campos de senha.
    pub fn set_masked(&mut self, masked: bool) {
        self.masked = masked;
    }

    pub fn is_masked(&self) -> bool {
        self.masked
    }

    pub fn label(&self) -> &str {
        &self.label
    }

    pub fn interaction(&self) -> &Interaction {
        &self.interaction
    }

    pub fn interaction_mut(&mut self) -> &mut Interaction {
        &mut self.interaction
    }

    fn changed(changed: bool) -> EventResponse<TextAction> {
        handled(changed.then_some(TextAction::Changed))
    }

    pub(crate) fn handle(
        &mut self,
        event: Event<'_>,
        context: Option<&mut EventContext>,
    ) -> EventResponse<TextAction> {
        if let Event::FocusChanged(focused) = event {
            let _ = self.interaction.handle(&event, None);
            if !focused {
                self.composition = None;
                self.edit.clear_selection();
            }
            return handled(None);
        }
        if !self.interaction.enabled() {
            return EventResponse::Ignored;
        }
        match event {
            Event::Text(text) | Event::Paste(text) => {
                self.composition = None;
                Self::changed(self.edit.insert(text))
            }
            Event::Composition { text, cursor } => {
                self.composition = (!text.is_empty()).then(|| {
                    let cursor = cursor.filter(|&(start, end)| {
                        start <= end
                            && end <= text.len()
                            && text.is_char_boundary(start)
                            && text.is_char_boundary(end)
                    });
                    (text.to_owned(), cursor)
                });
                handled(None)
            }
            Event::Key {
                chord,
                state: KeyState::Press | KeyState::Repeat,
            } => {
                if self.composition.is_some() {
                    return EventResponse::Ignored;
                }
                let plain = chord.modifiers == crate::Modifiers::default();
                match chord.key {
                    Key::Enter if plain => handled(Some(TextAction::Submitted)),
                    Key::Escape if plain && self.edit.selection().is_some() => {
                        self.edit.clear_selection();
                        handled(None)
                    }
                    key => match self.edit.handle_key(key, chord.modifiers) {
                        Some(changed) => Self::changed(changed),
                        None => EventResponse::Ignored,
                    },
                }
            }
            _ => match self.interaction.handle(&event, context) {
                Some(_) => handled(None),
                None => EventResponse::Ignored,
            },
        }
    }

    pub(crate) fn text_view(&self) -> TextView<'_> {
        TextView {
            label: &self.label,
            text: self.edit.text(),
            placeholder: &self.placeholder,
            cursor: self.edit.cursor(),
            selection: self.edit.selection(),
            composition: self
                .composition
                .as_ref()
                .map(|(text, cursor)| CompositionView {
                    text,
                    cursor: *cursor,
                }),
            masked: self.masked,
        }
    }
}

macro_rules! text_widget {
    ($name:ident, $action:ty, $view:ident, |$this:ident| $inner:expr) => {
        impl Widget for $name {
            type Action = $action;
            type View<'a> = $view<'a>;

            fn id(&self) -> WidgetId {
                let $this = self;
                $inner.interaction.id()
            }

            fn properties(&self) -> WidgetProperties<'_> {
                let $this = self;
                let inner = $inner;
                inner.interaction.properties(Some(&inner.label))
            }

            fn state(&self) -> WidgetState {
                let $this = self;
                $inner.interaction.state()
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

            fn view(&self) -> $view<'_> {
                self.make_view()
            }
        }
    };
}

impl TextInput {
    fn make_view(&self) -> TextView<'_> {
        self.text_view()
    }
}

text_widget!(TextInput, TextAction, TextView, |this| this);

/// Campo de busca. Escape limpa o texto antes de liberar a tecla ao hospedeiro.
#[derive(Clone, Debug, PartialEq)]
pub struct SearchInput {
    input: TextInput,
}

impl SearchInput {
    pub fn new(id: WidgetId, label: impl Into<String>) -> Self {
        Self {
            input: TextInput::new(id, label),
        }
    }

    pub fn input(&self) -> &TextInput {
        &self.input
    }

    pub fn input_mut(&mut self) -> &mut TextInput {
        &mut self.input
    }

    pub fn text(&self) -> &str {
        self.input.text()
    }

    fn handle(
        &mut self,
        event: Event<'_>,
        context: Option<&mut EventContext>,
    ) -> EventResponse<TextAction> {
        if let Event::Key {
            chord,
            state: KeyState::Press,
        } = event
            && chord.key == Key::Escape
            && chord.modifiers == crate::Modifiers::default()
            && self.input.interaction.enabled()
            && self.input.composition.is_none()
            && self.input.edit.selection().is_none()
            && !self.input.text().is_empty()
        {
            self.input.edit.set_text("");
            return handled(Some(TextAction::Changed));
        }
        self.input.handle(event, context)
    }

    fn make_view(&self) -> TextView<'_> {
        self.input.text_view()
    }
}

text_widget!(SearchInput, TextAction, TextView, |this| &this.input);

/// Ação do campo com sugestões.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AutocompleteAction {
    /// O texto mudou. A aplicação deve atualizar as sugestões.
    Changed,
    /// Enter confirmou o texto sem sugestão destacada.
    Submitted,
    /// A sugestão do índice foi aceita e copiada para o texto.
    Accepted(usize),
}

/// Dados de apresentação do campo com sugestões.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AutocompleteView<'a> {
    pub input: TextView<'a>,
    pub suggestions: &'a [String],
    pub highlighted: Option<usize>,
    /// A lista de sugestões deve ser exibida.
    pub open: bool,
}

/// Campo de texto com sugestões fornecidas pela aplicação.
///
/// Depois de cada `Changed`, a aplicação chama
/// [`Autocomplete::set_suggestions`]. Setas destacam uma sugestão, Enter a
/// aceita e Escape fecha a lista. Um clique em uma linha abaixo do campo aceita
/// a sugestão, com a altura de linha de [`Autocomplete::set_row_height`].
#[derive(Clone, Debug, PartialEq)]
pub struct Autocomplete {
    input: TextInput,
    suggestions: Vec<String>,
    highlighted: Option<usize>,
    open: bool,
    row_height: f64,
}

impl Autocomplete {
    pub fn new(id: WidgetId, label: impl Into<String>) -> Self {
        Self {
            input: TextInput::new(id, label),
            suggestions: Vec::new(),
            highlighted: None,
            open: false,
            row_height: 1.0,
        }
    }

    pub fn input(&self) -> &TextInput {
        &self.input
    }

    pub fn input_mut(&mut self) -> &mut TextInput {
        &mut self.input
    }

    pub fn text(&self) -> &str {
        self.input.text()
    }

    pub fn suggestions(&self) -> &[String] {
        &self.suggestions
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Troca as sugestões e limpa o destaque. A lista abre se o campo tem foco.
    pub fn set_suggestions(&mut self, suggestions: Vec<String>) {
        self.suggestions = suggestions;
        self.highlighted = None;
        self.open = !self.suggestions.is_empty() && self.input.interaction.state().focused;
    }

    /// Altura lógica do campo e de cada sugestão. Valores não positivos são ignorados.
    pub fn set_row_height(&mut self, height: f64) {
        if height.is_finite() && height > 0.0 {
            self.row_height = height;
        }
    }

    fn accept(&mut self, index: usize) -> EventResponse<AutocompleteAction> {
        let Some(suggestion) = self.suggestions.get(index) else {
            return handled(None);
        };
        self.input.edit.set_text(suggestion.clone());
        self.input.composition = None;
        self.open = false;
        self.highlighted = None;
        handled(Some(AutocompleteAction::Accepted(index)))
    }

    fn handle(
        &mut self,
        event: Event<'_>,
        context: Option<&mut EventContext>,
    ) -> EventResponse<AutocompleteAction> {
        if let Event::FocusChanged(false) = event {
            self.open = false;
            self.highlighted = None;
        }
        let enabled = self.input.interaction.enabled();
        let composing = self.input.composition.is_some();
        let len = self.suggestions.len();
        if enabled
            && !composing
            && let Event::Key {
                chord,
                state: KeyState::Press | KeyState::Repeat,
            } = event
            && chord.modifiers == crate::Modifiers::default()
        {
            match chord.key {
                Key::Down if len > 0 => {
                    self.open = true;
                    self.highlighted = Some(self.highlighted.map_or(0, |i| (i + 1).min(len - 1)));
                    return handled(None);
                }
                Key::Up if self.open && len > 0 => {
                    self.highlighted = self.highlighted.and_then(|i| i.checked_sub(1));
                    return handled(None);
                }
                Key::Enter if self.open => {
                    if let Some(index) = self.highlighted {
                        return self.accept(index);
                    }
                }
                Key::Escape if self.open => {
                    self.open = false;
                    self.highlighted = None;
                    return handled(None);
                }
                _ => {}
            }
        }
        if enabled
            && self.open
            && let Event::Pointer(pointer) = event
            && pointer.action == crate::PointerAction::Press(crate::PointerButton::Left)
            && pointer.y >= self.row_height
        {
            let row = (pointer.y / self.row_height).floor() as usize - 1;
            return if row < len {
                self.accept(row)
            } else {
                handled(None)
            };
        }
        match self.input.handle(event, context) {
            EventResponse::Ignored => EventResponse::Ignored,
            EventResponse::Handled { action, redraw } => EventResponse::Handled {
                action: action.map(|action| match action {
                    TextAction::Changed => {
                        self.highlighted = None;
                        AutocompleteAction::Changed
                    }
                    TextAction::Submitted => AutocompleteAction::Submitted,
                }),
                redraw,
            },
        }
    }

    fn make_view(&self) -> AutocompleteView<'_> {
        AutocompleteView {
            input: self.input.text_view(),
            suggestions: &self.suggestions,
            highlighted: self.highlighted,
            open: self.open && !self.suggestions.is_empty(),
        }
    }
}

text_widget!(Autocomplete, AutocompleteAction, AutocompleteView, |this| {
    &this.input
});
