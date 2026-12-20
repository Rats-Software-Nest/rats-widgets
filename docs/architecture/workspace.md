# Workspace e dependências

| Crate | Seleção na fachada | Estado |
| --- | --- | --- |
| `rats-widgets-core` | Sempre disponível como `core` | Contratos de componentes e renderização, roteamento de entrada, foco, captura, temas semânticos e componentes básicos. |
| `rats-widgets-layout` | `layout` | Motor de layout com linhas, colunas, grades, recorte, rolagem e conversão para células. |
| `rats-widgets-tui` | `tui` habilitada por padrão | Componentes Ratatui, conversão do rats-theme, tradução da entrada, teste de acerto, renderização do núcleo e compatibilidade de cores. |
| `rats-widgets-gui` | `gui` | Estrutura para o backend gráfico livre previsto na fase 8. |
| `rats-widgets-accessibility` | `accessibility` | Estrutura para semântica, navegação e foco. |

A fachada depende do núcleo e dos crates selecionados. O núcleo depende de rats-input para o vocabulário de teclas, botões e modificadores e de rats-assets para a fonte oficial e as cores da identidade usadas como fallback. Seus contratos separam o comportamento do componente da renderização. O backend TUI depende do núcleo, do layout, de Ratatui, rats-theme e rats-input, além dos parsers usados em Markdown e sintaxe. Os demais crates estão independentes nesta fase. A feature `gui` hoje seleciona um crate compilável que ainda aguarda os contratos de renderização livre do rats-wgpu. O exemplo gráfico existente em rats-wgpu usa Ratatui e continua consumindo a feature `tui`.

As dependências rats ficam em `[workspace.dependencies]` como dependências Git: rats-input na tag `v0.1.1`, rats-theme, rats-assets e rats-core em commits da `main`, e rats-runtime no commit que também trocou caminhos por Git. Para compartilhar a identidade Rust de `Theme` e `Event`, todas as bibliotecas e aplicações do grafo precisam declarar a mesma referência (mesma tag ou mesmo `rev`) de cada repositório; referências diferentes, mesmo para o mesmo commit, geram cópias distintas dos tipos. Ao mover uma referência, mova-a junto em todos os consumidores. O rats-core e o rats-runtime são usados apenas nos testes de integração do backend TUI. `Cargo.lock` fixa as dependências do registro e as versões resolvidas.

O [motor de layout](../reference/layout.md) recebe medidas de componentes e produz retângulos em unidades lógicas. O hospedeiro compõe esses retângulos, define o recorte e escolhe quando convertê-los para células. Os [temas](../reference/theme.md) resolvem papéis semânticos e estados visuais no núcleo, e cada backend converte as cores para o seu destino. O crate de layout tem apenas a biblioteca padrão como dependência.

O `EventRouter` usa a hierarquia, a ordem de foco e a geometria fornecidas pelo hospedeiro. Ele encaminha eventos e devolve ações tipadas para a aplicação. Os componentes da fachada TUI continuam recebendo eventos pelas APIs Ratatui existentes, com foco e sessões a cargo da aplicação ou de seu backend. O armazenamento, os caminhos de log e a retenção pertencem à aplicação. A biblioteca ainda não usa rats-logging. Os componentes atuais não escrevem arquivos de log nem enviam dados externamente.
