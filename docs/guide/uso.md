# Instalação e uso

Use Rust 1.92 ou posterior. No manifesto de uma aplicação, use dependências Git fixadas. Para `rats-theme` e `rats-input`, use exatamente a mesma referência que o rats-widgets declara em `[workspace.dependencies]`; com outra referência o Cargo cria uma segunda cópia do crate e `Theme` ou `Event` deixam de ser o mesmo tipo.

```toml
[dependencies]
rats-widgets = { git = "https://github.com/Rats-Software-Nest/rats-widgets", rev = "<commit da main>" }
rats-theme = { git = "https://github.com/Rats-Software-Nest/rats-theme", rev = "04ceb380c8b002c3250587f7d6be816a91709960" }
rats-input = { git = "https://github.com/Rats-Software-Nest/rats-input", tag = "v0.1.1" }
```

Use o tema selecionado pela aplicação ao desenhar com Ratatui.

```rust
use rats_widgets::Button;

frame.render_widget(
    Button { label: "Salvar", theme: &theme, focused: focused },
    area,
);
```

A aplicação decide quando mover o foco, tratar um clique ou executar a ação. Para personalizar estilos, forneça um `rats_theme::Theme` com os papéis usados pelo componente. O botão lê `focus` ou `primary_action` e usa a cor base se o papel estiver ausente. Para novos componentes e renderizadores, use `rats_widgets::tui::theme::widget_theme` e as regras descritas em [Temas e recursos](../reference/theme.md).

Ao editar texto, encaminhe os eventos normalizados ao método `input` de `TextField` ou `TextArea`. O retorno informa se o componente consumiu o evento. A paleta de comandos recebe também a lista de comandos e devolve a ação de navegação, seleção ou cancelamento.

Para usar o roteador de eventos do núcleo em um terminal, consulte [Backend TUI](../reference/backend-tui.md). O exemplo `tui_snapshot` mostra os componentes com o tema oficial.

Para usar a fachada sem Ratatui, desative as features padrão e selecione, quando necessário, `layout`, `gui` ou `accessibility`. A feature `decode` decodifica PNG e JPEG para o componente `Image`, e `raster-layer` gera a camada raster que o rats-wgpu compõe em resolução de pixels. Consulte [a arquitetura](../architecture/workspace.md) para a disponibilidade de cada módulo.
