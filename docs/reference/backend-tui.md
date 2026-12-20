# Backend TUI

O backend TUI liga os contratos do núcleo ao Ratatui e ao rats-runtime. Os
componentes existentes continuam com a mesma API. As novas peças permitem que a
aplicação use o roteador de eventos, o layout e os temas do núcleo em um
terminal.

<a href="../rustdoc/rats_widgets_tui/index.html">Referência Rustdoc do backend TUI</a>

| API | Uso |
| --- | --- |
| `CellInput` | Traduz `rats_input::Event` para `rats_widgets::core::Event`, com o ponteiro em coordenadas lógicas. |
| `HitRegions` | Registra as áreas desenhadas em cada quadro e responde ao teste de acerto e à conversão para coordenadas locais. |
| `regions::to_layout_rect`, `regions::to_buffer_rect` | Convertem áreas entre células Ratatui e o motor de layout. |
| `TextRenderer` | Implementa `Renderer` do núcleo e desenha visões textuais com o estilo resolvido pelo `WidgetTheme`. |
| `ColorDepth` | Detecta a profundidade de cor e aproxima as cores RGB para 256 ou 16 cores. |
| `write_ansi` | Escreve um buffer como texto com sequências SGR. |

## Entrada

`CellInput::translate` converte teclas, texto confirmado, colagem, composição e
mouse. A posição do mouse corresponde ao centro da célula nas métricas de
célula do layout. Com as métricas padrão, uma célula mede uma unidade lógica. O
arraste vira movimento, porque o roteador mantém a captura do botão pressionado.
A rolagem é multiplicada pelo tamanho da célula.

Redimensionamento, fechamento, arquivos soltos, erros de clipboard e foco da
janela do terminal ficam com o hospedeiro. O foco do terminal não corresponde ao
foco de um widget.

## Hospedeiro e foco

A aplicação implementa `EventHost` com sua hierarquia de widgets. Durante o
desenho, ela registra a área de cada widget em `HitRegions`, na ordem de
desenho. Os métodos `hit_test` e `to_local` do hospedeiro delegam ao registro.
O último widget desenhado sobre um ponto recebe o ponteiro. A área visível pode
ser recortada, como em uma região rolável.

O `EventRouter` cuida do foco, de Tab e Shift+Tab, da captura do ponteiro e da
coleta das ações tipadas.

## Integração com o rats-runtime

O `Runtime` do rats-runtime entrega `rats_runtime::Event::Input` ao `update` da
aplicação e chama `View::draw` com o `Frame` do Ratatui. O fluxo recomendado é:

1. Em `update`, traduzir a entrada com `CellInput` e passá-la a
   `EventRouter::route`. Retornar `Update::Draw` quando o resultado pedir
   redesenho.
2. Em `draw`, limpar `HitRegions`, desenhar cada widget e registrar sua área.
3. Tratar as ações devolvidas pelo roteador com a política da aplicação.

O teste `crates/rats-widgets-tui/tests/runtime.rs` executa esse fluxo com o
`Runtime` e o `TestBackend`, cobrindo teclado, Tab, mouse, redimensionamento e
encerramento.

## Compatibilidade com terminais

`ColorDepth::detect` recebe os valores de `COLORTERM` e `TERM`, sem ler o
ambiente por conta própria. `truecolor`, `24bit` e terminais `*-direct` usam
RGB. Terminais `linux`, `vt100`, `ansi` e `dumb` usam 16 cores. Os demais usam
256 cores. `ColorDepth::adapt_buffer` converte as cores do quadro depois do
desenho, então os componentes existentes funcionam sem mudanças. A aproximação
para 256 cores escolhe entre o cubo 6×6×6 e a rampa de cinzas do xterm. As 16
cores ANSI dependem do esquema do emulador, e a aproximação usa os valores de
referência do xterm.

## Exemplo

```sh
COLORTERM=truecolor cargo run --example tui_snapshot --jobs 5
```

O exemplo desenha botões, um botão desabilitado pelo `TextRenderer`, um campo
de texto, a paleta de comandos e a confirmação. Depois aplica a profundidade de
cor do terminal e imprime o quadro com `write_ansi`, sem modo interativo.

## Limitações

- Os componentes existentes continuam recebendo `&rats_theme::Theme` e eventos
  `rats_input::Event` diretamente. Os equivalentes sobre o núcleo, como
  `TextInput` e `Select`, usam `WidgetTheme` e o roteador e são desenhados pelo
  módulo `catalog`.
- A integração com o backend do rats-terminal depende dos contratos do núcleo
  de terminal, previstos nos marcos do rats-terminal.
- O backend não abre o terminal nem lê eventos. Essas tarefas ficam com o
  backend escolhido pela aplicação, como o do rats-runtime ou o do rats-wgpu.
