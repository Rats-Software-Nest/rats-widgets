# Etapa 2B — rats-widgets para rats-music e rats-chatgpt

18/12/2026 · Proposta de execução. Seguir o [plano de integração](../../rats-input/prompts/01-desbloquear-music-e-chatgpt.md). Preparar em paralelo com rats-runtime. Publicar com rats-input e rats-theme estáveis.

## Recorte a integrar

1. Reaproveitar `src/text.rs` e `src/raster.rs`. O player usa `TextField` para busca e `Raster` para capas em células. O ChatGPT usa `TextField` e `TextArea` para entrada e edição. Preservar o `Button` e seus testes.
2. Reaproveitar `src/markdown.rs` com `markdown`, `media` e `Media`, consumidos pelo ChatGPT. Manter a detecção de mídia separada de downloads e da execução de Mermaid. Integrar `src/syntax.rs` se o caminho adotado o exigir. Conferir `dialog.rs`, `menu.rs` e `palette.rs` contra os consumidores fixados e preservar o código local excedente para PR próprio.
3. Incluir as dependências Cargo exigidas pelos módulos selecionados e validar os papéis de cores na base estável atual. Conferir as features e a compatibilidade com Rust 1.92 dos parsers de Markdown e sintaxe. Manter a biblioteca sem dependência de wgpu ou do runtime neste recorte.

## Aceite

- Testar limites de grafemas, seleção, movimento do cursor, largura de célula, colagem multilinha e renderização em áreas estreitas. Conferir redução de capas a células, transparência e dimensões inválidas. Cobrir intervalos de Markdown com Unicode e reconhecimento de imagens e diagramas.
- Validar os componentes com backend de teste e a API com os manifests do player e do ChatGPT. Confirmar uma única identidade de `rats_input::Event` e `rats_theme::Theme` no grafo dos consumidores.
- Registrar testes, API e changelog. Publicar os widgets usados pelos aplicativos e manter os cinco crates e o catálogo aprovados no [plano v1](https://drive.google.com/file/d/1Z2SFdUYARDd3UB-60iG18my__qdgCKd2/view) como evolução subsequente.
