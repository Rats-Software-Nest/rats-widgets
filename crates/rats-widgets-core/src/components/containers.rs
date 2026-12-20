use std::convert::Infallible;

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

fn plain_key(event: &Event<'_>) -> Option<Key> {
    match event {
        Event::Key {
            chord,
            state: KeyState::Press | KeyState::Repeat,
        } if chord.modifiers == crate::Modifiers::default() => Some(chord.key),
        _ => None,
    }
}

fn passive_properties(visible: bool, name: Option<&str>) -> WidgetProperties<'_> {
    WidgetProperties {
        visible,
        enabled: true,
        focusable: false,
        accessible_name: name,
    }
}

/// Dados de apresentação de um ícone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IconView<'a> {
    /// Glifo exibido, como um caractere da Nerd Font ou um símbolo Unicode.
    pub glyph: &'a str,
    /// Nome acessível. `None` marca o ícone como decorativo.
    pub label: Option<&'a str>,
}

/// Ícone sem interação.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Icon {
    id: WidgetId,
    glyph: String,
    label: Option<String>,
    visible: bool,
}

impl Icon {
    /// Ícone com nome acessível. Use `None` para um ícone decorativo.
    pub fn new(id: WidgetId, glyph: impl Into<String>, label: Option<String>) -> Self {
        Self {
            id,
            glyph: glyph.into(),
            label,
            visible: true,
        }
    }

    pub fn set_glyph(&mut self, glyph: impl Into<String>) {
        self.glyph = glyph.into();
    }

    pub fn set_visible(&mut self, visible: bool) {
        self.visible = visible;
    }
}

impl Widget for Icon {
    type Action = Infallible;
    type View<'a> = IconView<'a>;

    fn id(&self) -> WidgetId {
        self.id
    }

    fn properties(&self) -> WidgetProperties<'_> {
        passive_properties(self.visible, self.label.as_deref())
    }

    fn state(&self) -> WidgetState {
        WidgetState::default()
    }

    fn handle_event(&mut self, _event: Event<'_>) -> EventResponse<Infallible> {
        EventResponse::Ignored
    }

    fn view(&self) -> IconView<'_> {
        IconView {
            glyph: &self.glyph,
            label: self.label.as_deref(),
        }
    }
}

/// Ação de um botão.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonAction {
    Activated,
}

/// Dados de apresentação do botão com ícone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IconButtonView<'a> {
    pub glyph: &'a str,
    pub label: &'a str,
    /// Exibe o rótulo ao lado do ícone. Sem ele, o rótulo só é o nome acessível.
    pub show_label: bool,
}

/// Botão com ícone. Enter, Espaço ou clique emitem `ButtonAction::Activated`.
///
/// O rótulo é sempre o nome acessível, mesmo quando só o ícone aparece.
#[derive(Clone, Debug, PartialEq)]
pub struct IconButton {
    interaction: Interaction,
    glyph: String,
    label: String,
    show_label: bool,
}

impl IconButton {
    pub fn new(id: WidgetId, glyph: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            interaction: Interaction::new(id),
            glyph: glyph.into(),
            label: label.into(),
            show_label: false,
        }
    }

    pub fn set_show_label(&mut self, show: bool) {
        self.show_label = show;
    }

    pub fn interaction(&self) -> &Interaction {
        &self.interaction
    }

    pub fn interaction_mut(&mut self) -> &mut Interaction {
        &mut self.interaction
    }

    fn handle(
        &mut self,
        event: Event<'_>,
        context: Option<&mut EventContext>,
    ) -> EventResponse<ButtonAction> {
        match self.interaction.handle(&event, context) {
            Some(Gesture::Activated) => handled(Some(ButtonAction::Activated)),
            Some(Gesture::Consumed) => handled(None),
            None => EventResponse::Ignored,
        }
    }
}

impl Widget for IconButton {
    type Action = ButtonAction;
    type View<'a> = IconButtonView<'a>;

    fn id(&self) -> WidgetId {
        self.interaction.id()
    }

    fn properties(&self) -> WidgetProperties<'_> {
        self.interaction.properties(Some(&self.label))
    }

    fn state(&self) -> WidgetState {
        self.interaction.state()
    }

    fn handle_event(&mut self, event: Event<'_>) -> EventResponse<ButtonAction> {
        self.handle(event, None)
    }

    fn handle_routed_event(
        &mut self,
        event: Event<'_>,
        context: &mut EventContext,
    ) -> EventResponse<ButtonAction> {
        self.handle(event, Some(context))
    }

    fn view(&self) -> IconButtonView<'_> {
        IconButtonView {
            glyph: &self.glyph,
            label: &self.label,
            show_label: self.show_label,
        }
    }
}

/// Dados de apresentação do cartão.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CardView<'a> {
    pub title: Option<&'a str>,
    pub footer: Option<&'a str>,
}

/// Container de destaque com superfície, título e rodapé opcionais.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    id: WidgetId,
    title: Option<String>,
    footer: Option<String>,
    visible: bool,
}

impl Card {
    pub fn new(id: WidgetId, title: Option<String>) -> Self {
        Self {
            id,
            title,
            footer: None,
            visible: true,
        }
    }

    pub fn set_title(&mut self, title: Option<String>) {
        self.title = title;
    }

    pub fn set_footer(&mut self, footer: Option<String>) {
        self.footer = footer;
    }

    pub fn set_visible(&mut self, visible: bool) {
        self.visible = visible;
    }
}

impl Widget for Card {
    type Action = Infallible;
    type View<'a> = CardView<'a>;

    fn id(&self) -> WidgetId {
        self.id
    }

    fn properties(&self) -> WidgetProperties<'_> {
        passive_properties(self.visible, self.title.as_deref())
    }

    fn state(&self) -> WidgetState {
        WidgetState::default()
    }

    fn handle_event(&mut self, _event: Event<'_>) -> EventResponse<Infallible> {
        EventResponse::Ignored
    }

    fn view(&self) -> CardView<'_> {
        CardView {
            title: self.title.as_deref(),
            footer: self.footer.as_deref(),
        }
    }
}

/// Ação da área de rolagem.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ScrollAction {
    /// Novo deslocamento horizontal e vertical.
    Scrolled { x: f64, y: f64 },
}

/// Dados de apresentação da área de rolagem.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollView {
    pub offset: (f64, f64),
    pub content: (f64, f64),
    pub viewport: (f64, f64),
}

impl ScrollView {
    /// Indica se o conteúdo ultrapassa a janela na vertical.
    pub fn vertical_overflow(&self) -> bool {
        self.content.1 > self.viewport.1
    }

    /// Indica se o conteúdo ultrapassa a janela na horizontal.
    pub fn horizontal_overflow(&self) -> bool {
        self.content.0 > self.viewport.0
    }
}

/// Janela rolável sobre um conteúdo maior.
///
/// O hospedeiro informa os tamanhos do conteúdo e da janela e desenha o
/// conteúdo deslocado por `offset`. Setas rolam uma linha, PageUp e PageDown
/// uma janela, Home e End vão às pontas. A roda do mouse rola pelas unidades
/// do evento. O deslocamento fica sempre dentro do conteúdo.
#[derive(Clone, Debug, PartialEq)]
pub struct ScrollArea {
    interaction: Interaction,
    label: String,
    content: (f64, f64),
    viewport: (f64, f64),
    offset: (f64, f64),
    line: f64,
}

fn size(width: f64, height: f64) -> (f64, f64) {
    let clean = |value: f64| {
        if value.is_finite() {
            value.max(0.0)
        } else {
            0.0
        }
    };
    (clean(width), clean(height))
}

impl ScrollArea {
    pub fn new(id: WidgetId, label: impl Into<String>) -> Self {
        Self {
            interaction: Interaction::new(id),
            label: label.into(),
            content: (0.0, 0.0),
            viewport: (0.0, 0.0),
            offset: (0.0, 0.0),
            line: 1.0,
        }
    }

    pub fn offset(&self) -> (f64, f64) {
        self.offset
    }

    /// Tamanho total do conteúdo. Ajusta o deslocamento aos novos limites.
    pub fn set_content_size(&mut self, width: f64, height: f64) {
        self.content = size(width, height);
        self.offset = self.clamp(self.offset);
    }

    /// Tamanho visível. Também define a área usada pelo clique.
    pub fn set_viewport_size(&mut self, width: f64, height: f64) {
        self.viewport = size(width, height);
        self.interaction.set_size(self.viewport.0, self.viewport.1);
        self.offset = self.clamp(self.offset);
    }

    /// Distância rolada por uma seta. Valores não positivos são ignorados.
    pub fn set_line_step(&mut self, step: f64) {
        if step.is_finite() && step > 0.0 {
            self.line = step;
        }
    }

    /// Maior deslocamento possível em cada eixo.
    pub fn max_offset(&self) -> (f64, f64) {
        (
            (self.content.0 - self.viewport.0).max(0.0),
            (self.content.1 - self.viewport.1).max(0.0),
        )
    }

    fn clamp(&self, (x, y): (f64, f64)) -> (f64, f64) {
        let (max_x, max_y) = self.max_offset();
        let fix = |value: f64, max: f64| {
            if value.is_finite() {
                value.clamp(0.0, max)
            } else {
                0.0
            }
        };
        (fix(x, max_x), fix(y, max_y))
    }

    /// Rola para um deslocamento sem emitir ação. Retorna se mudou.
    pub fn scroll_to(&mut self, x: f64, y: f64) -> bool {
        let offset = self.clamp((x, y));
        let changed = offset != self.offset;
        self.offset = offset;
        changed
    }

    /// Rola o mínimo para mostrar a faixa vertical `[top, top + height)`.
    pub fn scroll_into_view(&mut self, top: f64, height: f64) -> bool {
        let (x, y) = self.offset;
        let bottom = top + height.max(0.0);
        let target = if top < y {
            top
        } else if bottom > y + self.viewport.1 {
            bottom - self.viewport.1
        } else {
            y
        };
        self.scroll_to(x, target)
    }

    pub fn interaction(&self) -> &Interaction {
        &self.interaction
    }

    pub fn interaction_mut(&mut self) -> &mut Interaction {
        &mut self.interaction
    }

    fn scroll(&mut self, x: f64, y: f64) -> EventResponse<ScrollAction> {
        if self.scroll_to(x, y) {
            let (x, y) = self.offset;
            handled(Some(ScrollAction::Scrolled { x, y }))
        } else {
            handled(None)
        }
    }

    fn handle(
        &mut self,
        event: Event<'_>,
        context: Option<&mut EventContext>,
    ) -> EventResponse<ScrollAction> {
        if self.interaction.enabled() {
            let (x, y) = self.offset;
            let (max_x, max_y) = self.max_offset();
            let page = (self.viewport.1 - self.line).max(self.line);
            if let Some(key) = plain_key(&event) {
                let target = match key {
                    Key::Up => Some((x, y - self.line)),
                    Key::Down => Some((x, y + self.line)),
                    Key::Left => Some((x - self.line, y)),
                    Key::Right => Some((x + self.line, y)),
                    Key::PageUp => Some((x, y - page)),
                    Key::PageDown => Some((x, y + page)),
                    Key::Home => Some((x, 0.0)),
                    Key::End => Some((x, max_y)),
                    _ => None,
                };
                if let Some((x, y)) = target {
                    return self.scroll(x, y);
                }
            }
            if let Event::Pointer(pointer) = event
                && let PointerAction::Scroll {
                    horizontal,
                    vertical,
                } = pointer.action
            {
                let (horizontal, vertical) = if pointer.modifiers.shift && horizontal == 0.0 {
                    (vertical, 0.0)
                } else {
                    (horizontal, vertical)
                };
                if (horizontal != 0.0 && max_x > 0.0) || (vertical != 0.0 && max_y > 0.0) {
                    return self.scroll(x + horizontal, y + vertical);
                }
                return EventResponse::Ignored;
            }
        }
        match self.interaction.handle(&event, context) {
            Some(_) => handled(None),
            None => EventResponse::Ignored,
        }
    }
}

impl Widget for ScrollArea {
    type Action = ScrollAction;
    type View<'a> = ScrollView;

    fn id(&self) -> WidgetId {
        self.interaction.id()
    }

    fn properties(&self) -> WidgetProperties<'_> {
        self.interaction.properties(Some(&self.label))
    }

    fn state(&self) -> WidgetState {
        self.interaction.state()
    }

    fn handle_event(&mut self, event: Event<'_>) -> EventResponse<ScrollAction> {
        self.handle(event, None)
    }

    fn handle_routed_event(
        &mut self,
        event: Event<'_>,
        context: &mut EventContext,
    ) -> EventResponse<ScrollAction> {
        self.handle(event, Some(context))
    }

    fn view(&self) -> ScrollView {
        ScrollView {
            offset: self.offset,
            content: self.content,
            viewport: self.viewport,
        }
    }
}

/// Direção da divisão entre os dois painéis.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Orientation {
    /// Painéis lado a lado, com divisor vertical.
    #[default]
    Horizontal,
    /// Painéis empilhados, com divisor horizontal.
    Vertical,
}

/// Ação do painel dividido.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SplitAction {
    /// Nova fração do primeiro painel, entre 0 e 1.
    Resized(f64),
}

/// Dados de apresentação do painel dividido.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SplitView<'a> {
    pub label: &'a str,
    pub orientation: Orientation,
    /// Fração do tamanho total dada ao primeiro painel.
    pub ratio: f64,
}

/// Dois painéis com divisor ajustável.
///
/// O divisor recebe foco. As setas na direção da divisão movem o divisor um
/// passo, Home e End vão aos limites. Com o tamanho informado, pressionar
/// perto do divisor e arrastar o reposiciona. A fração fica entre os mínimos
/// definidos por [`SplitPane::set_limits`].
#[derive(Clone, Debug, PartialEq)]
pub struct SplitPane {
    interaction: Interaction,
    label: String,
    orientation: Orientation,
    ratio: f64,
    limits: (f64, f64),
    step: f64,
    length: Option<f64>,
    dragging: bool,
}

impl SplitPane {
    pub fn new(id: WidgetId, label: impl Into<String>, orientation: Orientation) -> Self {
        Self {
            interaction: Interaction::new(id),
            label: label.into(),
            orientation,
            ratio: 0.5,
            limits: (0.1, 0.9),
            step: 0.05,
            length: None,
            dragging: false,
        }
    }

    pub fn ratio(&self) -> f64 {
        self.ratio
    }

    pub fn orientation(&self) -> Orientation {
        self.orientation
    }

    /// Define a fração sem emitir ação, ajustada aos limites.
    pub fn set_ratio(&mut self, ratio: f64) {
        self.ratio = self.clamp(ratio);
    }

    /// Frações mínima e máxima do primeiro painel, entre 0 e 1. Valores
    /// inválidos são ignorados.
    pub fn set_limits(&mut self, min: f64, max: f64) {
        if min.is_finite() && max.is_finite() && 0.0 <= min && min <= max && max <= 1.0 {
            self.limits = (min, max);
            self.ratio = self.clamp(self.ratio);
        }
    }

    /// Fração movida por uma seta. Valores fora de (0, 1] são ignorados.
    pub fn set_step(&mut self, step: f64) {
        if step.is_finite() && step > 0.0 && step <= 1.0 {
            self.step = step;
        }
    }

    /// Tamanho lógico total, usado pelo arraste.
    pub fn set_size(&mut self, width: f64, height: f64) {
        self.interaction.set_size(width, height);
        let length = match self.orientation {
            Orientation::Horizontal => width,
            Orientation::Vertical => height,
        };
        self.length = (length.is_finite() && length > 0.0).then_some(length);
    }

    pub fn interaction(&self) -> &Interaction {
        &self.interaction
    }

    pub fn interaction_mut(&mut self) -> &mut Interaction {
        &mut self.interaction
    }

    fn clamp(&self, ratio: f64) -> f64 {
        if ratio.is_finite() {
            ratio.clamp(self.limits.0, self.limits.1)
        } else {
            self.ratio
        }
    }

    fn resize(&mut self, ratio: f64) -> EventResponse<SplitAction> {
        let ratio = self.clamp(ratio);
        if ratio == self.ratio {
            return handled(None);
        }
        self.ratio = ratio;
        handled(Some(SplitAction::Resized(ratio)))
    }

    fn handle(
        &mut self,
        event: Event<'_>,
        context: Option<&mut EventContext>,
    ) -> EventResponse<SplitAction> {
        if let Event::FocusChanged(false) | Event::PointerCaptureLost(PointerButton::Left) = event {
            self.dragging = false;
        }
        if self.interaction.enabled() {
            if let Some(key) = plain_key(&event) {
                let (back, forward) = match self.orientation {
                    Orientation::Horizontal => (Key::Left, Key::Right),
                    Orientation::Vertical => (Key::Up, Key::Down),
                };
                let target = match key {
                    key if key == back => Some(self.ratio - self.step),
                    key if key == forward => Some(self.ratio + self.step),
                    Key::Home => Some(self.limits.0),
                    Key::End => Some(self.limits.1),
                    _ => None,
                };
                if let Some(target) = target {
                    return self.resize(target);
                }
            }
            if let (Event::Pointer(pointer), Some(length)) = (event, self.length) {
                let position = match self.orientation {
                    Orientation::Horizontal => pointer.x,
                    Orientation::Vertical => pointer.y,
                };
                match pointer.action {
                    PointerAction::Press(PointerButton::Left) => {
                        let divider = self.ratio * length;
                        let grip = (length * 0.02).max(1.0);
                        if (position - divider).abs() > grip {
                            return EventResponse::Ignored;
                        }
                        self.dragging = true;
                        let _ = self.interaction.handle(&event, context);
                        return handled(None);
                    }
                    PointerAction::Move if self.dragging => {
                        return self.resize(position / length);
                    }
                    PointerAction::Release(PointerButton::Left) if self.dragging => {
                        self.dragging = false;
                        let _ = self.interaction.handle(&event, None);
                        return handled(None);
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

impl Widget for SplitPane {
    type Action = SplitAction;
    type View<'a> = SplitView<'a>;

    fn id(&self) -> WidgetId {
        self.interaction.id()
    }

    fn properties(&self) -> WidgetProperties<'_> {
        self.interaction.properties(Some(&self.label))
    }

    fn state(&self) -> WidgetState {
        self.interaction.state()
    }

    fn handle_event(&mut self, event: Event<'_>) -> EventResponse<SplitAction> {
        self.handle(event, None)
    }

    fn handle_routed_event(
        &mut self,
        event: Event<'_>,
        context: &mut EventContext,
    ) -> EventResponse<SplitAction> {
        self.handle(event, Some(context))
    }

    fn view(&self) -> SplitView<'_> {
        SplitView {
            label: &self.label,
            orientation: self.orientation,
            ratio: self.ratio,
        }
    }
}
