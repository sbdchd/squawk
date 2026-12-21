use std::cell::Cell;

use drop_bomb::DebugDropBomb;
use smallvec::SmallVec;

use text_size::TextRange;

use crate::input_error::InputErrorKind;
use crate::token::{Dialect, Token, TokenKind, delimiter_kind, next_token};
use crate::token_set::TokenSet;

const PARSER_STEP_LIMIT: u32 = 1_000_000;

pub(crate) type Tokens = SmallVec<[Token; 16]>;

pub(crate) fn lex(text: &str, dialect: Dialect) -> Tokens {
    let dialect = match dialect {
        Dialect::Range => Dialect::Range,
        Dialect::Array { delimiter } => Dialect::Array {
            delimiter: delimiter.filter(|&c| delimiter_kind(c) == Some(TokenKind::DELIM)),
        },
    };
    let mut tokens = Tokens::new();
    let mut pos = 0;
    while let Some(token) = next_token(text, pos, dialect) {
        pos = token.range.end().into();
        if token.kind != TokenKind::WHITESPACE {
            tokens.push(token);
        }
    }
    tokens
}

#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NodeKind {
    RANGE,
    LOWER_BOUND,
    UPPER_BOUND,
    EMPTY_RANGE,
    ARRAY,
    UNCLOSED_ARRAY,
    DIMENSION,
    BAD_DIMENSION,
    DIM_LOWER,
    DIM_UPPER,
    ELEMENT,
    BAD_ELEMENT,
    ERROR(InputErrorKind),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Event {
    Tombstone,
    Start(NodeKind),
    Finish,
    Token,
    Error(InputErrorKind),
}

pub(crate) type Events = SmallVec<[Event; 32]>;

pub(crate) struct Parser<'t> {
    tokens: &'t [Token],
    pos: usize,
    steps_left: Cell<u32>,
    events: Events,
}

impl<'t> Parser<'t> {
    pub(crate) fn new(tokens: &'t [Token]) -> Parser<'t> {
        Parser {
            tokens,
            pos: 0,
            steps_left: Cell::new(PARSER_STEP_LIMIT),
            events: Events::with_capacity(tokens.len()),
        }
    }

    pub(crate) fn finish(self) -> Events {
        self.events
    }

    fn current(&self) -> TokenKind {
        let steps_left = self.steps_left.get();
        assert!(steps_left != 0, "the parser seems stuck");
        self.steps_left.set(steps_left - 1);
        self.tokens
            .get(self.pos)
            .map_or(TokenKind::EOF, |token| token.kind)
    }

    #[must_use]
    pub(crate) fn at(&self, kind: TokenKind) -> bool {
        self.current() == kind
    }

    #[must_use]
    pub(crate) fn at_ts(&self, kinds: TokenSet) -> bool {
        kinds.contains(self.current())
    }

    pub(crate) fn start(&mut self) -> Marker {
        let pos = self.events.len();
        self.events.push(Event::Tombstone);
        Marker {
            pos,
            bomb: DebugDropBomb::new("Marker must be either completed or abandoned"),
        }
    }

    pub(crate) fn eat(&mut self, kind: TokenKind) -> bool {
        if !self.at(kind) {
            return false;
        }
        self.bump_any();
        true
    }

    pub(crate) fn bump(&mut self, kind: TokenKind) {
        assert!(self.eat(kind));
    }

    pub(crate) fn bump_any(&mut self) {
        if self.at(TokenKind::EOF) {
            return;
        }
        self.pos += 1;
        self.steps_left.set(PARSER_STEP_LIMIT);
        self.events.push(Event::Token);
    }

    pub(crate) fn joined(&self) -> bool {
        let (Some(prev), Some(current)) = (
            self.pos
                .checked_sub(1)
                .and_then(|prev| self.tokens.get(prev)),
            self.tokens.get(self.pos),
        ) else {
            return false;
        };
        prev.range.end() == current.range.start()
    }

    pub(crate) fn error(&mut self, kind: InputErrorKind) {
        self.events.push(Event::Error(kind));
    }
}

pub(crate) struct Marker {
    pos: usize,
    bomb: DebugDropBomb,
}

impl Marker {
    pub(crate) fn complete(mut self, p: &mut Parser<'_>, kind: NodeKind) {
        self.bomb.defuse();
        debug_assert_eq!(p.events[self.pos], Event::Tombstone);
        p.events[self.pos] = Event::Start(kind);
        p.events.push(Event::Finish);
    }

    pub(crate) fn abandon(mut self, p: &mut Parser<'_>) {
        self.bomb.defuse();
        if self.pos == p.events.len() - 1 {
            assert_eq!(p.events.pop(), Some(Event::Tombstone));
        }
    }
}

pub(crate) fn junk(p: &mut Parser<'_>, kind: InputErrorKind) {
    if p.at(TokenKind::EOF) {
        return;
    }
    let m = p.start();
    while !p.at(TokenKind::EOF) {
        p.bump_any();
    }
    m.complete(p, NodeKind::ERROR(kind));
}

pub(crate) fn span(tokens: &[Token]) -> Option<TextRange> {
    Some(tokens.first()?.range.cover(tokens.last()?.range))
}

#[cfg(test)]
mod tests {
    use super::{Parser, lex};
    use crate::token::Dialect;
    use crate::token::TokenKind::*;

    #[test]
    #[should_panic(expected = "the parser seems stuck")]
    fn parser_runs_out_of_fuel_without_progress() {
        let tokens = lex("[1,2)", Dialect::Range);
        let p = Parser::new(&tokens);
        while !p.at(EOF) {}
    }
}
