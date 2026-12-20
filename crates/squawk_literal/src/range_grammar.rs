use crate::parser::{NodeKind, NodeKind::*, Parser};
use crate::range::RangeSyntaxError;
use crate::token::TokenKind::*;
use crate::token_set::TokenSet;

const RANGE_FIRST: TokenSet = TokenSet::new(&[L_BRACK, L_PAREN]);
const RANGE_CLOSE: TokenSet = TokenSet::new(&[R_BRACK, R_PAREN]);
const BOUND_END: TokenSet = TokenSet::new(&[COMMA]).union(RANGE_CLOSE);
const ITEM_END: TokenSet = TokenSet::new(&[COMMA, R_CURLY]);

pub(crate) fn range_literal(p: &mut Parser<'_>) {
    if p.at(EMPTY_KW) {
        empty_range(p);
        junk(p, RangeSyntaxError::JunkAfterEmpty);
        return;
    }
    range(p);
    junk(p, RangeSyntaxError::JunkAfterClose);
}

pub(crate) fn multirange_literal(p: &mut Parser<'_>) {
    if !p.eat(L_CURLY) {
        p.error(RangeSyntaxError::MissingLeftBrace);
        return;
    }
    if multirange_end(p) {
        return;
    }
    while !p.at(EOF) {
        multirange_item(p);
        if p.eat(COMMA) {
            continue;
        }
        if multirange_end(p) {
            return;
        }
        if p.at(EOF) {
            break;
        }
        if recover_multirange_item(p) {
            return;
        }
    }
    p.error(RangeSyntaxError::UnexpectedMultirangeEnd);
}

fn multirange_end(p: &mut Parser<'_>) -> bool {
    if !p.eat(R_CURLY) {
        return false;
    }
    junk(p, RangeSyntaxError::JunkAfterRightBrace);
    true
}

fn recover_multirange_item(p: &mut Parser<'_>) -> bool {
    p.error(RangeSyntaxError::ExpectedCommaOrEnd);
    if p.at_ts(RANGE_FIRST) {
        return false;
    }
    skip_item(p);
    if multirange_end(p) {
        return true;
    }
    p.eat(COMMA);
    false
}

fn multirange_item(p: &mut Parser<'_>) {
    if p.at_ts(RANGE_FIRST) {
        range(p);
    } else if p.at(EMPTY_KW) {
        empty_range(p);
    } else if !p.at(EOF) {
        p.error(RangeSyntaxError::ExpectedRangeStart);
        skip_item(p);
    }
}

fn empty_range(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump(EMPTY_KW);
    m.complete(p, EMPTY_RANGE);
}

fn skip_item(p: &mut Parser<'_>) {
    let mut in_range = false;
    while !p.at(EOF) && (in_range || !p.at_ts(ITEM_END)) {
        if p.at_ts(RANGE_FIRST) {
            in_range = true;
        } else if p.at_ts(RANGE_CLOSE) {
            in_range = false;
        }
        p.bump_any();
    }
}

fn junk(p: &mut Parser<'_>, kind: RangeSyntaxError) {
    if p.at(EOF) {
        return;
    }
    let m = p.start();
    while !p.at(EOF) {
        p.bump_any();
    }
    m.complete(p, ERROR(kind));
}

fn range(p: &mut Parser<'_>) {
    let m = p.start();
    let missing_open = !p.at_ts(RANGE_FIRST);
    if missing_open {
        p.error(RangeSyntaxError::MissingOpen);
        if p.at(EOF) {
            m.abandon(p);
            return;
        }
    } else {
        p.bump_any();
    }
    bound(p, LOWER_BOUND);
    if p.at_ts(RANGE_CLOSE) {
        p.error(RangeSyntaxError::MissingComma);
        p.bump_any();
        m.abandon(p);
        return;
    }
    if !p.eat(COMMA) {
        if missing_open {
            m.abandon(p);
            return;
        }
        p.error(RangeSyntaxError::UnexpectedEnd);
        m.complete(p, RANGE);
        return;
    }
    bound(p, UPPER_BOUND);
    range_close(p);
    m.complete(p, RANGE);
}

fn range_close(p: &mut Parser<'_>) {
    if p.at(COMMA) {
        too_many_commas(p);
    }
    if !p.at_ts(RANGE_CLOSE) {
        p.error(RangeSyntaxError::UnexpectedEnd);
    }
    p.bump_any();
}

fn too_many_commas(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump(COMMA);
    while !p.at(EOF) && !p.at_ts(RANGE_CLOSE) {
        p.bump_any();
    }
    m.complete(p, ERROR(RangeSyntaxError::TooManyCommas));
}

fn bound(p: &mut Parser<'_>, kind: NodeKind) {
    let m = p.start();
    while !p.at(EOF) && !p.at_ts(BOUND_END) {
        p.bump_any();
    }
    m.complete(p, kind);
}
