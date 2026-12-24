# Histórico

## Em desenvolvimento

- Fases 0 e 1 estabeleceram o workspace, a fachada com features e os cinco crates especializados.
- O backend TUI mantém o `Button` e seu import pela fachada. Inclui confirmação, menu, raster em células, Markdown, detecção de mídia e realce de sintaxe.
- A Fase 2 adiciona contratos independentes de backend em `rats_widgets::core` para componentes, entrada, estado, ações, ciclo de vida e renderização.
- A Fase 3 adiciona propagação de eventos, foco, navegação com Tab e Shift+Tab, ações tipadas e captura do ponteiro ao núcleo.
- A Fase 4 disponibiliza `rats_widgets::layout` com dimensionamento por restrições, linhas, colunas, grades, rolagem, recorte e conversão para células.
- A Fase 5 adiciona `rats_widgets::core::theme` com tokens semânticos, estados visuais, regras de estilo personalizáveis, fallbacks de cores e tipografia do rats-assets. `rats_widgets::tui::theme` converte o `rats_theme::Theme` e as seis famílias adicionais para esses estilos.
- A Fase 6 integra o backend TUI ao núcleo: `CellInput` traduz a entrada do rats-input, `HitRegions` fornece teste de acerto e coordenadas locais, `TextRenderer` implementa o `Renderer` do núcleo com temas, `ColorDepth` adapta cores para terminais de 256 e 16 cores e `write_ansi` imprime quadros. O exemplo `tui_snapshot` e um teste com o rats-runtime cobrem o fluxo completo. As dependências passam a usar o rats-input `v0.1.1` e o rats-theme `0.1.1` com o rats Original v1.
- A Fase 7 adiciona os componentes básicos em `rats_widgets::core::components`: Checkbox, Switch, RadioGroup, Slider, NumberInput, Label, Badge, ProgressBar, Spinner e Panel, com a interação comum de foco, teclado, clique e desabilitação. O backend TUI desenha cada um pelo trait `Draw` com os estilos do tema. O exemplo `tui_components` mostra o conjunto.
- A Fase 7 completa o catálogo básico com TextInput, SearchInput e Autocomplete (edição por grafemas, seleção, palavras, colagem, composição IME e máscara), Select, IconButton, Icon, Card, ScrollArea e SplitPane. O módulo `rats_widgets::catalog` desenha esses componentes no TUI, e o exemplo `tui_catalog` mostra o conjunto.
- A Fase 9 começa pelos componentes de dados: List, VirtualList, Table, DataGrid e Tree, com cursor, seleção única ou múltipla, rolagem virtualizada, busca por letra, ordenação pedida pelo cabeçalho, edição de células e carga sob demanda de nós. O módulo `rats_widgets::data` desenha esses componentes no TUI, e o exemplo `tui_data` mostra o conjunto.
- A Fase 9 adiciona os componentes de navegação: Tabs (fecháveis), Menu (submenus, separadores, itens desabilitados e marcáveis), ContextMenu, Breadcrumb, Sidebar (modo compacto e selos) e Toolbar (foco móvel e itens alternáveis). O módulo `rats_widgets::navigation` desenha esses componentes no TUI e calcula as larguras para o clique, e o exemplo `tui_navigation` mostra o conjunto.
- A Fase 9 adiciona as sobreposições: Dialog, Modal, Popover, Tooltip, Dropdown e Notifications, além de `ModalStack` para restringir foco e ponteiro à camada modal do topo e devolver o foco ao fechar. O módulo `rats_widgets::overlays` desenha as sobreposições no TUI, escurece o fundo e posiciona painéis junto à âncora trocando de lado quando falta espaço, e o exemplo `tui_overlays` mostra o conjunto.
- A Fase 9 termina com os componentes especializados: CommandInput (prompt, histórico e sugestão em linha), ResultList (trechos casados, detalhe e dica), Inspector (seções e edição de propriedades) e OutputBuffer (saída com tons, limite de linhas e acompanhamento do fim). O módulo `rats_widgets::specialized` desenha esses componentes no TUI, e o exemplo `tui_specialized` mostra o conjunto. O TerminalView fica para a Fase 10, com o rats-terminal.
- A Fase 8 começa pelas imagens: `Image`, `ImageData` e `ImageFit` no núcleo, `Draw` TUI com meios-blocos e texto alternativo, `Raster::with_fit` (`Fill`, `Contain`, `Cover`), feature `raster-layer` com `tui::layer` para gerar a `RasterLayer` do rats-runtime composta pelo rats-wgpu, e feature `decode` com `ImageData::decode` para PNG e JPEG com limites. O rats-runtime sobe para a revisão com `Placement`, `Fit` e `PixelMetrics`.
- As dependências rats deixam de usar `path = "../…"` e passam a ser dependências Git fixadas em `[workspace.dependencies]`, para o rats-widgets resolver como dependência Git de aplicações. O script `checkout-dependencies.sh` e `.github/dependencies.lock` saem do CI.
- O CI valida a base estável das dependências, a MSRV e as combinações de features. A documentação usa Sphinx, MyST e Rustdoc.
- `TextField`, `TextArea` e `CommandPalette` estão disponíveis pela fachada TUI e recebem texto confirmado e colagem da versão estável `v0.1.0` do rats-input.

## 0.1.0

Botão visual reutilizando `Paragraph` do Ratatui e cores semânticas de `rats-theme`. A aplicação controla o foco e a ação.
