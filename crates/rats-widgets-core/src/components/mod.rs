//! Componentes básicos com estado e comportamento independentes de backend.
//!
//! Cada componente implementa [`crate::Widget`] e expõe uma visão com os
//! dados de apresentação. Os backends desenham essas visões com os temas do
//! núcleo. A aplicação decide o que fazer com as ações emitidas.

mod controls;
mod display;
mod interaction;
mod number;

pub use controls::{
    Checkbox, RadioAction, RadioGroup, RadioView, Range, Slider, SliderAction, SliderView, Switch,
    ToggleAction, ToggleView,
};
pub use display::{
    Badge, BadgeView, Label, Panel, PanelView, ProgressBar, ProgressView, Spinner, SpinnerView,
    Tone,
};
pub use interaction::{Gesture, Interaction};
pub use number::{NumberAction, NumberInput, NumberView};
