//! Tokens semânticos, estados visuais e resolução de estilos sem backend.
//!
//! O núcleo descreve estilos por papéis semânticos. Os backends convertem as
//! cores resolvidas para o destino de desenho. A paleta concreta vem do tema
//! escolhido pela aplicação. Os recursos do rats-assets fornecem os fallbacks.

use std::{collections::BTreeMap, fmt};

use crate::{WidgetProperties, WidgetState};

/// Cor RGBA com oito bits por canal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    /// Cria uma cor opaca.
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    /// Cria uma cor com transparência.
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// Interpreta `#RRGGBB` ou `#RRGGBBAA`.
    pub fn from_hex(value: &str) -> Option<Self> {
        let digits = value.strip_prefix('#')?;
        if !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return None;
        }
        let channel = |index: usize| u8::from_str_radix(&digits[index..index + 2], 16).ok();
        match digits.len() {
            6 => Some(Self::rgb(channel(0)?, channel(2)?, channel(4)?)),
            8 => Some(Self::rgba(
                channel(0)?,
                channel(2)?,
                channel(4)?,
                channel(6)?,
            )),
            _ => None,
        }
    }
}

impl fmt::Display for Color {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "#{:02X}{:02X}{:02X}", self.r, self.g, self.b)?;
        if self.a != 255 {
            write!(formatter, "{:02X}", self.a)?;
        }
        Ok(())
    }
}

macro_rules! tokens {
    ($($variant:ident => $name:literal),+ $(,)?) => {
        /// Papel cromático semântico da interface.
        ///
        /// Os nomes seguem a seção `[ui]` da revisão estável do rats-theme.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        #[non_exhaustive]
        pub enum Token {
            $($variant),+
        }

        impl Token {
            /// Todos os papéis conhecidos por esta versão.
            pub const ALL: &'static [Token] = &[$(Token::$variant),+];

            /// Nome do papel no arquivo de tema.
            pub const fn name(self) -> &'static str {
                match self {
                    $(Token::$variant => $name),+
                }
            }

            /// Procura um papel pelo nome usado no arquivo de tema.
            pub fn from_name(name: &str) -> Option<Self> {
                match name {
                    $($name => Some(Token::$variant),)+
                    _ => None,
                }
            }
        }
    };
}

tokens! {
    Background => "background",
    Foreground => "foreground",
    Surface => "surface",
    Overlay => "overlay",
    Selection => "selection",
    Border => "border",
    Muted => "muted",
    PrimaryAction => "primary_action",
    Focus => "focus",
    Cursor => "cursor",
    BrandAccent => "brand_accent",
    Success => "success",
    Warning => "warning",
    Error => "error",
    Info => "info",
}

impl Token {
    /// Papel usado quando este estiver ausente da paleta.
    ///
    /// A cadeia termina em `Background` ou `Foreground`, que sempre recebem
    /// uma cor da identidade visual.
    pub const fn fallback(self) -> Option<Token> {
        match self {
            Token::Background | Token::Foreground => None,
            Token::Surface => Some(Token::Background),
            Token::Overlay => Some(Token::Surface),
            Token::Selection => Some(Token::Overlay),
            Token::Border => Some(Token::Muted),
            Token::Muted => Some(Token::Foreground),
            Token::PrimaryAction => Some(Token::Foreground),
            Token::Focus => Some(Token::PrimaryAction),
            Token::Cursor => Some(Token::Focus),
            Token::BrandAccent => Some(Token::Focus),
            Token::Success => Some(Token::PrimaryAction),
            Token::Warning => Some(Token::Focus),
            Token::Error => Some(Token::BrandAccent),
            Token::Info => Some(Token::Foreground),
        }
    }
}

/// Origem da cor devolvida pela paleta, útil para diagnóstico.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorSource {
    /// O tema definiu o papel solicitado.
    Theme,
    /// O papel faltou e a cor veio de outro papel do tema.
    Fallback(Token),
    /// Nenhum papel da cadeia foi definido e a cor veio do rats-assets.
    Brand,
}

/// Cores resolvidas por papel semântico.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Palette {
    colors: BTreeMap<Token, Color>,
}

impl Palette {
    /// Paleta vazia. Todos os papéis usam os fallbacks da identidade visual.
    pub fn new() -> Self {
        Self::default()
    }

    /// Define ou substitui a cor de um papel.
    pub fn set(&mut self, token: Token, color: Color) -> &mut Self {
        self.colors.insert(token, color);
        self
    }

    /// Variante encadeável de [`Palette::set`].
    pub fn with(mut self, token: Token, color: Color) -> Self {
        self.set(token, color);
        self
    }

    /// Cor definida explicitamente, sem fallback.
    pub fn defined(&self, token: Token) -> Option<Color> {
        self.colors.get(&token).copied()
    }

    /// Papéis definidos explicitamente.
    pub fn defined_tokens(&self) -> impl Iterator<Item = Token> + '_ {
        self.colors.keys().copied()
    }

    /// Cor final e sua origem.
    pub fn resolve(&self, token: Token) -> (Color, ColorSource) {
        if let Some(color) = self.defined(token) {
            return (color, ColorSource::Theme);
        }
        let mut current = token;
        while let Some(next) = current.fallback() {
            if let Some(color) = self.defined(next) {
                return (color, ColorSource::Fallback(next));
            }
            current = next;
        }
        (brand_color(current), ColorSource::Brand)
    }

    /// Cor final de um papel.
    pub fn color(&self, token: Token) -> Color {
        self.resolve(token).0
    }

    /// Papéis conhecidos que dependem de fallback, para diagnóstico.
    pub fn missing_tokens(&self) -> Vec<Token> {
        Token::ALL
            .iter()
            .copied()
            .filter(|token| !self.colors.contains_key(token))
            .collect()
    }

    /// Paleta mínima construída com as cores da identidade do rats-assets.
    pub fn brand() -> Self {
        let [charcoal, cream, olive, mustard, rust] = brand_colors();
        Self::new()
            .with(Token::Background, charcoal)
            .with(Token::Foreground, cream)
            .with(Token::PrimaryAction, olive)
            .with(Token::Focus, mustard)
            .with(Token::BrandAccent, rust)
    }
}

fn brand_colors() -> [Color; 5] {
    rats_assets::BRAND_COLORS
        .map(|value| Color::from_hex(value).expect("cor da identidade incorporada válida"))
}

fn brand_color(token: Token) -> Color {
    let [charcoal, cream, ..] = brand_colors();
    match token {
        Token::Background => charcoal,
        _ => cream,
    }
}

/// Estado visual consolidado a partir de propriedades, interação e dados do componente.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct VisualState {
    pub disabled: bool,
    pub focused: bool,
    pub hovered: bool,
    pub pressed: bool,
    pub selected: bool,
    pub error: bool,
}

impl VisualState {
    /// Deriva o estado visual dos contratos comuns do widget.
    pub fn from_widget(properties: &WidgetProperties<'_>, state: WidgetState) -> Self {
        Self {
            disabled: !properties.enabled,
            focused: state.focused,
            hovered: state.hovered,
            pressed: state.pressed,
            ..Self::default()
        }
    }

    /// Marca o componente como selecionado.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Marca o componente com erro de validação.
    pub fn error(mut self, error: bool) -> Self {
        self.error = error;
        self
    }
}

/// Estado considerado por uma regra de estilo, em ordem crescente de precedência.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StateSelector {
    Normal,
    Hovered,
    Selected,
    Focused,
    Pressed,
    Error,
    Disabled,
}

impl StateSelector {
    /// Seletores em ordem de aplicação.
    pub const ALL: [StateSelector; 7] = [
        StateSelector::Normal,
        StateSelector::Hovered,
        StateSelector::Selected,
        StateSelector::Focused,
        StateSelector::Pressed,
        StateSelector::Error,
        StateSelector::Disabled,
    ];

    /// Informa se o seletor se aplica ao estado.
    pub fn matches(self, state: VisualState) -> bool {
        match self {
            StateSelector::Normal => true,
            StateSelector::Hovered => state.hovered && !state.disabled,
            StateSelector::Selected => state.selected,
            StateSelector::Focused => state.focused && !state.disabled,
            StateSelector::Pressed => state.pressed && !state.disabled,
            StateSelector::Error => state.error,
            StateSelector::Disabled => state.disabled,
        }
    }
}

/// Ênfase tipográfica independente de backend.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Emphasis {
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub reversed: bool,
}

/// Regra parcial. Campos `None` mantêm o valor de regras anteriores.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StyleRule {
    pub foreground: Option<Token>,
    pub background: Option<Token>,
    pub border: Option<Token>,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub underline: Option<bool>,
    pub reversed: Option<bool>,
}

impl StyleRule {
    pub const fn new() -> Self {
        Self {
            foreground: None,
            background: None,
            border: None,
            bold: None,
            italic: None,
            underline: None,
            reversed: None,
        }
    }
    pub const fn foreground(mut self, token: Token) -> Self {
        self.foreground = Some(token);
        self
    }
    pub const fn background(mut self, token: Token) -> Self {
        self.background = Some(token);
        self
    }
    pub const fn border(mut self, token: Token) -> Self {
        self.border = Some(token);
        self
    }
    pub const fn bold(mut self, value: bool) -> Self {
        self.bold = Some(value);
        self
    }
    pub const fn italic(mut self, value: bool) -> Self {
        self.italic = Some(value);
        self
    }
    pub const fn underline(mut self, value: bool) -> Self {
        self.underline = Some(value);
        self
    }
    pub const fn reversed(mut self, value: bool) -> Self {
        self.reversed = Some(value);
        self
    }

    /// Sobrepõe os campos definidos em `other`.
    pub fn merge(self, other: StyleRule) -> Self {
        Self {
            foreground: other.foreground.or(self.foreground),
            background: other.background.or(self.background),
            border: other.border.or(self.border),
            bold: other.bold.or(self.bold),
            italic: other.italic.or(self.italic),
            underline: other.underline.or(self.underline),
            reversed: other.reversed.or(self.reversed),
        }
    }
}

/// Classe de estilo de um componente, como `button` ou `menu.item`.
///
/// Classes com ponto herdam as regras do prefixo: `menu.item` usa `menu`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StyleClass(String);

impl StyleClass {
    /// Cria uma classe com segmentos não vazios separados por ponto.
    pub fn new(name: impl Into<String>) -> Option<Self> {
        let name = name.into();
        let valid = !name.is_empty()
            && name.split('.').all(|segment| {
                !segment.is_empty()
                    && segment.bytes().all(|byte| {
                        byte.is_ascii_lowercase()
                            || byte.is_ascii_digit()
                            || byte == b'_'
                            || byte == b'-'
                    })
            });
        valid.then_some(Self(name))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Classe e ancestrais, do mais genérico ao mais específico.
    fn lineage(&self) -> impl Iterator<Item = &str> {
        let name = self.0.as_str();
        name.match_indices('.')
            .map(move |(index, _)| &name[..index])
            .chain(std::iter::once(name))
    }
}

/// Estilo final em cores concretas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResolvedStyle {
    pub foreground: Color,
    pub background: Color,
    pub border: Option<Color>,
    pub emphasis: Emphasis,
}

/// Regras de estilo por classe e estado, com padrões semânticos do toolkit.
///
/// A aplicação personaliza a aparência adicionando regras, sem alterar o
/// código dos componentes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StyleSheet {
    defaults: BTreeMap<StateSelector, StyleRule>,
    classes: BTreeMap<String, BTreeMap<StateSelector, StyleRule>>,
}

impl Default for StyleSheet {
    fn default() -> Self {
        let mut sheet = Self::empty();
        let base = StyleRule::new()
            .foreground(Token::Foreground)
            .background(Token::Background);
        sheet.set_default(StateSelector::Normal, base);
        sheet.set_default(
            StateSelector::Hovered,
            StyleRule::new().background(Token::Surface),
        );
        sheet.set_default(
            StateSelector::Selected,
            StyleRule::new().background(Token::Selection),
        );
        sheet.set_default(
            StateSelector::Focused,
            StyleRule::new()
                .foreground(Token::Focus)
                .border(Token::Focus),
        );
        sheet.set_default(
            StateSelector::Pressed,
            StyleRule::new().background(Token::Overlay),
        );
        sheet.set_default(
            StateSelector::Error,
            StyleRule::new()
                .foreground(Token::Error)
                .border(Token::Error),
        );
        sheet.set_default(
            StateSelector::Disabled,
            StyleRule::new()
                .foreground(Token::Muted)
                .border(Token::Muted),
        );
        let class = |name: &str| StyleClass::new(name).expect("classe padrão válida");
        sheet.set(
            class("button"),
            StateSelector::Normal,
            StyleRule::new().foreground(Token::PrimaryAction).bold(true),
        );
        sheet.set(
            class("input"),
            StateSelector::Normal,
            StyleRule::new().border(Token::Border),
        );
        sheet.set(
            class("input"),
            StateSelector::Focused,
            StyleRule::new().foreground(Token::Foreground),
        );
        sheet.set(
            class("menu.item"),
            StateSelector::Selected,
            StyleRule::new().bold(true),
        );
        let accent = StyleRule::new()
            .foreground(Token::PrimaryAction)
            .background(Token::Background);
        for name in [
            "checkbox.mark",
            "switch.mark",
            "radio.mark",
            "slider.fill",
            "progress.fill",
            "spinner.mark",
        ] {
            sheet.set(class(name), StateSelector::Selected, accent);
        }
        for name in [
            "slider.track",
            "progress.track",
            "scroll.track",
            "split.divider",
        ] {
            sheet.set(
                class(name),
                StateSelector::Normal,
                StyleRule::new().foreground(Token::Border),
            );
        }
        sheet.set(
            class("image.alt"),
            StateSelector::Normal,
            StyleRule::new().foreground(Token::Muted),
        );
        sheet.set(
            class("breadcrumb.current"),
            StateSelector::Normal,
            StyleRule::new().bold(true),
        );
        for name in [
            "tabs.divider",
            "toolbar.separator",
            "breadcrumb.separator",
            "menu.separator",
        ] {
            sheet.set(
                class(name),
                StateSelector::Normal,
                StyleRule::new().foreground(Token::Border),
            );
        }
        sheet.set(
            class("menu"),
            StateSelector::Normal,
            StyleRule::new().background(Token::Surface),
        );
        sheet.set(
            class("menu.item"),
            StateSelector::Normal,
            StyleRule::new().background(Token::Surface),
        );
        for name in ["dialog", "modal", "popover", "notification", "tooltip"] {
            sheet.set(
                class(name),
                StateSelector::Normal,
                StyleRule::new()
                    .background(Token::Surface)
                    .border(Token::Border),
            );
        }
        for name in [
            "command.ghost",
            "results.detail",
            "results.empty",
            "inspector.name",
        ] {
            sheet.set(
                class(name),
                StateSelector::Normal,
                StyleRule::new().foreground(Token::Muted),
            );
        }
        sheet.set(
            class("command.prompt"),
            StateSelector::Normal,
            StyleRule::new().foreground(Token::PrimaryAction).bold(true),
        );
        sheet.set(
            class("inspector.section"),
            StateSelector::Normal,
            StyleRule::new().bold(true),
        );
        sheet.set(
            class("table.header"),
            StateSelector::Normal,
            StyleRule::new().bold(true),
        );
        sheet.set(
            class("input.placeholder"),
            StateSelector::Normal,
            StyleRule::new().foreground(Token::Muted),
        );
        sheet.set(
            class("card"),
            StateSelector::Normal,
            StyleRule::new()
                .background(Token::Surface)
                .border(Token::Border),
        );
        sheet.set(
            class("panel"),
            StateSelector::Normal,
            StyleRule::new()
                .background(Token::Surface)
                .border(Token::Border),
        );
        sheet
    }
}

impl StyleSheet {
    /// Folha sem regras. Estilos resolvidos usam texto e fundo da paleta.
    pub fn empty() -> Self {
        Self {
            defaults: BTreeMap::new(),
            classes: BTreeMap::new(),
        }
    }

    /// Define a regra aplicada a todos os componentes em um estado.
    pub fn set_default(&mut self, state: StateSelector, rule: StyleRule) -> &mut Self {
        self.defaults.insert(state, rule);
        self
    }

    /// Define a regra de uma classe em um estado, substituindo a anterior.
    pub fn set(&mut self, class: StyleClass, state: StateSelector, rule: StyleRule) -> &mut Self {
        self.classes.entry(class.0).or_default().insert(state, rule);
        self
    }

    /// Mescla campos à regra existente de uma classe e estado.
    pub fn extend(
        &mut self,
        class: StyleClass,
        state: StateSelector,
        rule: StyleRule,
    ) -> &mut Self {
        let entry = self
            .classes
            .entry(class.0)
            .or_default()
            .entry(state)
            .or_default();
        *entry = entry.merge(rule);
        self
    }

    /// Regra combinada para a classe e o estado, sem cores concretas.
    ///
    /// Para cada estado aplicável, em ordem de precedência, aplica a regra
    /// padrão e depois as regras da classe, do ancestral ao mais específico.
    pub fn rule(&self, class: Option<&StyleClass>, state: VisualState) -> StyleRule {
        let mut rule = StyleRule::new()
            .foreground(Token::Foreground)
            .background(Token::Background);
        for selector in StateSelector::ALL {
            if !selector.matches(state) {
                continue;
            }
            if let Some(default) = self.defaults.get(&selector) {
                rule = rule.merge(*default);
            }
            for name in class.into_iter().flat_map(StyleClass::lineage) {
                if let Some(specific) = self
                    .classes
                    .get(name)
                    .and_then(|rules| rules.get(&selector))
                {
                    rule = rule.merge(*specific);
                }
            }
        }
        rule
    }
}

/// Recursos tipográficos selecionados pela aplicação.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Typography {
    family: String,
    fallbacks: Vec<String>,
}

impl Default for Typography {
    fn default() -> Self {
        Self {
            family: rats_assets::FONT_FAMILY.to_owned(),
            fallbacks: vec!["monospace".to_owned()],
        }
    }
}

impl Typography {
    /// Usa outra família, mantendo a fonte oficial como primeiro fallback.
    ///
    /// Um nome vazio mantém a família atual.
    pub fn with_family(mut self, family: impl Into<String>) -> Self {
        let family = family.into();
        let family = family.trim();
        if family.is_empty() || family == self.family {
            return self;
        }
        let previous = std::mem::replace(&mut self.family, family.to_owned());
        self.fallbacks
            .retain(|name| name != family && name != &previous);
        self.fallbacks.insert(0, previous);
        self
    }

    /// Família preferida.
    pub fn family(&self) -> &str {
        &self.family
    }

    /// Famílias tentadas em ordem: a preferida e os fallbacks.
    pub fn families(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.family.as_str()).chain(self.fallbacks.iter().map(String::as_str))
    }
}

/// Conjunto de paleta, regras e tipografia entregue aos renderizadores.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WidgetTheme {
    pub id: String,
    pub palette: Palette,
    pub styles: StyleSheet,
    pub typography: Typography,
}

impl Default for WidgetTheme {
    fn default() -> Self {
        Self::new("rats-brand", Palette::brand())
    }
}

impl WidgetTheme {
    /// Tema com as regras e a tipografia padrão do toolkit.
    pub fn new(id: impl Into<String>, palette: Palette) -> Self {
        Self {
            id: id.into(),
            palette,
            styles: StyleSheet::default(),
            typography: Typography::default(),
        }
    }

    /// Resolve as cores finais de uma classe em um estado.
    pub fn resolve(&self, class: Option<&StyleClass>, state: VisualState) -> ResolvedStyle {
        let rule = self.styles.rule(class, state);
        let color =
            |token: Option<Token>, fallback: Token| self.palette.color(token.unwrap_or(fallback));
        ResolvedStyle {
            foreground: color(rule.foreground, Token::Foreground),
            background: color(rule.background, Token::Background),
            border: rule.border.map(|token| self.palette.color(token)),
            emphasis: Emphasis {
                bold: rule.bold.unwrap_or(false),
                italic: rule.italic.unwrap_or(false),
                underline: rule.underline.unwrap_or(false),
                reversed: rule.reversed.unwrap_or(false),
            },
        }
    }

    /// Atalho para resolver pelo nome da classe. Nomes inválidos usam só as regras padrão.
    pub fn resolve_named(&self, class: &str, state: VisualState) -> ResolvedStyle {
        self.resolve(StyleClass::new(class).as_ref(), state)
    }
}
