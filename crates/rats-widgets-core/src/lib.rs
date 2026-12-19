//! Contratos compartilhados para widgets e renderizadores.
//!
//! O roteador encaminha eventos com a topologia fornecida pelo hospedeiro,
//! que interpreta as ações devolvidas.
//! O renderizador recebe uma visão dos dados para o desenho. O núcleo
//! compartilha teclas, botões e modificadores com o rats-input.

mod event;
mod router;
mod widget;

pub use event::{Event, EventResponse, LifecycleEvent, PointerAction, PointerEvent};
pub use rats_input::{Button as PointerButton, Chord, Key, KeyState, Modifiers};
pub use router::{
    EventContext, EventHost, EventRouter, PointerCapture, RoutedAction, RoutingResult, WidgetNode,
};
pub use widget::{Renderer, Widget, WidgetId, WidgetProperties, WidgetState, WidgetView};
