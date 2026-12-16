// based on https://github.com/rust-lang/rust-analyzer/blob/d8887c0758bbd2d5f752d5bd405d4491e90e7ed6/crates/parser/src/lexed_str.rs

use std::{borrow::Cow, num::IntErrorKind, ops};

use squawk_lexer::tokenize;

use crate::SyntaxKind;
use crate::generated::token_sets::CONTEXTUAL_KEYWORDS;

pub struct LexedStr<'a> {
    text: &'a str,
    kind: Vec<SyntaxKind>,
    start: Vec<u32>,
    error: Vec<LexError>,
    contextual_keywords: Vec<ContextualKeyword>,
}

pub(crate) struct ContextualKeyword {
    pub(crate) token: u32,
    pub(crate) kind: SyntaxKind,
}

pub struct LexError {
    msg: Cow<'static, str>,
    range: ops::Range<u32>,
    hint: Option<Cow<'static, str>>,
}

impl LexError {
    pub fn range(&self) -> &ops::Range<u32> {
        &self.range
    }

    pub fn message(&self) -> &str {
        &self.msg
    }

    pub fn hint(&self) -> Option<&str> {
        self.hint.as_deref()
    }
}

impl<'a> LexedStr<'a> {
    // TODO: rust-analyzer has an edition thing to specify things that are only
    // available in certain versions, we can do that later
    pub fn new(text: &'a str) -> LexedStr<'a> {
        let mut conv = Converter::new(text);

        for token in tokenize(&text[conv.offset..]) {
            conv.extend_token(&token.kind, token.len as usize);
        }

        conv.finalize_with_eof()
    }

    // pub(crate) fn single_token(text: &'a str) -> Option<(SyntaxKind, Option<String>)> {
    //     if text.is_empty() {
    //         return None;
    //     }

    //     let token = tokenize(text).next()?;
    //     if token.len as usize != text.len() {
    //         return None;
    //     }

    //     let mut conv = Converter::new(text);
    //     conv.extend_token(&token.kind, text);
    //     match &*conv.res.kind {
    //         [kind] => Some((*kind, conv.res.error.pop().map(|it| it.msg))),
    //         _ => None,
    //     }
    // }

    // pub(crate) fn as_str(&self) -> &str {
    //     self.text
    // }

    #[inline]
    pub fn len(&self) -> usize {
        self.kind.len() - 1
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[inline]
    pub(crate) fn kind(&self, i: usize) -> SyntaxKind {
        assert!(i < self.len());
        self.kind[i]
    }

    #[inline]
    pub(crate) fn range_text(&self, r: ops::Range<usize>) -> &str {
        assert!(r.start < r.end && r.end <= self.len());
        let lo = self.start[r.start] as usize;
        let hi = self.start[r.end] as usize;
        &self.text[lo..hi]
    }

    // Naming is hard.
    pub fn text_range(&self, i: usize) -> ops::Range<usize> {
        assert!(i < self.len());
        let lo = self.start[i] as usize;
        let hi = self.start[i + 1] as usize;
        lo..hi
    }
    #[inline]
    pub fn text_start(&self, i: usize) -> usize {
        assert!(i <= self.len());
        self.start[i] as usize
    }
    // pub(crate) fn text_len(&self, i: usize) -> usize {
    //     assert!(i < self.len());
    //     let r = self.text_range(i);
    //     r.end - r.start
    // }

    // pub(crate) fn error(&self, i: usize) -> Option<&str> {
    //     assert!(i < self.len());
    //     let err = self
    //         .error
    //         .binary_search_by_key(&(i as u32), |i| i.token)
    //         .ok()?;
    //     Some(self.error[err].msg.as_str())
    // }

    pub fn errors(&self) -> impl Iterator<Item = &LexError> + '_ {
        self.error.iter()
    }

    pub(crate) fn contextual_keywords(&self) -> &[ContextualKeyword] {
        &self.contextual_keywords
    }

    fn push(&mut self, kind: SyntaxKind, offset: usize) {
        self.kind.push(kind);
        self.start.push(u32::try_from(offset).unwrap());
    }
}

struct Converter<'a> {
    res: LexedStr<'a>,
    offset: usize,
    prefixed_string_continuation: Option<PrefixedStringKind>,
}

#[derive(Clone, Copy)]
enum PrefixedStringKind {
    Bit,
    Byte,
    Escape,
}

fn is_empty_quoted_ident(token_text: &str, uescape: bool) -> bool {
    let inner = if uescape {
        token_text
            .strip_prefix(['u', 'U'])
            .and_then(|s| s.strip_prefix('&'))
    } else {
        Some(token_text)
    };
    inner == Some("\"\"")
}

fn simple_syntax_kind(kind: &squawk_lexer::TokenKind) -> Option<SyntaxKind> {
    match kind {
        squawk_lexer::TokenKind::Semi => Some(SyntaxKind::SEMICOLON),
        squawk_lexer::TokenKind::Comma => Some(SyntaxKind::COMMA),
        squawk_lexer::TokenKind::Dot => Some(SyntaxKind::DOT),
        squawk_lexer::TokenKind::DotDot => Some(SyntaxKind::DOT_DOT),
        squawk_lexer::TokenKind::OpenParen => Some(SyntaxKind::L_PAREN),
        squawk_lexer::TokenKind::CloseParen => Some(SyntaxKind::R_PAREN),
        squawk_lexer::TokenKind::OpenBracket => Some(SyntaxKind::L_BRACK),
        squawk_lexer::TokenKind::CloseBracket => Some(SyntaxKind::R_BRACK),
        squawk_lexer::TokenKind::OpenCurly => Some(SyntaxKind::L_CURLY),
        squawk_lexer::TokenKind::CloseCurly => Some(SyntaxKind::R_CURLY),
        squawk_lexer::TokenKind::At => Some(SyntaxKind::AT),
        squawk_lexer::TokenKind::Pound => Some(SyntaxKind::POUND),
        squawk_lexer::TokenKind::Tilde => Some(SyntaxKind::TILDE),
        squawk_lexer::TokenKind::Question => Some(SyntaxKind::QUESTION),
        squawk_lexer::TokenKind::Colon => Some(SyntaxKind::COLON),
        squawk_lexer::TokenKind::Eq => Some(SyntaxKind::EQ),
        squawk_lexer::TokenKind::Bang => Some(SyntaxKind::BANG),
        squawk_lexer::TokenKind::Lt => Some(SyntaxKind::L_ANGLE),
        squawk_lexer::TokenKind::Gt => Some(SyntaxKind::R_ANGLE),
        squawk_lexer::TokenKind::Minus => Some(SyntaxKind::MINUS),
        squawk_lexer::TokenKind::And => Some(SyntaxKind::AMP),
        squawk_lexer::TokenKind::Or => Some(SyntaxKind::PIPE),
        squawk_lexer::TokenKind::Plus => Some(SyntaxKind::PLUS),
        squawk_lexer::TokenKind::Star => Some(SyntaxKind::STAR),
        squawk_lexer::TokenKind::Slash => Some(SyntaxKind::SLASH),
        squawk_lexer::TokenKind::Caret => Some(SyntaxKind::CARET),
        squawk_lexer::TokenKind::Percent => Some(SyntaxKind::PERCENT),
        squawk_lexer::TokenKind::Unknown => Some(SyntaxKind::ERROR),
        squawk_lexer::TokenKind::Eof => Some(SyntaxKind::EOF),
        squawk_lexer::TokenKind::Backtick => Some(SyntaxKind::BACKTICK),
        squawk_lexer::TokenKind::Whitespace => Some(SyntaxKind::WHITESPACE),
        squawk_lexer::TokenKind::LineComment => Some(SyntaxKind::COMMENT),
        squawk_lexer::TokenKind::PsqlCommand { ends_query: false } => {
            Some(SyntaxKind::PSQL_COMMAND_TEXT)
        }
        squawk_lexer::TokenKind::PsqlCommand { ends_query: true } => {
            Some(SyntaxKind::PSQL_TERMINATOR_TEXT)
        }
        squawk_lexer::TokenKind::Ident
        | squawk_lexer::TokenKind::Literal { .. }
        | squawk_lexer::TokenKind::BlockComment { .. }
        | squawk_lexer::TokenKind::PositionalParam { .. }
        | squawk_lexer::TokenKind::QuotedIdent { .. } => None,
    }
}

impl<'a> Converter<'a> {
    fn new(text: &'a str) -> Self {
        let tokens = text.len() / 4 + 1;
        Self {
            res: LexedStr {
                text,
                kind: Vec::with_capacity(tokens),
                start: Vec::with_capacity(tokens),
                error: Vec::new(),
                contextual_keywords: vec![],
            },
            offset: 0,
            prefixed_string_continuation: None,
        }
    }

    fn finalize_with_eof(mut self) -> LexedStr<'a> {
        self.res.push(SyntaxKind::EOF, self.offset);
        self.res
    }

    fn push(&mut self, kind: SyntaxKind, len: usize) {
        self.res.push(kind, self.offset);
        self.offset += len;
    }

    #[cold]
    fn push_error(&mut self, msg: Cow<'static, str>, err_range: ops::Range<u32>) {
        let token_start = u32::try_from(self.offset).unwrap();
        self.res.error.push(LexError {
            msg,
            range: token_start + err_range.start..token_start + err_range.end,
            hint: None,
        });
    }

    fn extend_token(&mut self, kind: &squawk_lexer::TokenKind, len: usize) {
        if let Some(syntax_kind) = simple_syntax_kind(kind) {
            if !matches!(
                kind,
                squawk_lexer::TokenKind::Whitespace | squawk_lexer::TokenKind::LineComment
            ) {
                self.prefixed_string_continuation = None;
            }
            self.push(syntax_kind, len);
            return;
        }
        let (text, offset) = (self.res.text, self.offset);
        let token_text = || &text[offset..][..len];
        if !matches!(
            kind,
            squawk_lexer::TokenKind::BlockComment { .. } | squawk_lexer::TokenKind::Literal { .. }
        ) {
            self.prefixed_string_continuation = None;
        }

        // A note on an intended tradeoff:
        // We drop some useful information here (see patterns with double dots `..`)
        // Storing that info in `SyntaxKind` is not possible due to its layout requirements of
        // being `u16` that come from `squawk_rowan::SyntaxKind`.
        let mut err: Cow<'static, str> = Cow::Borrowed("");
        let mut err_range: Option<ops::Range<u32>> = None;

        let syntax_kind = {
            match kind {
                squawk_lexer::TokenKind::BlockComment { terminated } => {
                    if !terminated {
                        err = "missing trailing `*/` symbols to terminate the block comment".into();
                    }
                    SyntaxKind::COMMENT
                }

                squawk_lexer::TokenKind::Ident => match SyntaxKind::from_keyword(token_text()) {
                    Some(kind) if CONTEXTUAL_KEYWORDS.contains(kind) => {
                        self.res.contextual_keywords.push(ContextualKeyword {
                            token: u32::try_from(self.res.kind.len()).unwrap(),
                            kind,
                        });
                        SyntaxKind::IDENT
                    }
                    Some(kind) => kind,
                    None => SyntaxKind::IDENT,
                },
                squawk_lexer::TokenKind::Literal { kind, .. } => {
                    self.extend_literal(token_text(), kind);
                    return;
                }
                squawk_lexer::TokenKind::PositionalParam {
                    trailing_junk_start,
                } => {
                    let token_text = token_text();
                    let digits = &token_text[1..*trailing_junk_start as usize];
                    if digits.is_empty() {
                        err = "missing parameter number".into();
                        err_range = Some(0..1);
                    } else if digits
                        .parse::<i32>()
                        .is_err_and(|err| matches!(err.kind(), IntErrorKind::PosOverflow))
                    {
                        err = "parameter number too large".into();
                        err_range = Some(0..*trailing_junk_start);
                    } else if (*trailing_junk_start as usize) < token_text.len() {
                        err = format!(
                            "invalid suffix `{}` for positional parameter",
                            &token_text[*trailing_junk_start as usize..]
                        )
                        .into();
                        err_range =
                            Some(*trailing_junk_start..u32::try_from(token_text.len()).unwrap());
                    }
                    SyntaxKind::POSITIONAL_PARAM
                }
                squawk_lexer::TokenKind::Whitespace
                | squawk_lexer::TokenKind::LineComment
                | squawk_lexer::TokenKind::Semi
                | squawk_lexer::TokenKind::Comma
                | squawk_lexer::TokenKind::Dot
                | squawk_lexer::TokenKind::DotDot
                | squawk_lexer::TokenKind::OpenParen
                | squawk_lexer::TokenKind::CloseParen
                | squawk_lexer::TokenKind::OpenBracket
                | squawk_lexer::TokenKind::CloseBracket
                | squawk_lexer::TokenKind::OpenCurly
                | squawk_lexer::TokenKind::CloseCurly
                | squawk_lexer::TokenKind::At
                | squawk_lexer::TokenKind::Pound
                | squawk_lexer::TokenKind::Tilde
                | squawk_lexer::TokenKind::Question
                | squawk_lexer::TokenKind::Colon
                | squawk_lexer::TokenKind::Eq
                | squawk_lexer::TokenKind::Bang
                | squawk_lexer::TokenKind::Lt
                | squawk_lexer::TokenKind::Gt
                | squawk_lexer::TokenKind::Minus
                | squawk_lexer::TokenKind::And
                | squawk_lexer::TokenKind::Or
                | squawk_lexer::TokenKind::Plus
                | squawk_lexer::TokenKind::Star
                | squawk_lexer::TokenKind::Slash
                | squawk_lexer::TokenKind::Caret
                | squawk_lexer::TokenKind::Percent
                | squawk_lexer::TokenKind::Unknown
                | squawk_lexer::TokenKind::Eof
                | squawk_lexer::TokenKind::Backtick
                | squawk_lexer::TokenKind::PsqlCommand { .. } => {
                    unreachable!("handled by `simple_syntax_kind`")
                }
                squawk_lexer::TokenKind::QuotedIdent {
                    terminated,
                    uescape,
                } => {
                    if !terminated {
                        err = "missing trailing `\"` symbol to terminate the quoted identifier"
                            .into();
                    } else if is_empty_quoted_ident(token_text(), *uescape) {
                        err = "empty delimited identifier".into();
                    }
                    SyntaxKind::IDENT
                }
            }
        };

        let err = if err.is_empty() { None } else { Some(err) };
        let err = err.map(|msg| (msg, err_range.unwrap_or(0..u32::try_from(len).unwrap())));
        if let Some((msg, err_range)) = err {
            self.push_error(msg, err_range);
        }
        self.push(syntax_kind, len);
    }

    fn extend_literal(&mut self, token_text: &str, kind: &squawk_lexer::LiteralKind) {
        let mut err: Option<Cow<'static, str>> = None;
        let mut err_range: Option<ops::Range<u32>> = None;
        let continuation = self.prefixed_string_continuation.take();

        let syntax_kind = match *kind {
            squawk_lexer::LiteralKind::Int {
                empty_int,
                base,
                trailing_junk_start,
            } => {
                if empty_int {
                    err = Some("missing digits after the integer base prefix".into());
                } else {
                    if matches!(base, squawk_lexer::Base::Binary | squawk_lexer::Base::Octal) {
                        let prefix_len = 2u32;
                        let digits = &token_text[prefix_len as usize..trailing_junk_start as usize];
                        let base = base as u32;
                        let token_start = u32::try_from(self.offset).unwrap();
                        for (i, c) in digits.char_indices() {
                            if c != '_' && c.to_digit(base).is_none() {
                                let start = token_start + prefix_len + u32::try_from(i).unwrap();
                                let end = start + u32::try_from(c.len_utf8()).unwrap();
                                self.res.error.push(LexError {
                                    msg: format!("invalid digit `{c}` in base {base} literal")
                                        .into(),
                                    range: start..end,
                                    hint: None,
                                });
                            }
                        }
                    }
                    if (trailing_junk_start as usize) < token_text.len() {
                        err = Some(
                            format!(
                                "invalid suffix `{}` for numeric literal",
                                &token_text[trailing_junk_start as usize..]
                            )
                            .into(),
                        );
                        err_range =
                            Some(trailing_junk_start..u32::try_from(token_text.len()).unwrap());
                    }
                }
                SyntaxKind::INT_NUMBER
            }
            squawk_lexer::LiteralKind::Numeric {
                empty_exponent_start,
                trailing_junk_start,
            } => {
                if let Some(exponent_start) = empty_exponent_start {
                    err = Some("missing digits after the exponent symbol".into());
                    err_range = Some(exponent_start..exponent_start + 1);
                } else if (trailing_junk_start as usize) < token_text.len() {
                    err = Some(
                        format!(
                            "invalid suffix `{}` for numeric literal",
                            &token_text[trailing_junk_start as usize..]
                        )
                        .into(),
                    );
                    err_range = Some(trailing_junk_start..u32::try_from(token_text.len()).unwrap());
                }
                SyntaxKind::NUMERIC_NUMBER
            }
            squawk_lexer::LiteralKind::Str { terminated } => {
                if !terminated {
                    err =
                        Some("missing trailing `'` symbol to terminate the string literal".into());
                } else if let Some(kind) = continuation {
                    self.validate_prefixed_string_content(token_text, 1, kind);
                    self.prefixed_string_continuation = Some(kind);
                }
                SyntaxKind::STRING
            }
            squawk_lexer::LiteralKind::NationalStr { terminated } => {
                if !terminated {
                    err = Some(
                        "missing trailing `'` symbol to terminate the national character string literal"
                            .into(),
                    );
                }
                SyntaxKind::NATIONAL_STRING
            }
            squawk_lexer::LiteralKind::HexStr { terminated } => {
                if !terminated {
                    err = Some(
                        "missing trailing `'` symbol to terminate the hex bit string literal"
                            .into(),
                    );
                } else {
                    self.validate_prefixed_string_content(token_text, 2, PrefixedStringKind::Byte);
                    self.prefixed_string_continuation = Some(PrefixedStringKind::Byte);
                }
                SyntaxKind::HEX_STRING
            }
            squawk_lexer::LiteralKind::BitStr { terminated } => {
                if !terminated {
                    err = Some(
                        "missing trailing `'` symbol to terminate the bit string literal".into(),
                    );
                } else {
                    self.validate_prefixed_string_content(token_text, 2, PrefixedStringKind::Bit);
                    self.prefixed_string_continuation = Some(PrefixedStringKind::Bit);
                }
                SyntaxKind::BIT_STRING
            }
            squawk_lexer::LiteralKind::DollarQuotedString { terminated } => {
                if !terminated {
                    // TODO: we could be fancier and say the ending string we're looking for
                    err = Some("unterminated dollar quoted string literal".into());
                }
                SyntaxKind::DOLLAR_QUOTED_STRING
            }
            squawk_lexer::LiteralKind::UnicodeEscStr { terminated } => {
                if !terminated {
                    err = Some(
                        "missing trailing `'` symbol to terminate the Unicode escape string literal"
                            .into(),
                    );
                }
                // validated in squawk_syntax
                SyntaxKind::UNICODE_ESC_STRING
            }
            squawk_lexer::LiteralKind::EscStr { terminated } => {
                if !terminated {
                    err = Some(
                        "missing trailing `'` symbol to terminate the escape string literal".into(),
                    );
                } else {
                    self.validate_prefixed_string_content(
                        token_text,
                        2,
                        PrefixedStringKind::Escape,
                    );
                    self.prefixed_string_continuation = Some(PrefixedStringKind::Escape);
                }
                SyntaxKind::ESC_STRING
            }
        };

        let err = err.map(|msg| {
            (
                msg,
                err_range.unwrap_or(0..u32::try_from(token_text.len()).unwrap()),
            )
        });
        if let Some((msg, err_range)) = err {
            self.push_error(msg, err_range);
        }
        self.push(syntax_kind, token_text.len());
    }

    fn validate_prefixed_string_content(
        &mut self,
        token_text: &str,
        inner_start: usize,
        kind: PrefixedStringKind,
    ) {
        let inner = &token_text[inner_start..token_text.len() - 1];
        match kind {
            PrefixedStringKind::Bit => {
                for (i, c) in inner.char_indices() {
                    if !matches!(c, '0' | '1') {
                        self.push_content_error(
                            format!("invalid digit `{c}` in bit string literal"),
                            None,
                            inner_start + i,
                            c.len_utf8(),
                        );
                    }
                }
            }
            PrefixedStringKind::Byte => {
                for (i, c) in inner.char_indices() {
                    if !c.is_ascii_hexdigit() {
                        self.push_content_error(
                            format!("invalid digit `{c}` in hexadecimal string literal"),
                            None,
                            inner_start + i,
                            c.len_utf8(),
                        );
                    }
                }
            }
            PrefixedStringKind::Escape => {
                let mut chars = inner.char_indices().peekable();
                while let Some((escape_start, c)) = chars.next() {
                    if c != '\\' {
                        continue;
                    }
                    let Some((next_pos, next_c)) = chars.next() else {
                        break;
                    };
                    let (required, example) = match next_c {
                        'u' => (4usize, r"\uXXXX"),
                        'U' => (8usize, r"\UXXXXXXXX"),
                        _ => continue,
                    };
                    let mut end = next_pos + next_c.len_utf8();
                    let mut got_all = true;
                    for _ in 0..required {
                        match chars.peek() {
                            Some(&(i, ch)) if ch.is_ascii_hexdigit() => {
                                end = i + ch.len_utf8();
                                chars.next();
                            }
                            _ => {
                                got_all = false;
                                break;
                            }
                        }
                    }
                    if !got_all {
                        self.push_content_error(
                            "incomplete Unicode escape".to_owned(),
                            Some(format!("expected {required} hex digits, like `{example}`")),
                            inner_start + escape_start,
                            end - escape_start,
                        );
                    }
                }
            }
        }
    }

    fn push_content_error(&mut self, msg: String, hint: Option<String>, start: usize, len: usize) {
        let token_start = u32::try_from(self.offset).unwrap();
        let start = token_start + u32::try_from(start).unwrap();
        self.res.error.push(LexError {
            msg: msg.into(),
            range: start..start + u32::try_from(len).unwrap(),
            hint: hint.map(Cow::Owned),
        });
    }
}

#[cfg(test)]
mod tests {
    use annotate_snippets::{AnnotationKind, Level, Renderer, Snippet, renderer::DecorStyle};
    use insta::{assert_debug_snapshot, assert_snapshot};

    use super::LexedStr;

    fn lex(text: &str) -> String {
        let lexed = LexedStr::new(text);
        let renderer = Renderer::plain().decor_style(DecorStyle::Unicode);
        let mut res = String::new();

        for error in lexed.errors() {
            let range = error.range();
            let span = range.start as usize..range.end as usize;
            let mut group = Level::ERROR.primary_title(error.message()).element(
                Snippet::source(text)
                    .fold(true)
                    .annotation(AnnotationKind::Primary.span(span)),
            );
            if let Some(hint) = error.hint() {
                group = group.element(Level::HELP.with_name("hint").message(hint));
            }
            res.push_str(&renderer.render(&[group]));
            res.push('\n');
        }

        res
    }

    fn lex_errors(text: &str) -> Vec<(std::ops::Range<u32>, String)> {
        LexedStr::new(text)
            .errors()
            .map(|error| (error.range().clone(), error.message().to_owned()))
            .collect()
    }

    #[test]
    fn prefixed_string_content_errors() {
        assert_debug_snapshot!(lex_errors("B'102' X'1G' E'\\u00'"), @r#"
        [
            (
                4..5,
                "invalid digit `2` in bit string literal",
            ),
            (
                10..11,
                "invalid digit `G` in hexadecimal string literal",
            ),
            (
                15..19,
                "incomplete Unicode escape",
            ),
        ]
        "#);
    }

    #[test]
    fn prefixed_string_continuations_use_the_initial_string_kind() {
        assert_debug_snapshot!(lex_errors("B'0'\n'2'"), @r#"
        [
            (
                6..7,
                "invalid digit `2` in bit string literal",
            ),
        ]
        "#);
        assert_debug_snapshot!(lex_errors("X'F'\n'G'"), @r#"
        [
            (
                6..7,
                "invalid digit `G` in hexadecimal string literal",
            ),
        ]
        "#);
        assert_debug_snapshot!(lex_errors("E'ok'\n'\\u0'"), @r#"
        [
            (
                7..10,
                "incomplete Unicode escape",
            ),
        ]
        "#);
    }

    #[test]
    fn prefixed_string_continuation_state_resets() {
        assert_debug_snapshot!(
            lex_errors("B'01' || '2'; X'0F' N'x' 'G'; E'ok' $tag$x$tag$ '\\u0'"),
            @"[]"
        );
        assert_debug_snapshot!(lex_errors("B'01' 2 '2'; X'0F' 1.5 'G'"), @"[]");
    }

    #[test]
    fn empty_int_error() {
        assert_snapshot!(lex("select 0x;"), @"
        error: missing digits after the integer base prefix
          ╭▸ 
        1 │ select 0x;
          ╰╴       ━━
        ");
    }

    #[test]
    fn empty_int_with_trailing_ident_error() {
        assert_snapshot!(lex("select 0xg;"), @"
        error: invalid suffix `g` for numeric literal
          ╭▸ 
        1 │ select 0xg;
          ╰╴         ━
        ");
    }

    #[test]
    fn invalid_octal_digits_error() {
        assert_snapshot!(lex("select 0o999;"), @"
        error: invalid digit `9` in base 8 literal
          ╭▸ 
        1 │ select 0o999;
          ╰╴         ━
        error: invalid digit `9` in base 8 literal
          ╭▸ 
        1 │ select 0o999;
          ╰╴          ━
        error: invalid digit `9` in base 8 literal
          ╭▸ 
        1 │ select 0o999;
          ╰╴           ━
        ");
    }

    #[test]
    fn invalid_binary_digits_error() {
        assert_snapshot!(lex("select 0b234;"), @"
        error: invalid digit `2` in base 2 literal
          ╭▸ 
        1 │ select 0b234;
          ╰╴         ━
        error: invalid digit `3` in base 2 literal
          ╭▸ 
        1 │ select 0b234;
          ╰╴          ━
        error: invalid digit `4` in base 2 literal
          ╭▸ 
        1 │ select 0b234;
          ╰╴           ━
        ");
    }

    #[test]
    fn invalid_octal_digits_after_valid_error() {
        assert_snapshot!(lex("select 0o7889;"), @"
        error: invalid digit `8` in base 8 literal
          ╭▸ 
        1 │ select 0o7889;
          ╰╴          ━
        error: invalid digit `8` in base 8 literal
          ╭▸ 
        1 │ select 0o7889;
          ╰╴           ━
        error: invalid digit `9` in base 8 literal
          ╭▸ 
        1 │ select 0o7889;
          ╰╴            ━
        ");
    }

    #[test]
    fn empty_exponent_error() {
        assert_snapshot!(lex("select 1e;"), @"
        error: missing digits after the exponent symbol
          ╭▸ 
        1 │ select 1e;
          ╰╴        ━
        ");
    }

    #[test]
    fn unterminated_string_error() {
        assert_snapshot!(lex("select 'hello;"), @"
        error: missing trailing `'` symbol to terminate the string literal
          ╭▸ 
        1 │ select 'hello;
          ╰╴       ━━━━━━━
        ");
    }

    #[test]
    fn unterminated_hex_bit_string_error() {
        assert_snapshot!(lex("select X'1F;"), @"
        error: missing trailing `'` symbol to terminate the hex bit string literal
          ╭▸ 
        1 │ select X'1F;
          ╰╴       ━━━━━
        ");
    }

    #[test]
    fn unterminated_bit_string_error() {
        assert_snapshot!(lex("select B'101;"), @"
        error: missing trailing `'` symbol to terminate the bit string literal
          ╭▸ 
        1 │ select B'101;
          ╰╴       ━━━━━━
        ");
    }

    #[test]
    fn unterminated_dollar_quoted_string_error() {
        assert_snapshot!(lex("select $tag$hello;"), @"
        error: unterminated dollar quoted string literal
          ╭▸ 
        1 │ select $tag$hello;
          ╰╴       ━━━━━━━━━━━
        ");
    }

    #[test]
    fn unterminated_unicode_escape_string_error() {
        assert_snapshot!(lex("select U&'hello;"), @"
        error: missing trailing `'` symbol to terminate the Unicode escape string literal
          ╭▸ 
        1 │ select U&'hello;
          ╰╴       ━━━━━━━━━
        ");
    }

    #[test]
    fn unterminated_escape_string_error() {
        assert_snapshot!(lex("select E'hello;"), @"
        error: missing trailing `'` symbol to terminate the escape string literal
          ╭▸ 
        1 │ select E'hello;
          ╰╴       ━━━━━━━━
        ");
    }
}
