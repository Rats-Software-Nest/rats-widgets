# Componentes básicos

Os componentes básicos ficam em `rats_widgets::core::components`. O
comportamento e o estado ficam no núcleo, sem Ratatui. O backend TUI desenha
cada componente com o trait `rats_widgets::Draw` e os estilos do
`WidgetTheme`.

<a href="../rustdoc/rats_widgets_core/components/index.html">Referência Rustdoc dos componentes</a>

| Componente | Grupo | Comportamento | Ação |
| --- | --- | --- | --- |
| `Checkbox` | Controles | Enter, Espaço ou clique alternam o valor. | `ToggleAction::Toggled(bool)` |
| `Switch` | Controles | Igual à caixa de seleção, com a semântica de liga e desliga. | `ToggleAction::Toggled(bool)` |
| `RadioGroup` | Controles | Setas e Home/End movem o cursor e selecionam. Um clique seleciona a linha. | `RadioAction::Selected(usize)` |
| `Slider` | Controles | Setas mudam um passo, PageUp/PageDown mudam dez, Home/End vão às pontas. Pressionar e arrastar posicionam o valor. | `SliderAction::Changed(f64)` |
| `NumberInput` | Entrada | Setas mudam o valor. Dígitos, sinal, ponto ou vírgula editam. Enter ou a perda de foco confirmam, e Escape descarta. | `NumberAction::Changed(f64)` |
| `Label` | Apresentação | Texto estático. | Nenhuma |
| `Badge` | Apresentação | Selo com tom semântico: neutro, informação, sucesso, aviso, erro ou destaque. | Nenhuma |
| `ProgressBar` | Apresentação | Progresso determinado (0 a 1) ou indeterminado. | Nenhuma |
| `Spinner` | Apresentação | Avança um quadro a cada `tick` chamado pelo hospedeiro. | Nenhuma |
| `Panel` | Containers | Borda e título. O hospedeiro posiciona os filhos na área interna. | Nenhuma |

O `Button` TUI existente continua disponível na fachada.

## Interação comum

`Interaction` reúne identificador, habilitação e estado de foco, ponteiro e
acionamento. Os controles a usam para:

- registrar o foco recebido em `Event::FocusChanged`;
- ativar com Enter ou Espaço sem modificadores;
- iniciar o clique ao pressionar o botão principal, pedindo a captura do
  ponteiro quando o evento chega pelo roteador;
- ativar ao soltar o botão. Com o tamanho informado por `set_size`, a soltura
  fora da área cancela o clique;
- ignorar a entrada quando desabilitado, mantendo o registro do foco.

O núcleo não recebe eventos de saída do ponteiro. O hospedeiro informa o estado
com `Interaction::set_hovered` quando o backend detecta a saída.

`Range` valida a faixa dos controles numéricos e ajusta valores ao passo,
contado a partir do mínimo.

## Desenho TUI

| Componente | Representação |
| --- | --- |
| `Checkbox` | `[x] rótulo` ou `[ ] rótulo` |
| `Switch` | `[━●] rótulo` ou `[●━] rótulo` |
| `RadioGroup` | Uma linha por opção, com `(•)` na selecionada. O cursor recebe o estilo de foco. |
| `Slider` | Rótulo, trilha com marcador e valor. |
| `NumberInput` | Rótulo e valor entre colchetes, com cursor durante a edição. |
| `Badge` | Texto com o fundo do papel associado ao tom. |
| `ProgressBar` | Barra preenchida e porcentagem. O estado indeterminado usa hachura e reticências. |
| `Spinner` | Quadro Braille animado e rótulo. |
| `Panel` | Borda com título. `components::panel_inner` devolve a área interna. |

O desenho limpa as células da área antes de escrever. Componentes invisíveis e
áreas fora do buffer não são desenhados. As classes de estilo seguem o nome do
componente, como `checkbox`, `radio.item` e `progress.fill`, e podem ser
personalizadas pelo `StyleSheet`. Os marcadores, o preenchimento e o quadro do
indicador usam `primary_action` quando ativos, e as trilhas usam `border`.

`components::tone_token` associa cada tom de selo a um papel: neutro a `muted`,
informação a `info`, sucesso a `success`, aviso a `warning`, erro a `error` e
destaque a `brand_accent`.

## Exemplo

```sh
COLORTERM=truecolor cargo run --example tui_components --jobs 5
```

## Limitações e próximas etapas

- Os demais componentes do catálogo (IconButton, TextInput sobre o núcleo,
  SearchInput, Select, Autocomplete, Icon, Image, Card, SplitPane, ScrollArea,
  Grid e Stack como componentes) seguem nas fases 7 e 9. Grid e Stack já
  existem como layouts no crate de layout.
- O desenho GUI dos componentes depende do backend da Fase 8.
- `Image` depende da integração de recursos gráficos. O `Raster` TUI continua
  disponível para imagens em células.
