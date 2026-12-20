use rats_widgets_core::{
    WidgetProperties, WidgetState,
    theme::{
        Color, ColorSource, Palette, StateSelector, StyleClass, StyleRule, StyleSheet, Token,
        Typography, VisualState, WidgetTheme,
    },
};

const CHARCOAL: Color = Color::rgb(0x28, 0x21, 0x1C);
const CREAM: Color = Color::rgb(0xEB, 0xDB, 0xB2);
const OLIVE: Color = Color::rgb(0x98, 0x97, 0x1A);
const MUSTARD: Color = Color::rgb(0xD7, 0x99, 0x21);
const RUST: Color = Color::rgb(0xCC, 0x4D, 0x22);

fn class(name: &str) -> StyleClass {
    StyleClass::new(name).unwrap()
}

#[test]
fn parses_and_formats_hex_colors() {
    assert_eq!(Color::from_hex("#28211C"), Some(CHARCOAL));
    assert_eq!(
        Color::from_hex("#28211C80"),
        Some(Color::rgba(0x28, 0x21, 0x1C, 0x80))
    );
    for invalid in ["28211C", "#28211", "#28211G", "#+8211C", "", "#é8211C"] {
        assert_eq!(Color::from_hex(invalid), None, "{invalid}");
    }
    assert_eq!(CHARCOAL.to_string(), "#28211C");
    assert_eq!(Color::rgba(1, 2, 3, 4).to_string(), "#01020304");
}

#[test]
fn token_names_round_trip() {
    for &token in Token::ALL {
        assert_eq!(Token::from_name(token.name()), Some(token));
    }
    assert_eq!(Token::ALL.len(), 15);
    assert_eq!(Token::from_name("inexistente"), None);
}

#[test]
fn every_fallback_chain_ends_in_a_brand_color() {
    let empty = Palette::new();
    for &token in Token::ALL {
        let (color, source) = empty.resolve(token);
        assert_eq!(source, ColorSource::Brand);
        let mut root = token;
        while let Some(next) = root.fallback() {
            root = next;
        }
        let expected = match root {
            Token::Background => CHARCOAL,
            _ => CREAM,
        };
        assert_eq!(color, expected, "{token:?}");
    }
    assert_eq!(empty.missing_tokens().len(), Token::ALL.len());
}

#[test]
fn surfaces_fall_back_to_the_background() {
    for token in [Token::Surface, Token::Overlay, Token::Selection] {
        assert_eq!(Palette::new().color(token), CHARCOAL);
    }
    assert_eq!(Palette::new().color(Token::Border), CREAM);
}

#[test]
fn brand_palette_uses_the_identity_colors() {
    let palette = Palette::brand();
    assert_eq!(palette.color(Token::Background), CHARCOAL);
    assert_eq!(palette.color(Token::Foreground), CREAM);
    assert_eq!(palette.color(Token::PrimaryAction), OLIVE);
    assert_eq!(palette.color(Token::Focus), MUSTARD);
    assert_eq!(palette.color(Token::BrandAccent), RUST);
    assert_eq!(
        palette.resolve(Token::Cursor),
        (MUSTARD, ColorSource::Fallback(Token::Focus))
    );
    assert_eq!(
        palette.resolve(Token::Error),
        (RUST, ColorSource::Fallback(Token::BrandAccent))
    );
}

#[test]
fn explicit_colors_win_over_fallbacks() {
    let red = Color::rgb(255, 0, 0);
    let palette = Palette::brand().with(Token::Error, red);
    assert_eq!(palette.resolve(Token::Error), (red, ColorSource::Theme));
    assert_eq!(palette.defined(Token::Warning), None);
    assert!(palette.defined_tokens().any(|token| token == Token::Error));
}

#[test]
fn visual_state_follows_the_widget_contracts() {
    let properties = WidgetProperties {
        enabled: false,
        ..WidgetProperties::default()
    };
    let state = WidgetState {
        focused: true,
        hovered: true,
        pressed: false,
    };
    let visual = VisualState::from_widget(&properties, state)
        .selected(true)
        .error(true);
    assert!(visual.disabled && visual.focused && visual.hovered);
    assert!(visual.selected && visual.error && !visual.pressed);
}

#[test]
fn disabled_overrides_interaction_states() {
    let theme = WidgetTheme::default();
    let state = VisualState {
        disabled: true,
        focused: true,
        hovered: true,
        pressed: true,
        ..VisualState::default()
    };
    let style = theme.resolve_named("button", state);
    assert_eq!(style.foreground, theme.palette.color(Token::Muted));
    assert_eq!(style.background, theme.palette.color(Token::Background));
    assert!(!StateSelector::Focused.matches(state));
    assert!(StateSelector::Disabled.matches(state));
}

#[test]
fn each_state_has_a_distinct_default_role() {
    let palette = Palette::new()
        .with(Token::Background, Color::rgb(0, 0, 0))
        .with(Token::Foreground, Color::rgb(1, 1, 1))
        .with(Token::Surface, Color::rgb(2, 2, 2))
        .with(Token::Selection, Color::rgb(3, 3, 3))
        .with(Token::Focus, Color::rgb(4, 4, 4))
        .with(Token::Overlay, Color::rgb(5, 5, 5))
        .with(Token::Error, Color::rgb(6, 6, 6))
        .with(Token::Muted, Color::rgb(7, 7, 7));
    let theme = WidgetTheme::new("teste", palette);
    let resolve = |state| theme.resolve(None, state);
    let normal = resolve(VisualState::default());
    assert_eq!(
        (normal.foreground, normal.background),
        (Color::rgb(1, 1, 1), Color::rgb(0, 0, 0))
    );
    let hovered = resolve(VisualState {
        hovered: true,
        ..VisualState::default()
    });
    assert_eq!(hovered.background, Color::rgb(2, 2, 2));
    let selected = resolve(VisualState::default().selected(true));
    assert_eq!(selected.background, Color::rgb(3, 3, 3));
    let focused = resolve(VisualState {
        focused: true,
        ..VisualState::default()
    });
    assert_eq!(focused.foreground, Color::rgb(4, 4, 4));
    assert_eq!(focused.border, Some(Color::rgb(4, 4, 4)));
    let pressed = resolve(VisualState {
        pressed: true,
        ..VisualState::default()
    });
    assert_eq!(pressed.background, Color::rgb(5, 5, 5));
    let error = resolve(VisualState::default().error(true));
    assert_eq!(error.foreground, Color::rgb(6, 6, 6));
}

#[test]
fn class_rules_inherit_from_their_prefix() {
    let mut sheet = StyleSheet::empty();
    sheet.set(
        class("menu"),
        StateSelector::Normal,
        StyleRule::new().foreground(Token::Info).italic(true),
    );
    sheet.set(
        class("menu.item"),
        StateSelector::Normal,
        StyleRule::new().foreground(Token::Success),
    );
    let rule = sheet.rule(Some(&class("menu.item")), VisualState::default());
    assert_eq!(rule.foreground, Some(Token::Success));
    assert_eq!(rule.italic, Some(true));
    let unrelated = sheet.rule(Some(&class("menubar")), VisualState::default());
    assert_eq!(unrelated.foreground, Some(Token::Foreground));
}

#[test]
fn applications_customize_without_changing_components() {
    let mut theme = WidgetTheme::default();
    let before = theme.resolve_named("button", VisualState::default());
    assert_eq!(before.foreground, OLIVE);
    assert!(before.emphasis.bold);
    theme.styles.extend(
        class("button"),
        StateSelector::Normal,
        StyleRule::new()
            .foreground(Token::BrandAccent)
            .underline(true),
    );
    let after = theme.resolve_named("button", VisualState::default());
    assert_eq!(after.foreground, RUST);
    assert!(after.emphasis.bold && after.emphasis.underline);
}

#[test]
fn invalid_class_names_are_rejected() {
    for invalid in ["", ".", "menu.", ".menu", "Menu", "menu..item", "menu item"] {
        assert!(StyleClass::new(invalid).is_none(), "{invalid:?}");
    }
    assert_eq!(class("tab-bar.item_2").as_str(), "tab-bar.item_2");
    let theme = WidgetTheme::default();
    assert_eq!(
        theme.resolve_named("Inválida", VisualState::default()),
        theme.resolve(None, VisualState::default())
    );
}

#[test]
fn typography_keeps_the_official_font_as_fallback() {
    let default = Typography::default();
    assert_eq!(default.family(), "Monaspice Xe Nerd Font Mono");
    let custom = default.clone().with_family("Iosevka");
    assert_eq!(
        custom.families().collect::<Vec<_>>(),
        ["Iosevka", "Monaspice Xe Nerd Font Mono", "monospace"]
    );
    assert_eq!(default.clone().with_family("  "), default);
    let back = custom.with_family("Monaspice Xe Nerd Font Mono");
    assert_eq!(
        back.families().collect::<Vec<_>>(),
        ["Monaspice Xe Nerd Font Mono", "Iosevka", "monospace"]
    );
}
