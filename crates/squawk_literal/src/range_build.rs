use smallvec::SmallVec;
use text_size::{TextRange, TextSize};

use crate::input_error::InputError;
use crate::parser::{Event, NodeKind, NodeKind::*, span};
use crate::range::{Range, RangeBound, RangeEvent, RangeEvents};
use crate::token::Token;
use crate::token::TokenKind::*;
use crate::value::Value;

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
            Event::Error(kind) => out.push(RangeEvent::Error(InputError {
                kind,
                range: tokens.get(pos).map(|token| token.range),
            })),
            Event::Finish => {
                let frame = stack.pop().expect("`Finish` without a matching `Start`");
                let nodes = &tokens[frame.first..pos];
                match frame.kind {
                    ERROR(kind) => out.push(RangeEvent::Error(InputError {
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
                    ARRAY | UNCLOSED_ARRAY | DIMENSION | BAD_DIMENSION | DIM_LOWER | DIM_UPPER
                    | ELEMENT | BAD_ELEMENT => {}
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
    let stop = tokens
        .get(end)
        .map_or(TextSize::of(text), |token| token.range.start());
    if start == stop {
        return None;
    }
    Some(RangeBound {
        value: Value::new(text, TextRange::new(start, stop), &tokens[first..end])?,
        inclusive: false,
    })
}
