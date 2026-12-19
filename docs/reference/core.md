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
| `Event` | Carrega teclas, texto confirmado, colagem, composição IME, ponteiro ou mudança de foco. |
| `EventResponse` | Informa se o componente consumiu o evento, se precisa ser redesenhado e se produziu uma ação. |
| `WidgetView` e `Renderer` | Entregam os dados semânticos do componente ao backend de desenho. |

## Eventos e ações

O hospedeiro entrega cada evento ao widget montado. O teclado, os botões e os
modificadores reutilizam os tipos de `rats-input`. O adaptador entrega posição
e rolagem do ponteiro nas unidades lógicas usadas pelo componente, com origem
local e eixos crescentes para a direita e para baixo. Os eventos de texto
emprestam seus dados pelo tempo da chamada.

Ao devolver `Ignored`, o widget deixa o evento disponível para o hospedeiro.
Em `Handled`, o widget pode emitir uma ação tipada para a aplicação e pedir
redesenho. A aplicação ou seu adaptador coordena a distribuição de eventos,
as mudanças de foco e a captura do ponteiro.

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
