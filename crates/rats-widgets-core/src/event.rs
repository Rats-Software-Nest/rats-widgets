use crate::{Chord, KeyState, Modifiers, PointerButton};

/// Evento normalizado entregue a um componente.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event<'a> {
    /// Tecla lógica, modificadores e fase de acionamento.
    Key { chord: Chord, state: KeyState },
    /// Texto confirmado pelo backend.
    Text(&'a str),
    /// Texto recebido de uma operação de colagem.
    Paste(&'a str),
    /// Composição IME em andamento. O intervalo de seleção usa bytes UTF-8
    /// contados a partir do início de `text`.
    Composition {
        text: &'a str,
        cursor: Option<(usize, usize)>,
    },
    /// Evento do ponteiro com coordenadas lógicas locais.
    Pointer(PointerEvent),
    /// Captura cancelada antes da soltura do botão que a iniciou.
    PointerCaptureLost(PointerButton),
    /// Estado de foco atribuído pelo hospedeiro.
    FocusChanged(bool),
}

/// Movimento ou ação do ponteiro no alvo.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PointerAction {
    Move,
    Press(PointerButton),
    Release(PointerButton),
    /// Deslocamentos nas mesmas unidades lógicas da posição do ponteiro.
    Scroll {
        horizontal: f64,
        vertical: f64,
    },
}

/// Posição e ação do ponteiro relativas à origem do widget.
///
/// O backend fornece coordenadas finitas. O eixo `x` cresce para a direita e
/// `y` cresce para baixo. Durante uma captura, a posição pode estar fora dos
/// limites do widget.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointerEvent {
    pub x: f64,
    pub y: f64,
    pub action: PointerAction,
    pub modifiers: Modifiers,
}

/// Notificação sobre a montagem do componente na interface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LifecycleEvent {
    /// Entregue quando o componente entra na interface.
    Mount,
    /// Entregue antes de sua remoção da interface.
    Unmount,
}

/// Resultado de entregar um evento a um widget.
///
/// A ação é tipada pelo widget e interpretada pela aplicação. O pedido de
/// redesenho também pode acompanhar um evento que produz apenas efeito visual.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use = "o resultado indica o consumo do evento, a ação e o pedido de redesenho"]
pub enum EventResponse<Action> {
    /// O widget deixou o evento disponível para o hospedeiro.
    Ignored,
    /// O widget consumiu o evento.
    Handled {
        /// Ação produzida pelo evento, quando houver.
        action: Option<Action>,
        /// Solicita uma nova renderização.
        redraw: bool,
    },
}
