# Temas e recursos

Use `rats_widgets::core::theme` para descrever a aparência sem depender de um
backend. O backend TUI converte o tema da aplicação e os estilos resolvidos em
`rats_widgets::tui::theme`.

<a href="../rustdoc/rats_widgets_core/theme/index.html">Referência Rustdoc dos temas</a>

| Tipo | Uso |
| --- | --- |
| `Color` | Cor RGBA lida de `#RRGGBB` ou `#RRGGBBAA`. |
| `Token` | Papel semântico com os nomes da seção `[ui]` do rats-theme, como `focus`, `selection` e `error`. |
| `Palette` | Associa papéis a cores, informa a origem de cada cor e completa papéis ausentes por fallback. |
| `VisualState` | Consolida desabilitação, foco, ponteiro sobre o componente, acionamento, seleção e erro. |
| `StyleRule` e `StyleSheet` | Definem regras parciais por classe de componente e estado. |
| `Typography` | Mantém a família tipográfica preferida e seus fallbacks. |
| `WidgetTheme` | Reúne paleta, regras e tipografia e resolve o estilo final de um componente. |

## Papéis e fallbacks

Os componentes pedem papéis semânticos e não fixam cores. Quando o tema não
define um papel, a paleta segue uma cadeia de fallback até `background` ou
`foreground`. Se nenhum papel da cadeia existir, a cor vem da identidade visual
do rats-assets: Charcoal para o fundo e Cream para o texto.

| Papel ausente | Próximo papel |
| --- | --- |
| `surface` | `background` |
| `overlay` | `surface` |
| `selection` | `overlay` |
| `border` | `muted` |
| `muted`, `primary_action`, `info` | `foreground` |
| `focus` | `primary_action` |
| `cursor`, `brand_accent`, `warning` | `focus` |
| `success` | `primary_action` |
| `error` | `brand_accent` |

`Palette::resolve` devolve a cor e a origem (`Theme`, `Fallback` ou `Brand`).
`Palette::missing_tokens` lista os papéis que dependem de fallback. A aplicação
pode registrar esse diagnóstico no próprio log. A biblioteca não grava logs.

## Estados visuais

`VisualState::from_widget` deriva desabilitação, foco, ponteiro e acionamento
dos contratos `WidgetProperties` e `WidgetState`. O componente informa seleção
e erro. As regras são aplicadas nesta ordem de precedência: normal, ponteiro,
seleção, foco, acionamento, erro e desabilitado. Um componente desabilitado
ignora as regras de foco, ponteiro e acionamento.

| Estado | Regra padrão |
| --- | --- |
| Normal | Texto `foreground` sobre `background`. |
| Ponteiro | Fundo `surface`. |
| Seleção | Fundo `selection`. |
| Foco | Texto e borda `focus`. |
| Acionamento | Fundo `overlay`. |
| Erro | Texto e borda `error`. |
| Desabilitado | Texto e borda `muted`. |

As classes `button`, `input`, `menu.item` e `panel` acrescentam regras próprias. Os marcadores e preenchimentos dos [componentes básicos](components.md) usam `primary_action` quando selecionados, e as trilhas usam `border`.
O botão usa `primary_action` em negrito, como o `Button` TUI existente.

## Personalização

Classes com ponto herdam as regras do prefixo: `menu.item` aplica primeiro as
regras de `menu`. A aplicação personaliza a aparência com `StyleSheet::set`,
que substitui a regra de uma classe e estado, ou `StyleSheet::extend`, que
acrescenta campos. Os componentes não precisam mudar.

```rust
use rats_widgets::core::theme::{StateSelector, StyleClass, StyleRule, Token, VisualState};

let mut theme = rats_widgets::tui::theme::widget_theme(&rats_theme::Theme::original());
theme.styles.extend(
    StyleClass::new("button").unwrap(),
    StateSelector::Normal,
    StyleRule::new().foreground(Token::BrandAccent),
);
let style = rats_widgets::tui::theme::to_style(
    theme.resolve_named("button", VisualState::default()),
);
```

## Recursos

`Typography` usa `rats_assets::FONT_FAMILY`, Monaspice Xe Nerd Font Mono, como
família padrão e `monospace` como fallback. `Typography::with_family` aceita a
família configurada pela aplicação e mantém a anterior como primeiro fallback.
`Palette::brand` usa as cinco cores de `rats_assets::BRAND_COLORS`. No terminal,
a fonte depende do emulador. O backend gráfico aplicará a lista de famílias.

## Integração com rats-theme

`rats_widgets::tui::theme` depende do rats-theme estável fixado no CI.

| Função | Uso |
| --- | --- |
| `palette` | Lê os papéis definidos em um `rats_theme::Theme`. |
| `widget_theme` | Cria um `WidgetTheme` com o identificador do tema, as regras padrão e a tipografia do rats-assets. |
| `family` | Carrega `rats-original` completo ou a prévia de uma das seis famílias adicionais. |
| `to_style` e `border_style` | Convertem um estilo resolvido em `ratatui::style::Style`. |
| `to_tui_color` e `from_tui_color` | Convertem cores entre o núcleo e o Ratatui. |

As prévias das famílias Dracula, Gruvbox, Everforest, Catppuccin, Nightfox e
Material definem cinco papéis. Os demais vêm dos fallbacks.

## Limitações

- O rats-theme 0.1.1 na `main` traz os 60 papéis do rats Original v1. As
  consultas `ui` e `syntax` usadas pela paleta já devolvem as cores v1. Os 15
  `Token` cobrem os papéis de interface. Os demais papéis ficam disponíveis por
  `rats_theme::Theme::role(categoria, papel)`. Levá-los ao núcleo exige uma API
  do rats-theme que liste os papéis, e `Token` é `non_exhaustive` para isso.
- As variantes completas das seis famílias adicionais ainda não foram definidas
  no rats-theme.
- Os componentes TUI existentes continuam recebendo `&rats_theme::Theme` e
  mantêm sua aparência. A migração deles para `WidgetTheme` fica na Fase 6.
- O núcleo não depende de Ratatui. Por isso, a conversão de `rats_theme::Theme`
  fica no backend TUI. O backend GUI fará a conversão equivalente na Fase 8.
