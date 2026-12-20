use std::borrow::Cow;

use smallvec::SmallVec;
use text_size::{TextRange, TextSize};

use crate::parser::{Event, NodeKind, NodeKind::*};
use crate::range::{Range, RangeBound, RangeEvent, RangeEvents, RangeInputError};
use crate::token::TokenKind::*;
use crate::token::{Token, tokenize};
use crate::token_set::TokenSet;

const DECODED: TokenSet =
    TokenSet::new(&[QUOTED, UNTERMINATED_QUOTED, ESCAPE, UNTERMINATED_ESCAPE]);
const UNTERMINATED: TokenSet = TokenSet::new(&[UNTERMINATED_QUOTED, UNTERMINATED_ESCAPE]);

struct Frame<'a> {
    kind: NodeKind,
    first: usize,
    lower: Option<RangeBound<'a>>,
    upper: Option<RangeBound<'a>>,
}

pub(crate) fn build<'a>(text: &'a str, tokens: &[Token], events: &[Event]) -> RangeEvents<'a> {
    let ranges = events
        .iter()
        .filter(|event| matches!(event, Event::Start(RANGE | EMPTY_RANGE)))
        .count();
    let mut out = RangeEvents::with_capacity(ranges);
    let mut stack: SmallVec<[Frame<'a>; 4]> = SmallVec::new();
    let mut pos = 0;
    for event in events {
        match *event {
            Event::Tombstone => {}
            Event::Start(kind) => stack.push(Frame {
                kind,
                first: pos,
                lower: None,
                upper: None,
            }),
            Event::Token => pos += 1,
            Event::Error(kind) => out.push(RangeEvent::Error(RangeInputError {
                kind,
                range: tokens.get(pos).map(|token| token.range),
            })),
            Event::Finish => {
                let frame = stack.pop().expect("`Finish` without a matching `Start`");
                let nodes = &tokens[frame.first..pos];
                match frame.kind {
                    ERROR(kind) => out.push(RangeEvent::Error(RangeInputError {
                        kind,
                        range: span(nodes),
                    })),
                    EMPTY_RANGE => out.push(RangeEvent::Range(Range::Empty)),
                    LOWER_BOUND | UPPER_BOUND => {
                        let bound = range_bound(text, tokens, frame.first, pos);
                        if let Some(parent) = stack.last_mut()
                            && parent.kind == RANGE
                        {
                            if frame.kind == LOWER_BOUND {
                                parent.lower = bound;
                            } else {
                                parent.upper = bound;
                            }
                        }
                    }
                    RANGE => {
                        let (Some(first), Some(last)) = (nodes.first(), nodes.last()) else {
                            continue;
                        };
                        let mut lower = frame.lower;
                        let mut upper = frame.upper;
                        if let Some(lower) = &mut lower {
                            lower.inclusive = first.kind == L_BRACK;
                        }
                        if let Some(upper) = &mut upper {
                            upper.inclusive = last.kind == R_BRACK;
                        }
                        out.push(RangeEvent::Range(Range::Bounds {
                            range: first.range.cover(last.range),
                            lower,
                            upper,
                        }));
                    }
                }
            }
        }
    }
    debug_assert!(stack.is_empty(), "`Start` without a matching `Finish`");
    out
}

fn span(tokens: &[Token]) -> Option<TextRange> {
    Some(tokens.first()?.range.cover(tokens.last()?.range))
}

fn range_bound<'a>(
    text: &'a str,
    tokens: &[Token],
    first: usize,
    end: usize,
) -> Option<RangeBound<'a>> {
    let start = match first.checked_sub(1) {
        Some(prev) => tokens[prev].range.end(),
        None => tokens.first()?.range.start(),
    };
    let end = tokens
        .get(end)
        .map_or(TextSize::of(text), |token| token.range.start());
    let range = TextRange::new(start, end);
    let raw = &text[range];
    if raw.is_empty() {
        return None;
    }
    let mut decoded = false;
    for token in tokenize(raw) {
        if UNTERMINATED.contains(token.kind) {
            return None;
        }
        decoded |= DECODED.contains(token.kind);
    }
    let text = if decoded {
        let mut out = String::with_capacity(raw.len());
        for token in tokenize(raw) {
            token.push_decoded(raw, &mut out);
        }
        Cow::Owned(out)
    } else {
        Cow::Borrowed(raw)
    };
    Some(RangeBound {
        text,
        range,
        inclusive: false,
    })
}
