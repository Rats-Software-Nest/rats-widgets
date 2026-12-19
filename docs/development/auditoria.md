# Auditoria das fases 0 e 1

Em 18/12/2026, a auditoria do Grupo 2 e o plano v1 no Drive confirmaram o workspace de cinco crates e a preservação de Button/Ratatui. A especificação de documentação aprovada na mesma data define Sphinx, MyST e Rustdoc. A base Git observada, `2af71c9`, já estava em `main` e `develop`. O único widget publicado nessa base era `Button`. A cópia de trabalho anterior também continha implementações TUI e passou nos 10 testes existentes com as dependências locais.

## Consumidores identificados

- O exemplo `dual` de rats-wgpu usa `Button`, `TextArea` e a paleta de comandos.
- rats-music e rats-music-paridade-rbm usam `Raster` e `TextField`.
- rats-chatgpt usa `TextField`, `TextArea`, Markdown e detecção de mídia.
- rats-claude e rats-claude-paridade usam `TextArea`, `Menu`, Markdown e detecção de mídia.
- rats-editor-explorador usa `TextField`, `Raster`, Markdown, realce e detecção de mídia.

A API das peças migradas mantém os nomes e tipos de entrada. Os consumidores que dependem dos campos de texto ainda precisam da etapa de integração com rats-input. Os arquivos locais originais foram preservados.

## Dependências e sequência

- **rats-input e rats-theme.** A base estável fornece os eventos de teclado, estilos e cores usados nas peças já migradas. `Event::Text` existe nas alterações locais de rats-input e ainda falta na revisão estável. Isso bloqueia a publicação de `TextField`, `TextArea` e `CommandPalette` com o comportamento já adotado pelos consumidores. Os 60 papéis cromáticos e as famílias de tema completas têm evolução própria em rats-theme.
- **rats-wgpu e rats-terminal.** A integração existente usa a grade Ratatui. A API estável observada de rats-wgpu não fornece o renderer independente necessário ao backend GUI. A integração de sessões em `TerminalView` depende dos contratos do núcleo de terminal.
- **rats-core, rats-runtime, rats-assets e rats-config.** Há código no checkout. A migração inicial do backend usa os tipos já necessários. Os contratos de ciclo de vida, recursos compartilhados e configuração serão avaliados nas fases correspondentes.
- **rats-logging e rats-security.** O repositório consultado de rats-logging oferece documentação inicial. O checkout contém a especificação de rats-security. API utilizável por este workspace ainda não foi verificada.
- **rats-docs e workflows compartilhados.** A consulta ao repositório rats-docs retornou 404 e a árvore de `Rats-Software-Nest/.github` não continha workflows reutilizáveis. A configuração documental local usa a especificação aprovada e pode ser substituída pela infraestrutura comum quando estiver disponível.

O primeiro recorte integra as partes que compilam contra as revisões estáveis. Após a promoção da API de texto em rats-input, atualize os pins, integre os campos e a paleta preservados e valide os consumidores reais. A fase 2 começa pelos contratos independentes de backend conforme o prompt arquivado.
