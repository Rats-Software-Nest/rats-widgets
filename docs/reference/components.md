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
| `TextInput` | Entrada | Edição por grafemas. Shift seleciona, Ctrl move e apaga palavras, Ctrl+A seleciona tudo. Colagens trocam quebras de linha por espaços. Enter confirma. Pode mascarar o texto. | `TextAction::Changed` e `Submitted` |
| `SearchInput` | Entrada | Campo de texto com lupa. Escape limpa o texto antes de liberar a tecla. | `TextAction` |
| `Autocomplete` | Entrada | Sugestões fornecidas pela aplicação após cada `Changed`. Setas destacam, Enter ou clique aceitam, Escape fecha. | `AutocompleteAction::Changed`, `Submitted` e `Accepted(usize)` |
| `Select` | Controles | Fechado, setas trocam a opção e Enter, Espaço ou clique abrem a lista. Aberto, setas destacam, Enter escolhe e Escape fecha. | `SelectAction::Selected(usize)` |
| `IconButton` | Controles | Botão com ícone e nome acessível. Enter, Espaço ou clique ativam. | `ButtonAction::Activated` |
| `Icon` | Apresentação | Glifo com nome acessível opcional. Sem nome, é decorativo. | Nenhuma |
| `Card` | Containers | Superfície com borda arredondada, título e rodapé. | Nenhuma |
| `ScrollArea` | Containers | Setas, PageUp/PageDown, Home/End e roda do mouse rolam dentro do conteúdo. `scroll_into_view` mostra uma faixa. | `ScrollAction::Scrolled { x, y }` |
| `SplitPane` | Containers | Setas na direção da divisão e arraste do divisor ajustam a fração, entre limites. | `SplitAction::Resized(f64)` |
| `List` | Dados | Setas, PageUp/PageDown e Home/End movem o cursor, Espaço seleciona e Enter ativa. Uma letra leva à próxima linha que começa com ela. A roda rola sem mover o cursor. | `ListAction::CursorMoved`, `SelectionChanged` e `Activated` |
| `VirtualList` | Dados | A navegação da lista sobre uma quantidade de linhas; o hospedeiro fornece o texto da janela visível. | `ListAction` |
| `Table` | Dados | Cabeçalho e linhas com a navegação da lista. Um clique no cabeçalho pede a ordenação da coluna. | `TableAction::Row` e `SortRequested(Sort)` |
| `DataGrid` | Dados | Tabela com cursor de coluna. Enter ou F2 editam a célula, Enter confirma e Escape descarta. | `GridAction::ColumnMoved`, `CellActivated` e `CellEdited` |
| `Tree` | Dados | Direita expande ou desce ao filho, Esquerda recolhe ou sobe ao pai, Espaço seleciona, Enter ativa. Nós `lazy` aparecem expansíveis para carga sob demanda. | `TreeAction` com o caminho do nó |
| `Tabs` | Navegação | Esquerda e Direita trocam a aba de forma circular, Home/End vão às pontas. Abas fecháveis pedem o fechamento por Delete ou clique no `×`. | `TabsAction::Selected` e `CloseRequested` |
| `Menu` | Navegação | Cima e Baixo pulam separadores e itens desabilitados. Direita abre submenu, Esquerda fecha, Enter ou Espaço ativam, Escape fecha ou dispensa. Uma letra leva ao próximo item. | `MenuAction::Activated(caminho)` e `Dismissed` |
| `ContextMenu` | Navegação | Menu aberto em uma âncora com `open_at`; fecha ao ativar, ao ser dispensado ou ao perder o foco. | `MenuAction` |
| `Breadcrumb` | Navegação | Esquerda e Direita movem o foco entre segmentos, Enter ou clique navegam. | `BreadcrumbAction::Navigate(usize)` |
| `Sidebar` | Navegação | Navegação de lista; Enter, Espaço ou clique escolhem a seção ativa. Modo compacto só com ícones. | `SidebarAction::Selected(usize)` |
| `Toolbar` | Navegação | Uma parada de Tab. Esquerda e Direita movem o foco entre itens habilitados, Enter, Espaço ou clique ativam ou alternam. | `ToolbarAction::Activated` e `Toggled` |
| `Dialog` | Sobreposições | Esquerda e Direita movem entre botões, Enter ou Espaço escolhem, Escape escolhe o botão de cancelar ou dispensa. Fecha após a ação. | `DialogAction::Chosen(usize)` e `Dismissed` |
| `Modal` | Sobreposições | Container com conteúdo do hospedeiro. Escape vindo dos filhos pede o fechamento quando dispensável. | `OverlayAction::CloseRequested` |
| `Popover` | Sobreposições | Painel ancorado aberto com `open_at`; Escape fecha. | `OverlayAction::CloseRequested` |
| `Tooltip` | Sobreposições | Aparece após o atraso com `hover` e `advance`; some com `leave` ou qualquer tecla. Não recebe foco. | Nenhuma |
| `Dropdown` | Sobreposições | Botão que abre um menu abaixo; Enter, Espaço, Baixo ou clique abrem, e ativar ou dispensar fecha. | `MenuAction` |
| `Notifications` | Sobreposições | Pilha com limite e expiração por `advance`. Com foco, Cima e Baixo percorrem e Escape ou Delete dispensam. | `NotificationAction::Dismissed(id)` |
| `CommandInput` | Especializados | Edição de texto com prompt. Cima e Baixo percorrem o histórico, Direita ou End no fim aceitam a sugestão, Enter emite e guarda, Escape limpa. | `CommandAction::Changed` e `Submitted(String)` |
| `ResultList` | Especializados | Navegação de lista sem seleção; Enter ou clique ativam. Trechos casados ficam em destaque. | `ResultAction::CursorMoved` e `Activated` |
| `Inspector` | Especializados | Propriedades nome e valor com seções. Enter ou F2 editam valores editáveis, Enter confirma e Escape descarta. | `InspectorAction::CursorMoved`, `Edited` e `Activated` |
| `OutputBuffer` | Especializados | Saída por acréscimo com tons e limite de linhas. Rolar para cima pausa o acompanhamento do fim; End o retoma. | `OutputAction::FollowChanged(bool)` |

O `Button` TUI existente continua disponível na fachada.

## Campos de texto

`TextEdit` guarda o texto, o cursor e a seleção em índices de byte sempre
alinhados a grafemas. Inserções descartam caracteres de controle e trocam
quebras de linha e tabulações por espaços. Durante uma composição IME, o
texto composto aparece no cursor, as teclas ficam com o backend e só o
`Event::Text` final altera o valor. A máscara afeta só a apresentação: o
valor continua disponível em `text()`.

## Listas e containers

`Select` e `Autocomplete` informam na visão se a lista está aberta. A linha 0
é o campo e as opções ocupam as linhas seguintes, com a altura definida por
`set_row_height`. O hospedeiro reserva essa área como sobreposição e chama
`Select::close` quando detecta um clique fora.

`ScrollArea` não desenha o conteúdo. O hospedeiro informa os tamanhos com
`set_content_size` e `set_viewport_size` e desenha o conteúdo deslocado por
`offset()`. `SplitPane` só controla a fração e o divisor; os painéis são
desenhados pelo hospedeiro.

## Dados

Listas, tabelas e árvores compartilham a mesma navegação por linhas. O
hospedeiro informa a altura com `set_height` (ou `set_size` na tabela, que
reserva a primeira linha para o cabeçalho), e a visão expõe em `RowsView` o
cursor, a seleção e a janela visível `offset..offset + viewport`. Só essa
janela precisa ser desenhada, o que permite listas de milhões de linhas.

`SelectionMode::None` deixa só o cursor, `Single` mantém uma linha e
`Multiple` aceita Shift para intervalos, Ctrl+clique para alternar e Ctrl+A.
A tabela não reordena as linhas: a aplicação recebe `SortRequested`, ordena e
chama `set_rows`. Na árvore, a aplicação preenche os filhos de um nó `lazy` ao
receber `Expanded`, por `node_mut`, e chama `refresh`.

## Navegação

O núcleo não mede texto. Abas, trilha e barra de ferramentas mapeiam o clique
pelas larguras que o hospedeiro informa em `set_item_widths`; no TUI, elas vêm
de `navigation::tab_widths`, `breadcrumb_widths` e `toolbar_widths`. Os atalhos
exibidos no menu são só texto: a aplicação os registra no seu mapa de teclas.
O menu de contexto é desenhado como sobreposição; o hospedeiro entrega o foco a
ele ao abrir e o devolve quando ele fecha.

## Sobreposições

O hospedeiro desenha as sobreposições por último. Para modais, ele registra a
camada em `ModalStack` com o foco atual, monta `focus_order` e `hit_test` só
com os widgets que `allows` aceita e, ao fechar, devolve o foco a `restore` com
`EventRouter::focus`. Dica e notificações não leem o relógio: o hospedeiro
chama `advance` com o tempo passado, por exemplo a cada tique do laço de
eventos.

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
| `TextInput` | Rótulo e texto entre colchetes, com cursor, seleção, composição sublinhada e máscara `•`. O texto longo rola para manter o cursor visível. |
| `SearchInput` | Campo com a lupa `⌕`. |
| `Autocomplete` | Campo na primeira linha e sugestões nas seguintes, com a destacada no estilo de seleção. |
| `Select` | Opção escolhida com `▾`, ou `▴` e a lista com `✓` na escolhida quando aberto. |
| `IconButton` | Glifo e, opcionalmente, rótulo no estilo de botão. |
| `Icon` | Glifo. |
| `Card` | Borda arredondada sobre `surface`, título em negrito e rodapé à direita. `catalog::card_inner` devolve a área interna. |
| `ScrollArea` | Barras com polegar proporcional. `catalog::scroll_viewport` devolve a área do conteúdo. |
| `SplitPane` | Divisor de uma célula. `catalog::split_areas` devolve os painéis e o divisor. |
| `List` e `VirtualList` | Uma linha por item, com `›` no cursor focado, fundo de seleção e barra de rolagem quando as linhas não cabem. `data::draw_virtual` recebe o texto de cada linha visível. |
| `Table` e `DataGrid` | Cabeçalho em negrito com `▲` ou `▼` na coluna ordenada, colunas de `layout_columns` com uma célula de espaço e textos cortados com `…`. A célula do cursor da grade usa a classe `grid.cell`. |
| `Tree` | Recuo de duas células por nível e `▸` ou `▾` nos nós expansíveis. |
| `Tabs` | Títulos entre espaços separados por `│`, com `×` nas fecháveis e a ativa no estilo de seleção. |
| `Menu` e `ContextMenu` | Uma linha por item sobre `surface`, com `✓` nos marcados, atalho à direita, `▸` nos submenus e separadores de linha. Submenus abrem à direita do item, ajustados aos limites por `navigation::place`. `navigation::menu_size` calcula o tamanho de um nível. |
| `Breadcrumb` | Segmentos separados por ` › `, com o atual em negrito. |
| `Sidebar` | Ícone, rótulo e selo; no modo compacto, só o ícone centralizado. |
| `Toolbar` | Ícones, com rótulos opcionais, separadores `│` e alternáveis ligados no estilo de seleção. |
| `Dialog` | Moldura arredondada com título, mensagem com quebra de linha e botões `[ rótulo ]` à direita; a borda usa a cor do tom. `overlays::dialog_size`, `centered` e `dialog_button_row` calculam o lugar e o clique. |
| `Modal` e `Popover` | Moldura arredondada sobre `surface`; o conteúdo vai em `overlays::overlay_inner`. O popover fica junto à âncora, no lado preferido ou no oposto. `overlays::dim` escurece o fundo. |
| `Tooltip` | Uma linha sobre `surface` abaixo da âncora, ou acima quando falta espaço. |
| `Dropdown` | Botão com `▾` ou `▴` e o menu logo abaixo. |
| `Notifications` | Caixas de três linhas no canto superior direito, com a borda na cor do tom. |
| `CommandInput` | Prompt em `primary_action`, texto com cursor e o restante da sugestão apagado. |
| `ResultList` | Marcador do cursor, título com trechos em `primary_action` e negrito, detalhe apagado e dica à direita. Sem resultados, mostra o texto vazio. |
| `Inspector` | Seções em negrito e duas colunas; `specialized::inspector_name_width` calcula a coluna de nomes. |
| `OutputBuffer` | Linhas na cor do tom e `↓` no canto quando o acompanhamento está pausado. |

O desenho limpa as células da área antes de escrever. Componentes invisíveis e
áreas fora do buffer não são desenhados. As classes de estilo seguem o nome do
componente, como `checkbox`, `radio.item`, `progress.fill`, `input.placeholder`,
`card`, `scroll.thumb` e `split.divider`, e podem ser
personalizadas pelo `StyleSheet`. Os marcadores, o preenchimento e o quadro do
indicador usam `primary_action` quando ativos, e as trilhas usam `border`.

`components::tone_token` associa cada tom de selo a um papel: neutro a `muted`,
informação a `info`, sucesso a `success`, aviso a `warning`, erro a `error` e
destaque a `brand_accent`.

## Image

`Image` guarda pixels RGBA já decodificados (`ImageData`), o modo de ajuste
(`ImageFit::Contain` por padrão, `Fill` ou `Cover`) e o texto alternativo, que
é o nome acessível. Sem texto alternativo a imagem é decorativa. A imagem não
recebe foco nem emite ações.

- No terminal, `Draw` desenha a imagem em células com meios-blocos (`Raster`),
  compondo a transparência sobre o fundo da classe `image`. Sem pixels, mostra
  o texto alternativo centralizado com a classe `image.alt` (`muted`).
- No rats-wgpu, a feature `raster-layer` acrescenta `tui::layer::image_layer`
  e `image_layer_scrolled`, que devolvem a `RasterLayer` do rats-runtime para
  `View::raster_layers`. A imagem aparece em resolução de pixels, com o mesmo
  ajuste e recorte para conteúdo rolado. Desenhe também o `Draw` na mesma área.
- A feature `decode` acrescenta `ImageData::decode` para PNG e JPEG, com
  limites de bytes, lado e total de pixels (`DecodeLimits`). SVG, fórmulas e
  diagramas são rasterizados pela aplicação, que entrega o RGBA pronto.

```rust
fn raster_layers(&self) -> Vec<RasterLayer> {
    rats_widgets::tui::layer::image_layer(&self.figure, self.figure_area)
        .into_iter()
        .collect()
}
```

## Exemplo

```sh
COLORTERM=truecolor cargo run --example tui_components --jobs 5
COLORTERM=truecolor cargo run --example tui_catalog --jobs 5
COLORTERM=truecolor cargo run --example tui_data --jobs 5
COLORTERM=truecolor cargo run --example tui_navigation --jobs 5
COLORTERM=truecolor cargo run --example tui_overlays --jobs 5
COLORTERM=truecolor cargo run --example tui_specialized --jobs 5
```

## Limitações e próximas etapas

- Grid e Stack são servidos pelos layouts do crate de layout.
- O TerminalView depende do motor do rats-terminal e fica para a Fase 10.
- Os componentes TUI antigos (`TextField`, `TextArea`, `Menu`,
  `CommandPalette`) mantêm a API com `&Theme`.
- O desenho GUI dos componentes depende do backend da Fase 8.
- `Image` cobre só imagens na Fase 8: formas, texto e hit testing gráficos
  continuam pendentes.
