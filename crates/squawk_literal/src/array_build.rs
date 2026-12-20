use smallvec::SmallVec;

use crate::array::{ArrayEvent, ArrayEvents};
use crate::array_shape::{MAX_DIMENSIONS, Shape};
use crate::input_error::{InputError, InputErrorKind};
use crate::parser::{Event, NodeKind, NodeKind::*, span};
use crate::token::Token;
use crate::value::Value;

struct Frame {
    kind: NodeKind,
    first: usize,
}

#[derive(Default)]
struct Dimension {
    lower: Option<i32>,
    upper: Option<i32>,
}

pub(crate) fn build<'a>(text: &'a str, tokens: &[Token], events: &[Event]) -> ArrayEvents<'a> {
    let mut syntax_ok = true;
    let mut elements = 0;
    for event in events {
        if matches!(event, Event::Start(ELEMENT)) {
            elements += 1;
        } else if matches!(
            event,
            Event::Error(_) | Event::Start(ERROR(_) | BAD_DIMENSION | BAD_ELEMENT)
        ) {
            syntax_ok = false;
        }
    }
    let mut out = ArrayEvents::with_capacity(elements);
    let mut shape: Option<Shape> = None;
    let mut sizes: SmallVec<[i64; MAX_DIMENSIONS]> = SmallVec::new();
    let mut sizes_ok = true;
    let mut dimension_count = 0;
    let mut dimension = Dimension::default();
    let mut stack: SmallVec<[Frame; 8]> = SmallVec::new();
    let mut pos = 0;
    for event in events {
        match *event {
            Event::Tombstone => {}
            Event::Start(kind) => {
                if matches!(kind, ARRAY | UNCLOSED_ARRAY) {
                    let shape =
                        shape.get_or_insert_with(|| Shape::new(syntax_ok && sizes_ok, &sizes));
                    let error = tokens
                        .get(pos)
                        .and_then(|token| shape.level_start(token.range));
                    out.extend(error.map(ArrayEvent::Error));
                }
                stack.push(Frame { kind, first: pos });
            }
            Event::Token => pos += 1,
            Event::Error(kind) => out.push(ArrayEvent::Error(InputError {
                kind,
                range: tokens.get(pos).map(|token| token.range),
            })),
            Event::Finish => {
                let Frame { kind, first } =
                    stack.pop().expect("`Finish` without a matching `Start`");
                let nodes = &tokens[first..pos];
                let Some(range) = span(nodes) else {
                    continue;
                };
                match kind {
                    ERROR(kind) => out.push(ArrayEvent::Error(InputError {
                        kind,
                        range: Some(range),
                    })),
                    DIM_LOWER | DIM_UPPER => {
                        let Some(value) = dimension_bound(&text[range]) else {
                            sizes_ok = false;
                            out.push(ArrayEvent::Error(InputError {
                                kind: InputErrorKind::ArrayBoundOutOfRange,
                                range: Some(range),
                            }));
                            continue;
                        };
                        if kind == DIM_LOWER {
                            dimension.lower = Some(value);
                        } else {
                            dimension.upper = Some(value);
                        }
                    }
                    DIMENSION | BAD_DIMENSION => {
                        dimension_count += 1;
                        let current = std::mem::take(&mut dimension);
                        if dimension_count > MAX_DIMENSIONS {
                            sizes_ok = false;
                            if dimension_count == MAX_DIMENSIONS + 1 {
                                out.push(ArrayEvent::Error(InputError {
                                    kind: InputErrorKind::ArrayTooManyDimensions,
                                    range: Some(range),
                                }));
                            }
                            continue;
                        }
                        if kind == BAD_DIMENSION {
                            sizes_ok = false;
                            continue;
                        }
                        let Some(upper) = current.upper else {
                            sizes_ok = false;
                            continue;
                        };
                        match dimension_size(current.lower.unwrap_or(1), upper) {
                            Ok(size) => sizes.push(size),
                            Err(kind) => {
                                sizes_ok = false;
                                out.push(ArrayEvent::Error(InputError {
                                    kind,
                                    range: Some(range),
                                }));
                            }
                        }
                    }
                    ELEMENT => {
                        let error = shape.as_mut().and_then(|shape| shape.element(range));
                        out.extend(error.map(ArrayEvent::Error));
                        if let Some(value) = Value::new(text, range, nodes)
                            && !is_null(&value)
                        {
                            out.push(ArrayEvent::Element(value));
                        }
                    }
                    BAD_ELEMENT => {
                        let error = shape.as_mut().and_then(|shape| shape.element(range));
                        out.extend(error.map(ArrayEvent::Error));
                    }
                    ARRAY => {
                        let error = shape.as_mut().and_then(|shape| shape.level_end(range));
                        out.extend(error.map(ArrayEvent::Error));
                    }
                    UNCLOSED_ARRAY => {
                        if let Some(shape) = &mut shape {
                            shape.checking = false;
                        }
                        if stack.is_empty() {
                            out.push(ArrayEvent::Error(InputError {
                                kind: InputErrorKind::ArrayUnexpectedEnd,
                                range: None,
                            }));
                        }
                    }
                    RANGE | LOWER_BOUND | UPPER_BOUND | EMPTY_RANGE => {}
                }
            }
        }
    }
    debug_assert!(stack.is_empty(), "`Start` without a matching `Finish`");
    out
}

fn dimension_bound(text: &str) -> Option<i32> {
    text.strip_prefix('+').unwrap_or(text).parse().ok()
}

fn dimension_size(lower: i32, upper: i32) -> Result<i64, InputErrorKind> {
    if upper < lower {
        return Err(InputErrorKind::ArrayUpperBelowLower);
    }
    if upper == i32::MAX {
        return Err(InputErrorKind::ArrayUpperTooLarge);
    }
    let size = i64::from(upper) - i64::from(lower) + 1;
    if size > i64::from(i32::MAX) {
        return Err(InputErrorKind::ArraySizeTooLarge);
    }
    Ok(size)
}

fn is_null(value: &Value<'_>) -> bool {
    !value.decoded && value.text().eq_ignore_ascii_case("null")
}
