# Histórico

## Em desenvolvimento

- Fases 0 e 1 estabeleceram o workspace, a fachada com features e os cinco crates especializados.
- O backend TUI mantém o `Button` e seu import pela fachada. Inclui confirmação, menu, raster em células, Markdown, detecção de mídia e realce de sintaxe.
- A Fase 2 adiciona contratos independentes de backend em `rats_widgets::core` para componentes, entrada, estado, ações, ciclo de vida e renderização.
- A Fase 3 adiciona propagação de eventos, foco, navegação com Tab e Shift+Tab, ações tipadas e captura do ponteiro ao núcleo.
- A Fase 4 disponibiliza `rats_widgets::layout` com dimensionamento por restrições, linhas, colunas, grades, rolagem, recorte e conversão para células.
- A Fase 5 adiciona `rats_widgets::core::theme` com tokens semânticos, estados visuais, regras de estilo personalizáveis, fallbacks de cores e tipografia do rats-assets. `rats_widgets::tui::theme` converte o `rats_theme::Theme` e as seis famílias adicionais para esses estilos.
- O CI valida a base estável das dependências, a MSRV e as combinações de features. A documentação usa Sphinx, MyST e Rustdoc.
- `TextField`, `TextArea` e `CommandPalette` estão disponíveis pela fachada TUI e recebem texto confirmado e colagem da versão estável `v0.1.0` do rats-input.

## 0.1.0

Botão visual reutilizando `Paragraph` do Ratatui e cores semânticas de `rats-theme`. A aplicação controla o foco e a ação.
