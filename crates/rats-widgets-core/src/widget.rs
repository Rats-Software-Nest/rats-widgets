use std::num::NonZeroU64;

use crate::{Event, EventContext, EventResponse, LifecycleEvent};

/// Identificador estável atribuído pelo hospedeiro.
///
/// Cada instância montada recebe um valor único no seu espaço de endereçamento.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WidgetId(NonZeroU64);

impl WidgetId {
    /// Cria um identificador a partir de um valor diferente de zero.
    pub const fn new(value: u64) -> Option<Self> {
        match NonZeroU64::new(value) {
            Some(value) => Some(Self(value)),
            None => None,
        }
    }

    /// Retorna o valor atribuído pelo hospedeiro.
    pub const fn get(self) -> u64 {
        self.0.get()
    }
}

/// Propriedades comuns lidas pelo hospedeiro e pelo renderizador.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WidgetProperties<'a> {
    /// Indica se o widget deve ser apresentado.
    pub visible: bool,
    /// Indica se o widget aceita interação.
    pub enabled: bool,
    /// Indica se o widget pode receber foco.
    pub focusable: bool,
    /// Nome semântico disponível para integração com acessibilidade.
    pub accessible_name: Option<&'a str>,
}

impl Default for WidgetProperties<'_> {
    fn default() -> Self {
        Self {
            visible: true,
            enabled: true,
            focusable: false,
            accessible_name: None,
        }
    }
}

/// Estado de interação usado na apresentação do widget.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WidgetState {
    pub focused: bool,
    pub hovered: bool,
    pub pressed: bool,
}

/// Comportamento e dados de apresentação de um componente.
pub trait Widget {
    /// Ações que a aplicação pode receber deste componente.
    type Action;

    /// Dados semânticos da apresentação. Podem emprestar do widget.
    type View<'a>
    where
        Self: 'a;

    fn id(&self) -> WidgetId;
    fn properties(&self) -> WidgetProperties<'_>;
    fn state(&self) -> WidgetState;

    /// Recebe uma notificação de montagem ou remoção.
    fn on_lifecycle(&mut self, _event: LifecycleEvent) {}

    /// Trata um evento encaminhado pelo hospedeiro.
    fn handle_event(&mut self, event: Event<'_>) -> EventResponse<Self::Action>;

    /// Trata um evento do roteador e, quando necessário, pede captura do ponteiro.
    fn handle_routed_event(
        &mut self,
        event: Event<'_>,
        _context: &mut EventContext,
    ) -> EventResponse<Self::Action> {
        self.handle_event(event)
    }

    /// Expõe os dados específicos que o renderizador precisa para desenhar.
    fn view(&self) -> Self::View<'_>;

    /// Reúne os dados do widget para uma chamada ao renderizador.
    fn render_view(&self) -> WidgetView<'_, Self::View<'_>> {
        WidgetView {
            id: self.id(),
            properties: self.properties(),
            state: self.state(),
            content: self.view(),
        }
    }
}

/// Dados entregues ao renderizador, com identidade, propriedades e estado.
#[derive(Debug)]
pub struct WidgetView<'a, View> {
    pub id: WidgetId,
    pub properties: WidgetProperties<'a>,
    pub state: WidgetState,
    pub content: View,
}

/// Desenha a visão de um componente em um destino escolhido pelo backend.
///
/// O renderizador carrega o contexto de desenho e a região de layout. A visão
/// fornece dados do componente para a duração da chamada.
pub trait Renderer<View> {
    type Error;

    fn render(&mut self, view: WidgetView<'_, View>) -> Result<(), Self::Error>;
}
