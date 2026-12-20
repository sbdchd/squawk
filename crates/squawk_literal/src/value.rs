use std::borrow::Cow;

use text_size::{TextRange, TextSize};

use crate::token::TokenKind::*;
use crate::token::{Token, tokenize};
use crate::token_set::TokenSet;

const DECODED: TokenSet =
    TokenSet::new(&[QUOTED, UNTERMINATED_QUOTED, ESCAPE, UNTERMINATED_ESCAPE]);
const UNTERMINATED: TokenSet = TokenSet::new(&[UNTERMINATED_QUOTED, UNTERMINATED_ESCAPE]);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Value<'a> {
    raw: &'a str,
    pub range: TextRange,
    pub(crate) decoded: bool,
}

impl<'a> Value<'a> {
    pub(crate) fn new(text: &'a str, range: TextRange, tokens: &[Token]) -> Option<Value<'a>> {
        let mut decoded = false;
        for token in tokens {
            if UNTERMINATED.contains(token.kind) {
                return None;
            }
            decoded |= DECODED.contains(token.kind);
        }
        Some(Value {
            raw: &text[range],
            range,
            decoded,
        })
    }

    pub fn text(&self) -> Cow<'a, str> {
        if !self.decoded {
            return Cow::Borrowed(self.raw);
        }
        let mut out = String::with_capacity(self.raw.len());
        for token in tokenize(self.raw) {
            token.push_decoded(self.raw, &mut out);
        }
        Cow::Owned(out)
    }

    pub fn source_range(&self, range: TextRange) -> Option<TextRange> {
        if self.decoded {
            return None;
        }
        debug_assert!(range.end() <= TextSize::of(self.raw));
        Some(range + self.range.start())
    }
}
