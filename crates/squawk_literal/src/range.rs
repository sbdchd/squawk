use std::borrow::Cow;

use smallvec::SmallVec;
use text_size::{TextRange, TextSize};

use crate::parser::{Parser, lex};
use crate::range_build::build;
use crate::range_grammar::{multirange_literal, range_literal};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Range<'a> {
    Empty,
    Bounds {
        range: TextRange,
        lower: Option<RangeBound<'a>>,
        upper: Option<RangeBound<'a>>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RangeBound<'a> {
    pub text: Cow<'a, str>,
    pub range: TextRange,
    pub inclusive: bool,
}

impl RangeBound<'_> {
    pub fn source_range(&self, range: TextRange) -> Option<TextRange> {
        debug_assert!(range.end() <= TextSize::of(&*self.text));
        match self.text {
            Cow::Borrowed(_) => Some(range + self.range.start()),
            Cow::Owned(_) => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RangeSyntaxError {
    MissingOpen,
    MissingComma,
    TooManyCommas,
    JunkAfterEmpty,
    JunkAfterClose,
    MissingLeftBrace,
    ExpectedRangeStart,
    ExpectedCommaOrEnd,
    JunkAfterRightBrace,
    UnexpectedEnd,
    UnexpectedMultirangeEnd,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RangeInputError {
    pub kind: RangeSyntaxError,
    pub range: Option<TextRange>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RangeEvent<'a> {
    Range(Range<'a>),
    Error(RangeInputError),
}

pub type RangeEvents<'a> = SmallVec<[RangeEvent<'a>; 2]>;

// see: https://github.com/postgres/postgres/blob/b82d69abf64fc0c2fc6fdd491d7cecb8244680c2/src/backend/utils/adt/rangetypes.c#L2579
pub fn parse_range(text: &str) -> RangeEvents<'_> {
    let tokens = lex(text);
    let mut p = Parser::new(&tokens);
    range_literal(&mut p);
    build(text, &tokens, &p.finish())
}

// see: https://github.com/postgres/postgres/blob/b82d69abf64fc0c2fc6fdd491d7cecb8244680c2/src/backend/utils/adt/multirangetypes.c#L118
pub fn parse_multirange(text: &str) -> RangeEvents<'_> {
    let tokens = lex(text);
    let mut p = Parser::new(&tokens);
    multirange_literal(&mut p);
    build(text, &tokens, &p.finish())
}

#[cfg(test)]
mod tests {
    use insta::assert_snapshot;

    use super::{Range, RangeBound, RangeEvent, parse_range};
    use crate::parser::{Parser, lex};
    use crate::range_build::build;
    use crate::range_grammar::{multirange_literal, range_literal};
    use crate::test_render::render;

    #[track_caller]
    fn check(text: &str, grammar: fn(&mut Parser<'_>)) -> String {
        let tokens = lex(text);
        let mut p = Parser::new(&tokens);
        grammar(&mut p);
        let events = p.finish();
        let errors = build(text, &tokens, &events)
            .into_iter()
            .filter_map(|event| match event {
                RangeEvent::Error(error) => Some(error),
                RangeEvent::Range(_) => None,
            });
        render(text, &tokens, &events, errors)
    }

    #[track_caller]
    fn range(text: &str) -> String {
        check(text, range_literal)
    }

    #[track_caller]
    fn multirange(text: &str) -> String {
        check(text, multirange_literal)
    }

    #[track_caller]
    fn bounds(text: &str) -> String {
        parse_range(text)
            .iter()
            .map(|event| match event {
                RangeEvent::Range(Range::Empty) => "empty".to_owned(),
                RangeEvent::Range(Range::Bounds { lower, upper, .. }) => format!(
                    "lower {}, upper {}",
                    bound(lower.as_ref()),
                    bound(upper.as_ref())
                ),
                RangeEvent::Error(error) => format!("error {:?}", error.kind),
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn bound(bound: Option<&RangeBound<'_>>) -> String {
        match bound {
            Some(bound) => format!(
                "`{}` {}",
                bound.text,
                if bound.inclusive {
                    "inclusive"
                } else {
                    "exclusive"
                }
            ),
            None => "unbounded".to_owned(),
        }
    }

    #[test]
    fn bound_values() {
        assert_snapshot!(bounds("[1,4)"), @"lower `1` inclusive, upper `4` exclusive");
        assert_snapshot!(bounds("  (1, 4]  "), @"lower `1` exclusive, upper ` 4` inclusive");
        assert_snapshot!(bounds("(,)"), @"lower unbounded, upper unbounded");
        assert_snapshot!(bounds("[ ,2 )"), @"lower ` ` inclusive, upper `2 ` exclusive");
        assert_snapshot!(bounds(r#"["a,b","c""d"]"#), @r#"lower `a,b` inclusive, upper `c"d` inclusive"#);
        assert_snapshot!(bounds(r"[a\,b,(c]"), @"lower `a,b` inclusive, upper `(c` inclusive");
        assert_snapshot!(bounds(r#"["",c]"#), @"lower `` inclusive, upper `c` inclusive");
        assert_snapshot!(bounds("empty"), @"empty");
        assert_snapshot!(bounds(" EmPtY \n"), @"empty");
    }

    #[test]
    fn ranges() {
        assert_snapshot!(range("[1,4)"), @r#"
        RANGE
          L_BRACK "["
          LOWER_BOUND
            TEXT "1"
          COMMA ","
          UPPER_BOUND
            TEXT "4"
          R_PAREN ")"
        "#);
        assert_snapshot!(range("(,]"), @r#"
        RANGE
          L_PAREN "("
          LOWER_BOUND
          COMMA ","
          UPPER_BOUND
          R_BRACK "]"
        "#);
        assert_snapshot!(range(r#"["a,b",c)"#), @r#"
        RANGE
          L_BRACK "["
          LOWER_BOUND
            QUOTED "\"a,b\""
          COMMA ","
          UPPER_BOUND
            TEXT "c"
          R_PAREN ")"
        "#);
        assert_snapshot!(range("empty"), @r#"
        EMPTY_RANGE
          EMPTY_KW "empty"
        "#);
    }

    #[test]
    fn errors() {
        assert_snapshot!(range(""), @"
        ---
        error: MissingOpen
          ╭▸ 
        1 │
          ╰╴━
        ");
        assert_snapshot!(range("[1]"), @r#"
        L_BRACK "["
        LOWER_BOUND
          TEXT "1"
        R_BRACK "]"
        ---
        error: MissingComma
          ╭▸ 
        1 │ [1]
          ╰╴  ━
        "#);
        assert_snapshot!(range("emptyish "), @r#"
        EMPTY_RANGE
          EMPTY_KW "empty"
        ERROR(JunkAfterEmpty)
          TEXT "ish"
        ---
        error: JunkAfterEmpty
          ╭▸ 
        1 │ emptyish 
          ╰╴     ━━━
        "#);
        assert_snapshot!(range(r#"[1,"2)"#), @r#"
        RANGE
          L_BRACK "["
          LOWER_BOUND
            TEXT "1"
          COMMA ","
          UPPER_BOUND
            UNTERMINATED_QUOTED "\"2)"
        ---
        error: UnexpectedEnd
          ╭▸ 
        1 │ [1,"2)
          ╰╴      ━
        "#);
        assert_snapshot!(range(r"[1,2\"), @r#"
        RANGE
          L_BRACK "["
          LOWER_BOUND
            TEXT "1"
          COMMA ","
          UPPER_BOUND
            TEXT "2"
            UNTERMINATED_ESCAPE "\\"
        ---
        error: UnexpectedEnd
          ╭▸ 
        1 │ [1,2\
          ╰╴     ━
        "#);
    }

    #[test]
    fn recovery() {
        assert_snapshot!(range(" 1,2]"), @r#"
        RANGE
          LOWER_BOUND
            TEXT "1"
          COMMA ","
          UPPER_BOUND
            TEXT "2"
          R_BRACK "]"
        ---
        error: MissingOpen
          ╭▸ 
        1 │  1,2]
          ╰╴ ━
        "#);
        assert_snapshot!(range("2)"), @r#"
        LOWER_BOUND
          TEXT "2"
        R_PAREN ")"
        ---
        error: MissingOpen
          ╭▸ 
        1 │ 2)
          ╰╴━
        error: MissingComma
          ╭▸ 
        1 │ 2)
          ╰╴ ━
        "#);
        assert_snapshot!(range("abc"), @r#"
        LOWER_BOUND
          TEXT "abc"
        ---
        error: MissingOpen
          ╭▸ 
        1 │ abc
          ╰╴━━━
        "#);
        assert_snapshot!(range("[1,2,3,4]"), @r#"
        RANGE
          L_BRACK "["
          LOWER_BOUND
            TEXT "1"
          COMMA ","
          UPPER_BOUND
            TEXT "2"
          ERROR(TooManyCommas)
            COMMA ","
            TEXT "3"
            COMMA ","
            TEXT "4"
          R_BRACK "]"
        ---
        error: TooManyCommas
          ╭▸ 
        1 │ [1,2,3,4]
          ╰╴    ━━━━
        "#);
        assert_snapshot!(range("[1,2,3"), @r#"
        RANGE
          L_BRACK "["
          LOWER_BOUND
            TEXT "1"
          COMMA ","
          UPPER_BOUND
            TEXT "2"
          ERROR(TooManyCommas)
            COMMA ","
            TEXT "3"
        ---
        error: TooManyCommas
          ╭▸ 
        1 │ [1,2,3
          ╰╴    ━━
        error: UnexpectedEnd
          ╭▸ 
        1 │ [1,2,3
          ╰╴      ━
        "#);
        assert_snapshot!(range("[1,x] y"), @r#"
        RANGE
          L_BRACK "["
          LOWER_BOUND
            TEXT "1"
          COMMA ","
          UPPER_BOUND
            TEXT "x"
          R_BRACK "]"
        ERROR(JunkAfterClose)
          TEXT "y"
        ---
        error: JunkAfterClose
          ╭▸ 
        1 │ [1,x] y
          ╰╴      ━
        "#);
        assert_snapshot!(range("[1,x"), @r#"
        RANGE
          L_BRACK "["
          LOWER_BOUND
            TEXT "1"
          COMMA ","
          UPPER_BOUND
            TEXT "x"
        ---
        error: UnexpectedEnd
          ╭▸ 
        1 │ [1,x
          ╰╴    ━
        "#);
    }

    #[test]
    fn multiranges() {
        assert_snapshot!(multirange(" { } "), @r#"
        L_CURLY "{"
        R_CURLY "}"
        "#);
        assert_snapshot!(multirange("{[1,2), empty, (3,]}"), @r#"
        L_CURLY "{"
        RANGE
          L_BRACK "["
          LOWER_BOUND
            TEXT "1"
          COMMA ","
          UPPER_BOUND
            TEXT "2"
          R_PAREN ")"
        COMMA ","
        EMPTY_RANGE
          EMPTY_KW "empty"
        COMMA ","
        RANGE
          L_PAREN "("
          LOWER_BOUND
            TEXT "3"
          COMMA ","
          UPPER_BOUND
          R_BRACK "]"
        R_CURLY "}"
        "#);
    }

    #[test]
    fn multirange_errors() {
        assert_snapshot!(multirange("[1,2)"), @"
        ---
        error: MissingLeftBrace
          ╭▸ 
        1 │ [1,2)
          ╰╴━
        ");
        assert_snapshot!(multirange(""), @"
        ---
        error: MissingLeftBrace
          ╭▸ 
        1 │
          ╰╴━
        ");
        assert_snapshot!(multirange("{1, [2,3), x}"), @r#"
        L_CURLY "{"
        TEXT "1"
        COMMA ","
        RANGE
          L_BRACK "["
          LOWER_BOUND
            TEXT "2"
          COMMA ","
          UPPER_BOUND
            TEXT "3"
          R_PAREN ")"
        COMMA ","
        TEXT "x"
        R_CURLY "}"
        ---
        error: ExpectedRangeStart
          ╭▸ 
        1 │ {1, [2,3), x}
          ╰╴ ━
        error: ExpectedRangeStart
          ╭▸ 
        1 │ {1, [2,3), x}
          ╰╴           ━
        "#);
        assert_snapshot!(multirange("{[1,2) [3,4)}"), @r#"
        L_CURLY "{"
        RANGE
          L_BRACK "["
          LOWER_BOUND
            TEXT "1"
          COMMA ","
          UPPER_BOUND
            TEXT "2"
          R_PAREN ")"
        RANGE
          L_BRACK "["
          LOWER_BOUND
            TEXT "3"
          COMMA ","
          UPPER_BOUND
            TEXT "4"
          R_PAREN ")"
        R_CURLY "}"
        ---
        error: ExpectedCommaOrEnd
          ╭▸ 
        1 │ {[1,2) [3,4)}
          ╰╴       ━
        "#);
        assert_snapshot!(multirange("{x[1,2), [3,4)}"), @r#"
        L_CURLY "{"
        TEXT "x"
        L_BRACK "["
        TEXT "1"
        COMMA ","
        TEXT "2"
        R_PAREN ")"
        COMMA ","
        RANGE
          L_BRACK "["
          LOWER_BOUND
            TEXT "3"
          COMMA ","
          UPPER_BOUND
            TEXT "4"
          R_PAREN ")"
        R_CURLY "}"
        ---
        error: ExpectedRangeStart
          ╭▸ 
        1 │ {x[1,2), [3,4)}
          ╰╴ ━
        "#);
        assert_snapshot!(multirange("{[1,2),}"), @r#"
        L_CURLY "{"
        RANGE
          L_BRACK "["
          LOWER_BOUND
            TEXT "1"
          COMMA ","
          UPPER_BOUND
            TEXT "2"
          R_PAREN ")"
        COMMA ","
        R_CURLY "}"
        ---
        error: ExpectedRangeStart
          ╭▸ 
        1 │ {[1,2),}
          ╰╴       ━
        "#);
        assert_snapshot!(multirange("{x, [1,2"), @r#"
        L_CURLY "{"
        TEXT "x"
        COMMA ","
        RANGE
          L_BRACK "["
          LOWER_BOUND
            TEXT "1"
          COMMA ","
          UPPER_BOUND
            TEXT "2"
        ---
        error: ExpectedRangeStart
          ╭▸ 
        1 │ {x, [1,2
          ╰╴ ━
        error: UnexpectedEnd
          ╭▸ 
        1 │ {x, [1,2
          ╰╴        ━
        error: UnexpectedMultirangeEnd
          ╭▸ 
        1 │ {x, [1,2
          ╰╴        ━
        "#);
        assert_snapshot!(multirange("{} x"), @r#"
        L_CURLY "{"
        R_CURLY "}"
        ERROR(JunkAfterRightBrace)
          TEXT "x"
        ---
        error: JunkAfterRightBrace
          ╭▸ 
        1 │ {} x
          ╰╴   ━
        "#);
        assert_snapshot!(multirange("{[1,2)"), @r#"
        L_CURLY "{"
        RANGE
          L_BRACK "["
          LOWER_BOUND
            TEXT "1"
          COMMA ","
          UPPER_BOUND
            TEXT "2"
          R_PAREN ")"
        ---
        error: UnexpectedMultirangeEnd
          ╭▸ 
        1 │ {[1,2)
          ╰╴      ━
        "#);
    }
}
