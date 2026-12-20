//! Integração entre `rats_theme::Theme` e os estilos semânticos do núcleo.
//!
//! Converte o tema escolhido pela aplicação em [`WidgetTheme`] e as cores
//! resolvidas em estilos Ratatui. Os componentes existentes continuam
//! recebendo `&rats_theme::Theme`.

use ratatui::style::{Color as TuiColor, Modifier, Style};
use rats_theme::Theme;
use rats_widgets_core::theme::{Color, Palette, ResolvedStyle, Token, Typography, WidgetTheme};

/// Converte uma cor do núcleo para Ratatui. O canal alfa é descartado.
pub fn to_tui_color(color: Color) -> TuiColor {
    TuiColor::Rgb(color.r, color.g, color.b)
}

/// Converte uma cor RGB do Ratatui para o núcleo.
///
/// Cores indexadas ou nomeadas dependem do emulador e retornam `None`.
pub fn from_tui_color(color: TuiColor) -> Option<Color> {
    match color {
        TuiColor::Rgb(r, g, b) => Some(Color::rgb(r, g, b)),
        _ => None,
    }
}

/// Lê os papéis semânticos definidos no tema.
///
/// Papéis ausentes ficam indefinidos e usam os fallbacks da paleta.
pub fn palette(theme: &Theme) -> Palette {
    let mut palette = Palette::new();
    for &token in Token::ALL {
        if let Some(color) = theme.ui(token.name()).and_then(from_tui_color) {
            palette.set(token, color);
        }
    }
    palette
}

/// Cria o tema de widgets com a paleta, as regras padrão e a tipografia do
/// rats-assets.
pub fn widget_theme(theme: &Theme) -> WidgetTheme {
    WidgetTheme {
        id: theme.id().to_owned(),
        palette: palette(theme),
        styles: Default::default(),
        typography: Typography::default(),
    }
}

/// Tema de uma das famílias aprovadas pelo identificador.
///
/// `rats-original` usa a definição oficial completa. As demais famílias usam
/// as prévias do rats-theme e completam os papéis ausentes por fallback.
pub fn family(id: &str) -> Option<WidgetTheme> {
    if id == rats_theme::FAMILIES[0] {
        return Some(widget_theme(&Theme::original()));
    }
    rats_theme::preview(id).map(|theme| widget_theme(&theme))
}

/// Converte um estilo resolvido em estilo Ratatui de texto e fundo.
pub fn to_style(style: ResolvedStyle) -> Style {
    let mut modifiers = Modifier::empty();
    for (enabled, modifier) in [
        (style.emphasis.bold, Modifier::BOLD),
        (style.emphasis.italic, Modifier::ITALIC),
        (style.emphasis.underline, Modifier::UNDERLINED),
        (style.emphasis.reversed, Modifier::REVERSED),
    ] {
        if enabled {
            modifiers |= modifier;
        }
    }
    Style::default()
        .fg(to_tui_color(style.foreground))
        .bg(to_tui_color(style.background))
        .add_modifier(modifiers)
}

/// Estilo Ratatui para bordas. Sem regra de borda, usa a cor do texto.
pub fn border_style(style: ResolvedStyle) -> Style {
    Style::default()
        .fg(to_tui_color(style.border.unwrap_or(style.foreground)))
        .bg(to_tui_color(style.background))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rats_widgets_core::theme::{ColorSource, VisualState};

    #[test]
    fn original_theme_defines_every_known_role() {
        let theme = Theme::original();
        let palette = palette(&theme);
        assert!(palette.missing_tokens().is_empty());
        for &token in Token::ALL {
            assert_eq!(
                Some(to_tui_color(palette.color(token))),
                theme.ui(token.name())
            );
        }
    }

    #[test]
    fn preview_families_fill_missing_roles_by_fallback() {
        for id in &rats_theme::FAMILIES[1..] {
            let theme = family(id).unwrap();
            assert_eq!(theme.id, format!("{id}-preview"));
            let (_, source) = theme.palette.resolve(Token::Selection);
            assert_eq!(source, ColorSource::Fallback(Token::Background));
            assert_eq!(
                theme.palette.color(Token::Error),
                theme.palette.color(Token::BrandAccent)
            );
        }
        assert!(family("desconhecida").is_none());
    }

    #[test]
    fn button_style_matches_the_existing_component() {
        let theme = Theme::original();
        let widgets = widget_theme(&theme);
        let normal = to_style(widgets.resolve_named("button", VisualState::default()));
        assert_eq!(normal.fg, theme.ui("primary_action"));
        assert_eq!(normal.bg, theme.ui("background"));
        assert!(normal.add_modifier.contains(Modifier::BOLD));
        let focused = VisualState {
            focused: true,
            ..VisualState::default()
        };
        let focused = to_style(widgets.resolve_named("button", focused));
        assert_eq!(focused.fg, theme.ui("focus"));
    }

    #[test]
    fn border_style_falls_back_to_the_foreground() {
        let theme = widget_theme(&Theme::original());
        let mut style = theme.resolve(None, VisualState::default());
        style.border = None;
        assert_eq!(border_style(style).fg, Some(to_tui_color(style.foreground)));
    }
}
