use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};
use ratatui::{
    style::Modifier,
    text::{Line, Span, Text},
};
use rats_theme::Theme;

/// Converte Markdown em texto Ratatui. Imagens e HTML são tratados como conteúdo textual.
pub fn markdown(source: &str, theme: &Theme) -> Text<'static> {
    let base = theme.base_style();
    let accent = theme
        .ui("brand_accent")
        .map_or(base, |color| base.fg(color));
    let code = theme.syntax("string").map_or(base, |color| base.fg(color));
    let mut styles = vec![base];
    let mut lines = Vec::new();
    let mut line = Line::default();
    let mut block: Option<(String, String)> = None;

    for event in Parser::new_ext(source, Options::ENABLE_STRIKETHROUGH) {
        let style = *styles.last().unwrap_or(&base);
        match event {
            Event::Start(Tag::CodeBlock(kind)) => {
                if !line.spans.is_empty() {
                    lines.push(std::mem::take(&mut line));
                }
                let language = match kind {
                    CodeBlockKind::Fenced(info) => info
                        .split_whitespace()
                        .next()
                        .unwrap_or_default()
                        .to_owned(),
                    CodeBlockKind::Indented => String::new(),
                };
                block = Some((language, String::new()));
            }
            Event::End(TagEnd::CodeBlock) => {
                if let Some((language, source)) = block.take() {
                    lines.extend(crate::highlight(&source, &language, theme).lines);
                }
            }
            Event::Text(text) if block.is_some() => {
                if let Some((_, source)) = &mut block {
                    source.push_str(&text);
                }
            }
            Event::Start(tag) => match tag {
                Tag::Heading { .. } => {
                    styles.push(style.patch(accent).add_modifier(Modifier::BOLD))
                }
                Tag::Emphasis => styles.push(style.add_modifier(Modifier::ITALIC)),
                Tag::Strong => styles.push(style.add_modifier(Modifier::BOLD)),
                Tag::Strikethrough => styles.push(style.add_modifier(Modifier::CROSSED_OUT)),
                Tag::Link { .. } => styles.push(style.add_modifier(Modifier::UNDERLINED)),
                Tag::Item => line.spans.push(Span::styled("• ", style)),
                _ => {}
            },
            Event::End(tag) => {
                if matches!(
                    tag,
                    TagEnd::Heading(_)
                        | TagEnd::Emphasis
                        | TagEnd::Strong
                        | TagEnd::Strikethrough
                        | TagEnd::Link
                ) {
                    styles.pop();
                }
                if matches!(tag, TagEnd::Paragraph | TagEnd::Heading(_) | TagEnd::Item)
                    && !line.spans.is_empty()
                {
                    lines.push(std::mem::take(&mut line));
                }
            }
            Event::Code(text) => line
                .spans
                .push(Span::styled(text.into_string(), style.patch(code))),
            Event::Text(text) | Event::Html(text) | Event::InlineHtml(text) => {
                for (index, part) in text.split('\n').enumerate() {
                    if index != 0 {
                        lines.push(std::mem::take(&mut line));
                    }
                    if !part.is_empty() {
                        line.spans.push(Span::styled(part.to_owned(), style));
                    }
                }
            }
            Event::HardBreak => lines.push(std::mem::take(&mut line)),
            Event::SoftBreak => line.spans.push(Span::raw(" ")),
            _ => {}
        }
    }
    if !line.spans.is_empty() {
        lines.push(line);
    }
    Text::from(lines)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_headings_links_and_code_without_executing_html() {
        let input = "# Olá\n\n**forte** e [link](https://example.com)\n\n```rs\nlet x = 2;\n```\n\n<b>html</b>";
        let output = markdown(input, &Theme::original());
        assert!(
            output.lines[0].spans[0]
                .style
                .add_modifier
                .contains(Modifier::BOLD)
        );
        assert!(
            output.lines[1]
                .spans
                .iter()
                .any(|span| span.style.add_modifier.contains(Modifier::UNDERLINED))
        );
        assert!(output.lines.iter().any(|line| {
            line.spans
                .iter()
                .map(|span| span.content.as_ref())
                .collect::<String>()
                == "let x = 2;"
        }));
        assert!(
            output
                .lines
                .iter()
                .any(|line| line.spans.iter().any(|span| span.content.contains("<b>")))
        );
    }
}

/// Um bloco ou uma referência que a aplicação pode reservar em células e desenhar como imagem.
#[derive(Debug, PartialEq, Eq)]
pub enum Media {
    Image { url: String, alt: String },
    Mermaid(String),
}

/// Extrai mídia junto ao intervalo de bytes do Markdown que a originou.
/// A aplicação decide como resolver caminhos, buscar imagens e renderizar diagramas.
pub fn media(source: &str) -> Vec<(std::ops::Range<usize>, Media)> {
    let mut found = Vec::new();
    let mut pending = None;
    for (event, range) in Parser::new(source).into_offset_iter() {
        match event {
            Event::Start(Tag::Image { dest_url, .. }) => {
                pending = Some((
                    range.start,
                    Media::Image {
                        url: dest_url.into_string(),
                        alt: String::new(),
                    },
                ));
            }
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info)))
                if info
                    .split_whitespace()
                    .next()
                    .is_some_and(|kind| kind.eq_ignore_ascii_case("mermaid")) =>
            {
                pending = Some((range.start, Media::Mermaid(String::new())));
            }
            Event::Text(text) | Event::Code(text) => {
                if let Some((_, item)) = &mut pending {
                    match item {
                        Media::Image { alt, .. } => alt.push_str(&text),
                        Media::Mermaid(source) => source.push_str(&text),
                    }
                }
            }
            Event::End(TagEnd::Image | TagEnd::CodeBlock) => {
                if let Some((start, item)) = pending.take() {
                    found.push((start..range.end, item));
                }
            }
            _ => {}
        }
    }
    found
}

#[cfg(test)]
mod media_tests {
    use super::*;

    #[test]
    fn exposes_original_spans_for_images_and_diagrams() {
        let input = "![**pasta**](photo.png)\n\n```mermaid\ngraph LR; A-->B\n```\n";
        let entries = media(input);
        assert_eq!(entries.len(), 2);
        assert_eq!(
            entries[0].1,
            Media::Image {
                url: "photo.png".into(),
                alt: "pasta".into()
            }
        );
        assert!(input[entries[0].0.clone()].starts_with("!["));
        assert_eq!(entries[1].1, Media::Mermaid("graph LR; A-->B\n".into()));
        assert!(input[entries[1].0.clone()].contains("mermaid"));
    }
}
