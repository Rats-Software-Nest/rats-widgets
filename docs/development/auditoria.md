# Auditoria das fases 0 e 1

Em 18/12/2026, a auditoria do Grupo 2 e o plano v1 no Drive confirmaram o workspace de cinco crates e a preservação de Button/Ratatui. A especificação de documentação aprovada na mesma data define Sphinx, MyST e Rustdoc. A base Git observada, `2af71c9`, já estava em `main` e `develop`. O único widget publicado nessa base era `Button`. A cópia de trabalho anterior também continha implementações TUI e passou nos 10 testes existentes com as dependências locais.

## Consumidores identificados

- O exemplo `dual` de rats-wgpu usa `Button`, `TextArea` e a paleta de comandos.
- rats-music e rats-music-paridade-rbm usam `Raster` e `TextField`.
- rats-chatgpt usa `TextField`, `TextArea`, Markdown e detecção de mídia.
- rats-claude e rats-claude-paridade usam `TextArea`, `Menu`, Markdown e detecção de mídia.
- rats-editor-explorador usa `TextField`, `Raster`, Markdown, realce e detecção de mídia.

A API mantém os nomes e os tipos de entrada usados pelos consumidores. Após a promoção de `Event::Text`, os campos de texto e a paleta foram migrados para o backend TUI.

## Dependências e sequência

- **rats-input e rats-theme.** A tag estável `v0.1.0` do rats-input, no commit `c13b9e2`, fornece `Event::Text` e mantém `Event::Paste` e os eventos de teclado. O CI usa essa revisão para validar `TextField`, `TextArea` e `CommandPalette`. Os 60 papéis cromáticos e as famílias de tema completas têm evolução própria em rats-theme.
- **rats-wgpu e rats-terminal.** A integração existente usa a grade Ratatui. A API estável observada de rats-wgpu não fornece o renderer independente necessário ao backend GUI. A integração de sessões em `TerminalView` depende dos contratos do núcleo de terminal.
- **rats-core, rats-runtime, rats-assets e rats-config.** Há código no checkout. A migração inicial do backend usa os tipos já necessários. Os contratos de ciclo de vida, recursos compartilhados e configuração serão avaliados nas fases correspondentes.
- **rats-logging e rats-security.** O repositório consultado de rats-logging oferece documentação inicial. O checkout contém a especificação de rats-security. API utilizável por este workspace ainda não foi verificada.
- **rats-docs e workflows compartilhados.** A consulta ao repositório rats-docs retornou 404 e a árvore de `Rats-Software-Nest/.github` não continha workflows reutilizáveis. A configuração documental local usa a especificação aprovada e pode ser substituída pela infraestrutura comum quando estiver disponível.

## Fase 2

O núcleo ganhou contratos para identificação, propriedades, estado de interação, eventos, ações, ciclo de vida e renderização. Ele reutiliza os tipos de entrada do rats-input e recebe ponteiros em coordenadas lógicas. Um teste de integração implementa um componente e um renderizador sem Ratatui ou wgpu. A fachada TUI mantém os componentes existentes.

## Fase 3

O `EventRouter` usa os contratos do núcleo para propagar eventos entre widgets montados. A navegação por Tab segue a ordem fornecida pelo hospedeiro. A captura mantém o encaminhamento ao widget que consumiu o pressionamento, inclusive fora de sua área. Eventos de teclado e ponteiro podem acionar a lógica do componente e gerar ações tipadas. A suíte cobre os fluxos com um hospedeiro em memória. Os contratos de geometria e layout continuam previstos na fase 4.

## Fase 4

O crate `rats-widgets-layout` resolve tamanhos e posições em unidades lógicas. Linhas, colunas e grades compartilham as regras de distribuição de espaço. `Viewport` calcula o recorte após a rolagem, e `CellMetrics` converte posições e áreas para índices de células. Os testes cobrem composição de layouts, limites de tamanho, áreas visíveis e conversões em bordas fracionárias. O hospedeiro pode usar a geometria resultante com o roteador da Fase 3. A fachada TUI continua usando os tipos Ratatui existentes.

## Fase 5

O núcleo ganhou o módulo `theme`, com papéis semânticos, estados visuais, regras por classe e estado, cadeias de fallback e tipografia. Ele depende do rats-assets na revisão estável da `main` para a fonte oficial e as cores da identidade, e continua sem Ratatui. O backend TUI converte o `rats_theme::Theme` estável e as prévias das seis famílias adicionais para esses estilos. Os testes cobrem leitura de cores, fallbacks, precedência de estados, herança de classes, personalização e a equivalência com o estilo do `Button` existente. Os componentes TUI mantêm a API e a aparência. Os 60 papéis do rats Original v1 dependem da promoção da branch `feat/rats-original-v1` do rats-theme para a `main`.

## Fase 6

O rats-theme 0.1.1, com o rats Original v1, e o rats-logging 0.1.0 foram promovidos para a `main` em 19/12/2026, com autorização do mantenedor. O workspace passou a usar o rats-input `v0.1.1` e o rats-theme 0.1.1. O backend TUI ganhou a tradução da entrada para o núcleo, o registro de áreas para teste de acerto, a conversão entre células e o layout, um renderizador do núcleo com temas, a adaptação de cores para terminais de 256 e 16 cores e a saída ANSI. Um teste executa o roteador, o foco, o mouse e o desenho dentro do `Runtime` do rats-runtime. O rats-runtime e o rats-core entram apenas como dependências de desenvolvimento, fixados nos commits da `main`. A integração com o backend do rats-terminal continua dependente dos contratos do núcleo de terminal. Os componentes existentes mantêm a API e serão reimplementados sobre o núcleo no catálogo da Fase 7.

## Fase 7

O núcleo ganhou os componentes básicos Checkbox, Switch, RadioGroup, Slider, NumberInput, Label, Badge, ProgressBar, Spinner e Panel, todos sobre o contrato `Widget`. `Interaction` concentra foco, ativação por teclado, clique com captura do ponteiro, cancelamento fora da área e desabilitação. `Range` valida faixas e passos. O backend TUI desenha cada componente com o trait `Draw` e as classes de estilo do tema. A folha padrão ganhou regras para marcadores, preenchimentos e trilhas. Os testes cobrem o comportamento no núcleo e a renderização em buffer, incluindo estados desabilitado, foco e seleção. Os componentes restantes do catálogo continuam nas fases 7 e 9, e o desenho GUI depende da Fase 8.

O catálogo da Fase 7 foi completado com TextInput, SearchInput, Autocomplete, Select, IconButton, Icon, Card, ScrollArea e SplitPane. `TextEdit` edita por grafemas, com seleção por Shift, palavras por Ctrl, Ctrl+A, colagem sem quebras de linha e composição IME exibida no cursor. O campo mascarado oculta o texto só na apresentação. Select e Autocomplete expõem o estado aberto para o hospedeiro desenhar a lista como sobreposição. ScrollArea mantém o deslocamento dentro do conteúdo e SplitPane limita a fração do primeiro painel. O módulo TUI `catalog` desenha esses componentes e fornece `card_inner`, `scroll_viewport`, `split_areas` e `list_rows`. O exemplo `tui_catalog` mostra o conjunto. `Image` depende da camada raster e fica para a GUI. Grid e Stack continuam servidos pelo crate de layout. Os componentes TUI antigos (`TextField`, `TextArea`, `Menu`, `CommandPalette`) mantêm a API com `&Theme`.

## Fase 8 — imagens

A camada raster aprovada para o rats-wak entrou primeiro pela parte de imagens da Fase 8. `Image` vive no núcleo, sem dependência de backend. O desenho em células reaproveita o `Raster`, que ganhou os modos `Fill` e `Cover`. A ponte para o rats-wgpu fica no backend Ratatui (feature `raster-layer`), porque o rats-wgpu atual é um backend Ratatui e o `rats-widgets-gui` precisa continuar sem Ratatui no grafo, como o `check-features.sh` exige. A decodificação de PNG e JPEG é opcional (`decode`) e limitada; SVG, fórmulas e diagramas ficam com a aplicação. Formas, texto e hit testing gráficos continuam pendentes.

## Fase 9

A primeira parte da Fase 9 adiciona os componentes de dados. `Rows`, interno ao núcleo, concentra cursor, deslocamento, janela visível e seleção (nenhuma, única ou múltipla, com intervalos por Shift, alternância por Ctrl e Ctrl+A), e é compartilhado por List, VirtualList, Table, DataGrid e Tree. A virtualização vem da janela: os renderizadores desenham só `offset..offset + viewport`, e `draw_virtual` pede ao hospedeiro apenas o texto dessas linhas. Table pede a ordenação à aplicação pelo cabeçalho ou por `request_sort`, sem reordenar dados. DataGrid edita células com o mesmo `TextEdit` dos campos de texto. Tree guarda nós aninhados, recalcula as linhas visíveis ao expandir e emite `Expanded` para carga sob demanda. O módulo TUI `data` desenha os componentes com barra de rolagem quando as linhas não cabem. Navegação, sobreposições e componentes especializados seguem nas próximas partes da fase.

A segunda parte adiciona a navegação. Tabs, Breadcrumb e Toolbar recebem cliques pela posição horizontal, com as larguras que o renderizador calcula (`tab_widths`, `breadcrumb_widths`, `toolbar_widths`) e o hospedeiro entrega a `set_item_widths`, para o núcleo continuar sem medir texto. Menu guarda o caminho do destaque em cada nível aberto, pula separadores e itens desabilitados e alterna itens marcáveis ao ativar. ContextMenu acrescenta a âncora e fecha ao ativar, ao ser dispensado ou ao perder o foco. Sidebar reaproveita a navegação por linhas, e Toolbar é uma única parada de Tab com foco móvel entre os itens. O módulo TUI `navigation` desenha os componentes e posiciona menus e submenus dentro dos limites com `place`.

A terceira parte adiciona as sobreposições. O núcleo não decide a ordem de desenho nem a captura global: `ModalStack` guarda as camadas modais e o widget que recebe o foco de volta, e `allows` sobe pelos pais do `EventHost` para o hospedeiro filtrar `focus_order` e `hit_test`. Dialog fecha depois de escolher ou dispensar e consome o resto da entrada enquanto aberto. Modal e Popover hospedam conteúdo da aplicação; o Escape que os filhos não tratam sobe até eles pelo roteador. Tooltip e Notifications recebem o tempo passado do hospedeiro (`advance`), sem relógio próprio, o que mantém os testes determinísticos; a notificação com o cursor não expira enquanto a área tem foco. Dropdown reaproveita o Menu da segunda parte. O módulo TUI `overlays` fornece `dim`, `centered`, `anchored`, `dialog_size`, `dialog_button_row` e `popover_area`.

A quarta parte fecha a fase com os componentes especializados. CommandInput reaproveita o `TextEdit`, guarda o rascunho ao percorrer o histórico e aceita a sugestão da aplicação só com o cursor no fim. ResultItem normaliza os trechos casados (descarta intervalos inválidos e funde sobreposições), para o renderizador destacar sem cortar caracteres. Inspector pula cabeçalhos de seção na navegação e edita valores como a grade. OutputBuffer junta trechos sem quebra final, limita a quantidade de linhas e desliga o acompanhamento do fim quando o usuário rola para cima. O TerminalView depende do motor do rats-terminal e fica para a Fase 10.

