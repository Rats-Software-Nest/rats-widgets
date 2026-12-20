# Contratos do núcleo

Use `rats_widgets::core` para acessar os contratos na fachada ou
`rats_widgets_core` como dependência direta.

<a href="../rustdoc/rats_widgets_core/index.html">Referência Rustdoc do núcleo</a>

| Contrato | Uso |
| --- | --- |
| `WidgetId` | O hospedeiro atribui um identificador diferente de zero a cada componente e mantém o valor enquanto ele estiver montado. |
| `WidgetProperties` | Expõe visibilidade, habilitação, possibilidade de foco e um nome semântico opcional para acessibilidade. |
| `WidgetState` | Informa os estados de foco, ponteiro sobre o componente e acionamento. |
| `LifecycleEvent` | Notifica o componente quando entra na interface e antes de sair. |
| `Event` | Carrega teclas, texto confirmado, colagem, composição IME, ponteiro, mudança de foco ou cancelamento de captura. |
| `EventResponse` | Informa se o componente consumiu o evento, se precisa ser redesenhado e se produziu uma ação. |
| `EventHost` e `WidgetNode` | Expõem os widgets montados, seus pais, a ordem de foco e a geometria usada no despacho. |
| `EventRouter` e `EventContext` | Coordenam o roteamento, o foco e os pedidos de captura do ponteiro. |
| `RoutingResult` | Reúne consumo do evento, redesenho e ações identificadas pelo widget que as emitiu. |
| `WidgetView` e `Renderer` | Entregam os dados semânticos do componente ao backend de desenho. |

## Eventos e ações

O teclado, os botões e os modificadores reutilizam os tipos de `rats-input`.
Os eventos de texto emprestam seus dados pelo tempo da chamada. Teclas, texto
confirmado, colagem e composição começam no widget com foco. A entrada de
ponteiro começa no widget capturado ou no alvo indicado por `EventHost::hit_test`.
O hospedeiro determina sobreposição e recorte. A posição chega ao roteador no
espaço lógico do hospedeiro e `EventHost::to_local` a converte para a origem de
cada destinatário, com a mesma escala lógica e eixos para a direita e para baixo.

Ao devolver `Ignored`, o widget deixa a entrada seguir para seu pai. O primeiro
`Handled` encerra a propagação. Um widget ativo precisa estar montado, visível e
habilitado, assim como seus ancestrais. Em `Handled`, o widget pode emitir uma
ação tipada e pedir redesenho. Por exemplo, o widget pode produzir a mesma ação
de ativação ao receber Enter com foco ou ao completar um clique válido.

### Foco e captura

Tab e Shift+Tab, ao pressionar ou repetir, percorrem a ordem de `focus_order`
nos dois sentidos e dão a volta nas extremidades. O roteador pula candidatos
inativos ou sem `focusable`. O botão principal do ponteiro, quando livre,
foca o primeiro candidato elegível a partir do alvo. Pressionar uma área vazia
limpa o foco. A aplicação também pode usar `EventRouter::focus` diretamente.
O widget anterior recebe `FocusChanged(false)` antes de o novo receber
`FocusChanged(true)`. Essas notificações são entregues diretamente aos envolvidos.

Ao consumir o pressionamento de um botão, o widget pode chamar
`EventContext::capture_pointer`. Enquanto durar a captura, a entrada de ponteiro
começa nesse widget, mesmo que a posição esteja fora de seus limites. A soltura
do botão que iniciou a captura encerra a captura após ser encaminhada. O
widget também pode pedir `release_pointer` ao consumir um evento de ponteiro.
No cancelamento antecipado, o widget, se ainda montado, recebe
`PointerCaptureLost` para encerrar interações como arraste. Envie
`FocusChanged(false)` quando a interface inteira perder foco para limpar foco
e captura. Use `refresh` para atualizar o estado depois de ocultar, desabilitar
ou desmontar widgets entre eventos.

Em `EventHost::handle_event`, encaminhe a chamada para `Widget::handle_routed_event`.
A implementação padrão chama `Widget::handle_event`. A aplicação pode usar
`RoutingResult::actions` após cada rota para aplicar mudanças de hierarquia e
tratar ações de componentes distintos em um tipo comum. `consumed` acompanha
o evento de entrada. O resultado também reúne ações e pedidos de redesenho
das notificações de foco e captura.

## Comportamento e desenho

Um `Widget` possui seu estado específico e define o tipo de mensagem que emite.
O método `render_view` reúne a identidade, as propriedades, o estado de
interação e os dados semânticos emprestados do widget. Renderizadores podem
desenhar a mesma visão com destinos diferentes. O backend fornece o destino
de desenho e a região de layout.

Os componentes Ratatui continuam disponíveis pela [API TUI](api.md).
Para validar os contratos independentes, execute:

```sh
cargo test -p rats-widgets-core --locked --jobs 5
cargo check -p rats-widgets --no-default-features --locked --jobs 5
```
