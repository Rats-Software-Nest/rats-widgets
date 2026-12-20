use super::{Gesture, Interaction};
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

/// Ação da lista de seleção.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectAction {
    Selected(usize),
}

/// Dados de apresentação da lista de seleção.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelectView<'a> {
    pub label: &'a str,
    pub options: &'a [String],
    pub selected: Option<usize>,
    /// Opção destacada na lista aberta.
    pub highlighted: usize,
    /// A lista de opções deve ser exibida abaixo do campo.
    pub open: bool,
}

/// Lista de seleção com uma opção escolhida.
///
/// Fechada, Enter, Espaço ou clique abrem a lista, e as setas trocam a opção
/// diretamente. Aberta, setas, Home e End movem o destaque, Enter ou Espaço
/// escolhem e Escape, a perda de foco ou um clique no campo fecham sem mudar a
/// escolha. Um clique em uma linha abaixo do campo escolhe a opção, com a altura de linha de
/// [`Select::set_row_height`]. O hospedeiro desenha a lista aberta como
/// sobreposição.
#[derive(Clone, Debug, PartialEq)]
pub struct Select {
    interaction: Interaction,
    label: String,
    options: Vec<String>,
    selected: Option<usize>,
    highlighted: usize,
    open: bool,
    row_height: f64,
}

impl Select {
    pub fn new(id: WidgetId, label: impl Into<String>, options: Vec<String>) -> Self {
        Self {
            interaction: Interaction::new(id),
            label: label.into(),
            options,
            selected: None,
            highlighted: 0,
            open: false,
            row_height: 1.0,
        }
    }

    pub fn options(&self) -> &[String] {
        &self.options
    }

    /// Troca as opções, fecha a lista e limpa uma escolha fora da nova lista.
    pub fn set_options(&mut self, options: Vec<String>) {
        self.options = options;
        self.selected = self.selected.filter(|&index| index < self.options.len());
        self.highlighted = self.selected.unwrap_or(0);
        self.open = false;
    }

    pub fn selected(&self) -> Option<usize> {
        self.selected
    }

    /// Texto da opção escolhida.
    pub fn selected_text(&self) -> Option<&str> {
        self.selected
            .and_then(|index| self.options.get(index))
            .map(String::as_str)
    }

    /// Escolhe sem emitir ação. Índices fora da lista limpam a escolha.
    pub fn set_selected(&mut self, selected: Option<usize>) {
        self.selected = selected.filter(|&index| index < self.options.len());
        self.highlighted = self.selected.unwrap_or(0);
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Fecha a lista, por exemplo quando o hospedeiro detecta um clique fora.
    pub fn close(&mut self) {
        self.open = false;
    }

    /// Altura lógica do campo e de cada opção. Valores não positivos são ignorados.
    pub fn set_row_height(&mut self, height: f64) {
        if height.is_finite() && height > 0.0 {
            self.row_height = height;
        }
    }

    pub fn interaction(&self) -> &Interaction {
        &self.interaction
    }

    pub fn interaction_mut(&mut self) -> &mut Interaction {
        &mut self.interaction
    }

    fn choose(&mut self, index: usize) -> EventResponse<SelectAction> {
        self.open = false;
        self.highlighted = index;
        if self.selected == Some(index) {
            return handled(None);
        }
        self.selected = Some(index);
        handled(Some(SelectAction::Selected(index)))
    }

    fn handle(
        &mut self,
        event: Event<'_>,
        context: Option<&mut EventContext>,
    ) -> EventResponse<SelectAction> {
        if let Event::FocusChanged(false) = event {
            self.open = false;
        }
        let len = self.options.len();
        if len == 0 || !self.interaction.enabled() {
            self.open = false;
            return match self.interaction.handle(&event, context) {
                Some(_) => handled(None),
                None => EventResponse::Ignored,
            };
        }
        self.highlighted = self.highlighted.min(len - 1);
        if let Event::Key {
            chord,
            state: KeyState::Press | KeyState::Repeat,
        } = event
            && chord.modifiers == crate::Modifiers::default()
        {
            let current = if self.open {
                self.highlighted
            } else {
                self.selected.unwrap_or(0)
            };
            let target = match chord.key {
                Key::Up => Some(current.saturating_sub(1)),
                Key::Down if self.open || self.selected.is_some() => {
                    Some((current + 1).min(len - 1))
                }
                Key::Down => Some(0),
                Key::Home => Some(0),
                Key::End => Some(len - 1),
                Key::Escape if self.open => {
                    self.open = false;
                    return handled(None);
                }
                Key::Enter | Key::Char(' ') if self.open => return self.choose(self.highlighted),
                _ => None,
            };
            if let Some(target) = target {
                if self.open {
                    self.highlighted = target;
                    return handled(None);
                }
                return self.choose(target);
            }
        }
        if self.open
            && let Event::Pointer(pointer) = event
            && pointer.action == PointerAction::Release(PointerButton::Left)
            && self.interaction.state().pressed
            && pointer.y >= self.row_height
        {
            let _ = self.interaction.handle(&event, None);
            let row = (pointer.y / self.row_height).floor() as usize - 1;
            return if row < len {
                self.choose(row)
            } else {
                handled(None)
            };
        }
        match self.interaction.handle(&event, context) {
            Some(Gesture::Activated) if self.open => {
                self.open = false;
                handled(None)
            }
            Some(Gesture::Activated) => {
                self.open = true;
                self.highlighted = self.selected.unwrap_or(0);
                handled(None)
            }
            Some(Gesture::Consumed) => handled(None),
            None => EventResponse::Ignored,
        }
    }
}

impl Widget for Select {
    type Action = SelectAction;
    type View<'a> = SelectView<'a>;

    fn id(&self) -> WidgetId {
        self.interaction.id()
    }

    fn properties(&self) -> WidgetProperties<'_> {
        self.interaction.properties(Some(&self.label))
    }

    fn state(&self) -> WidgetState {
        self.interaction.state()
    }

    fn handle_event(&mut self, event: Event<'_>) -> EventResponse<SelectAction> {
        self.handle(event, None)
    }

    fn handle_routed_event(
        &mut self,
        event: Event<'_>,
        context: &mut EventContext,
    ) -> EventResponse<SelectAction> {
        self.handle(event, Some(context))
    }

    fn view(&self) -> SelectView<'_> {
        SelectView {
            label: &self.label,
            options: &self.options,
            selected: self.selected,
            highlighted: self.highlighted.min(self.options.len().saturating_sub(1)),
            open: self.open,
        }
    }
}
