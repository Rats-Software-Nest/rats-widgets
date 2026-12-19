# Instalação e uso

Use Rust 1.92 ou posterior. Instale o projeto no diretório de bibliotecas do checkout integrado. Ao usar um clone isolado, rode `bash .github/scripts/checkout-dependencies.sh` na raiz para obter os repositórios irmãos nas revisões estáveis fixadas.

No manifesto de uma aplicação, ajuste os caminhos ao checkout.

```toml
[dependencies]
rats-widgets = { path = "../rats-widgets", version = "0.1.0" }
rats-theme = { path = "../rats-theme", version = "0.1.0" }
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

Para usar a fachada sem Ratatui, desative as features padrão e selecione, quando necessário, `layout`, `gui` ou `accessibility`. Consulte [a arquitetura](../architecture/workspace.md) para a disponibilidade de cada módulo.
