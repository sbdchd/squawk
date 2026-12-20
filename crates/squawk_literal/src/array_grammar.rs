use crate::input_error::InputErrorKind;
use crate::parser::{Marker, NodeKind::*, Parser, junk};
use crate::token::TokenKind::{self, *};
use crate::token_set::TokenSet;

const CURLIES: TokenSet = TokenSet::new(&[L_CURLY, R_CURLY]);
const QUOTE: TokenSet = TokenSet::new(&[QUOTED, UNTERMINATED_QUOTED]);
const DIMENSION_RECOVERY: TokenSet = TokenSet::new(&[R_BRACK, EQ, L_CURLY]);

pub(crate) fn array_literal(p: &mut Parser<'_>, delim: TokenKind) {
    if p.at(L_BRACK) {
        if !dimensions(p) {
            return;
        }
    } else if !p.at(L_CURLY) {
        p.error(InputErrorKind::ArrayMissingStart);
        return;
    }
    sub_array(p, delim);
    junk(p, InputErrorKind::ArrayJunkAfterEnd);
}

fn dimensions(p: &mut Parser<'_>) -> bool {
    while p.at(L_BRACK) {
        dimension(p);
    }
    if !p.eat(EQ) {
        p.error(InputErrorKind::ArrayMissingEquals);
        return p.at(L_CURLY);
    }
    if !p.at(L_CURLY) {
        p.error(InputErrorKind::ArrayContentsMissingStart);
        return false;
    }
    true
}

// see: https://github.com/postgres/postgres/blob/892cfb4cbfe0e37cc492f0e750e80cfa6394d26d/src/backend/utils/adt/arrayfuncs.c#L401
fn dimension(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump(L_BRACK);
    if !at_joined(p, INT) {
        p.error(InputErrorKind::ArrayDimensionMissing);
        bad_dimension(p, m);
        return;
    }
    if !dimension_bounds(p) {
        bad_dimension(p, m);
        return;
    }
    if !at_joined(p, R_BRACK) {
        p.error(InputErrorKind::ArrayDimensionMissingRBracket);
        bad_dimension(p, m);
        return;
    }
    p.bump(R_BRACK);
    m.complete(p, DIMENSION);
}

fn dimension_bounds(p: &mut Parser<'_>) -> bool {
    let m = p.start();
    p.bump(INT);
    if !at_joined(p, COLON) {
        m.complete(p, DIM_UPPER);
        return true;
    }
    m.complete(p, DIM_LOWER);
    p.bump(COLON);
    if !at_joined(p, INT) {
        p.error(InputErrorKind::ArrayDimensionMissingValue);
        return false;
    }
    let m = p.start();
    p.bump(INT);
    m.complete(p, DIM_UPPER);
    true
}

fn bad_dimension(p: &mut Parser<'_>, m: Marker) {
    while !p.at(EOF) && !p.at_ts(DIMENSION_RECOVERY) {
        p.bump_any();
    }
    p.eat(R_BRACK);
    m.complete(p, BAD_DIMENSION);
}

fn at_joined(p: &Parser<'_>, kind: TokenKind) -> bool {
    p.at(kind) && p.joined()
}

// see: https://github.com/postgres/postgres/blob/892cfb4cbfe0e37cc492f0e750e80cfa6394d26d/src/backend/utils/adt/arrayfuncs.c#L578
fn sub_array(p: &mut Parser<'_>, delim: TokenKind) {
    let m = p.start();
    p.bump(L_CURLY);
    while !p.at(EOF) && !p.at(R_CURLY) {
        if p.at(delim) {
            p.error(InputErrorKind::ArrayUnexpectedDelimiter);
            p.bump_any();
            continue;
        }
        if p.at(L_CURLY) {
            sub_array(p, delim);
        } else {
            element(p, delim);
        }
        item_separator(p, delim);
    }
    let kind = if p.eat(R_CURLY) {
        ARRAY
    } else {
        UNCLOSED_ARRAY
    };
    m.complete(p, kind);
}

fn item_separator(p: &mut Parser<'_>, delim: TokenKind) {
    if p.eat(delim) {
        if p.at(R_CURLY) {
            p.error(InputErrorKind::ArrayUnexpectedRCurly);
        }
    } else if p.at(L_CURLY) {
        p.error(InputErrorKind::ArrayUnexpectedLCurly);
    } else if !p.at(R_CURLY) && !p.at(EOF) {
        p.error(InputErrorKind::ArrayUnexpectedElement);
    }
}

// see: https://github.com/postgres/postgres/blob/892cfb4cbfe0e37cc492f0e750e80cfa6394d26d/src/backend/utils/adt/arrayfuncs.c#L795
fn element(p: &mut Parser<'_>, delim: TokenKind) {
    let m = p.start();
    let mut incorrectly_quoted = false;
    if p.at_ts(QUOTE) {
        p.bump_any();
        if !at_element_end(p, delim) {
            p.error(InputErrorKind::ArrayIncorrectlyQuoted);
            incorrectly_quoted = true;
        }
    }
    while !at_element_end(p, delim) {
        if p.at_ts(QUOTE) && !incorrectly_quoted {
            p.error(InputErrorKind::ArrayIncorrectlyQuoted);
            incorrectly_quoted = true;
        }
        p.bump_any();
    }
    m.complete(
        p,
        if incorrectly_quoted {
            BAD_ELEMENT
        } else {
            ELEMENT
        },
    );
}

fn at_element_end(p: &Parser<'_>, delim: TokenKind) -> bool {
    p.at(EOF) || p.at(delim) || p.at_ts(CURLIES)
}
