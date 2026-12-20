use crate::{
    Event, EventContext, Key, KeyState, PointerAction, PointerButton, WidgetId, WidgetProperties,
    WidgetState,
};

/// Resultado da interação comum de um controle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gesture {
    /// O evento foi consumido sem ativar o controle.
    Consumed,
    /// O controle foi ativado por Enter, Espaço ou clique.
    Activated,
}

/// Estado de foco, ponteiro e habilitação compartilhado pelos controles.
///
/// Trata a mudança de foco, a ativação por teclado e o clique com o botão
/// principal. Um clique só ativa se o botão for solto dentro do tamanho
/// informado pelo hospedeiro com [`Interaction::set_size`]. Sem tamanho, a
/// soltura ativa em qualquer posição.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Interaction {
    id: WidgetId,
    enabled: bool,
    state: WidgetState,
    size: Option<(f64, f64)>,
}

impl Interaction {
    pub fn new(id: WidgetId) -> Self {
        Self {
            id,
            enabled: true,
            state: WidgetState::default(),
            size: None,
        }
    }

    pub fn id(&self) -> WidgetId {
        self.id
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    /// Habilita ou desabilita. Desabilitar limpa o acionamento e o ponteiro sobre o controle.
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        if !enabled {
            self.state.pressed = false;
            self.state.hovered = false;
        }
    }

    pub fn state(&self) -> WidgetState {
        self.state
    }

    /// Informa se o ponteiro está sobre o controle. O núcleo não recebe eventos de saída.
    pub fn set_hovered(&mut self, hovered: bool) {
        self.state.hovered = hovered && self.enabled;
    }

    /// Tamanho lógico usado para confirmar o clique.
    pub fn set_size(&mut self, width: f64, height: f64) {
        self.size = (width.is_finite() && height.is_finite() && width >= 0.0 && height >= 0.0)
            .then_some((width, height));
    }

    /// Propriedades comuns, com nome acessível opcional.
    pub fn properties<'a>(&self, accessible_name: Option<&'a str>) -> WidgetProperties<'a> {
        WidgetProperties {
            visible: true,
            enabled: self.enabled,
            focusable: true,
            accessible_name,
        }
    }

    fn inside(&self, x: f64, y: f64) -> bool {
        self.size
            .is_none_or(|(width, height)| x >= 0.0 && y >= 0.0 && x < width && y < height)
    }

    /// Trata foco, Enter, Espaço e clique. Retorna `None` quando o evento não pertence à interação comum.
    pub fn handle(
        &mut self,
        event: &Event<'_>,
        context: Option<&mut EventContext>,
    ) -> Option<Gesture> {
        if let Event::FocusChanged(focused) = event {
            self.state.focused = *focused;
            if !focused {
                self.state.pressed = false;
            }
            return Some(Gesture::Consumed);
        }
        if !self.enabled {
            return None;
        }
        match event {
            Event::Key {
                chord,
                state: KeyState::Press,
            } if chord.modifiers == Default::default()
                && matches!(chord.key, Key::Enter | Key::Char(' ')) =>
            {
                Some(Gesture::Activated)
            }
            Event::PointerCaptureLost(PointerButton::Left) => {
                self.state.pressed = false;
                Some(Gesture::Consumed)
            }
            Event::Pointer(pointer) => match pointer.action {
                PointerAction::Press(PointerButton::Left) => {
                    self.state.pressed = true;
                    if let Some(context) = context {
                        context.capture_pointer();
                    }
                    Some(Gesture::Consumed)
                }
                PointerAction::Release(PointerButton::Left) if self.state.pressed => {
                    self.state.pressed = false;
                    if self.inside(pointer.x, pointer.y) {
                        Some(Gesture::Activated)
                    } else {
                        Some(Gesture::Consumed)
                    }
                }
                _ => None,
            },
            _ => None,
        }
    }
}
