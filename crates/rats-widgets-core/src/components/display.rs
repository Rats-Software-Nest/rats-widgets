use std::convert::Infallible;

use crate::{Event, EventResponse, Widget, WidgetId, WidgetProperties, WidgetState};

macro_rules! passive_widget {
    ($name:ident, <$lt:lifetime> $view:ty, |$this:ident| $view_expr:expr, |$props:ident| $name_expr:expr) => {
        impl Widget for $name {
            type Action = Infallible;
            type View<$lt> = $view;

            fn id(&self) -> WidgetId {
                self.id
            }

            fn properties(&self) -> WidgetProperties<'_> {
                let $props = self;
                WidgetProperties {
                    visible: self.visible,
                    enabled: true,
                    focusable: false,
                    accessible_name: $name_expr,
                }
            }

            fn state(&self) -> WidgetState {
                WidgetState::default()
            }

            fn handle_event(&mut self, _event: Event<'_>) -> EventResponse<Infallible> {
                EventResponse::Ignored
            }

            fn view(&self) -> Self::View<'_> {
                let $this = self;
                $view_expr
            }
        }

        impl $name {
            pub fn set_visible(&mut self, visible: bool) {
                self.visible = visible;
            }
        }
    };
}

/// Texto estático.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Label {
    id: WidgetId,
    text: String,
    visible: bool,
}

impl Label {
    pub fn new(id: WidgetId, text: impl Into<String>) -> Self {
        Self {
            id,
            text: text.into(),
            visible: true,
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn set_text(&mut self, text: impl Into<String>) {
        self.text = text.into();
    }
}

passive_widget!(Label, <'a> &'a str, |this| &this.text, |this| Some(&this.text));

/// Tom semântico de um selo. O renderizador associa cada tom a um papel do tema.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Tone {
    #[default]
    Neutral,
    Info,
    Success,
    Warning,
    Error,
    Accent,
}

/// Dados de apresentação do selo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BadgeView<'a> {
    pub text: &'a str,
    pub tone: Tone,
}

/// Selo curto para estado, contagem ou categoria.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Badge {
    id: WidgetId,
    text: String,
    tone: Tone,
    visible: bool,
}

impl Badge {
    pub fn new(id: WidgetId, text: impl Into<String>, tone: Tone) -> Self {
        Self {
            id,
            text: text.into(),
            tone,
            visible: true,
        }
    }

    pub fn set_text(&mut self, text: impl Into<String>) {
        self.text = text.into();
    }

    pub fn set_tone(&mut self, tone: Tone) {
        self.tone = tone;
    }
}

passive_widget!(
    Badge,
    <'a> BadgeView<'a>,
    |this| BadgeView {
        text: &this.text,
        tone: this.tone
    },
    |this| Some(&this.text)
);

/// Dados de apresentação da barra de progresso.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProgressView<'a> {
    pub label: &'a str,
    /// Fração concluída entre 0 e 1, ou `None` quando indeterminada.
    pub fraction: Option<f64>,
}

/// Barra de progresso determinada ou indeterminada.
#[derive(Clone, Debug, PartialEq)]
pub struct ProgressBar {
    id: WidgetId,
    label: String,
    fraction: Option<f64>,
    visible: bool,
}

impl ProgressBar {
    pub fn new(id: WidgetId, label: impl Into<String>) -> Self {
        Self {
            id,
            label: label.into(),
            fraction: None,
            visible: true,
        }
    }

    /// Define a fração concluída. Valores são limitados a 0..=1; `NaN` torna o progresso indeterminado.
    pub fn set_fraction(&mut self, fraction: Option<f64>) {
        self.fraction = fraction
            .filter(|value| !value.is_nan())
            .map(|value| value.clamp(0.0, 1.0));
    }

    pub fn fraction(&self) -> Option<f64> {
        self.fraction
    }
}

passive_widget!(
    ProgressBar,
    <'a> ProgressView<'a>,
    |this| ProgressView {
        label: &this.label,
        fraction: this.fraction
    },
    |this| Some(&this.label)
);

/// Dados de apresentação do indicador de atividade.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpinnerView<'a> {
    pub label: &'a str,
    pub frame: usize,
    pub active: bool,
}

/// Indicador de atividade. O hospedeiro chama [`Spinner::tick`] no ritmo
/// escolhido; o componente não cria temporizadores.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spinner {
    id: WidgetId,
    label: String,
    frame: usize,
    active: bool,
    visible: bool,
}

impl Spinner {
    pub fn new(id: WidgetId, label: impl Into<String>) -> Self {
        Self {
            id,
            label: label.into(),
            frame: 0,
            active: true,
            visible: true,
        }
    }

    pub fn set_active(&mut self, active: bool) {
        self.active = active;
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    /// Avança um quadro quando ativo. Retorna se é preciso redesenhar.
    pub fn tick(&mut self) -> bool {
        if self.active {
            self.frame = self.frame.wrapping_add(1);
        }
        self.active
    }
}

passive_widget!(
    Spinner,
    <'a> SpinnerView<'a>,
    |this| SpinnerView {
        label: &this.label,
        frame: this.frame,
        active: this.active
    },
    |this| Some(&this.label)
);

/// Dados de apresentação do painel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PanelView<'a> {
    pub title: Option<&'a str>,
}

/// Container com borda e título opcional. O hospedeiro posiciona os filhos
/// na área interna devolvida pelo renderizador.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Panel {
    id: WidgetId,
    title: Option<String>,
    visible: bool,
}

impl Panel {
    pub fn new(id: WidgetId, title: Option<String>) -> Self {
        Self {
            id,
            title,
            visible: true,
        }
    }

    pub fn set_title(&mut self, title: Option<String>) {
        self.title = title;
    }
}

passive_widget!(
    Panel,
    <'a> PanelView<'a>,
    |this| PanelView {
        title: this.title.as_deref()
    },
    |this| this.title.as_deref()
);
