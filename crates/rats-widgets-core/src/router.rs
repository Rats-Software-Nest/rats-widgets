use crate::{
    Chord, Event, EventResponse, Key, KeyState, PointerAction, PointerButton, PointerEvent,
    WidgetId, WidgetProperties,
};

/// Posição de um widget na hierarquia e propriedades usadas no roteamento.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WidgetNode<'a> {
    pub parent: Option<WidgetId>,
    pub properties: WidgetProperties<'a>,
}

/// Hierarquia, geometria e despacho de eventos fornecidos pela aplicação.
pub trait EventHost {
    type Action;

    /// Retorna o nó montado. IDs devem ser únicos e a hierarquia, acíclica.
    fn node(&self, widget: WidgetId) -> Option<WidgetNode<'_>>;

    /// Lista de candidatos à navegação sequencial, na ordem de Tab, sem repetições.
    fn focus_order(&self) -> &[WidgetId];

    /// Identifica o alvo sob o ponteiro, considerando sobreposição e recorte.
    /// Use `None` para indicar que nenhum widget foi atingido.
    fn hit_test(&self, _x: f64, _y: f64) -> Option<WidgetId> {
        None
    }

    /// Converte a posição para a origem local do widget, inclusive fora de seus
    /// limites. Retorna `None` quando o widget não tem uma posição disponível.
    /// A implementação padrão usa a origem do hospedeiro.
    fn to_local(&self, _widget: WidgetId, x: f64, y: f64) -> Option<(f64, f64)> {
        Some((x, y))
    }

    /// Entrega um evento ao destinatário e reúne suas ações no tipo da aplicação.
    /// Para alterações na hierarquia, retorne uma ação e aplique-a após a rota.
    fn handle_event(
        &mut self,
        widget: WidgetId,
        event: Event<'_>,
        context: &mut EventContext,
    ) -> EventResponse<Self::Action>;
}

#[derive(Default)]
enum CaptureRequest {
    #[default]
    None,
    Capture,
    Release,
}

/// Pedidos do destinatário durante uma entrega. Vale o último pedido.
#[derive(Default)]
pub struct EventContext {
    request: CaptureRequest,
}

impl EventContext {
    /// Pede a captura ao consumir um pressionamento e se o ponteiro estiver livre.
    pub fn capture_pointer(&mut self) {
        self.request = CaptureRequest::Capture;
    }

    /// Pede que o destinatário solte sua captura ao consumir um evento de ponteiro.
    pub fn release_pointer(&mut self) {
        self.request = CaptureRequest::Release;
    }
}

/// Captura ativa, vinculada ao widget e ao botão que a iniciou.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PointerCapture {
    pub widget: WidgetId,
    pub button: PointerButton,
}

/// Ação tipada com o identificador de quem a emitiu.
#[derive(Debug, PartialEq, Eq)]
pub struct RoutedAction<Action> {
    pub widget: WidgetId,
    pub action: Action,
}

/// Resultados da rota, incluindo as notificações diretas geradas pelo roteador.
#[derive(Debug, PartialEq, Eq)]
#[must_use = "o resultado indica o consumo do evento, as ações e o pedido de redesenho"]
pub struct RoutingResult<Action> {
    /// O evento de entrada foi tratado por um widget ou pela navegação por Tab.
    pub consumed: bool,
    pub redraw: bool,
    /// Ações de widgets na ordem em que os eventos foram entregues.
    pub actions: Vec<RoutedAction<Action>>,
}

impl<Action> Default for RoutingResult<Action> {
    fn default() -> Self {
        Self {
            consumed: false,
            redraw: false,
            actions: Vec::new(),
        }
    }
}

impl<Action> RoutingResult<Action> {
    fn record(&mut self, widget: WidgetId, response: EventResponse<Action>) -> bool {
        let EventResponse::Handled { action, redraw } = response else {
            return false;
        };
        self.redraw |= redraw;
        if let Some(action) = action {
            self.actions.push(RoutedAction { widget, action });
        }
        true
    }
}

/// Roteia a entrada de uma interface com um foco e uma captura de ponteiro.
#[derive(Debug, Default)]
pub struct EventRouter {
    focused: Option<WidgetId>,
    capture: Option<PointerCapture>,
}

impl EventRouter {
    pub fn focused(&self) -> Option<WidgetId> {
        self.focused
    }

    pub fn pointer_capture(&self) -> Option<PointerCapture> {
        self.capture
    }

    /// Troca o foco e notifica os widgets envolvidos. `None` limpa o foco.
    /// Um destino inelegível mantém o foco atual se ele ainda for válido.
    pub fn focus<H: EventHost>(
        &mut self,
        host: &mut H,
        target: Option<WidgetId>,
    ) -> RoutingResult<H::Action> {
        let mut result = self.refresh(host);
        if target.is_none_or(|widget| can_focus(host, widget)) {
            self.change_focus(host, target, &mut result);
        }
        result
    }

    /// Libera foco e captura que perderam elegibilidade após mudanças na interface.
    /// Chame após uma mudança sem evento de entrada para atualizar o estado já.
    pub fn refresh<H: EventHost>(&mut self, host: &mut H) -> RoutingResult<H::Action> {
        let mut result = RoutingResult::default();
        self.reconcile(host, &mut result);
        result
    }

    /// Entrega o evento ao alvo e sobe aos pais até que um widget o consuma.
    /// Coordenadas do ponteiro entram no espaço do hospedeiro e saem no espaço
    /// local de cada destinatário, usando a mesma escala lógica.
    /// `FocusChanged(false)` indica perda de foco da interface inteira.
    /// `PointerCaptureLost(button)` cancela uma captura ativa desse botão.
    pub fn route<H: EventHost>(
        &mut self,
        host: &mut H,
        event: Event<'_>,
    ) -> RoutingResult<H::Action> {
        let mut result = self.refresh(host);
        match event {
            Event::FocusChanged(false) => {
                self.cancel_capture(host, &mut result);
                self.change_focus(host, None, &mut result);
            }
            Event::FocusChanged(true) => {}
            Event::PointerCaptureLost(button) => {
                if self.capture.is_some_and(|capture| capture.button == button) {
                    self.cancel_capture(host, &mut result);
                }
            }
            Event::Pointer(pointer) => self.route_pointer(host, pointer, &mut result),
            Event::Key {
                chord:
                    Chord {
                        key: Key::Tab,
                        modifiers,
                    },
                state: KeyState::Press | KeyState::Repeat,
            } if !modifiers.control && !modifiers.alt && !modifiers.super_key => {
                if let Some(target) = self.next_focus(host, modifiers.shift) {
                    self.change_focus(host, Some(target), &mut result);
                    result.consumed = true;
                } else {
                    self.route_focused(host, event, &mut result);
                }
            }
            _ => self.route_focused(host, event, &mut result),
        }
        self.reconcile(host, &mut result);
        result
    }

    fn next_focus(&self, host: &impl EventHost, reverse: bool) -> Option<WidgetId> {
        let order = host.focus_order();
        let current = order
            .iter()
            .position(|widget| Some(*widget) == self.focused);
        if reverse {
            let (before, after) = order.split_at(current.unwrap_or(order.len()));
            before
                .iter()
                .rev()
                .chain(after.iter().rev())
                .copied()
                .find(|widget| can_focus(host, *widget))
        } else {
            let (before, after) = order.split_at(current.map_or(0, |index| index + 1));
            after
                .iter()
                .chain(before)
                .copied()
                .find(|widget| can_focus(host, *widget))
        }
    }

    fn change_focus<H: EventHost>(
        &mut self,
        host: &mut H,
        target: Option<WidgetId>,
        result: &mut RoutingResult<H::Action>,
    ) {
        if self.focused == target {
            return;
        }
        if let Some(previous) = self.focused.take() {
            notify(host, previous, Event::FocusChanged(false), result);
        }
        self.focused = target.filter(|widget| can_focus(host, *widget));
        if let Some(current) = self.focused {
            notify(host, current, Event::FocusChanged(true), result);
        }
        result.redraw = true;
    }

    fn route_focused<H: EventHost>(
        &self,
        host: &mut H,
        event: Event<'_>,
        result: &mut RoutingResult<H::Action>,
    ) {
        if let Some(path) = self.focused.and_then(|widget| active_path(host, widget)) {
            for widget in path {
                let response = host.handle_event(widget, event, &mut EventContext::default());
                if result.record(widget, response) {
                    result.consumed = true;
                    break;
                }
            }
        }
    }

    fn route_pointer<H: EventHost>(
        &mut self,
        host: &mut H,
        pointer: PointerEvent,
        result: &mut RoutingResult<H::Action>,
    ) {
        let captured = self.capture.and_then(|capture| {
            let local = project_pointer(host, capture.widget, pointer)?;
            Some((active_path(host, capture.widget)?, local))
        });
        let (path, owner_event) = if let Some((path, local)) = captured {
            (path, Some(local))
        } else {
            self.cancel_capture(host, result);
            if !pointer.x.is_finite() || !pointer.y.is_finite() {
                return;
            }
            let primary_press = pointer.action == PointerAction::Press(PointerButton::Left);
            let Some(target) = host.hit_test(pointer.x, pointer.y) else {
                if primary_press {
                    self.change_focus(host, None, result);
                }
                return;
            };
            let Some(mut path) = active_path(host, target) else {
                return;
            };
            if primary_press {
                let focus = path
                    .iter()
                    .copied()
                    .find(|widget| is_focusable(host, *widget));
                self.change_focus(host, focus, result);
                let Some(updated_path) = active_path(host, target) else {
                    return;
                };
                path = updated_path;
            }
            (path, None)
        };

        for (index, widget) in path.into_iter().enumerate() {
            let local = owner_event
                .filter(|_| index == 0)
                .or_else(|| project_pointer(host, widget, pointer));
            let Some(local) = local else { continue };
            let mut context = EventContext::default();
            let response = host.handle_event(widget, Event::Pointer(local), &mut context);
            if result.record(widget, response) {
                result.consumed = true;
                self.apply_capture_request(host, widget, pointer.action, context.request, result);
                break;
            }
        }
        if self
            .capture
            .is_some_and(|capture| pointer.action == PointerAction::Release(capture.button))
        {
            self.capture = None;
        }
    }

    fn apply_capture_request<H: EventHost>(
        &mut self,
        host: &mut H,
        widget: WidgetId,
        action: PointerAction,
        request: CaptureRequest,
        result: &mut RoutingResult<H::Action>,
    ) {
        match (request, self.capture, action) {
            (CaptureRequest::Capture, None, PointerAction::Press(button)) => {
                self.capture = Some(PointerCapture { widget, button });
            }
            (CaptureRequest::Release, Some(capture), _) if capture.widget == widget => {
                if action == PointerAction::Release(capture.button) {
                    self.capture = None;
                } else {
                    self.cancel_capture(host, result);
                }
            }
            _ => {}
        }
    }

    fn cancel_capture<H: EventHost>(
        &mut self,
        host: &mut H,
        result: &mut RoutingResult<H::Action>,
    ) {
        if let Some(capture) = self.capture.take() {
            notify(
                host,
                capture.widget,
                Event::PointerCaptureLost(capture.button),
                result,
            );
            result.redraw = true;
        }
    }

    fn reconcile<H: EventHost>(&mut self, host: &mut H, result: &mut RoutingResult<H::Action>) {
        if self
            .capture
            .is_some_and(|capture| active_path(host, capture.widget).is_none())
        {
            self.cancel_capture(host, result);
        }
        if self.focused.is_some_and(|widget| !can_focus(host, widget)) {
            self.change_focus(host, None, result);
        }
    }
}

fn active_path(host: &impl EventHost, mut widget: WidgetId) -> Option<Vec<WidgetId>> {
    let mut path = Vec::new();
    loop {
        let node = host.node(widget)?;
        if !node.properties.enabled || !node.properties.visible || path.contains(&widget) {
            return None;
        }
        path.push(widget);
        match node.parent {
            Some(parent) => widget = parent,
            None => return Some(path),
        }
    }
}

fn is_focusable(host: &impl EventHost, widget: WidgetId) -> bool {
    host.node(widget)
        .is_some_and(|node| node.properties.focusable)
}

fn can_focus(host: &impl EventHost, widget: WidgetId) -> bool {
    is_focusable(host, widget) && active_path(host, widget).is_some()
}

fn project_pointer(
    host: &impl EventHost,
    widget: WidgetId,
    pointer: PointerEvent,
) -> Option<PointerEvent> {
    if !pointer.x.is_finite() || !pointer.y.is_finite() {
        return None;
    }
    let (x, y) = host.to_local(widget, pointer.x, pointer.y)?;
    (x.is_finite() && y.is_finite()).then_some(PointerEvent { x, y, ..pointer })
}

fn notify<H: EventHost>(
    host: &mut H,
    widget: WidgetId,
    event: Event<'_>,
    result: &mut RoutingResult<H::Action>,
) {
    if host.node(widget).is_some() {
        result.record(
            widget,
            host.handle_event(widget, event, &mut EventContext::default()),
        );
    }
}
