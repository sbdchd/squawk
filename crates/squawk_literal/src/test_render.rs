use std::fmt::Write;

use annotate_snippets::{AnnotationKind, Level, Renderer, Snippet, renderer::DecorStyle};
use text_size::TextRange;

use crate::input_error::InputError;
use crate::parser::Event;
use crate::token::Token;

pub(crate) fn render(
    text: &str,
    tokens: &[Token],
    events: &[Event],
    errors: impl Iterator<Item = InputError>,
) -> String {
    let mut out = String::new();
    let mut indent = String::new();
    let mut pos = 0;
    for event in events {
        match event {
            Event::Tombstone => {}
            Event::Start(kind) => {
                writeln!(out, "{indent}{kind:?}").unwrap();
                indent.push_str("  ");
            }
            Event::Finish => {
                indent.truncate(indent.len().saturating_sub(2));
            }
            Event::Token => {
                let token = tokens[pos];
                writeln!(out, "{indent}{:?} {:?}", token.kind, token.text(text)).unwrap();
                pos += 1;
            }
            Event::Error(_) => {}
        }
    }

    let mut errors: Vec<InputError> = errors.collect();
    if errors.is_empty() {
        return out;
    }
    errors.sort_by_key(|error| error.range.map_or(text.len(), |range| range.start().into()));
    let renderer = Renderer::plain().decor_style(DecorStyle::Unicode);
    out.push_str("---\n");
    for error in errors {
        let span = error
            .range
            .map_or(text.len()..text.len(), |range| range.into());
        let message = format!("{:?}", error.kind);
        let group = Level::ERROR.primary_title(&message).element(
            Snippet::source(text)
                .fold(true)
                .annotation(AnnotationKind::Primary.span(span)),
        );
        out.push_str(&renderer.render(&[group]));
        out.push('\n');
    }
    out
}

pub(crate) fn render_range(text: &str, range: TextRange, message: &str) -> String {
    let group = Level::ERROR.primary_title(message).element(
        Snippet::source(text)
            .fold(true)
            .annotation(AnnotationKind::Primary.span(range.into())),
    );
    Renderer::plain()
        .decor_style(DecorStyle::Unicode)
        .render(&[group])
}
