use super::{Interaction, Range};
use crate::{
    Event, EventContext, EventResponse, Key, KeyState, Widget, WidgetId, WidgetProperties,
    WidgetState,
};

/// Ação emitida quando o valor confirmado muda.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NumberAction {
    Changed(f64),
}

/// Dados de apresentação do campo numérico.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NumberView<'a> {
    pub label: &'a str,
    /// Texto exibido: a edição em andamento ou o valor formatado.
    pub text: &'a str,
    pub editing: bool,
    pub value: f64,
    pub range: Range,
}

/// Campo numérico com faixa e passo.
///
/// Setas para cima e para baixo mudam um passo, PageUp e PageDown dez passos.
/// Dígitos, sinal e separador decimal (ponto ou vírgula) iniciam uma edição.
/// Enter ou a perda de foco confirmam, ajustando o valor à faixa e ao passo.
/// Escape descarta a edição. Texto inválido restaura o valor anterior.
#[derive(Clone, Debug, PartialEq)]
pub struct NumberInput {
    interaction: Interaction,
    label: String,
    range: Range,
    value: f64,
    text: String,
    editing: bool,
}

impl NumberInput {
    pub fn new(id: WidgetId, label: impl Into<String>, range: Range) -> Self {
        let mut input = Self {
            interaction: Interaction::new(id),
            label: label.into(),
            range,
            value: range.min(),
            text: String::new(),
            editing: false,
        };
        input.text = input.format(input.value);
        input
    }

    pub fn value(&self) -> f64 {
        self.value
    }

    /// Define o valor sem emitir ação e descarta a edição.
    pub fn set_value(&mut self, value: f64) {
        self.value = self.range.snap(value);
        self.editing = false;
        self.text = self.format(self.value);
    }

    pub fn interaction(&self) -> &Interaction {
        &self.interaction
    }

    pub fn interaction_mut(&mut self) -> &mut Interaction {
        &mut self.interaction
    }

    /// Casas decimais suficientes para representar o passo, até seis.
    fn precision(&self) -> usize {
        let step = self.range.step();
        (0..=6)
            .find(|&digits| {
                let scaled = step * 10f64.powi(digits as i32);
                (scaled - scaled.round()).abs() < 1e-9
            })
            .unwrap_or(6)
    }

    fn format(&self, value: f64) -> String {
        format!("{value:.precision$}", precision = self.precision())
    }

    fn set(&mut self, value: f64) -> EventResponse<NumberAction> {
        let value = self.range.snap(value);
        self.editing = false;
        self.text = self.format(value);
        let changed = value != self.value;
        self.value = value;
        EventResponse::Handled {
            action: changed.then_some(NumberAction::Changed(value)),
            redraw: true,
        }
    }

    fn commit(&mut self) -> EventResponse<NumberAction> {
        if !self.editing {
            return EventResponse::Handled {
                action: None,
                redraw: false,
            };
        }
        match self.text.replace(',', ".").parse::<f64>() {
            Ok(value) if value.is_finite() => self.set(value),
            _ => self.set(self.value),
        }
    }

    fn redraw() -> EventResponse<NumberAction> {
        EventResponse::Handled {
            action: None,
            redraw: true,
        }
    }

    fn handle(
        &mut self,
        event: Event<'_>,
        context: Option<&mut EventContext>,
    ) -> EventResponse<NumberAction> {
        if let Event::FocusChanged(focused) = event {
            let _ = self.interaction.handle(&event, None);
            return if focused {
                Self::redraw()
            } else {
                self.commit()
            };
        }
        if !self.interaction.enabled() {
            return EventResponse::Ignored;
        }
        match event {
            Event::Text(text) | Event::Paste(text) => {
                let accepted: String = text
                    .chars()
                    .filter(|c| c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | ','))
                    .collect();
                if accepted.is_empty() {
                    return EventResponse::Ignored;
                }
                if !self.editing {
                    self.text.clear();
                    self.editing = true;
                }
                self.text.push_str(&accepted);
                Self::redraw()
            }
            Event::Key {
                chord,
                state: KeyState::Press | KeyState::Repeat,
            } if !chord.modifiers.control && !chord.modifiers.alt && !chord.modifiers.super_key => {
                let step = self.range.step();
                match chord.key {
                    Key::Up => self.set(self.value + step),
                    Key::Down => self.set(self.value - step),
                    Key::PageUp => self.set(self.value + 10.0 * step),
                    Key::PageDown => self.set(self.value - 10.0 * step),
                    Key::Enter => self.commit(),
                    Key::Escape if self.editing => self.set(self.value),
                    Key::Backspace if self.editing => {
                        self.text.pop();
                        Self::redraw()
                    }
                    _ => EventResponse::Ignored,
                }
            }
            _ => match self.interaction.handle(&event, context) {
                Some(_) => Self::redraw(),
                None => EventResponse::Ignored,
            },
        }
    }
}

impl Widget for NumberInput {
    type Action = NumberAction;
    type View<'a> = NumberView<'a>;

    fn id(&self) -> WidgetId {
        self.interaction.id()
    }

    fn properties(&self) -> WidgetProperties<'_> {
        self.interaction.properties(Some(&self.label))
    }

    fn state(&self) -> WidgetState {
        self.interaction.state()
    }

    fn handle_event(&mut self, event: Event<'_>) -> EventResponse<NumberAction> {
        self.handle(event, None)
    }

    fn handle_routed_event(
        &mut self,
        event: Event<'_>,
        context: &mut EventContext,
    ) -> EventResponse<NumberAction> {
        self.handle(event, Some(context))
    }

    fn view(&self) -> NumberView<'_> {
        NumberView {
            label: &self.label,
            text: &self.text,
            editing: self.editing,
            value: self.value,
            range: self.range,
        }
    }
}
