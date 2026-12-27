use std::fmt;
use std::marker::PhantomData;

use squawk_rowan::{GreenNode, TextRange};

use crate::{
    Parse, SyntaxNode, ast, ast::AstNode, decoded_text::DecodedText, syntax_error::SyntaxError,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Body<T: BodyLanguage> {
    green: GreenNode,
    errors: Vec<SyntaxError>,
    decoded: DecodedText,
    context: T::Context,
    _ty: PhantomData<fn() -> T>,
}

pub trait BodyLanguage: AstNode {
    const LANGUAGE: &'static str;

    type Context: Clone + fmt::Debug + Eq;

    fn parse_text(text: &str) -> (GreenNode, Vec<SyntaxError>);

    fn validate(root: &SyntaxNode, context: &Self::Context, acc: &mut Vec<SyntaxError>);

    fn is_language(language: Option<ast::LanguageName>) -> bool {
        language.is_some_and(|language| language.name == Self::LANGUAGE)
    }
}

impl<T: BodyLanguage> Body<T> {
    pub const LANGUAGE: &'static str = T::LANGUAGE;

    pub(crate) fn parse(decoded: DecodedText, context: T::Context) -> Self {
        let (green, errors) = T::parse_text(decoded.text());
        let errors = errors
            .into_iter()
            .map(|error| {
                let range = decoded.source_range(error.range());
                error.with_range(range)
            })
            .collect();

        Self {
            green,
            errors,
            decoded,
            context,
            _ty: PhantomData,
        }
    }

    pub(crate) fn literal_from_options(options: &ast::FuncOptionList) -> Option<ast::Literal> {
        let mut matches = false;
        let mut body = None;

        for option in options.options() {
            match option {
                ast::FuncOption::LanguageFuncOption(option) => {
                    matches = T::is_language(option.language_name());
                }
                ast::FuncOption::AsFuncOption(option) => {
                    if let Some(ast::AsFuncTarget::AsDefinition(definition)) =
                        option.as_func_target()
                    {
                        body = definition.literal();
                    }
                }
                _ => (),
            }
        }

        matches.then_some(())?;
        body
    }

    pub(crate) fn from_options(
        options: &ast::FuncOptionList,
        context: impl FnOnce() -> T::Context,
    ) -> Option<Self> {
        let body = Self::literal_from_options(options)?;
        Some(Self::parse(body.decoded_value()?, context()))
    }

    pub fn to_parse(&self) -> Parse<T> {
        Parse::new(self.green.clone(), vec![])
    }

    pub fn syntax(&self) -> SyntaxNode {
        SyntaxNode::new_root(self.green.clone())
    }

    pub fn tree(&self) -> T {
        T::cast(self.syntax()).expect("root is always the body's node")
    }

    pub fn text(&self) -> &str {
        self.decoded.text()
    }

    pub fn source_range(&self, range: TextRange) -> TextRange {
        self.decoded.source_range(range)
    }

    pub fn body_position(&self, source: squawk_rowan::TextSize) -> Option<squawk_rowan::TextSize> {
        self.decoded.decoded_pos(source)
    }

    pub fn errors(&self) -> Vec<SyntaxError> {
        let mut validation_errors = vec![];
        T::validate(&self.syntax(), &self.context, &mut validation_errors);

        let mut errors = self.errors.clone();
        errors.extend(validation_errors.into_iter().map(|error| {
            let range = self.decoded.source_range(error.range());
            error.with_range(range)
        }));
        errors.sort_by_key(|error| error.range().start());
        errors
    }
}
