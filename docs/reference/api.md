# API TUI

As APIs de TUI estão em `rats_widgets::tui` e continuam acessíveis na raiz da fachada quando a feature `tui` está habilitada.

| API | Comportamento |
| --- | --- |
| `Button` | Desenha o rótulo centralizado com os estilos semânticos do tema. O chamador fornece o estado de foco e decide a ativação. |
| `Confirm`, `Confirmation` | Mantêm e retornam a ação de um diálogo de confirmação. |
| `Menu`, `MenuAction` | Gerenciam a seleção e as ações de menu a partir de eventos de teclado reconhecidos pelo componente. |
| `TextField` | Edita uma linha com seleção e cursor alinhados a grafemas. |
| `TextArea` | Edita texto multilinha com seleção e rolagem em células. |
| `Command`, `CommandPalette`, `PaletteAction` | Filtram comandos por rótulo ou identificador e retornam o identificador da seleção. |
| `Raster` | Compõe pixels RGBA em células de terminal com blocos de duas metades. |
| `markdown`, `media`, `Media` | Renderizam texto Markdown e identificam intervalos de imagens e diagramas Mermaid no original. A aplicação decide como lidar com os recursos encontrados. |
| `highlight` | Produz texto Ratatui com realce semântico de sintaxe. |
| `CellInput`, `HitRegions`, `TextRenderer`, `ColorDepth`, `write_ansi` | Integram a entrada, o teste de acerto, a renderização e as cores do terminal ao núcleo. Consulte [Backend TUI](backend-tui.md). |
| `Draw`, `components`, `catalog`, `data`, `navigation`, `overlays`, `specialized` | Desenham os [componentes básicos](components.md) do núcleo com o tema. |
| `theme` | Converte `rats_theme::Theme` em `WidgetTheme` e estilos resolvidos em estilos Ratatui. Consulte [Temas e recursos](theme.md). |

Os widgets que tratam entrada recebem `rats_input::Event`. Campos de texto e paleta inserem texto de `Event::Text` e `Event::Paste`. `Event::Key` trata navegação e teclas de edição. O suporte atual utiliza o rats-theme 0.1.1, com os 60 papéis do rats Original v1. As variantes completas das seis famílias adicionais estão em evolução no projeto de temas. A identidade visual do site de documentação aplica os tokens aprovados do rats Original v1 e usa Monaspice Xe Nerd Font Mono quando instalada.

A árvore semântica de acessibilidade, a navegação transversal entre componentes e a conversão explícita entre coordenadas gráficas e células ficam nas fases planejadas.
