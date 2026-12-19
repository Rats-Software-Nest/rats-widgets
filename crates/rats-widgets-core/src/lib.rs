//! Contratos compartilhados para widgets e renderizadores.
//!
//! O hospedeiro entrega eventos ao widget e interpreta as ações devolvidas.
//! O renderizador recebe uma visão dos dados para o desenho. O núcleo
//! compartilha teclas, botões e modificadores com o rats-input.

mod event;
mod widget;

pub use event::{Event, EventResponse, LifecycleEvent, PointerAction, PointerEvent};
pub use rats_input::{Button as PointerButton, Chord, Key, KeyState, Modifiers};
pub use widget::{Renderer, Widget, WidgetId, WidgetProperties, WidgetState, WidgetView};
