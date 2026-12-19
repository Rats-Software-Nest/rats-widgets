# Implementação do rats-widgets

## 1. Objetivo

Implemente e evolua o `rats-widgets`, toolkit oficial de interfaces do ecossistema rats, escrito em Rust.

O projeto deverá fornecer componentes reutilizáveis para aplicações TUI, GUI e híbridas, compartilhando estado, comportamento, identidade visual, eventos e contratos fundamentais, sem obrigar todas as aplicações a utilizar o mesmo backend de renderização.

O objetivo arquitetural é que o `rats-widgets` desempenhe, dentro do ecossistema rats, um papel equivalente ao GTK ou Qt, respeitando a filosofia modular e nativa do projeto.

## 2. Preparação obrigatória

Antes de modificar qualquer código:

1. Leia `/home/jpbeckner/rats/AGENTS.md`.
2. Leia todas as instruções específicas do repositório.
3. Consulte as especificações aprovadas do rats, especialmente a auditoria do Grupo 2, a identidade visual rats Original v1 e as especificações de documentação, logging, armazenamento e arquitetura.
4. Verifique o estado real das bibliotecas compartilhadas.
5. Analise o código existente, preservando funcionalidades e compatibilidade.
6. Identifique dependências disponíveis, pendentes e bloqueios reais.
7. Salve este prompt em `prompts/implementacao-rats-widgets.md`.
8. Atualize o planejamento com base nas condições reais encontradas, sem substituir decisões arquiteturais aprovadas.

Diretório do projeto:

`/home/jpbeckner/rats/software/bibliotecas/rats-widgets`

Repositório:

https://github.com/Rats-Software-Nest/rats-widgets

## 3. Regras arquiteturais

- Utilize Rust nativo.
- Priorize Linux, mantendo portabilidade quando possível.
- Preserve o suporte ao Ratatui existente.
- Não limite interfaces gráficas a células de terminal.
- Separe comportamento, estado, layout e renderização.
- Permita que aplicações utilizem somente os componentes necessários.
- Não introduza dependências circulares.
- Não duplique funcionalidades das bibliotecas compartilhadas.
- Não implemente regras de negócio de aplicações específicas no toolkit.
- Não utilize serviços externos, inteligência artificial ou conectividade como requisitos fundamentais.
- Preserve eficiência de CPU, GPU e memória.
- Ofereça suporte a teclado e mouse.
- Considere acessibilidade desde a definição dos contratos fundamentais.

Respeite a filosofia arquitetural rats v1:

**Especificações definem padrões. Bibliotecas fornecem mecanismos. Aplicações definem políticas. Usuários controlam as configurações permitidas.**

## 4. Arquitetura modular aprovada

Transforme o repositório em um Cargo Workspace, preservando o crate principal como fachada pública.

```text
rats-widgets/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── CHANGELOG.md
├── src/
│   └── lib.rs
├── crates/
│   ├── rats-widgets-core/
│   ├── rats-widgets-layout/
│   ├── rats-widgets-tui/
│   ├── rats-widgets-gui/
│   └── rats-widgets-accessibility/
├── examples/
├── tests/
├── benches/
├── docs/
├── prompts/
└── .github/
    └── workflows/
```

Mantenha todos os crates no mesmo repositório Git.

### rats-widgets-core

Responsável por:

- Identificadores de componentes.
- Estado e comportamento.
- Contratos de widgets.
- Eventos.
- Ações.
- Foco.
- Interação.
- Ciclo de vida.
- Propriedades e estados visuais.
- Composição de componentes.

Não deverá depender obrigatoriamente de Ratatui, wgpu ou sistemas de janelas.

### rats-widgets-layout

Responsável por:

- Dimensionamento.
- Posicionamento.
- Restrições de tamanho.
- Alinhamento.
- Espaçamento.
- Layout horizontal e vertical.
- Grades.
- Painéis redimensionáveis.
- Rolagem.
- Clipping.
- Layout adaptativo.

Suporte tanto unidades gráficas contínuas quanto células de terminal, com conversões explícitas.

### rats-widgets-tui

Responsável por:

- Integração com Ratatui.
- Renderização em células.
- Adaptação de layouts.
- Eventos de terminal.
- Integração com o backend TUI do rats-terminal.
- Preservação do componente Button existente.
- Implementação TUI dos componentes compatíveis.

### rats-widgets-gui

Responsável por:

- Renderização gráfica livre.
- Integração com rats-wgpu.
- Formas, bordas, imagens e texto.
- Estados visuais de interação.
- HiDPI.
- Hit testing.
- Clipping.
- Redesenho eficiente.
- Integração de componentes gráficos e terminais incorporados.

Não implemente um segundo motor GPU independente do rats-wgpu.

### rats-widgets-accessibility

Responsável por:

- Árvore semântica de acessibilidade.
- Papéis dos componentes.
- Nomes e descrições acessíveis.
- Estados acessíveis.
- Navegação por teclado.
- Semântica de foco.
- Contratos para integração com tecnologias assistivas.

Avalie mecanismos adequados ao Linux e aos backends utilizados.

### rats-widgets — fachada pública

Responsável por:

- API pública conveniente.
- Reexportação dos componentes.
- Compatibilidade com consumidores existentes.
- Cargo features para selecionar backends e funcionalidades.
- Documentação de utilização.

Consumidores sem interface gráfica não deverão ser obrigados a compilar wgpu. Consumidores exclusivamente GUI não deverão depender obrigatoriamente de Ratatui.

## 5. Catálogo aprovado de componentes

Implemente progressivamente o catálogo de 46 componentes, considerando as capacidades efetivas de cada backend.

### Controles — 6

- Button
- IconButton
- Checkbox
- RadioButton
- Switch
- Slider

### Entrada — 6

- TextInput
- TextArea
- SearchInput
- NumberInput
- Select
- Autocomplete

### Apresentação — 6

- Label
- Icon
- Image
- Badge
- ProgressBar
- Spinner

### Dados — 5

- List
- Table
- Tree
- DataGrid
- VirtualList

### Navegação — 6

- Tabs
- Menu
- ContextMenu
- Breadcrumb
- Sidebar
- Toolbar

### Containers — 6

- Panel
- Card
- SplitPane
- ScrollArea
- Grid
- Stack

### Sobreposições — 6

- Dialog
- Modal
- Popover
- Tooltip
- Dropdown
- Notification

### Especializados — 5

- TerminalView
- CommandInput
- ResultList
- Inspector
- OutputView

Nem todos os componentes precisam apresentar representação idêntica em GUI e TUI. Documente limitações e alternativas semânticas de cada backend.

## 6. Identidade visual

Respeite integralmente o tema oficial rats Original v1 e seus 60 papéis cromáticos aprovados.

Utilize:

- rats-theme como fonte de estilos e tokens visuais.
- rats-assets como fonte de recursos compartilhados.
- Monaspice Xe Nerd Font Mono como família tipográfica padrão do ecossistema, respeitando configurações permitidas.
- Paletas semânticas, sem cores arbitrárias fixadas nos componentes.
- Estados visuais consistentes de foco, hover, seleção, ativação, erro e desabilitação.
- As seis famílias adicionais de temas aprovadas.

A biblioteca deverá permitir personalização sem exigir alterações no código dos componentes.

## 7. Integração com bibliotecas compartilhadas

| Biblioteca | Responsabilidade na integração |
|---|---|
| rats-core | Contratos fundamentais |
| rats-runtime | Ciclo de vida e execução |
| rats-input | Teclado, mouse e atalhos |
| rats-theme | Estilos e papéis cromáticos |
| rats-assets | Fontes, ícones e recursos |
| rats-wgpu | Renderização gráfica |
| rats-terminal | Estado de terminal e sessões |
| rats-config | Mecanismos de configuração, quando necessários |
| rats-logging | Diagnóstico e logging |
| rats-security | Mecanismos de segurança, quando aplicáveis |

As integrações deverão respeitar os limites arquiteturais das bibliotecas.

Se alguma dependência ainda não possuir a capacidade necessária, implemente apenas os contratos independentes que possam ser validados de forma real. Não invente APIs externas, não crie implementações falsas e não declare integrações inexistentes como concluídas.

Registre os bloqueios e continue com as atividades independentes.

## 8. Plano de implementação aprovado

### Fase 0 — Regularização

- Auditar o código e os consumidores existentes.
- Regularizar branches e dependências.
- Preservar alterações locais.
- Configurar CI.
- Estabelecer documentação Sphinx.
- Definir testes de regressão do Button existente.

### Fase 1 — Modularização

- Criar o Cargo Workspace.
- Estabelecer os cinco crates especializados.
- Migrar o código existente para o backend TUI.
- Preservar a API pública.
- Definir Cargo features e direção das dependências.
- Validar compilação e testes independentes.

### Fase 2 — Contratos fundamentais

- Identificadores.
- Contratos de componentes.
- Propriedades.
- Estado.
- Eventos.
- Ações.
- Ciclo de vida.
- Contratos de renderização.

### Fase 3 — Eventos, estado e foco

- Gerenciamento de foco.
- Navegação por teclado.
- Interação por mouse.
- Ativação de componentes.
- Propagação de eventos.
- Estados desabilitados.
- Captura e encaminhamento de entrada.

### Fase 4 — Motor de layout

- Restrições geométricas.
- Dimensionamento.
- Alinhamento.
- Espaçamento.
- Layout horizontal e vertical.
- Grades.
- Clipping.
- Rolagem.
- Conversão entre células e coordenadas gráficas.

### Fase 5 — Temas e recursos

- Integração com rats-theme.
- Tokens semânticos.
- Estados visuais.
- Integração com rats-assets.
- Personalização.
- Fallbacks de recursos e estilos.

### Fase 6 — Backend TUI

- Consolidação da integração com Ratatui.
- Renderização de componentes.
- Gerenciamento de entrada.
- Integração com o runtime TUI.
- Compatibilidade com terminais existentes.
- Exemplos executáveis.

### Fase 7 — Componentes básicos

- Implementar controles fundamentais.
- Implementar componentes básicos de entrada.
- Implementar componentes básicos de apresentação.
- Implementar containers essenciais.
- Criar testes de comportamento e renderização.

### Fase 8 — Backend GUI

- Integrar o rats-wgpu quando seus contratos estiverem disponíveis.
- Renderizar formas, texto e imagens.
- Implementar hit testing.
- Suportar HiDPI.
- Validar estados visuais e interação.
- Implementar os componentes básicos em GUI.

### Fase 9 — Componentes avançados

- Listas.
- Tabelas.
- Árvores.
- Virtualização.
- Navegação.
- Menus.
- Sobreposições.
- Componentes especializados.

### Fase 10 — Interfaces híbridas

- Integrar TerminalView ao rats-terminal.
- Permitir composição de componentes gráficos e terminais.
- Coordenar entrada, foco e redimensionamento.
- Preservar sessões de terminal durante mudanças de apresentação.
- Validar a integração em aplicações reais.

### Fase 11 — Acessibilidade e integração

- Consolidar a infraestrutura de acessibilidade construída desde as fases iniciais.
- Validar navegação por teclado.
- Verificar contraste e estados de foco.
- Testar aplicações reais.
- Executar benchmarks.
- Revisar estabilidade e compatibilidade.
- Consolidar a documentação pública.

## 9. Logging

Todos os componentes relevantes deverão disponibilizar diagnóstico claro, completo e configurável.

Registre erros, falhas de layout, problemas de recursos, falhas de integração, operações relevantes e diagnóstico dos backends.

Evite logging excessivo por frame e a exposição de dados digitados, senhas ou conteúdo sensível.

Utilize rats-logging quando disponível. A biblioteca não deverá impor caminhos de armazenamento nem políticas de retenção às aplicações consumidoras.

## 10. Documentação obrigatória

Utilize Sphinx, MyST Markdown, Rustdoc e GitHub Actions, conforme a especificação oficial do rats.

Documente:

- Arquitetura.
- Contratos e APIs.
- Direção das dependências.
- Cargo features.
- Componentes.
- Eventos.
- Layout.
- Temas.
- Backends.
- Acessibilidade.
- Exemplos.
- Desenvolvimento e testes.
- Limitações conhecidas.
- Changelog.

Mantenha documentação e implementação sincronizadas durante todas as fases.

## 11. Git e GitHub

Siga integralmente o AGENTS.md e as políticas aprovadas do ecossistema.

- Utilize a organização Rats-Software-Nest.
- Confira a raiz do repositório e o remoto origin.
- Mantenha develop como branch padrão de integração.
- Preserve main como branch estável.
- Atualize o clone original por fast-forward.
- Utilize worktree separado e branch própria para cada implementação.
- Utilize versões estáveis das bibliotecas compartilhadas provenientes de main, com referências reproduzíveis.
- Não dependa exclusivamente de caminhos locais para compilar no CI.
- Faça commits coerentes.
- Envie a branch ao GitHub.
- Abra PR para develop.
- Realize code review e corrija apontamentos bloqueantes.
- Faça merge pelo PR somente após aprovação e sucesso dos checks obrigatórios.
- Remova o worktree após confirmação do merge.
- Não faça push direto para develop.
- Não contorne proteções ou checks.
- Gere releases em main conforme a política oficial.

## 12. Validação obrigatória

Execute, quando aplicável:

```sh
cargo fmt --all -- --check
cargo check --workspace --all-targets --all-features --locked --jobs 5
cargo clippy --workspace --all-targets --all-features --locked --jobs 5 -- -D warnings
cargo test --workspace --all-features --locked --jobs 5
cargo doc --workspace --all-features --no-deps --locked --jobs 5
```

Valide também combinações individuais de Cargo features, incluindo configurações sem backend gráfico ou sem backend TUI.

Execute os builds e verificações Sphinx conforme a configuração do projeto.

Utilize pelo menos cinco jobs em comandos Cargo que compilam código, quando houver recursos suficientes.

Adicione testes unitários, testes de integração, testes de regressão, testes de renderização quando aplicáveis e benchmarks para operações críticas.

Não considere um componente concluído apenas porque sua estrutura ou assinatura foi criada.

## 13. Estratégia de execução

Trabalhe incrementalmente, começando pelas fases 0 e 1.

Conclua as atividades independentes e avance na ordem aprovada sempre que existirem condições técnicas e dependências disponíveis.

Não aguarde a conclusão de toda a infraestrutura gráfica para evoluir contratos, layout, comportamento e componentes TUI.

Não faça uma reescrita integral desnecessária do código existente.

Ao concluir cada fase:

1. Valide os critérios de aceitação.
2. Atualize a documentação.
3. Registre o progresso no changelog.
4. Execute o workflow Git aprovado.
5. Sincronize os arquivos Markdown e a estrutura de pastas com o Google Drive.
6. Identifique bloqueios, riscos e próximas atividades.

## 14. Entrega esperada

Apresente um relatório contendo:

- Fases concluídas.
- Crates implementados.
- Componentes efetivamente funcionais.
- Compatibilidade preservada.
- Testes e resultados.
- Documentação produzida.
- Dependências pendentes.
- Bloqueios técnicos.
- Decisões tomadas.
- Commits e pull requests.
- Estado da integração no GitHub.
- Estado da sincronização com o Google Drive.

Diferencie claramente funcionalidades planejadas, parcialmente implementadas, implementadas e efetivamente validadas.

Comece agora pela auditoria técnica local e pelas fases 0 e 1 do rats-widgets.