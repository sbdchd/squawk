// via https://github.com/rust-lang/rust-analyzer/blob/d8887c0758bbd2d5f752d5bd405d4491e90e7ed6/crates/parser/src/lib.rs
//
// Permission is hereby granted, free of charge, to any
// person obtaining a copy of this software and associated
// documentation files (the "Software"), to deal in the
// Software without restriction, including without
// limitation the rights to use, copy, modify, merge,
// publish, distribute, sublicense, and/or sell copies of
// the Software, and to permit persons to whom the Software
// is furnished to do so, subject to the following
// conditions:
//
// The above copyright notice and this permission notice
// shall be included in all copies or substantial portions
// of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF
// ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED
// TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A
// PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT
// SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
// CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
// OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR
// IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
// DEALINGS IN THE SOFTWARE.

use drop_bomb::DebugDropBomb;
use event::Event;
use grammar::OPERATOR_FIRST;
use std::cell::Cell;
use std::num::NonZeroU32;
use token_set::TokenSet;
mod event;
mod generated;
mod grammar;
mod input;
mod lexed_str;
mod output;
mod plpgsql_grammar;
mod shortcuts;
mod syntax_kind;
mod token_set;

pub use crate::{
    lexed_str::{LexError, LexedStr},
    // output::{Output, Step},
    shortcuts::StrStep,
    syntax_kind::{
        SyntaxKind, is_col_name_keyword, is_reserved_keyword, is_type_func_name_keyword,
    },
};

use crate::input::{Input, InputView};
pub use crate::output::Output;
use crate::output::ParseError;

/// See [`Parser::start`].
pub(crate) struct Marker {
    pos: u32,
    bomb: DebugDropBomb,
}

impl Marker {
    fn new(pos: u32) -> Marker {
        Marker {
            pos,
            bomb: DebugDropBomb::new("Marker must be either completed or abandoned"),
        }
    }

    /// Finishes the syntax tree node and assigns `kind` to it,
    /// and creates a `CompletedMarker` for possible future
    /// operation like `.precede()` to deal with `forward_parent`.
    #[expect(clippy::inline_always)]
    #[inline(always)]
    pub(crate) fn complete(mut self, p: &mut Parser<'_>, kind: SyntaxKind) -> CompletedMarker {
        self.bomb.defuse();
        let idx = self.pos as usize;
        p.events[idx].complete_start(kind);
        p.node_count += 1;
        p.push_event(Event::finish());
        CompletedMarker::new(self.pos, kind)
    }

    /// Abandons the syntax tree node. All its children
    /// are attached to its parent instead.
    pub(crate) fn abandon(mut self, p: &mut Parser<'_>) {
        self.bomb.defuse();
        let idx = self.pos as usize;
        if idx == p.events.len() - 1 {
            assert_eq!(p.events.pop(), Some(Event::TOMBSTONE));
        }
    }
}

pub(crate) struct CompletedMarker {
    pos: u32,
    kind: SyntaxKind,
}

impl CompletedMarker {
    fn new(pos: u32, kind: SyntaxKind) -> Self {
        CompletedMarker { pos, kind }
    }

    /// This method allows creating a new node which starts
    /// *before* the current one. That is, parser could start
    /// node `A`, then complete it, and then after parsing the
    /// whole `A`, decide that it should have started some node
    /// `B` before starting `A`. `precede` allows doing exactly
    /// that. See also docs about
    /// [`Event`](crate::event::Event).
    ///
    /// Given completed events `[START, FINISH]` and its corresponding
    /// `CompletedMarker(pos: 0, _)`.
    /// Append a new `START` event as `[START, FINISH, NEWSTART]`,
    /// then mark `NEWSTART` as `START`'s parent while saving its relative
    /// distance to `NEWSTART` into `forward_parent`(=2 in this case);
    pub(crate) fn precede(self, p: &mut Parser<'_>) -> Marker {
        let new_pos = p.start();
        let idx = self.pos as usize;
        let forward_parent = NonZeroU32::new(new_pos.pos - self.pos).unwrap();
        p.events[idx].set_forward_parent(forward_parent);
        new_pos
    }

    /// Extends this completed marker *to the left* up to `m`.
    pub(crate) fn extend_to(self, p: &mut Parser<'_>, mut m: Marker) -> CompletedMarker {
        m.bomb.defuse();
        let distance = self.pos - m.pos;
        if distance == 1 {
            return self;
        }
        let idx = m.pos as usize;
        let forward_parent = NonZeroU32::new(distance).unwrap();
        p.events[idx].set_forward_parent(forward_parent);
        self
    }

    pub(crate) fn kind(&self) -> SyntaxKind {
        self.kind
    }
}

#[derive(Clone, Copy, Debug)]
pub enum EntryPoint {
    SourceFile,
    Plpgsql,
}

impl EntryPoint {
    pub fn parse(&self, input: &Input) -> Output {
        let mut p = Parser::new(input);
        // 2. lex tokens to event vec via parser aka actually run the parser code,
        // it calls the methods on the parser to create a vector of events
        match self {
            Self::SourceFile => grammar::entry_point(&mut p),
            Self::Plpgsql => plpgsql_grammar::plpgsql_entry_point(&mut p),
        }
        // 3. forward parents
        event::process(p.events, p.errors, p.node_count)
    }
}

pub(crate) struct Parser<'t> {
    inp: InputView<'t>,
    pos: usize,
    current_kind: SyntaxKind,
    events: Vec<Event>,
    errors: Vec<ParseError>,
    node_count: usize,
    steps_left: Cell<u32>,
}

const PARSER_STEP_LIMIT: u32 = 15_000_000;

#[derive(Clone, Copy)]
enum TriviaBetween {
    NotAllowed,
    Allowed,
}

const OPERATOR_SIGN: TokenSet = TokenSet::new(&[SyntaxKind::PLUS, SyntaxKind::MINUS]);

/// In order for an operator to end in `+` or `-`, it must contain one of the
/// following chars:
///
/// ```sql
/// ~ ! @ # % ^ & | ` ?
/// ```
///
/// see: <https://www.postgresql.org/docs/18/sql-createoperator.html>
const SPECIAL_OP_CHARS: TokenSet = TokenSet::new(&[
    SyntaxKind::TILDE,
    SyntaxKind::BANG,
    SyntaxKind::AT,
    SyntaxKind::POUND,
    SyntaxKind::PERCENT,
    SyntaxKind::CARET,
    SyntaxKind::AMP,
    SyntaxKind::PIPE,
    SyntaxKind::BACKTICK,
    SyntaxKind::QUESTION,
]);

impl<'t> Parser<'t> {
    fn new(inp: &'t Input) -> Parser<'t> {
        Parser {
            inp: inp.view(),
            pos: 0,
            current_kind: inp.view().kind(0),
            events: Vec::with_capacity(inp.len() * 4),
            errors: vec![],
            node_count: 0,
            steps_left: Cell::new(PARSER_STEP_LIMIT),
        }
    }

    // Part of a hack to support pl/pgsql loops where we have to stop at `loop`
    pub(crate) fn with_limit<T>(&mut self, n: usize, f: impl FnOnce(&mut Parser<'t>) -> T) -> T {
        let inp = self.inp;
        self.inp = inp.limited(self.pos + n);
        self.current_kind = self.inp.kind(self.pos);
        let res = f(self);
        self.inp = inp;
        self.current_kind = self.inp.kind(self.pos);
        res
    }

    fn kind_at(&self, idx: usize) -> SyntaxKind {
        if idx == self.pos {
            self.current_kind
        } else {
            self.inp.kind(idx)
        }
    }

    fn contextual_kind_at(&self, idx: usize) -> SyntaxKind {
        self.inp.contextual_kind(idx)
    }

    fn is_joint_at(&self, idx: usize) -> bool {
        idx + 1 < self.inp.len() && self.inp.is_joint(idx)
    }

    /// Consume the next token if `kind` matches.
    #[expect(clippy::inline_always)]
    #[inline(always)]
    pub(crate) fn eat(&mut self, kind: SyntaxKind) -> bool {
        if !self.at(kind) {
            return false;
        }
        let n_raw_tokens = match kind {
            SyntaxKind::COLON_EQ
            | SyntaxKind::NEQ
            | SyntaxKind::NEQB
            | SyntaxKind::LTEQ
            | SyntaxKind::FAT_ARROW
            | SyntaxKind::LESS_LESS
            | SyntaxKind::GREATER_GREATER
            | SyntaxKind::GTEQ => 2,
            SyntaxKind::SIMILAR_TO => {
                let m = self.start();
                self.bump(SyntaxKind::SIMILAR_KW);
                self.bump(SyntaxKind::TO_KW);
                m.complete(self, SyntaxKind::SIMILAR_TO);
                return true;
            }
            SyntaxKind::AT_TIME_ZONE => {
                let m = self.start();
                self.bump(SyntaxKind::AT_KW);
                self.bump(SyntaxKind::TIME_KW);
                self.bump(SyntaxKind::ZONE_KW);
                m.complete(self, SyntaxKind::AT_TIME_ZONE);
                return true;
            }
            SyntaxKind::AT_LOCAL => {
                let m = self.start();
                self.bump(SyntaxKind::AT_KW);
                self.bump(SyntaxKind::LOCAL_KW);
                m.complete(self, SyntaxKind::AT_LOCAL);
                return true;
            }
            SyntaxKind::IS_NOT_NORMALIZED => {
                let m = self.start();
                self.bump(SyntaxKind::IS_KW);
                self.bump(SyntaxKind::NOT_KW);
                if matches!(
                    self.current(),
                    SyntaxKind::NFC_KW
                        | SyntaxKind::NFD_KW
                        | SyntaxKind::NFKC_KW
                        | SyntaxKind::NFKD_KW
                ) {
                    let fm = self.start();
                    self.bump_any();
                    fm.complete(self, SyntaxKind::UNICODE_NORMAL_FORM);
                }
                self.bump(SyntaxKind::NORMALIZED_KW);
                m.complete(self, SyntaxKind::IS_NOT_NORMALIZED);
                return true;
            }
            SyntaxKind::IS_NORMALIZED => {
                let m = self.start();
                self.bump(SyntaxKind::IS_KW);
                if matches!(
                    self.current(),
                    SyntaxKind::NFC_KW
                        | SyntaxKind::NFD_KW
                        | SyntaxKind::NFKC_KW
                        | SyntaxKind::NFKD_KW
                ) {
                    let fm = self.start();
                    self.bump_any();
                    fm.complete(self, SyntaxKind::UNICODE_NORMAL_FORM);
                }
                self.bump(SyntaxKind::NORMALIZED_KW);
                m.complete(self, SyntaxKind::IS_NORMALIZED);
                return true;
            }
            SyntaxKind::COLON_COLON => {
                let m = self.start();
                self.bump(SyntaxKind::COLON);
                self.bump(SyntaxKind::COLON);
                m.complete(self, SyntaxKind::COLON_COLON);
                return true;
            }
            SyntaxKind::IS_DOCUMENT => {
                let m = self.start();
                self.bump(SyntaxKind::IS_KW);
                self.bump(SyntaxKind::DOCUMENT_KW);
                m.complete(self, SyntaxKind::IS_DOCUMENT);
                return true;
            }
            SyntaxKind::IS_NOT_DOCUMENT => {
                let m = self.start();
                self.bump(SyntaxKind::IS_KW);
                self.bump(SyntaxKind::NOT_KW);
                self.bump(SyntaxKind::DOCUMENT_KW);
                m.complete(self, SyntaxKind::IS_NOT_DOCUMENT);
                return true;
            }
            SyntaxKind::IS_JSON => {
                let m = self.start();
                self.bump(SyntaxKind::IS_KW);
                self.bump(SyntaxKind::JSON_KW);
                grammar::opt_json_keys_unique_clause(self);
                m.complete(self, SyntaxKind::IS_JSON);
                return true;
            }
            SyntaxKind::IS_NOT_JSON => {
                let m = self.start();
                self.bump(SyntaxKind::IS_KW);
                self.bump(SyntaxKind::NOT_KW);
                self.bump(SyntaxKind::JSON_KW);
                grammar::opt_json_keys_unique_clause(self);
                m.complete(self, SyntaxKind::IS_NOT_JSON);
                return true;
            }
            SyntaxKind::IS_NOT_JSON_OBJECT => {
                let m = self.start();
                self.bump(SyntaxKind::IS_KW);
                self.bump(SyntaxKind::NOT_KW);
                self.bump(SyntaxKind::JSON_KW);
                self.bump(SyntaxKind::OBJECT_KW);
                grammar::opt_json_keys_unique_clause(self);
                m.complete(self, SyntaxKind::IS_NOT_JSON_OBJECT);
                return true;
            }
            SyntaxKind::IS_NOT_JSON_ARRAY => {
                let m = self.start();
                self.bump(SyntaxKind::IS_KW);
                self.bump(SyntaxKind::NOT_KW);
                self.bump(SyntaxKind::JSON_KW);
                self.bump(SyntaxKind::ARRAY_KW);
                grammar::opt_json_keys_unique_clause(self);
                m.complete(self, SyntaxKind::IS_NOT_JSON_ARRAY);
                return true;
            }
            SyntaxKind::IS_NOT_JSON_VALUE => {
                let m = self.start();
                self.bump(SyntaxKind::IS_KW);
                self.bump(SyntaxKind::NOT_KW);
                self.bump(SyntaxKind::JSON_KW);
                self.bump(SyntaxKind::VALUE_KW);
                grammar::opt_json_keys_unique_clause(self);
                m.complete(self, SyntaxKind::IS_NOT_JSON_VALUE);
                return true;
            }
            SyntaxKind::IS_NOT_JSON_SCALAR => {
                let m = self.start();
                self.bump(SyntaxKind::IS_KW);
                self.bump(SyntaxKind::NOT_KW);
                self.bump(SyntaxKind::JSON_KW);
                self.bump(SyntaxKind::SCALAR_KW);
                grammar::opt_json_keys_unique_clause(self);
                m.complete(self, SyntaxKind::IS_NOT_JSON_SCALAR);
                return true;
            }
            SyntaxKind::IS_JSON_OBJECT => {
                let m = self.start();
                self.bump(SyntaxKind::IS_KW);
                self.bump(SyntaxKind::JSON_KW);
                self.bump(SyntaxKind::OBJECT_KW);
                grammar::opt_json_keys_unique_clause(self);
                m.complete(self, SyntaxKind::IS_JSON_OBJECT);
                return true;
            }
            SyntaxKind::IS_JSON_ARRAY => {
                let m = self.start();
                self.bump(SyntaxKind::IS_KW);
                self.bump(SyntaxKind::JSON_KW);
                self.bump(SyntaxKind::ARRAY_KW);
                grammar::opt_json_keys_unique_clause(self);
                m.complete(self, SyntaxKind::IS_JSON_ARRAY);
                return true;
            }
            SyntaxKind::IS_JSON_VALUE => {
                let m = self.start();
                self.bump(SyntaxKind::IS_KW);
                self.bump(SyntaxKind::JSON_KW);
                self.bump(SyntaxKind::VALUE_KW);
                grammar::opt_json_keys_unique_clause(self);
                m.complete(self, SyntaxKind::IS_JSON_VALUE);
                return true;
            }
            SyntaxKind::IS_JSON_SCALAR => {
                let m = self.start();
                self.bump(SyntaxKind::IS_KW);
                self.bump(SyntaxKind::JSON_KW);
                self.bump(SyntaxKind::SCALAR_KW);
                grammar::opt_json_keys_unique_clause(self);
                m.complete(self, SyntaxKind::IS_JSON_SCALAR);
                return true;
            }
            SyntaxKind::NOT_SIMILAR_TO => {
                let m = self.start();
                self.bump(SyntaxKind::NOT_KW);
                self.bump(SyntaxKind::SIMILAR_KW);
                self.bump(SyntaxKind::TO_KW);
                m.complete(self, SyntaxKind::NOT_SIMILAR_TO);
                return true;
            }
            SyntaxKind::IS_NOT_DISTINCT_FROM => {
                let m = self.start();
                self.bump(SyntaxKind::IS_KW);
                self.bump(SyntaxKind::NOT_KW);
                self.bump(SyntaxKind::DISTINCT_KW);
                self.bump(SyntaxKind::FROM_KW);
                m.complete(self, SyntaxKind::IS_NOT_DISTINCT_FROM);
                return true;
            }
            SyntaxKind::OPERATOR_CALL => {
                let m = self.start();
                self.bump(SyntaxKind::OPERATOR_KW);
                self.bump(SyntaxKind::L_PAREN);

                // e.g. `+`, `pg_catalog.+`, `db.pg_catalog.+`
                grammar::qual_op(self);

                self.expect(SyntaxKind::R_PAREN);
                m.complete(self, SyntaxKind::OPERATOR_CALL);
                return true;
            }
            SyntaxKind::IS_DISTINCT_FROM => {
                let m = self.start();
                self.bump(SyntaxKind::IS_KW);
                self.bump(SyntaxKind::DISTINCT_KW);
                self.bump(SyntaxKind::FROM_KW);
                m.complete(self, SyntaxKind::IS_DISTINCT_FROM);
                return true;
            }
            SyntaxKind::NOT_LIKE => {
                let m = self.start();
                self.bump(SyntaxKind::NOT_KW);
                self.bump(SyntaxKind::LIKE_KW);
                m.complete(self, SyntaxKind::NOT_LIKE);
                return true;
            }
            SyntaxKind::NOT_ILIKE => {
                let m = self.start();
                self.bump(SyntaxKind::NOT_KW);
                self.bump(SyntaxKind::ILIKE_KW);
                m.complete(self, SyntaxKind::NOT_ILIKE);
                return true;
            }
            SyntaxKind::NOT_IN => {
                let m = self.start();
                self.bump(SyntaxKind::NOT_KW);
                self.bump(SyntaxKind::IN_KW);
                m.complete(self, SyntaxKind::NOT_IN);
                return true;
            }
            SyntaxKind::IS_NOT => {
                let m = self.start();
                self.bump(SyntaxKind::IS_KW);
                self.bump(SyntaxKind::NOT_KW);
                m.complete(self, SyntaxKind::IS_NOT);
                return true;
            }
            SyntaxKind::CUSTOM_OP => {
                let m = self.start();
                for _ in 0..self.op_len() {
                    self.bump_any();
                }
                m.complete(self, SyntaxKind::CUSTOM_OP);
                return true;
            }
            _ => 1,
        };
        self.do_bump(kind, n_raw_tokens);
        true
    }

    fn at_composite2(
        &self,
        n: usize,
        k1: SyntaxKind,
        k2: SyntaxKind,
        trivia: TriviaBetween,
    ) -> bool {
        let tokens_match = self.kind_at(self.pos + n) == k1 && self.kind_at(self.pos + n + 1) == k2;
        // We need to do this so we can say that:
        // 1 > > 2, is not the same as 1 >> 2
        match trivia {
            TriviaBetween::Allowed => tokens_match,
            TriviaBetween::NotAllowed => {
                return tokens_match
                    && self.is_joint_at(self.pos + n)
                    && self.next_not_joined_op_at(n, n + 1);
            }
        }
    }

    fn at_composite3(&self, n: usize, k1: SyntaxKind, k2: SyntaxKind, k3: SyntaxKind) -> bool {
        self.kind_at(self.pos + n) == k1
            && self.kind_at(self.pos + n + 1) == k2
            && self.kind_at(self.pos + n + 2) == k3
    }

    fn at_composite4(
        &self,
        n: usize,
        k1: SyntaxKind,
        k2: SyntaxKind,
        k3: SyntaxKind,
        k4: SyntaxKind,
    ) -> bool {
        self.kind_at(self.pos + n) == k1
            && self.kind_at(self.pos + n + 1) == k2
            && self.kind_at(self.pos + n + 2) == k3
            && self.kind_at(self.pos + n + 3) == k4
    }

    fn next_not_joined_op(&self) -> bool {
        self.next_not_joined_op_at(0, 0)
    }

    fn next_not_joined_op_at(&self, start: usize, n: usize) -> bool {
        if !self.nth_at_ts(start, OPERATOR_FIRST) {
            return true;
        }
        // next isn't an operator so we know we're not joined to it
        if !self.nth_at_ts(n + 1, OPERATOR_FIRST) {
            return true;
        }
        // current kind isn't joined
        if !self.is_joint_at(self.pos + n) {
            return true;
        }
        self.op_len_at(start) == n + 1 - start
    }

    fn op_len(&self) -> usize {
        self.op_len_at(0)
    }

    fn op_len_at(&self, start: usize) -> usize {
        if !self.nth_at_ts(start, OPERATOR_FIRST) {
            return 0;
        }

        let mut len = 1;
        let mut has_special = self.nth_at_ts(start, SPECIAL_OP_CHARS);
        while self.is_joint_at(self.pos + start + len - 1)
            && self.nth_at_ts(start + len, OPERATOR_FIRST)
        {
            has_special |= self.nth_at_ts(start + len, SPECIAL_OP_CHARS);
            len += 1;
        }

        // PostgreSQL skips trailing signs from ops if they don't contain a
        // special char.
        // This means `2*-3` parses as `2 * -3`.
        if !has_special {
            while len > 1 && self.nth_at_ts(start + len - 1, OPERATOR_SIGN) {
                len -= 1;
            }
        }

        len
    }

    /// Checks if the current token is in `kinds`.
    pub(crate) fn at_ts(&self, kinds: TokenSet) -> bool {
        kinds.contains(self.current())
    }

    /// Starts a new node in the syntax tree. All nodes and tokens
    /// consumed between the `start` and the corresponding `Marker::complete`
    /// belong to the same node.
    pub(crate) fn start(&mut self) -> Marker {
        let pos = u32::try_from(self.events.len()).unwrap();
        self.push_event(Event::TOMBSTONE);
        Marker::new(pos)
    }

    /// Consume the next token. Panics if the parser isn't currently at `kind`.
    pub(crate) fn bump(&mut self, kind: SyntaxKind) {
        assert!(self.eat(kind));
    }

    /// Advances the parser by one token
    pub(crate) fn bump_any(&mut self) {
        let kind = self.nth(0);
        if kind == SyntaxKind::EOF {
            return;
        }
        self.do_bump(kind, 1);
    }

    /// Advances the parser by one token, remapping its kind.
    /// This is useful to create contextual keywords from
    /// identifiers.
    pub(crate) fn bump_remap(&mut self, kind: SyntaxKind) {
        if self.nth(0) == SyntaxKind::EOF {
            // FIXME: panic!?
            return;
        }
        self.do_bump(kind, 1);
    }

    /// Checks if the current token is contextual keyword `kw`.
    pub(crate) fn at_contextual_kw(&self, kw: SyntaxKind) -> bool {
        self.contextual_kind_at(self.pos) == kw
    }

    /// Checks if the nth token is contextual keyword `kw`.
    pub(crate) fn nth_at_contextual_kw(&self, n: usize, kw: SyntaxKind) -> bool {
        self.contextual_kind_at(self.pos + n) == kw
    }

    /// Consume the next token if it is `kind` or emit an error
    /// otherwise.
    pub(crate) fn expect(&mut self, kind: SyntaxKind) -> bool {
        if self.eat(kind) {
            return true;
        }
        self.error(ParseError::ExpectedKind(kind));
        false
    }

    /// Create an error node and consume the next token.
    pub(crate) fn err_and_bump(&mut self, message: impl Into<ParseError>) {
        self.err_recover(message, TokenSet::EMPTY);
    }

    /// Create an error node and consume the next token.
    pub(crate) fn err_recover(&mut self, message: impl Into<ParseError>, recovery: TokenSet) {
        // TODO: maybe we actually want this?
        // if matches!(self.current(), SyntaxKind::L_PAREN | SyntaxKind::R_PAREN) {
        //     self.error(message);
        //     return;
        // }

        if self.at_ts(recovery) {
            self.error(message);
            return;
        }

        let m = self.start();
        self.error(message);
        self.bump_any();
        m.complete(self, SyntaxKind::ERROR);
    }

    fn do_bump(&mut self, kind: SyntaxKind, n_raw_tokens: u8) {
        self.pos += n_raw_tokens as usize;
        self.current_kind = self.inp.kind(self.pos);
        self.steps_left.set(PARSER_STEP_LIMIT);
        self.push_event(Event::token(kind, n_raw_tokens));
    }

    fn push_event(&mut self, event: Event) {
        self.events.push(event);
    }

    /// Emit error with the `message`
    /// FIXME: this should be much more fancy and support
    /// structured errors with spans and notes, like rustc
    /// does.
    pub(crate) fn error(&mut self, message: impl Into<ParseError>) {
        let index = u32::try_from(self.errors.len()).expect("too many parse errors");
        self.errors.push(message.into());
        self.push_event(Event::error(index));
    }

    /// Checks if the current token is `kind`.
    #[must_use]
    #[inline]
    pub(crate) fn at(&self, kind: SyntaxKind) -> bool {
        self.nth_at(0, kind)
    }

    /// Checks if the nth token is in `kinds`.
    #[must_use]
    pub(crate) fn nth_at_ts(&self, n: usize, kinds: TokenSet) -> bool {
        kinds.contains(self.nth(n))
    }

    /// Checks if the nth token is a contextual keyword in `kinds`.
    #[must_use]
    pub(crate) fn nth_at_contextual_ts(&self, n: usize, kinds: TokenSet) -> bool {
        kinds.contains(self.nth_contextual_kind(n))
    }

    /// The contextual keyword kind of the nth token.
    #[must_use]
    pub(crate) fn nth_contextual_kind(&self, n: usize) -> SyntaxKind {
        self.contextual_kind_at(self.pos + n)
    }

    #[must_use]
    #[inline]
    pub(crate) fn nth_at(&self, n: usize, kind: SyntaxKind) -> bool {
        if kind >= SyntaxKind::ABORT_KW && kind <= SyntaxKind::WHITESPACE {
            return self.kind_at(self.pos + n) == kind;
        }
        match kind {
            // =>
            SyntaxKind::FAT_ARROW => self.at_composite2(
                n,
                SyntaxKind::EQ,
                SyntaxKind::R_ANGLE,
                TriviaBetween::NotAllowed,
            ),
            // :=
            SyntaxKind::COLON_EQ => self.at_composite2(
                n,
                SyntaxKind::COLON,
                SyntaxKind::EQ,
                TriviaBetween::NotAllowed,
            ),
            // ::
            SyntaxKind::COLON_COLON => self.at_composite2(
                n,
                SyntaxKind::COLON,
                SyntaxKind::COLON,
                TriviaBetween::NotAllowed,
            ),
            // !=
            SyntaxKind::NEQ => self.at_composite2(
                n,
                SyntaxKind::BANG,
                SyntaxKind::EQ,
                TriviaBetween::NotAllowed,
            ),
            // <>
            SyntaxKind::NEQB => self.at_composite2(
                n,
                SyntaxKind::L_ANGLE,
                SyntaxKind::R_ANGLE,
                TriviaBetween::NotAllowed,
            ),
            // is not
            SyntaxKind::IS_NOT => self.at_composite2(
                n,
                SyntaxKind::IS_KW,
                SyntaxKind::NOT_KW,
                TriviaBetween::Allowed,
            ),
            // not like
            SyntaxKind::NOT_LIKE => self.at_composite2(
                n,
                SyntaxKind::NOT_KW,
                SyntaxKind::LIKE_KW,
                TriviaBetween::Allowed,
            ),
            // not ilike
            SyntaxKind::NOT_ILIKE => self.at_composite2(
                n,
                SyntaxKind::NOT_KW,
                SyntaxKind::ILIKE_KW,
                TriviaBetween::Allowed,
            ),
            // not in
            SyntaxKind::NOT_IN => self.at_composite2(
                n,
                SyntaxKind::NOT_KW,
                SyntaxKind::IN_KW,
                TriviaBetween::Allowed,
            ),
            // at time zone
            SyntaxKind::AT_TIME_ZONE => self.at_composite3(
                n,
                SyntaxKind::AT_KW,
                SyntaxKind::TIME_KW,
                SyntaxKind::ZONE_KW,
            ),
            // at local
            SyntaxKind::AT_LOCAL => self.at_composite2(
                n,
                SyntaxKind::AT_KW,
                SyntaxKind::LOCAL_KW,
                TriviaBetween::Allowed,
            ),
            // is distinct from
            SyntaxKind::IS_DISTINCT_FROM => self.at_composite3(
                n,
                SyntaxKind::IS_KW,
                SyntaxKind::DISTINCT_KW,
                SyntaxKind::FROM_KW,
            ),
            // is not distinct from
            SyntaxKind::IS_NOT_DISTINCT_FROM => self.at_composite4(
                n,
                SyntaxKind::IS_KW,
                SyntaxKind::NOT_KW,
                SyntaxKind::DISTINCT_KW,
                SyntaxKind::FROM_KW,
            ),
            // is normalized
            SyntaxKind::IS_NORMALIZED => {
                if self.at(SyntaxKind::IS_KW) {
                    if matches!(
                        self.nth(1),
                        SyntaxKind::NFC_KW
                            | SyntaxKind::NFD_KW
                            | SyntaxKind::NFKC_KW
                            | SyntaxKind::NFKD_KW
                    ) {
                        if self.nth_at(2, SyntaxKind::NORMALIZED_KW) {
                            return true;
                        }
                    } else {
                        if self.nth_at(1, SyntaxKind::NORMALIZED_KW) {
                            return true;
                        }
                    }
                }
                return false;
            }
            // is not normalized
            SyntaxKind::IS_NOT_NORMALIZED => {
                if self.at(SyntaxKind::IS_KW) && self.nth_at(1, SyntaxKind::NOT_KW) {
                    if matches!(
                        self.nth(2),
                        SyntaxKind::NFC_KW
                            | SyntaxKind::NFD_KW
                            | SyntaxKind::NFKC_KW
                            | SyntaxKind::NFKD_KW
                    ) {
                        if self.nth_at(3, SyntaxKind::NORMALIZED_KW) {
                            return true;
                        }
                    } else if self.nth_at(2, SyntaxKind::NORMALIZED_KW) {
                        return true;
                    }
                }
                return false;
            }
            SyntaxKind::NOT_SIMILAR_TO => self.at_composite3(
                n,
                SyntaxKind::NOT_KW,
                SyntaxKind::SIMILAR_KW,
                SyntaxKind::TO_KW,
            ),
            // similar to
            SyntaxKind::SIMILAR_TO => self.at_composite2(
                n,
                SyntaxKind::SIMILAR_KW,
                SyntaxKind::TO_KW,
                TriviaBetween::Allowed,
            ),
            // https://www.postgresql.org/docs/17/sql-expressions.html#SQL-EXPRESSIONS-OPERATOR-CALLS
            // TODO: is this right?
            SyntaxKind::OPERATOR_CALL => self.at_composite2(
                n,
                SyntaxKind::OPERATOR_KW,
                SyntaxKind::L_PAREN,
                TriviaBetween::Allowed,
            ),
            // is document
            SyntaxKind::IS_DOCUMENT => self.at_composite2(
                n,
                SyntaxKind::IS_KW,
                SyntaxKind::DOCUMENT_KW,
                TriviaBetween::Allowed,
            ),
            // is not document
            SyntaxKind::IS_NOT_DOCUMENT => self.at_composite3(
                n,
                SyntaxKind::IS_KW,
                SyntaxKind::NOT_KW,
                SyntaxKind::DOCUMENT_KW,
            ),
            // is json
            SyntaxKind::IS_JSON => self.at_composite2(
                n,
                SyntaxKind::IS_KW,
                SyntaxKind::JSON_KW,
                TriviaBetween::Allowed,
            ),
            // is not json
            SyntaxKind::IS_NOT_JSON => self.at_composite3(
                n,
                SyntaxKind::IS_KW,
                SyntaxKind::NOT_KW,
                SyntaxKind::JSON_KW,
            ),
            // is not json object
            SyntaxKind::IS_NOT_JSON_OBJECT => self.at_composite4(
                n,
                SyntaxKind::IS_KW,
                SyntaxKind::NOT_KW,
                SyntaxKind::JSON_KW,
                SyntaxKind::OBJECT_KW,
            ),
            // is not json array
            SyntaxKind::IS_NOT_JSON_ARRAY => self.at_composite4(
                n,
                SyntaxKind::IS_KW,
                SyntaxKind::NOT_KW,
                SyntaxKind::JSON_KW,
                SyntaxKind::ARRAY_KW,
            ),
            // is not json value
            SyntaxKind::IS_NOT_JSON_VALUE => self.at_composite4(
                n,
                SyntaxKind::IS_KW,
                SyntaxKind::NOT_KW,
                SyntaxKind::JSON_KW,
                SyntaxKind::VALUE_KW,
            ),
            // is not json scalar
            SyntaxKind::IS_NOT_JSON_SCALAR => self.at_composite4(
                n,
                SyntaxKind::IS_KW,
                SyntaxKind::NOT_KW,
                SyntaxKind::JSON_KW,
                SyntaxKind::SCALAR_KW,
            ),
            // is json object
            SyntaxKind::IS_JSON_OBJECT => self.at_composite3(
                n,
                SyntaxKind::IS_KW,
                SyntaxKind::JSON_KW,
                SyntaxKind::OBJECT_KW,
            ),
            // is json array
            SyntaxKind::IS_JSON_ARRAY => self.at_composite3(
                n,
                SyntaxKind::IS_KW,
                SyntaxKind::JSON_KW,
                SyntaxKind::ARRAY_KW,
            ),
            // is json value
            SyntaxKind::IS_JSON_VALUE => self.at_composite3(
                n,
                SyntaxKind::IS_KW,
                SyntaxKind::JSON_KW,
                SyntaxKind::VALUE_KW,
            ),
            // is json scalar
            SyntaxKind::IS_JSON_SCALAR => self.at_composite3(
                n,
                SyntaxKind::IS_KW,
                SyntaxKind::JSON_KW,
                SyntaxKind::SCALAR_KW,
            ),
            // <=
            SyntaxKind::LTEQ => self.at_composite2(
                n,
                SyntaxKind::L_ANGLE,
                SyntaxKind::EQ,
                TriviaBetween::NotAllowed,
            ),
            // <=
            SyntaxKind::GTEQ => self.at_composite2(
                n,
                SyntaxKind::R_ANGLE,
                SyntaxKind::EQ,
                TriviaBetween::NotAllowed,
            ),
            // << used for PL/pgSQL
            SyntaxKind::LESS_LESS => self.at_composite2(
                n,
                SyntaxKind::L_ANGLE,
                SyntaxKind::L_ANGLE,
                TriviaBetween::NotAllowed,
            ),
            // >>
            SyntaxKind::GREATER_GREATER => self.at_composite2(
                n,
                SyntaxKind::R_ANGLE,
                SyntaxKind::R_ANGLE,
                TriviaBetween::NotAllowed,
            ),
            SyntaxKind::CUSTOM_OP => {
                // TODO: is this right?
                if self.at_ts(OPERATOR_FIRST) {
                    return true;
                }
                return false;
            }
            // TODO: we probably shouldn't be using a _ for this but be explicit for each type?
            _ => self.kind_at(self.pos + n) == kind,
        }
    }

    /// Returns the kind of the current token.
    /// If parser has already reached the end of input,
    /// the special `EOF` kind is returned.
    #[must_use]
    pub(crate) fn current(&self) -> SyntaxKind {
        self.nth(0)
    }

    /// Lookahead operation: returns the kind of the next nth
    /// token.
    #[must_use]
    fn nth(&self, n: usize) -> SyntaxKind {
        let steps_left = self.steps_left.get();
        assert!(steps_left != 0, "the parser seems stuck");
        self.steps_left.set(steps_left - 1);

        self.kind_at(self.pos + n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_token_kinds_support_current_and_lookahead_checks() {
        let kinds = (SyntaxKind::ABORT_KW as u16)..=(SyntaxKind::WHITESPACE as u16);
        let mut input = Input::with_capacity(kinds.len());
        for kind in kinds.clone() {
            input.push(kind.into());
        }
        let mut parser = Parser::new(&input);
        for kind in kinds {
            let expected = SyntaxKind::from(kind);
            assert!(parser.nth_at(0, expected));
            assert!(!parser.nth_at(1, expected));
            let next = if kind < SyntaxKind::WHITESPACE as u16 {
                SyntaxKind::from(kind + 1)
            } else {
                SyntaxKind::EOF
            };
            assert!(parser.nth_at(1, next));
            parser.bump_any();
        }
        assert!(parser.nth_at(0, SyntaxKind::EOF));
    }

    #[test]
    fn cached_kind_tracks_composite_token_consumption() {
        let lexed = LexedStr::new("select a::b + 1;");
        let input = lexed.to_input();
        let mut parser = Parser::new(&input);
        parser.bump(SyntaxKind::SELECT_KW);
        assert_eq!(parser.current(), SyntaxKind::IDENT);
        parser.bump(SyntaxKind::IDENT);
        assert_eq!(parser.current(), SyntaxKind::COLON);
        assert!(!parser.eat(SyntaxKind::MINUS));
        assert_eq!(parser.current(), SyntaxKind::COLON);
        parser.bump(SyntaxKind::COLON_COLON);
        assert_eq!(parser.current(), SyntaxKind::IDENT);
        parser.bump(SyntaxKind::IDENT);
        assert_eq!(parser.current(), SyntaxKind::PLUS);
        parser.bump(SyntaxKind::PLUS);
        assert_eq!(parser.current(), SyntaxKind::INT_NUMBER);
        parser.bump_any();
        assert_eq!(parser.current(), SyntaxKind::SEMICOLON);
        parser.bump(SyntaxKind::SEMICOLON);
        assert_eq!(parser.current(), SyntaxKind::EOF);
        parser.bump_any();
        assert_eq!(parser.current(), SyntaxKind::EOF);
    }

    #[test]
    fn nested_input_limits_restore_token_metadata() {
        let lexed = LexedStr::new("loop+1");
        let input = lexed.to_input();
        let mut parser = Parser::new(&input);
        assert_eq!(parser.contextual_kind_at(0), SyntaxKind::LOOP_KW);
        assert!(parser.is_joint_at(0));
        assert!(parser.is_joint_at(1));
        parser.with_limit(2, |parser| {
            assert_eq!(parser.kind_at(2), SyntaxKind::EOF);
            assert_eq!(parser.contextual_kind_at(2), SyntaxKind::EOF);
            assert!(parser.is_joint_at(0));
            assert!(!parser.is_joint_at(1));
            parser.with_limit(1, |parser| {
                assert_eq!(parser.kind_at(0), SyntaxKind::IDENT);
                assert_eq!(parser.contextual_kind_at(0), SyntaxKind::LOOP_KW);
                assert_eq!(parser.kind_at(1), SyntaxKind::EOF);
                assert!(!parser.is_joint_at(0));
                parser.with_limit(3, |parser| {
                    assert_eq!(parser.kind_at(1), SyntaxKind::EOF);
                });
            });
            assert_eq!(parser.kind_at(1), SyntaxKind::PLUS);
            assert!(parser.is_joint_at(0));
            assert!(!parser.is_joint_at(1));
        });
        assert_eq!(parser.kind_at(2), SyntaxKind::INT_NUMBER);
        assert!(parser.is_joint_at(1));
        parser.bump_any();
        parser.with_limit(1, |parser| {
            assert_eq!(parser.kind_at(1), SyntaxKind::PLUS);
            assert_eq!(parser.kind_at(2), SyntaxKind::EOF);
            assert!(!parser.is_joint_at(1));
        });
        parser.with_limit(0, |parser| {
            assert_eq!(parser.current(), SyntaxKind::EOF);
        });
        assert_eq!(parser.current(), SyntaxKind::PLUS);
        assert_eq!(parser.kind_at(2), SyntaxKind::INT_NUMBER);
    }
}
