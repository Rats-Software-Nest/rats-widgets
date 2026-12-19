# Histórico

## Em desenvolvimento

- Fases 0 e 1 estabeleceram o workspace, a fachada com features e os cinco crates especializados.
- O backend TUI mantém o `Button` e seu import pela fachada. Inclui confirmação, menu, raster em células, Markdown, detecção de mídia e realce de sintaxe.
- O CI valida a base estável das dependências, a MSRV e as combinações de features. A documentação usa Sphinx, MyST e Rustdoc.
- `TextField`, `TextArea` e `CommandPalette` estão disponíveis pela fachada TUI e recebem texto confirmado e colagem da versão estável `v0.1.0` do rats-input.

## 0.1.0

Botão visual reutilizando `Paragraph` do Ratatui e cores semânticas de `rats-theme`. A aplicação controla o foco e a ação.
