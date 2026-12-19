# Histórico

## Em desenvolvimento

- Fases 0 e 1 estabeleceram o workspace, a fachada com features e os cinco crates especializados.
- O backend TUI mantém o `Button` e seu import pela fachada. Inclui confirmação, menu, raster em células, Markdown, detecção de mídia e realce de sintaxe.
- O CI valida a base estável das dependências, a MSRV e as combinações de features. A documentação usa Sphinx, MyST e Rustdoc.
- A integração dos campos de texto e da paleta depende da publicação de `rats_input::Event::Text` na `main` do rats-input.

## 0.1.0

Botão visual reutilizando `Paragraph` do Ratatui e cores semânticas de `rats-theme`. A aplicação controla o foco e a ação.
