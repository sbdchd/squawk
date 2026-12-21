use squawk_lexer::is_whitespace;
use text_size::{TextRange, TextSize};

#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    L_CURLY,
    R_CURLY,
    L_PAREN,
    R_PAREN,
    L_BRACK,
    R_BRACK,
    COMMA,
    COLON,
    EQ,
    SEMICOLON,
    DELIM,
    WHITESPACE,
    QUOTED,
    UNTERMINATED_QUOTED,
    ESCAPE,
    UNTERMINATED_ESCAPE,
    EMPTY_KW,
    INT,
    TEXT,
    EOF,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub range: TextRange,
}

impl Token {
    pub fn text(self, text: &str) -> &str {
        &text[self.range]
    }

    pub fn push_decoded(self, text: &str, out: &mut String) {
        let raw = self.text(text);
        match self.kind {
            TokenKind::QUOTED | TokenKind::UNTERMINATED_QUOTED => {
                let end = if self.kind == TokenKind::QUOTED {
                    raw.len() - 1
                } else {
                    raw.len()
                };
                let mut chars = raw[1..end].chars();
                while let Some(c) = chars.next() {
                    match c {
                        '\\' | '"' => out.extend(chars.next()),
                        _ => out.push(c),
                    }
                }
            }
            TokenKind::ESCAPE | TokenKind::UNTERMINATED_ESCAPE => out.push_str(&raw[1..]),
            TokenKind::L_CURLY
            | TokenKind::R_CURLY
            | TokenKind::L_PAREN
            | TokenKind::R_PAREN
            | TokenKind::L_BRACK
            | TokenKind::R_BRACK
            | TokenKind::COMMA
            | TokenKind::COLON
            | TokenKind::EQ
            | TokenKind::SEMICOLON
            | TokenKind::DELIM
            | TokenKind::WHITESPACE
            | TokenKind::EMPTY_KW
            | TokenKind::INT
            | TokenKind::TEXT
            | TokenKind::EOF => out.push_str(raw),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Dialect {
    Range,
    Array { delimiter: Option<char> },
}

pub fn tokenize(text: &str) -> impl Iterator<Item = Token> + '_ {
    let mut pos = 0;
    std::iter::from_fn(move || {
        let token = next_token(text, pos, Dialect::Range)?;
        pos = token.range.end().into();
        Some(token)
    })
}

pub(crate) fn delimiter_kind(delimiter: char) -> Option<TokenKind> {
    match delimiter {
        ',' => Some(TokenKind::COMMA),
        ';' => Some(TokenKind::SEMICOLON),
        ':' => Some(TokenKind::COLON),
        '=' => Some(TokenKind::EQ),
        c if is_special(c) || is_whitespace(c) || c.is_alphanumeric() || matches!(c, '+' | '-') => {
            None
        }
        _ => Some(TokenKind::DELIM),
    }
}

pub(crate) fn next_token(text: &str, pos: usize, dialect: Dialect) -> Option<Token> {
    let array_delimiter = match dialect {
        Dialect::Range => None,
        Dialect::Array { delimiter } => delimiter,
    };
    let rest = &text[pos..];
    let first = rest.chars().next()?;
    let (kind, len) = match first {
        '{' => (TokenKind::L_CURLY, 1),
        '}' => (TokenKind::R_CURLY, 1),
        '(' => (TokenKind::L_PAREN, 1),
        ')' => (TokenKind::R_PAREN, 1),
        '[' => (TokenKind::L_BRACK, 1),
        ']' => (TokenKind::R_BRACK, 1),
        ',' => (TokenKind::COMMA, 1),
        ':' => (TokenKind::COLON, 1),
        '=' => (TokenKind::EQ, 1),
        ';' => (TokenKind::SEMICOLON, 1),
        '"' => quoted(rest, dialect),
        '\\' => match rest[1..].chars().next() {
            Some(c) => (TokenKind::ESCAPE, 1 + c.len_utf8()),
            None => (TokenKind::UNTERMINATED_ESCAPE, 1),
        },
        c if Some(c) == array_delimiter => (TokenKind::DELIM, c.len_utf8()),
        c if is_whitespace(c) => (
            TokenKind::WHITESPACE,
            rest.len() - rest.trim_start_matches(is_whitespace).len(),
        ),
        _ if starts_with_empty_kw(rest) => (TokenKind::EMPTY_KW, EMPTY_KW.len()),
        _ if let Some(len) = int_len(rest) => (TokenKind::INT, len),
        _ => (
            TokenKind::TEXT,
            rest.find(|c: char| is_special(c) || is_whitespace(c) || Some(c) == array_delimiter)
                .unwrap_or(rest.len()),
        ),
    };
    debug_assert!(len > 0, "lexer must make progress");
    Some(Token {
        kind,
        range: TextRange::new(offset(pos), offset(pos + len)),
    })
}

fn quoted(rest: &str, dialect: Dialect) -> (TokenKind, usize) {
    let bytes = rest.as_bytes();
    let mut i = 1;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => match rest[i + 1..].chars().next() {
                Some(c) => i += 1 + c.len_utf8(),
                None => break,
            },
            b'"' if dialect == Dialect::Range && bytes.get(i + 1) == Some(&b'"') => i += 2,
            b'"' => return (TokenKind::QUOTED, i + 1),
            _ => i += 1,
        }
    }
    (TokenKind::UNTERMINATED_QUOTED, rest.len())
}

const EMPTY_KW: &str = "empty";

fn starts_with_empty_kw(rest: &str) -> bool {
    rest.as_bytes()
        .get(..EMPTY_KW.len())
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(EMPTY_KW.as_bytes()))
}

fn int_len(rest: &str) -> Option<usize> {
    let sign = usize::from(rest.starts_with(['+', '-']));
    let digits = rest[sign..].bytes().take_while(u8::is_ascii_digit).count();
    (digits > 0).then_some(sign + digits)
}

fn is_special(c: char) -> bool {
    matches!(
        c,
        '{' | '}' | '(' | ')' | '[' | ']' | ',' | ':' | '=' | ';' | '"' | '\\'
    )
}

fn offset(pos: usize) -> TextSize {
    TextSize::new(u32::try_from(pos).unwrap_or(u32::MAX))
}

#[cfg(test)]
mod tests {
    use super::{Dialect, TokenKind::*, next_token, tokenize};

    #[track_caller]
    fn lex(text: &str) -> Vec<(super::TokenKind, &str)> {
        tokenize(text)
            .map(|token| (token.kind, token.text(text)))
            .collect()
    }

    #[track_caller]
    fn decode(text: &str) -> String {
        let mut out = String::new();
        for token in tokenize(text) {
            token.push_decoded(text, &mut out);
        }
        out
    }

    #[test]
    fn delimiters() {
        assert_eq!(
            lex("{[1, 2)}"),
            vec![
                (L_CURLY, "{"),
                (L_BRACK, "["),
                (INT, "1"),
                (COMMA, ","),
                (WHITESPACE, " "),
                (INT, "2"),
                (R_PAREN, ")"),
                (R_CURLY, "}"),
            ]
        );
    }

    #[test]
    fn quotes_and_escapes() {
        assert_eq!(
            lex(r#"a"b,""c\""d\,é"#),
            vec![
                (TEXT, "a"),
                (QUOTED, r#""b,""c\"""#),
                (TEXT, "d"),
                (ESCAPE, r"\,"),
                (TEXT, "é"),
            ]
        );
        assert_eq!(decode(r#"a"b,""c\""d\,é"#), r#"ab,"c"d,é"#);
    }

    #[test]
    fn array_punctuation() {
        assert_eq!(
            lex("[1:3]={a;b}"),
            vec![
                (L_BRACK, "["),
                (INT, "1"),
                (COLON, ":"),
                (INT, "3"),
                (R_BRACK, "]"),
                (EQ, "="),
                (L_CURLY, "{"),
                (TEXT, "a"),
                (SEMICOLON, ";"),
                (TEXT, "b"),
                (R_CURLY, "}"),
            ]
        );
    }

    #[test]
    fn custom_delimiter() {
        let text = "a|b|-1";
        let mut tokens = vec![];
        let mut pos = 0;
        while let Some(token) = next_token(
            text,
            pos,
            Dialect::Array {
                delimiter: Some('|'),
            },
        ) {
            pos = token.range.end().into();
            tokens.push((token.kind, token.text(text)));
        }
        assert_eq!(
            tokens,
            vec![
                (TEXT, "a"),
                (DELIM, "|"),
                (TEXT, "b"),
                (DELIM, "|"),
                (INT, "-1"),
            ]
        );
        assert_eq!(lex("a|b"), vec![(TEXT, "a|b")]);
    }

    #[test]
    fn ints() {
        assert_eq!(
            lex("+1 -23 1x x1 - +"),
            vec![
                (INT, "+1"),
                (WHITESPACE, " "),
                (INT, "-23"),
                (WHITESPACE, " "),
                (INT, "1"),
                (TEXT, "x"),
                (WHITESPACE, " "),
                (TEXT, "x1"),
                (WHITESPACE, " "),
                (TEXT, "-"),
                (WHITESPACE, " "),
                (TEXT, "+"),
            ]
        );
    }

    #[test]
    fn empty_keyword_prefix() {
        assert_eq!(
            lex("EmPtYish empt"),
            vec![
                (EMPTY_KW, "EmPtY"),
                (TEXT, "ish"),
                (WHITESPACE, " "),
                (TEXT, "empt"),
            ]
        );
    }

    #[test]
    fn unterminated() {
        assert_eq!(
            lex(r#"a"b\"#),
            vec![(TEXT, "a"), (UNTERMINATED_QUOTED, r#""b\"#),]
        );
        assert_eq!(lex(r"a\"), vec![(TEXT, "a"), (UNTERMINATED_ESCAPE, r"\"),]);
    }
}
