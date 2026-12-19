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

fn key_press(event: &Event<'_>) -> Option<Key> {
    match event {
        Event::Key {
            chord,
            state: KeyState::Press | KeyState::Repeat,
        } if !chord.modifiers.control && !chord.modifiers.alt && !chord.modifiers.super_key => {
            Some(chord.key)
        }
        _ => None,
    }
}

macro_rules! interaction_accessors {
    () => {
        /// Estado comum de foco, ponteiro e habilitação.
        pub fn interaction(&self) -> &Interaction {
            &self.interaction
        }

        /// Permite ao hospedeiro ajustar habilitação, tamanho e ponteiro.
        pub fn interaction_mut(&mut self) -> &mut Interaction {
            &mut self.interaction
        }
    };
}

/// Ação de um controle de dois estados.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToggleAction {
    /// Novo valor após a ativação.
    Toggled(bool),
}

/// Dados de apresentação de um controle de dois estados.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToggleView<'a> {
    pub label: &'a str,
    pub on: bool,
}

macro_rules! toggle_widget {
    ($name:ident, $doc:literal) => {
        #[doc = $doc]
        #[derive(Clone, Debug, PartialEq)]
        pub struct $name {
            interaction: Interaction,
            label: String,
            on: bool,
        }

        impl $name {
            pub fn new(id: WidgetId, label: impl Into<String>) -> Self {
                Self {
                    interaction: Interaction::new(id),
                    label: label.into(),
                    on: false,
                }
            }

            pub fn label(&self) -> &str {
                &self.label
            }

            pub fn is_on(&self) -> bool {
                self.on
            }

            /// Define o valor sem emitir ação.
            pub fn set_on(&mut self, on: bool) {
                self.on = on;
            }

            interaction_accessors!();

            fn handle(
                &mut self,
                event: Event<'_>,
                context: Option<&mut EventContext>,
            ) -> EventResponse<ToggleAction> {
                match self.interaction.handle(&event, context) {
                    Some(Gesture::Activated) => {
                        self.on = !self.on;
                        handled(Some(ToggleAction::Toggled(self.on)))
                    }
                    Some(Gesture::Consumed) => handled(None),
                    None => EventResponse::Ignored,
                }
            }
        }

        impl Widget for $name {
            type Action = ToggleAction;
            type View<'a> = ToggleView<'a>;

            fn id(&self) -> WidgetId {
                self.interaction.id()
            }

            fn properties(&self) -> WidgetProperties<'_> {
                self.interaction.properties(Some(&self.label))
            }

            fn state(&self) -> WidgetState {
                self.interaction.state()
            }

            fn handle_event(&mut self, event: Event<'_>) -> EventResponse<ToggleAction> {
                self.handle(event, None)
            }

            fn handle_routed_event(
                &mut self,
                event: Event<'_>,
                context: &mut EventContext,
            ) -> EventResponse<ToggleAction> {
                self.handle(event, Some(context))
            }

            fn view(&self) -> ToggleView<'_> {
                ToggleView {
                    label: &self.label,
                    on: self.on,
                }
            }
        }
    };
}

toggle_widget!(
    Checkbox,
    "Caixa de seleção com rótulo. Enter, Espaço ou clique alternam o valor."
);
toggle_widget!(
    Switch,
    "Interruptor liga e desliga. Tem o mesmo comportamento da caixa de seleção e outra semântica visual."
);

/// Ação do grupo de opções exclusivas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RadioAction {
    Selected(usize),
}

/// Dados de apresentação do grupo de opções.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RadioView<'a> {
    pub options: &'a [String],
    pub selected: Option<usize>,
    /// Opção sob o cursor de teclado.
    pub cursor: usize,
}

/// Grupo de RadioButton com uma seleção exclusiva.
///
/// Setas movem o cursor e selecionam a opção, como nos grupos de rádio
/// nativos. Home e End vão às pontas. Um clique seleciona a linha sob o
/// ponteiro, com a altura de linha definida por [`RadioGroup::set_row_height`].
#[derive(Clone, Debug, PartialEq)]
pub struct RadioGroup {
    interaction: Interaction,
    label: String,
    options: Vec<String>,
    selected: Option<usize>,
    cursor: usize,
    row_height: f64,
}

impl RadioGroup {
    pub fn new(id: WidgetId, label: impl Into<String>, options: Vec<String>) -> Self {
        Self {
            interaction: Interaction::new(id),
            label: label.into(),
            options,
            selected: None,
            cursor: 0,
            row_height: 1.0,
        }
    }

    pub fn options(&self) -> &[String] {
        &self.options
    }

    pub fn selected(&self) -> Option<usize> {
        self.selected
    }

    /// Seleciona sem emitir ação. Índices fora da lista limpam a seleção.
    pub fn set_selected(&mut self, selected: Option<usize>) {
        self.selected = selected.filter(|&index| index < self.options.len());
        if let Some(index) = self.selected {
            self.cursor = index;
        }
    }

    /// Altura lógica de cada opção para o clique. Valores não positivos são ignorados.
    pub fn set_row_height(&mut self, height: f64) {
        if height.is_finite() && height > 0.0 {
            self.row_height = height;
        }
    }

    interaction_accessors!();

    fn select(&mut self, index: usize) -> EventResponse<RadioAction> {
        self.cursor = index;
        if self.selected == Some(index) {
            return handled(None);
        }
        self.selected = Some(index);
        handled(Some(RadioAction::Selected(index)))
    }

    fn handle(
        &mut self,
        event: Event<'_>,
        context: Option<&mut EventContext>,
    ) -> EventResponse<RadioAction> {
        let len = self.options.len();
        if len == 0 {
            return match event {
                Event::FocusChanged(_) => {
                    let _ = self.interaction.handle(&event, None);
                    handled(None)
                }
                _ => EventResponse::Ignored,
            };
        }
        self.cursor = self.cursor.min(len - 1);
        if self.interaction.enabled() {
            if let Some(key) = key_press(&event) {
                let target = match key {
                    Key::Up | Key::Left => Some(self.cursor.saturating_sub(1)),
                    Key::Down | Key::Right => Some((self.cursor + 1).min(len - 1)),
                    Key::Home => Some(0),
                    Key::End => Some(len - 1),
                    _ => None,
                };
                if let Some(target) = target {
                    return self.select(target);
                }
            }
            if let Event::Pointer(pointer) = event
                && pointer.action == PointerAction::Release(PointerButton::Left)
                && self.interaction.state().pressed
            {
                let _ = self.interaction.handle(&event, None);
                let row = (pointer.y / self.row_height).floor();
                if row >= 0.0 && (row as usize) < len {
                    return self.select(row as usize);
                }
                return handled(None);
            }
        }
        match self.interaction.handle(&event, context) {
            Some(Gesture::Activated) => self.select(self.cursor),
            Some(Gesture::Consumed) => handled(None),
            None => EventResponse::Ignored,
        }
    }
}

impl Widget for RadioGroup {
    type Action = RadioAction;
    type View<'a> = RadioView<'a>;

    fn id(&self) -> WidgetId {
        self.interaction.id()
    }

    fn properties(&self) -> WidgetProperties<'_> {
        let mut properties = self.interaction.properties(Some(&self.label));
        properties.focusable = !self.options.is_empty();
        properties
    }

    fn state(&self) -> WidgetState {
        self.interaction.state()
    }

    fn handle_event(&mut self, event: Event<'_>) -> EventResponse<RadioAction> {
        self.handle(event, None)
    }

    fn handle_routed_event(
        &mut self,
        event: Event<'_>,
        context: &mut EventContext,
    ) -> EventResponse<RadioAction> {
        self.handle(event, Some(context))
    }

    fn view(&self) -> RadioView<'_> {
        RadioView {
            options: &self.options,
            selected: self.selected,
            cursor: self.cursor.min(self.options.len().saturating_sub(1)),
        }
    }
}

/// Faixa contínua com passo de um controle deslizante.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Range {
    min: f64,
    max: f64,
    step: f64,
}

impl Range {
    /// Exige valores finitos, `min < max` e `step > 0`.
    pub fn new(min: f64, max: f64, step: f64) -> Option<Self> {
        (min.is_finite() && max.is_finite() && step.is_finite() && min < max && step > 0.0)
            .then_some(Self { min, max, step })
    }

    pub fn min(self) -> f64 {
        self.min
    }
    pub fn max(self) -> f64 {
        self.max
    }
    pub fn step(self) -> f64 {
        self.step
    }

    /// Limita à faixa e arredonda para o passo mais próximo a partir de `min`.
    pub fn snap(self, value: f64) -> f64 {
        if !value.is_finite() {
            return self.min;
        }
        let steps = ((value.clamp(self.min, self.max) - self.min) / self.step).round();
        (self.min + steps * self.step).clamp(self.min, self.max)
    }

    /// Posição relativa entre 0 e 1.
    pub fn fraction(self, value: f64) -> f64 {
        ((value - self.min) / (self.max - self.min)).clamp(0.0, 1.0)
    }
}

/// Ação emitida quando o valor muda.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SliderAction {
    Changed(f64),
}

/// Dados de apresentação do controle deslizante.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SliderView<'a> {
    pub label: &'a str,
    pub value: f64,
    pub range: Range,
}

/// Controle deslizante. Setas mudam um passo, PageUp e PageDown dez passos,
/// Home e End vão às pontas. Com o tamanho informado, pressionar e arrastar
/// posicionam o valor pela coordenada horizontal.
#[derive(Clone, Debug, PartialEq)]
pub struct Slider {
    interaction: Interaction,
    label: String,
    range: Range,
    value: f64,
    width: Option<f64>,
}

impl Slider {
    pub fn new(id: WidgetId, label: impl Into<String>, range: Range) -> Self {
        Self {
            interaction: Interaction::new(id),
            label: label.into(),
            range,
            value: range.min,
            width: None,
        }
    }

    pub fn value(&self) -> f64 {
        self.value
    }

    pub fn range(&self) -> Range {
        self.range
    }

    /// Define o valor, ajustado à faixa e ao passo, sem emitir ação.
    pub fn set_value(&mut self, value: f64) {
        self.value = self.range.snap(value);
    }

    /// Tamanho lógico da trilha, usado pelo ponteiro.
    pub fn set_size(&mut self, width: f64, height: f64) {
        self.interaction.set_size(width, height);
        self.width = (width.is_finite() && width > 0.0).then_some(width);
    }

    interaction_accessors!();

    fn change(&mut self, value: f64) -> EventResponse<SliderAction> {
        let value = self.range.snap(value);
        if value == self.value {
            return handled(None);
        }
        self.value = value;
        handled(Some(SliderAction::Changed(value)))
    }

    fn handle(
        &mut self,
        event: Event<'_>,
        context: Option<&mut EventContext>,
    ) -> EventResponse<SliderAction> {
        if self.interaction.enabled() {
            if let Some(key) = key_press(&event) {
                let step = self.range.step;
                let target = match key {
                    Key::Left | Key::Down => Some(self.value - step),
                    Key::Right | Key::Up => Some(self.value + step),
                    Key::PageDown => Some(self.value - 10.0 * step),
                    Key::PageUp => Some(self.value + 10.0 * step),
                    Key::Home => Some(self.range.min),
                    Key::End => Some(self.range.max),
                    _ => None,
                };
                if let Some(target) = target {
                    return self.change(target);
                }
            }
            if let (Event::Pointer(pointer), Some(width)) = (event, self.width) {
                let at = |x: f64| {
                    self.range.min + (x / width).clamp(0.0, 1.0) * (self.range.max - self.range.min)
                };
                match pointer.action {
                    PointerAction::Press(PointerButton::Left) => {
                        let _ = self.interaction.handle(&event, context);
                        return self.change(at(pointer.x));
                    }
                    PointerAction::Move if self.interaction.state().pressed => {
                        return self.change(at(pointer.x));
                    }
                    _ => {}
                }
            }
        }
        match self.interaction.handle(&event, None) {
            Some(_) => handled(None),
            None => EventResponse::Ignored,
        }
    }
}

impl Widget for Slider {
    type Action = SliderAction;
    type View<'a> = SliderView<'a>;

    fn id(&self) -> WidgetId {
        self.interaction.id()
    }

    fn properties(&self) -> WidgetProperties<'_> {
        self.interaction.properties(Some(&self.label))
    }

    fn state(&self) -> WidgetState {
        self.interaction.state()
    }

    fn handle_event(&mut self, event: Event<'_>) -> EventResponse<SliderAction> {
        self.handle(event, None)
    }

    fn handle_routed_event(
        &mut self,
        event: Event<'_>,
        context: &mut EventContext,
    ) -> EventResponse<SliderAction> {
        self.handle(event, Some(context))
    }

    fn view(&self) -> SliderView<'_> {
        SliderView {
            label: &self.label,
            value: self.value,
            range: self.range,
        }
    }
}
