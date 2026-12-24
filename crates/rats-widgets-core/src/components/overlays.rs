//! Sobreposições: diálogo, modal, popover, dica, menu suspenso e notificações.
//!
//! Sobreposições ficam acima da interface. O hospedeiro as desenha por último,
//! entrega o foco a elas ao abrir e, para modais, usa [`ModalStack`] para
//! restringir o foco e o ponteiro à camada do topo.

use std::time::Duration;

use super::{Interaction, Menu, MenuAction, MenuItem, MenuView, Tone};
use crate::{
    Event, EventContext, EventHost, EventResponse, Key, KeyState, PointerAction, PointerButton,
    Widget, WidgetId, WidgetProperties, WidgetState,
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

fn left_press(event: &Event<'_>) -> Option<(f64, f64)> {
    match event {
        Event::Pointer(pointer) if pointer.action == PointerAction::Press(PointerButton::Left) => {
            Some((pointer.x, pointer.y))
        }
        _ => None,
    }
}

/// Camada modal aberta: a raiz e o widget que recebe o foco de volta ao fechar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModalLayer {
    pub root: WidgetId,
    pub restore: Option<WidgetId>,
}

/// Pilha de modais abertos.
///
/// Enquanto houver uma camada, o hospedeiro só inclui em `focus_order` e em
/// `hit_test` os widgets para os quais [`ModalStack::allows`] é verdadeiro. Ao
/// fechar, devolve o foco a `restore` pelo roteador.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModalStack {
    layers: Vec<ModalLayer>,
}

impl ModalStack {
    pub fn new() -> Self {
        Self::default()
    }

    /// Abre uma camada. `restore` costuma ser o foco atual do roteador.
    pub fn push(&mut self, root: WidgetId, restore: Option<WidgetId>) {
        self.layers.retain(|layer| layer.root != root);
        self.layers.push(ModalLayer { root, restore });
    }

    /// Fecha a camada do topo e a devolve.
    pub fn pop(&mut self) -> Option<ModalLayer> {
        self.layers.pop()
    }

    /// Fecha a camada de uma raiz, onde estiver na pilha.
    pub fn remove(&mut self, root: WidgetId) -> Option<ModalLayer> {
        let index = self.layers.iter().position(|layer| layer.root == root)?;
        Some(self.layers.remove(index))
    }

    pub fn top(&self) -> Option<ModalLayer> {
        self.layers.last().copied()
    }

    pub fn is_empty(&self) -> bool {
        self.layers.is_empty()
    }

    pub fn len(&self) -> usize {
        self.layers.len()
    }

    /// Indica se o widget pode receber foco e ponteiro: sem modal, todos podem;
    /// com modal, só a raiz do topo e seus descendentes.
    pub fn allows<H: EventHost>(&self, host: &H, widget: WidgetId) -> bool {
        let Some(top) = self.layers.last() else {
            return true;
        };
        let mut current = Some(widget);
        let mut steps = 0;
        while let Some(id) = current {
            if id == top.root {
                return true;
            }
            steps += 1;
            if steps > 10_000 {
                return false;
            }
            current = host.node(id).and_then(|node| node.parent);
        }
        false
    }
}

/// Larguras dos itens em linha e sua posição, informadas pelo renderizador.
#[derive(Clone, Debug, Default, PartialEq)]
struct ButtonRow {
    x: f64,
    y: f64,
    height: f64,
    widths: Vec<f64>,
    gap: f64,
}

impl ButtonRow {
    fn hit(&self, x: f64, y: f64) -> Option<usize> {
        if y < self.y || y >= self.y + self.height {
            return None;
        }
        let mut start = self.x;
        for (index, width) in self.widths.iter().enumerate() {
            if x >= start && x < start + width {
                return Some(index);
            }
            start += width + self.gap;
        }
        None
    }
}

/// Ação do diálogo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogAction {
    /// Botão escolhido. O diálogo já fechou.
    Chosen(usize),
    /// Escape sem botão de cancelar. O diálogo já fechou.
    Dismissed,
}

/// Dados de apresentação do diálogo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DialogView<'a> {
    pub title: &'a str,
    pub message: &'a str,
    pub buttons: &'a [String],
    /// Botão com o foco do teclado.
    pub cursor: usize,
    pub tone: Tone,
}

/// Diálogo com mensagem e botões, como confirmações e alertas.
///
/// Esquerda e Direita movem o foco entre os botões; Enter ou Espaço escolhem.
/// Escape escolhe o botão de cancelar, quando definido, ou dispensa. O diálogo
/// fecha depois de qualquer ação. Para o clique, o renderizador informa a
/// posição dos botões com [`Dialog::set_button_row`].
#[derive(Clone, Debug, PartialEq)]
pub struct Dialog {
    interaction: Interaction,
    title: String,
    message: String,
    buttons: Vec<String>,
    default: usize,
    cancel: Option<usize>,
    cursor: usize,
    tone: Tone,
    open: bool,
    row: ButtonRow,
}

impl Dialog {
    pub fn new(
        id: WidgetId,
        title: impl Into<String>,
        message: impl Into<String>,
        buttons: Vec<String>,
    ) -> Self {
        Self {
            interaction: Interaction::new(id),
            title: title.into(),
            message: message.into(),
            buttons,
            default: 0,
            cancel: None,
            cursor: 0,
            tone: Tone::Neutral,
            open: false,
            row: ButtonRow::default(),
        }
    }

    /// Botão focado ao abrir. Índices inválidos são ignorados.
    pub fn set_default(&mut self, index: usize) {
        if index < self.buttons.len() {
            self.default = index;
        }
    }

    /// Botão escolhido por Escape.
    pub fn set_cancel(&mut self, index: Option<usize>) {
        self.cancel = index.filter(|&index| index < self.buttons.len());
    }

    pub fn set_tone(&mut self, tone: Tone) {
        self.tone = tone;
    }

    pub fn set_message(&mut self, message: impl Into<String>) {
        self.message = message.into();
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Abre com o foco no botão padrão.
    pub fn open(&mut self) {
        self.open = true;
        self.cursor = self.default;
    }

    pub fn close(&mut self) {
        self.open = false;
    }

    /// Posição lógica dos botões: origem, linha, altura, larguras e espaço.
    pub fn set_button_row(&mut self, x: f64, y: f64, height: f64, widths: Vec<f64>, gap: f64) {
        let clean = |value: f64| if value.is_finite() { value } else { 0.0 };
        self.row = ButtonRow {
            x: clean(x),
            y: clean(y),
            height: clean(height).max(0.0),
            widths: widths.into_iter().map(|w| clean(w).max(0.0)).collect(),
            gap: clean(gap).max(0.0),
        };
    }

    pub fn interaction(&self) -> &Interaction {
        &self.interaction
    }

    pub fn interaction_mut(&mut self) -> &mut Interaction {
        &mut self.interaction
    }

    fn finish(&mut self, action: DialogAction) -> EventResponse<DialogAction> {
        self.open = false;
        handled(Some(action))
    }

    fn handle(
        &mut self,
        event: Event<'_>,
        _context: Option<&mut EventContext>,
    ) -> EventResponse<DialogAction> {
        if let Event::FocusChanged(_) = event {
            let _ = self.interaction.handle(&event, None);
            return handled(None);
        }
        if !self.open || !self.interaction.enabled() {
            return EventResponse::Ignored;
        }
        let len = self.buttons.len();
        if let Some(key) = plain_key(&event) {
            return match key {
                Key::Left if len > 0 => {
                    self.cursor = self.cursor.saturating_sub(1);
                    handled(None)
                }
                Key::Right if len > 0 => {
                    self.cursor = (self.cursor + 1).min(len - 1);
                    handled(None)
                }
                Key::Enter | Key::Char(' ') if len > 0 => {
                    self.finish(DialogAction::Chosen(self.cursor.min(len - 1)))
                }
                Key::Escape => match self.cancel {
                    Some(cancel) => self.finish(DialogAction::Chosen(cancel)),
                    None => self.finish(DialogAction::Dismissed),
                },
                _ => handled(None),
            };
        }
        if let Some((x, y)) = left_press(&event) {
            return match self.row.hit(x, y).filter(|&index| index < len) {
                Some(index) => self.finish(DialogAction::Chosen(index)),
                None => handled(None),
            };
        }
        // O diálogo é modal: consome o resto da entrada enquanto aberto.
        match event {
            Event::Text(_) | Event::Paste(_) | Event::Key { .. } => handled(None),
            _ => EventResponse::Ignored,
        }
    }
}

impl Widget for Dialog {
    type Action = DialogAction;
    type View<'a> = DialogView<'a>;

    fn id(&self) -> WidgetId {
        self.interaction.id()
    }

    fn properties(&self) -> WidgetProperties<'_> {
        let mut properties = self.interaction.properties(Some(&self.title));
        properties.visible = self.open;
        properties.focusable = self.open;
        properties
    }

    fn state(&self) -> WidgetState {
        self.interaction.state()
    }

    fn handle_event(&mut self, event: Event<'_>) -> EventResponse<DialogAction> {
        self.handle(event, None)
    }

    fn handle_routed_event(
        &mut self,
        event: Event<'_>,
        context: &mut EventContext,
    ) -> EventResponse<DialogAction> {
        self.handle(event, Some(context))
    }

    fn view(&self) -> DialogView<'_> {
        DialogView {
            title: &self.title,
            message: &self.message,
            buttons: &self.buttons,
            cursor: self.cursor.min(self.buttons.len().saturating_sub(1)),
            tone: self.tone,
        }
    }
}

/// Ação de modais e popovers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverlayAction {
    /// Escape chegou à sobreposição. O modal pede o fechamento à aplicação;
    /// o popover já fechou.
    CloseRequested,
}

/// Dados de apresentação do modal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModalView<'a> {
    pub title: Option<&'a str>,
}

/// Container modal com conteúdo do hospedeiro.
///
/// Os filhos são widgets comuns cujo pai é o modal; o Escape que eles não
/// tratam sobe até o modal, que emite `CloseRequested` quando dispensável. A
/// aplicação fecha o modal, remove a camada do [`ModalStack`] e devolve o foco.
#[derive(Clone, Debug, PartialEq)]
pub struct Modal {
    id: WidgetId,
    title: Option<String>,
    open: bool,
    dismissible: bool,
}

impl Modal {
    pub fn new(id: WidgetId, title: Option<String>) -> Self {
        Self {
            id,
            title,
            open: false,
            dismissible: true,
        }
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn set_open(&mut self, open: bool) {
        self.open = open;
    }

    /// Permite fechar por Escape. Desligue em fluxos que exigem uma escolha.
    pub fn set_dismissible(&mut self, dismissible: bool) {
        self.dismissible = dismissible;
    }
}

impl Widget for Modal {
    type Action = OverlayAction;
    type View<'a> = ModalView<'a>;

    fn id(&self) -> WidgetId {
        self.id
    }

    fn properties(&self) -> WidgetProperties<'_> {
        WidgetProperties {
            visible: self.open,
            enabled: true,
            focusable: false,
            accessible_name: self.title.as_deref(),
        }
    }

    fn state(&self) -> WidgetState {
        WidgetState::default()
    }

    fn handle_event(&mut self, event: Event<'_>) -> EventResponse<OverlayAction> {
        if !self.open {
            return EventResponse::Ignored;
        }
        match plain_key(&event) {
            Some(Key::Escape) if self.dismissible => handled(Some(OverlayAction::CloseRequested)),
            _ => EventResponse::Ignored,
        }
    }

    fn view(&self) -> ModalView<'_> {
        ModalView {
            title: self.title.as_deref(),
        }
    }
}

/// Lado preferido de uma sobreposição em relação à âncora.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Placement {
    #[default]
    Below,
    Above,
    Right,
    Left,
}

/// Retângulo lógico de uma âncora.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Anchor {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Anchor {
    pub fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        let clean = |value: f64| if value.is_finite() { value } else { 0.0 };
        Self {
            x: clean(x),
            y: clean(y),
            width: clean(width).max(0.0),
            height: clean(height).max(0.0),
        }
    }
}

/// Dados de apresentação do popover.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PopoverView<'a> {
    pub title: Option<&'a str>,
    pub anchor: Option<Anchor>,
    pub placement: Placement,
    /// Tamanho desejado do conteúdo.
    pub size: (f64, f64),
}

/// Painel flutuante ancorado a um elemento, com conteúdo do hospedeiro.
///
/// Abre com [`Popover::open_at`]. Escape que chega a ele fecha e emite
/// `CloseRequested`. O renderizador escolhe o lado preferido ou o oposto,
/// quando falta espaço.
#[derive(Clone, Debug, PartialEq)]
pub struct Popover {
    id: WidgetId,
    title: Option<String>,
    anchor: Option<Anchor>,
    placement: Placement,
    size: (f64, f64),
}

impl Popover {
    pub fn new(id: WidgetId, title: Option<String>, width: f64, height: f64) -> Self {
        let mut popover = Self {
            id,
            title,
            anchor: None,
            placement: Placement::Below,
            size: (0.0, 0.0),
        };
        popover.set_size(width, height);
        popover
    }

    pub fn set_size(&mut self, width: f64, height: f64) {
        let clean = |value: f64| {
            if value.is_finite() {
                value.max(0.0)
            } else {
                0.0
            }
        };
        self.size = (clean(width), clean(height));
    }

    pub fn set_placement(&mut self, placement: Placement) {
        self.placement = placement;
    }

    pub fn open_at(&mut self, anchor: Anchor) {
        self.anchor = Some(anchor);
    }

    pub fn close(&mut self) {
        self.anchor = None;
    }

    pub fn is_open(&self) -> bool {
        self.anchor.is_some()
    }
}

impl Widget for Popover {
    type Action = OverlayAction;
    type View<'a> = PopoverView<'a>;

    fn id(&self) -> WidgetId {
        self.id
    }

    fn properties(&self) -> WidgetProperties<'_> {
        WidgetProperties {
            visible: self.anchor.is_some(),
            enabled: true,
            focusable: false,
            accessible_name: self.title.as_deref(),
        }
    }

    fn state(&self) -> WidgetState {
        WidgetState::default()
    }

    fn handle_event(&mut self, event: Event<'_>) -> EventResponse<OverlayAction> {
        if self.anchor.is_none() {
            return EventResponse::Ignored;
        }
        match plain_key(&event) {
            Some(Key::Escape) => {
                self.anchor = None;
                handled(Some(OverlayAction::CloseRequested))
            }
            _ => EventResponse::Ignored,
        }
    }

    fn view(&self) -> PopoverView<'_> {
        PopoverView {
            title: self.title.as_deref(),
            anchor: self.anchor,
            placement: self.placement,
            size: self.size,
        }
    }
}

/// Dados de apresentação da dica.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TooltipView<'a> {
    pub text: &'a str,
    /// Âncora da dica, presente só quando visível.
    pub anchor: Option<Anchor>,
}

/// Dica que aparece depois de o ponteiro repousar sobre um elemento.
///
/// O hospedeiro chama [`Tooltip::hover`] quando o ponteiro entra no alvo,
/// [`Tooltip::leave`] quando sai, e [`Tooltip::advance`] com o tempo passado. A
/// dica aparece após o atraso e some com qualquer tecla. Não recebe foco; o
/// texto também serve de descrição acessível do alvo.
#[derive(Clone, Debug, PartialEq)]
pub struct Tooltip {
    id: WidgetId,
    text: String,
    delay: Duration,
    waited: Duration,
    anchor: Option<Anchor>,
    visible: bool,
}

impl Tooltip {
    pub fn new(id: WidgetId, text: impl Into<String>) -> Self {
        Self {
            id,
            text: text.into(),
            delay: Duration::from_millis(600),
            waited: Duration::ZERO,
            anchor: None,
            visible: false,
        }
    }

    pub fn set_text(&mut self, text: impl Into<String>) {
        self.text = text.into();
    }

    pub fn set_delay(&mut self, delay: Duration) {
        self.delay = delay;
    }

    /// O ponteiro entrou no alvo. Reinicia a espera.
    pub fn hover(&mut self, anchor: Anchor) {
        self.anchor = Some(anchor);
        self.waited = Duration::ZERO;
        self.visible = self.delay.is_zero();
    }

    /// O ponteiro saiu do alvo.
    pub fn leave(&mut self) {
        self.anchor = None;
        self.visible = false;
    }

    /// Avança a espera. Retorna `true` quando a dica acabou de aparecer.
    pub fn advance(&mut self, elapsed: Duration) -> bool {
        if self.anchor.is_none() || self.visible {
            return false;
        }
        self.waited = self.waited.saturating_add(elapsed);
        self.visible = self.waited >= self.delay;
        self.visible
    }

    pub fn is_visible(&self) -> bool {
        self.visible
    }
}

impl Widget for Tooltip {
    type Action = std::convert::Infallible;
    type View<'a> = TooltipView<'a>;

    fn id(&self) -> WidgetId {
        self.id
    }

    fn properties(&self) -> WidgetProperties<'_> {
        WidgetProperties {
            visible: self.visible,
            enabled: true,
            focusable: false,
            accessible_name: Some(&self.text),
        }
    }

    fn state(&self) -> WidgetState {
        WidgetState::default()
    }

    fn handle_event(&mut self, event: Event<'_>) -> EventResponse<std::convert::Infallible> {
        if self.visible && matches!(event, Event::Key { .. }) {
            self.visible = false;
            self.anchor = None;
        }
        EventResponse::Ignored
    }

    fn view(&self) -> TooltipView<'_> {
        TooltipView {
            text: &self.text,
            anchor: self.anchor.filter(|_| self.visible),
        }
    }
}

/// Dados de apresentação do menu suspenso.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DropdownView<'a> {
    pub label: &'a str,
    pub open: bool,
    pub menu: MenuView<'a>,
}

/// Botão que abre um menu logo abaixo.
///
/// Fechado, Enter, Espaço, Baixo ou clique abrem o menu. Aberto, o menu trata
/// o teclado; ativar um item ou dispensar fecha. Um clique no botão com o menu
/// aberto também fecha.
#[derive(Clone, Debug, PartialEq)]
pub struct Dropdown {
    menu: Menu,
    label: String,
    open: bool,
}

impl Dropdown {
    pub fn new(id: WidgetId, label: impl Into<String>, items: Vec<MenuItem>) -> Self {
        let label = label.into();
        Self {
            menu: Menu::new(id, label.clone(), items),
            label,
            open: false,
        }
    }

    pub fn menu(&self) -> &Menu {
        &self.menu
    }

    pub fn menu_mut(&mut self) -> &mut Menu {
        &mut self.menu
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn close(&mut self) {
        self.open = false;
    }

    fn open(&mut self) -> EventResponse<MenuAction> {
        self.menu.reset();
        self.open = true;
        handled(None)
    }

    fn handle(
        &mut self,
        event: Event<'_>,
        context: Option<&mut EventContext>,
    ) -> EventResponse<MenuAction> {
        if let Event::FocusChanged(focused) = event {
            if !focused {
                self.open = false;
            }
            return Widget::handle_event(&mut self.menu, event);
        }
        if !self.menu.interaction().enabled() {
            return EventResponse::Ignored;
        }
        if !self.open {
            if let Some(Key::Enter | Key::Char(' ') | Key::Down) = plain_key(&event) {
                return self.open();
            }
            if left_press(&event).is_some() {
                return self.open();
            }
            return EventResponse::Ignored;
        }
        if let Some((_, y)) = left_press(&event)
            && y < 1.0
        {
            self.open = false;
            return handled(None);
        }
        // O menu desenhado fica uma linha abaixo do botão.
        let event = match event {
            Event::Pointer(mut pointer) => {
                pointer.y -= 1.0;
                Event::Pointer(pointer)
            }
            other => other,
        };
        let response = match context {
            Some(context) => self.menu.handle_routed_event(event, context),
            None => self.menu.handle_event(event),
        };
        if let EventResponse::Handled {
            action: Some(MenuAction::Activated(_) | MenuAction::Dismissed),
            ..
        } = response
        {
            self.open = false;
        }
        response
    }
}

impl Widget for Dropdown {
    type Action = MenuAction;
    type View<'a> = DropdownView<'a>;

    fn id(&self) -> WidgetId {
        self.menu.id()
    }

    fn properties(&self) -> WidgetProperties<'_> {
        let mut properties = self.menu.properties();
        properties.accessible_name = Some(&self.label);
        properties
    }

    fn state(&self) -> WidgetState {
        self.menu.state()
    }

    fn handle_event(&mut self, event: Event<'_>) -> EventResponse<MenuAction> {
        self.handle(event, None)
    }

    fn handle_routed_event(
        &mut self,
        event: Event<'_>,
        context: &mut EventContext,
    ) -> EventResponse<MenuAction> {
        self.handle(event, Some(context))
    }

    fn view(&self) -> DropdownView<'_> {
        DropdownView {
            label: &self.label,
            open: self.open,
            menu: self.menu.view(),
        }
    }
}

/// Notificação curta.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notification {
    pub id: u64,
    pub title: String,
    pub body: String,
    pub tone: Tone,
    /// Tempo até expirar. `None` fica até ser dispensada.
    pub timeout: Option<Duration>,
    elapsed: Duration,
}

impl Notification {
    fn expired(&self) -> bool {
        self.timeout.is_some_and(|timeout| self.elapsed >= timeout)
    }
}

/// Ação da área de notificações.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotificationAction {
    /// Dispensada por Escape, Delete ou clique.
    Dismissed(u64),
}

/// Dados de apresentação das notificações, da mais recente para a mais antiga.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotificationsView<'a> {
    pub items: &'a [Notification],
    /// Notificação com o foco do teclado.
    pub cursor: usize,
}

/// Área de notificações empilhadas, com expiração e limite de itens.
///
/// A aplicação adiciona com [`Notifications::push`] e chama
/// [`Notifications::advance`] com o tempo passado, que remove e devolve as
/// expiradas. Com foco, Cima e Baixo percorrem as notificações e Escape ou
/// Delete dispensam a do cursor. Um clique dispensa a notificação na linha,
/// com a altura de [`Notifications::set_item_height`].
#[derive(Clone, Debug, PartialEq)]
pub struct Notifications {
    interaction: Interaction,
    label: String,
    items: Vec<Notification>,
    next: u64,
    limit: usize,
    cursor: usize,
    item_height: f64,
}

impl Notifications {
    pub fn new(id: WidgetId, label: impl Into<String>) -> Self {
        Self {
            interaction: Interaction::new(id),
            label: label.into(),
            items: Vec::new(),
            next: 1,
            limit: 5,
            cursor: 0,
            item_height: 3.0,
        }
    }

    /// Adiciona no topo e devolve o identificador. Passando do limite, a mais
    /// antiga sai.
    pub fn push(
        &mut self,
        title: impl Into<String>,
        body: impl Into<String>,
        tone: Tone,
        timeout: Option<Duration>,
    ) -> u64 {
        let id = self.next;
        self.next += 1;
        self.items.insert(
            0,
            Notification {
                id,
                title: title.into(),
                body: body.into(),
                tone,
                timeout,
                elapsed: Duration::ZERO,
            },
        );
        self.items.truncate(self.limit);
        self.cursor = 0;
        id
    }

    /// Remove uma notificação. Retorna se existia.
    pub fn dismiss(&mut self, id: u64) -> bool {
        let before = self.items.len();
        self.items.retain(|item| item.id != id);
        self.cursor = self.cursor.min(self.items.len().saturating_sub(1));
        before != self.items.len()
    }

    /// Avança o tempo e devolve os identificadores expirados, já removidos.
    /// A notificação do cursor não expira enquanto a área tem foco.
    pub fn advance(&mut self, elapsed: Duration) -> Vec<u64> {
        let focused = self.interaction.state().focused;
        let held = focused
            .then(|| self.items.get(self.cursor).map(|item| item.id))
            .flatten();
        let mut expired = Vec::new();
        for item in &mut self.items {
            if Some(item.id) != held {
                item.elapsed = item.elapsed.saturating_add(elapsed);
            }
            if item.expired() {
                expired.push(item.id);
            }
        }
        self.items.retain(|item| !item.expired());
        self.cursor = self.cursor.min(self.items.len().saturating_sub(1));
        expired
    }

    pub fn items(&self) -> &[Notification] {
        &self.items
    }

    /// Quantidade máxima exibida, pelo menos uma.
    pub fn set_limit(&mut self, limit: usize) {
        self.limit = limit.max(1);
        self.items.truncate(self.limit);
        self.cursor = self.cursor.min(self.items.len().saturating_sub(1));
    }

    pub fn set_item_height(&mut self, height: f64) {
        if height.is_finite() && height > 0.0 {
            self.item_height = height;
        }
    }

    pub fn interaction(&self) -> &Interaction {
        &self.interaction
    }

    pub fn interaction_mut(&mut self) -> &mut Interaction {
        &mut self.interaction
    }

    fn dismiss_at(&mut self, index: usize) -> EventResponse<NotificationAction> {
        let Some(id) = self.items.get(index).map(|item| item.id) else {
            return handled(None);
        };
        self.dismiss(id);
        handled(Some(NotificationAction::Dismissed(id)))
    }

    fn handle(
        &mut self,
        event: Event<'_>,
        _context: Option<&mut EventContext>,
    ) -> EventResponse<NotificationAction> {
        if let Event::FocusChanged(_) = event {
            let _ = self.interaction.handle(&event, None);
            return handled(None);
        }
        if self.items.is_empty() || !self.interaction.enabled() {
            return EventResponse::Ignored;
        }
        if let Some(key) = plain_key(&event) {
            return match key {
                Key::Up => {
                    self.cursor = self.cursor.saturating_sub(1);
                    handled(None)
                }
                Key::Down => {
                    self.cursor = (self.cursor + 1).min(self.items.len() - 1);
                    handled(None)
                }
                Key::Escape | Key::Delete => self.dismiss_at(self.cursor),
                _ => EventResponse::Ignored,
            };
        }
        if let Some((_, y)) = left_press(&event) {
            let index = (y / self.item_height).floor();
            return if index >= 0.0 {
                self.dismiss_at(index as usize)
            } else {
                handled(None)
            };
        }
        EventResponse::Ignored
    }
}

impl Widget for Notifications {
    type Action = NotificationAction;
    type View<'a> = NotificationsView<'a>;

    fn id(&self) -> WidgetId {
        self.interaction.id()
    }

    fn properties(&self) -> WidgetProperties<'_> {
        let mut properties = self.interaction.properties(Some(&self.label));
        properties.visible = !self.items.is_empty();
        properties.focusable = !self.items.is_empty();
        properties
    }

    fn state(&self) -> WidgetState {
        self.interaction.state()
    }

    fn handle_event(&mut self, event: Event<'_>) -> EventResponse<NotificationAction> {
        self.handle(event, None)
    }

    fn handle_routed_event(
        &mut self,
        event: Event<'_>,
        context: &mut EventContext,
    ) -> EventResponse<NotificationAction> {
        self.handle(event, Some(context))
    }

    fn view(&self) -> NotificationsView<'_> {
        NotificationsView {
            items: &self.items,
            cursor: self.cursor,
        }
    }
}
