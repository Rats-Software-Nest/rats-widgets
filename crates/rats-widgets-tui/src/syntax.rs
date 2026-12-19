use ratatui::{
    style::Style,
    text::{Line, Span, Text},
};
use rats_theme::Theme;
use std::sync::OnceLock;
use syntect::{
    parsing::{ParseState, ScopeStack, SyntaxSet},
    util::LinesWithEndings,
};

static SYNTAXES: OnceLock<SyntaxSet> = OnceLock::new();

/// Highlights a language token (for example `rust` or `rs`) using the selected theme.
/// Unknown languages and syntax errors fall back to plain text.
pub fn highlight(source: &str, language: &str, theme: &Theme) -> Text<'static> {
    let syntaxes = SYNTAXES.get_or_init(SyntaxSet::load_defaults_newlines);
    let Some(syntax) = syntaxes.find_syntax_by_token(language) else {
        return Text::raw(source.to_owned()).style(theme.base_style());
    };
    let mut state = ParseState::new(syntax);
    let mut scopes = ScopeStack::new();
    let mut lines = Vec::new();
    let base = theme.base_style();
    for source_line in LinesWithEndings::from(source) {
        let Ok(operations) = state.parse_line(source_line, syntaxes) else {
            return Text::raw(source.to_owned()).style(base);
        };
        let line = source_line.trim_end_matches(['\r', '\n']);
        let mut spans = Vec::new();
        let mut start = 0;
        for (offset, operation) in operations {
            let end = offset.min(line.len());
            push_span(&mut spans, &line[start..end], &scopes, base, theme);
            if scopes.apply(&operation).is_err() {
                return Text::raw(source.to_owned()).style(base);
            }
            start = end;
        }
        push_span(&mut spans, &line[start..], &scopes, base, theme);
        lines.push(Line::from(spans));
    }
    Text::from(lines)
}

fn push_span(
    spans: &mut Vec<Span<'static>>,
    text: &str,
    scopes: &ScopeStack,
    base: Style,
    theme: &Theme,
) {
    if text.is_empty() {
        return;
    }
    let roles = [
        ("comment", "comment"),
        ("string", "string"),
        ("constant.numeric", "number"),
        ("keyword", "keyword"),
        ("entity.name.function", "function"),
        ("support.function", "function"),
        ("entity.name.type", "type"),
        ("support.type", "type"),
        ("entity.name.namespace", "module"),
    ];
    let color = scopes.as_slice().iter().rev().find_map(|scope| {
        let scope = scope.build_string();
        roles.iter().find_map(|(prefix, role)| {
            let suffix = scope.strip_prefix(prefix)?;
            (suffix.is_empty() || suffix.starts_with('.'))
                .then(|| theme.syntax(role))
                .flatten()
        })
    });
    spans.push(Span::styled(
        text.to_owned(),
        color.map_or(base, |color| base.fg(color)),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_source_and_highlights_a_comment() {
        let theme = Theme::original();
        let text = highlight("let x = 13; // comentário\n", "rs", &theme);
        assert_eq!(
            text.lines[0]
                .spans
                .iter()
                .map(|span| span.content.as_ref())
                .collect::<String>(),
            "let x = 13; // comentário"
        );
        assert!(
            text.lines[0]
                .spans
                .iter()
                .any(|span| span.content.contains("comentário")
                    && span.style.fg == theme.syntax("comment"))
        );
    }
}
