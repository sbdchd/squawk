use smallvec::SmallVec;

use crate::array_build::build;
use crate::array_grammar::array_literal;
pub use crate::array_shape::MAX_DIMENSIONS;
use crate::input_error::InputError;
use crate::parser::{Parser, lex};
use crate::token::{Dialect, delimiter_kind};
use crate::value::Value;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArrayEvent<'a> {
    Element(Value<'a>),
    Error(InputError),
}

pub type ArrayEvents<'a> = SmallVec<[ArrayEvent<'a>; 8]>;

// see: https://github.com/postgres/postgres/blob/892cfb4cbfe0e37cc492f0e750e80cfa6394d26d/src/backend/utils/adt/arrayfuncs.c#L176
pub fn parse_array(text: &str, delimiter: char) -> ArrayEvents<'_> {
    let Some(delim) = delimiter_kind(delimiter) else {
        return ArrayEvents::new();
    };
    let tokens = lex(
        text,
        Dialect::Array {
            delimiter: Some(delimiter),
        },
    );
    let mut p = Parser::new(&tokens);
    array_literal(&mut p, delim);
    build(text, &tokens, &p.finish())
}

#[cfg(test)]
mod tests {
    use insta::assert_snapshot;

    use super::{ArrayEvent, parse_array};
    use crate::array_build::build;
    use crate::array_grammar::array_literal;
    use crate::parser::{Parser, lex};
    use crate::test_render::render;
    use crate::token::{Dialect, delimiter_kind};

    #[track_caller]
    fn array_with(text: &str, delimiter: char) -> String {
        let delim = delimiter_kind(delimiter).unwrap();
        let tokens = lex(
            text,
            Dialect::Array {
                delimiter: Some(delimiter),
            },
        );
        let mut p = Parser::new(&tokens);
        array_literal(&mut p, delim);
        let events = p.finish();
        let errors = build(text, &tokens, &events)
            .into_iter()
            .filter_map(|event| match event {
                ArrayEvent::Error(error) => Some(error),
                ArrayEvent::Element(_) => None,
            });
        render(text, &tokens, &events, errors)
    }

    #[track_caller]
    fn array(text: &str) -> String {
        array_with(text, ',')
    }

    #[track_caller]
    fn elements(text: &str, delimiter: char) -> String {
        parse_array(text, delimiter)
            .iter()
            .map(|event| match event {
                ArrayEvent::Element(value) => format!("`{}`", value.text()),
                ArrayEvent::Error(error) => format!("error {:?}", error.kind),
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn element_values() {
        assert_snapshot!(elements("{1, 2 ,3}", ','), @"
        `1`
        `2`
        `3`
        ");
        assert_snapshot!(elements("{1 2}", ','), @"`1 2`");
        assert_snapshot!(elements(r#"{"a,b","c\"d",""}"#, ','), @r#"
        `a,b`
        `c"d`
        ``
        "#);
        assert_snapshot!(elements(r"{a b, c\ }", ','), @"
        `a b`
        `c `
        ");
        assert_snapshot!(elements("{[1:2],x=y,empty}", ','), @"
        `[1:2]`
        `x=y`
        `empty`
        ");
        assert_snapshot!(elements(r#"{NULL,null,Null,"NULL",\NULL,nul l}"#, ','), @"
        `NULL`
        `NULL`
        `nul l`
        ");
    }

    #[test]
    fn element_delimiters() {
        assert_snapshot!(elements("{(1,1),(0,0);(2,2),(1,1)}", ';'), @"
        `(1,1),(0,0)`
        `(2,2),(1,1)`
        ");
        assert_snapshot!(elements("{a,b}", ';'), @"`a,b`");
        assert_snapshot!(elements("{a,b}", ':'), @"`a,b`");
        assert_snapshot!(elements("{a|b c|d}", '|'), @"
        `a`
        `b c`
        `d`
        ");
        assert_snapshot!(elements("{a,b", '"'), @"");
        assert_snapshot!(elements("{a,b", ' '), @"");
    }

    #[test]
    fn arrays() {
        assert_snapshot!(array(" { } "), @r#"
        ARRAY
          L_CURLY "{"
          R_CURLY "}"
        "#);
        assert_snapshot!(array(r#"{1,"a,b",NULL}"#), @r#"
        ARRAY
          L_CURLY "{"
          ELEMENT
            INT "1"
          COMMA ","
          ELEMENT
            QUOTED "\"a,b\""
          COMMA ","
          ELEMENT
            TEXT "NULL"
          R_CURLY "}"
        "#);
        assert_snapshot!(array("{{1,2},{}}"), @r#"
        ARRAY
          L_CURLY "{"
          ARRAY
            L_CURLY "{"
            ELEMENT
              INT "1"
            COMMA ","
            ELEMENT
              INT "2"
            R_CURLY "}"
          COMMA ","
          ARRAY
            L_CURLY "{"
            R_CURLY "}"
          R_CURLY "}"
        ---
        error: ArraySubArraysMismatch
          ╭▸ 
        1 │ {{1,2},{}}
          ╰╴       ━━
        "#);
        assert_snapshot!(array("[1:2][3]={{1,2,3},{4,5,6}}"), @r#"
        DIMENSION
          L_BRACK "["
          DIM_LOWER
            INT "1"
          COLON ":"
          DIM_UPPER
            INT "2"
          R_BRACK "]"
        DIMENSION
          L_BRACK "["
          DIM_UPPER
            INT "3"
          R_BRACK "]"
        EQ "="
        ARRAY
          L_CURLY "{"
          ARRAY
            L_CURLY "{"
            ELEMENT
              INT "1"
            COMMA ","
            ELEMENT
              INT "2"
            COMMA ","
            ELEMENT
              INT "3"
            R_CURLY "}"
          COMMA ","
          ARRAY
            L_CURLY "{"
            ELEMENT
              INT "4"
            COMMA ","
            ELEMENT
              INT "5"
            COMMA ","
            ELEMENT
              INT "6"
            R_CURLY "}"
          R_CURLY "}"
        "#);
        assert_snapshot!(array_with("[1:2]={POINT(1 2):POINT(3 4)}", ':'), @r#"
        DIMENSION
          L_BRACK "["
          DIM_LOWER
            INT "1"
          COLON ":"
          DIM_UPPER
            INT "2"
          R_BRACK "]"
        EQ "="
        ARRAY
          L_CURLY "{"
          ELEMENT
            TEXT "POINT"
            L_PAREN "("
            INT "1"
            INT "2"
            R_PAREN ")"
          COLON ":"
          ELEMENT
            TEXT "POINT"
            L_PAREN "("
            INT "3"
            INT "4"
            R_PAREN ")"
          R_CURLY "}"
        "#);
    }

    #[test]
    fn missing_start() {
        assert_snapshot!(array("1,2"), @"
        ---
        error: ArrayMissingStart
          ╭▸ 
        1 │ 1,2
          ╰╴━
        ");
        assert_snapshot!(array(""), @"
        ---
        error: ArrayMissingStart
          ╭▸ 
        1 │
          ╰╴━
        ");
        assert_snapshot!(array("[1:3]"), @r#"
        DIMENSION
          L_BRACK "["
          DIM_LOWER
            INT "1"
          COLON ":"
          DIM_UPPER
            INT "3"
          R_BRACK "]"
        ---
        error: ArrayMissingEquals
          ╭▸ 
        1 │ [1:3]
          ╰╴     ━
        "#);
        assert_snapshot!(array("[1:2] {1,2}"), @r#"
        DIMENSION
          L_BRACK "["
          DIM_LOWER
            INT "1"
          COLON ":"
          DIM_UPPER
            INT "2"
          R_BRACK "]"
        ARRAY
          L_CURLY "{"
          ELEMENT
            INT "1"
          COMMA ","
          ELEMENT
            INT "2"
          R_CURLY "}"
        ---
        error: ArrayMissingEquals
          ╭▸ 
        1 │ [1:2] {1,2}
          ╰╴      ━
        "#);
        assert_snapshot!(array("[1:2]=1"), @r#"
        DIMENSION
          L_BRACK "["
          DIM_LOWER
            INT "1"
          COLON ":"
          DIM_UPPER
            INT "2"
          R_BRACK "]"
        EQ "="
        ---
        error: ArrayContentsMissingStart
          ╭▸ 
        1 │ [1:2]=1
          ╰╴      ━
        "#);
    }

    #[test]
    fn malformed_dimensions() {
        assert_snapshot!(array("[ 1]={1}"), @r#"
        BAD_DIMENSION
          L_BRACK "["
          INT "1"
          R_BRACK "]"
        EQ "="
        ARRAY
          L_CURLY "{"
          ELEMENT
            INT "1"
          R_CURLY "}"
        ---
        error: ArrayDimensionMissing
          ╭▸ 
        1 │ [ 1]={1}
          ╰╴  ━
        "#);
        assert_snapshot!(array("[1 :2]={1,2}"), @r#"
        BAD_DIMENSION
          L_BRACK "["
          DIM_UPPER
            INT "1"
          COLON ":"
          INT "2"
          R_BRACK "]"
        EQ "="
        ARRAY
          L_CURLY "{"
          ELEMENT
            INT "1"
          COMMA ","
          ELEMENT
            INT "2"
          R_CURLY "}"
        ---
        error: ArrayDimensionMissingRBracket
          ╭▸ 
        1 │ [1 :2]={1,2}
          ╰╴   ━
        "#);
        assert_snapshot!(array("[1: 2]={1,2}"), @r#"
        BAD_DIMENSION
          L_BRACK "["
          DIM_LOWER
            INT "1"
          COLON ":"
          INT "2"
          R_BRACK "]"
        EQ "="
        ARRAY
          L_CURLY "{"
          ELEMENT
            INT "1"
          COMMA ","
          ELEMENT
            INT "2"
          R_CURLY "}"
        ---
        error: ArrayDimensionMissingValue
          ╭▸ 
        1 │ [1: 2]={1,2}
          ╰╴    ━
        "#);
        assert_snapshot!(array("[1x]={1}"), @r#"
        BAD_DIMENSION
          L_BRACK "["
          DIM_UPPER
            INT "1"
          TEXT "x"
          R_BRACK "]"
        EQ "="
        ARRAY
          L_CURLY "{"
          ELEMENT
            INT "1"
          R_CURLY "}"
        ---
        error: ArrayDimensionMissingRBracket
          ╭▸ 
        1 │ [1x]={1}
          ╰╴  ━
        "#);
        assert_snapshot!(array("[-]={1}"), @r#"
        BAD_DIMENSION
          L_BRACK "["
          TEXT "-"
          R_BRACK "]"
        EQ "="
        ARRAY
          L_CURLY "{"
          ELEMENT
            INT "1"
          R_CURLY "}"
        ---
        error: ArrayDimensionMissing
          ╭▸ 
        1 │ [-]={1}
          ╰╴ ━
        "#);
    }

    #[test]
    fn dimension_values() {
        assert_snapshot!(array("[99999999999]={1}"), @r#"
        DIMENSION
          L_BRACK "["
          DIM_UPPER
            INT "99999999999"
          R_BRACK "]"
        EQ "="
        ARRAY
          L_CURLY "{"
          ELEMENT
            INT "1"
          R_CURLY "}"
        ---
        error: ArrayBoundOutOfRange
          ╭▸ 
        1 │ [99999999999]={1}
          ╰╴ ━━━━━━━━━━━
        "#);
        assert_snapshot!(array("[3:1]={1}"), @r#"
        DIMENSION
          L_BRACK "["
          DIM_LOWER
            INT "3"
          COLON ":"
          DIM_UPPER
            INT "1"
          R_BRACK "]"
        EQ "="
        ARRAY
          L_CURLY "{"
          ELEMENT
            INT "1"
          R_CURLY "}"
        ---
        error: ArrayUpperBelowLower
          ╭▸ 
        1 │ [3:1]={1}
          ╰╴━━━━━
        "#);
        assert_snapshot!(array("[2147483647]={1}"), @r#"
        DIMENSION
          L_BRACK "["
          DIM_UPPER
            INT "2147483647"
          R_BRACK "]"
        EQ "="
        ARRAY
          L_CURLY "{"
          ELEMENT
            INT "1"
          R_CURLY "}"
        ---
        error: ArrayUpperTooLarge
          ╭▸ 
        1 │ [2147483647]={1}
          ╰╴━━━━━━━━━━━━
        "#);
        assert_snapshot!(array("[-2147483648:2147483646]={1}"), @r#"
        DIMENSION
          L_BRACK "["
          DIM_LOWER
            INT "-2147483648"
          COLON ":"
          DIM_UPPER
            INT "2147483646"
          R_BRACK "]"
        EQ "="
        ARRAY
          L_CURLY "{"
          ELEMENT
            INT "1"
          R_CURLY "}"
        ---
        error: ArraySizeTooLarge
          ╭▸ 
        1 │ [-2147483648:2147483646]={1}
          ╰╴━━━━━━━━━━━━━━━━━━━━━━━━
        "#);
        assert_snapshot!(array("[1][1][1][1][1][1][1]={1}"), @r#"
        DIMENSION
          L_BRACK "["
          DIM_UPPER
            INT "1"
          R_BRACK "]"
        DIMENSION
          L_BRACK "["
          DIM_UPPER
            INT "1"
          R_BRACK "]"
        DIMENSION
          L_BRACK "["
          DIM_UPPER
            INT "1"
          R_BRACK "]"
        DIMENSION
          L_BRACK "["
          DIM_UPPER
            INT "1"
          R_BRACK "]"
        DIMENSION
          L_BRACK "["
          DIM_UPPER
            INT "1"
          R_BRACK "]"
        DIMENSION
          L_BRACK "["
          DIM_UPPER
            INT "1"
          R_BRACK "]"
        DIMENSION
          L_BRACK "["
          DIM_UPPER
            INT "1"
          R_BRACK "]"
        EQ "="
        ARRAY
          L_CURLY "{"
          ELEMENT
            INT "1"
          R_CURLY "}"
        ---
        error: ArrayTooManyDimensions
          ╭▸ 
        1 │ [1][1][1][1][1][1][1]={1}
          ╰╴                  ━━━
        "#);
        assert_snapshot!(array("{{{{{{{1}}}}}}}"), @r#"
        ARRAY
          L_CURLY "{"
          ARRAY
            L_CURLY "{"
            ARRAY
              L_CURLY "{"
              ARRAY
                L_CURLY "{"
                ARRAY
                  L_CURLY "{"
                  ARRAY
                    L_CURLY "{"
                    ARRAY
                      L_CURLY "{"
                      ELEMENT
                        INT "1"
                      R_CURLY "}"
                    R_CURLY "}"
                  R_CURLY "}"
                R_CURLY "}"
              R_CURLY "}"
            R_CURLY "}"
          R_CURLY "}"
        ---
        error: ArrayTooManyDimensions
          ╭▸ 
        1 │ {{{{{{{1}}}}}}}
          ╰╴      ━
        "#);
    }

    #[test]
    fn unexpected_end() {
        assert_snapshot!(array("{1,2"), @r#"
        UNCLOSED_ARRAY
          L_CURLY "{"
          ELEMENT
            INT "1"
          COMMA ","
          ELEMENT
            INT "2"
        ---
        error: ArrayUnexpectedEnd
          ╭▸ 
        1 │ {1,2
          ╰╴    ━
        "#);
        assert_snapshot!(array("{{1,2}"), @r#"
        UNCLOSED_ARRAY
          L_CURLY "{"
          ARRAY
            L_CURLY "{"
            ELEMENT
              INT "1"
            COMMA ","
            ELEMENT
              INT "2"
            R_CURLY "}"
        ---
        error: ArrayUnexpectedEnd
          ╭▸ 
        1 │ {{1,2}
          ╰╴      ━
        "#);
        assert_snapshot!(array(r#"{"a"#), @r#"
        UNCLOSED_ARRAY
          L_CURLY "{"
          ELEMENT
            UNTERMINATED_QUOTED "\"a"
        ---
        error: ArrayUnexpectedEnd
          ╭▸ 
        1 │ {"a
          ╰╴   ━
        "#);
        assert_snapshot!(array(r"{a\"), @r#"
        UNCLOSED_ARRAY
          L_CURLY "{"
          ELEMENT
            TEXT "a"
            UNTERMINATED_ESCAPE "\\"
        ---
        error: ArrayUnexpectedEnd
          ╭▸ 
        1 │ {a\
          ╰╴   ━
        "#);
    }

    #[test]
    fn unexpected_tokens() {
        assert_snapshot!(array("{1,}"), @r#"
        ARRAY
          L_CURLY "{"
          ELEMENT
            INT "1"
          COMMA ","
          R_CURLY "}"
        ---
        error: ArrayUnexpectedRCurly
          ╭▸ 
        1 │ {1,}
          ╰╴   ━
        "#);
        assert_snapshot!(array("{1,,2}"), @r#"
        ARRAY
          L_CURLY "{"
          ELEMENT
            INT "1"
          COMMA ","
          COMMA ","
          ELEMENT
            INT "2"
          R_CURLY "}"
        ---
        error: ArrayUnexpectedDelimiter
          ╭▸ 
        1 │ {1,,2}
          ╰╴   ━
        "#);
        assert_snapshot!(array("{1{2}}"), @r#"
        ARRAY
          L_CURLY "{"
          ELEMENT
            INT "1"
          ARRAY
            L_CURLY "{"
            ELEMENT
              INT "2"
            R_CURLY "}"
          R_CURLY "}"
        ---
        error: ArrayUnexpectedLCurly
          ╭▸ 
        1 │ {1{2}}
          ╰╴  ━
        "#);
        assert_snapshot!(array("{{1} 2}"), @r#"
        ARRAY
          L_CURLY "{"
          ARRAY
            L_CURLY "{"
            ELEMENT
              INT "1"
            R_CURLY "}"
          ELEMENT
            INT "2"
          R_CURLY "}"
        ---
        error: ArrayUnexpectedElement
          ╭▸ 
        1 │ {{1} 2}
          ╰╴     ━
        "#);
        assert_snapshot!(array(r#"{"a"{b}}"#), @r#"
        ARRAY
          L_CURLY "{"
          ELEMENT
            QUOTED "\"a\""
          ARRAY
            L_CURLY "{"
            ELEMENT
              TEXT "b"
            R_CURLY "}"
          R_CURLY "}"
        ---
        error: ArrayUnexpectedLCurly
          ╭▸ 
        1 │ {"a"{b}}
          ╰╴    ━
        "#);
        assert_snapshot!(array_with("{a|}", '|'), @r#"
        ARRAY
          L_CURLY "{"
          ELEMENT
            TEXT "a"
          DELIM "|"
          R_CURLY "}"
        ---
        error: ArrayUnexpectedRCurly
          ╭▸ 
        1 │ {a|}
          ╰╴   ━
        "#);
    }

    #[test]
    fn incorrect_quoting() {
        assert_snapshot!(array(r#"{"a"b}"#), @r#"
        ARRAY
          L_CURLY "{"
          BAD_ELEMENT
            QUOTED "\"a\""
            TEXT "b"
          R_CURLY "}"
        ---
        error: ArrayIncorrectlyQuoted
          ╭▸ 
        1 │ {"a"b}
          ╰╴    ━
        "#);
        assert_snapshot!(array(r#"{a"b"}"#), @r#"
        ARRAY
          L_CURLY "{"
          BAD_ELEMENT
            TEXT "a"
            QUOTED "\"b\""
          R_CURLY "}"
        ---
        error: ArrayIncorrectlyQuoted
          ╭▸ 
        1 │ {a"b"}
          ╰╴  ━━━
        "#);
        assert_snapshot!(array(r#"{"a""b"}"#), @r#"
        ARRAY
          L_CURLY "{"
          BAD_ELEMENT
            QUOTED "\"a\""
            QUOTED "\"b\""
          R_CURLY "}"
        ---
        error: ArrayIncorrectlyQuoted
          ╭▸ 
        1 │ {"a""b"}
          ╰╴    ━━━
        "#);
        assert_snapshot!(array(r#"{""""}"#), @r#"
        ARRAY
          L_CURLY "{"
          BAD_ELEMENT
            QUOTED "\"\""
            QUOTED "\"\""
          R_CURLY "}"
        ---
        error: ArrayIncorrectlyQuoted
          ╭▸ 
        1 │ {""""}
          ╰╴   ━━
        "#);
        assert_snapshot!(array(r#"{"a"b"c"d,e}"#), @r#"
        ARRAY
          L_CURLY "{"
          BAD_ELEMENT
            QUOTED "\"a\""
            TEXT "b"
            QUOTED "\"c\""
            TEXT "d"
          COMMA ","
          ELEMENT
            TEXT "e"
          R_CURLY "}"
        ---
        error: ArrayIncorrectlyQuoted
          ╭▸ 
        1 │ {"a"b"c"d,e}
          ╰╴    ━
        "#);
    }

    #[test]
    fn junk() {
        assert_snapshot!(array("{1} x"), @r#"
        ARRAY
          L_CURLY "{"
          ELEMENT
            INT "1"
          R_CURLY "}"
        ERROR(ArrayJunkAfterEnd)
          TEXT "x"
        ---
        error: ArrayJunkAfterEnd
          ╭▸ 
        1 │ {1} x
          ╰╴    ━
        "#);
        assert_snapshot!(array("{1}}"), @r#"
        ARRAY
          L_CURLY "{"
          ELEMENT
            INT "1"
          R_CURLY "}"
        ERROR(ArrayJunkAfterEnd)
          R_CURLY "}"
        ---
        error: ArrayJunkAfterEnd
          ╭▸ 
        1 │ {1}}
          ╰╴   ━
        "#);
    }

    #[test]
    fn mismatched_dimensions() {
        assert_snapshot!(array("{{1,2},{3}}"), @r#"
        ARRAY
          L_CURLY "{"
          ARRAY
            L_CURLY "{"
            ELEMENT
              INT "1"
            COMMA ","
            ELEMENT
              INT "2"
            R_CURLY "}"
          COMMA ","
          ARRAY
            L_CURLY "{"
            ELEMENT
              INT "3"
            R_CURLY "}"
          R_CURLY "}"
        ---
        error: ArraySubArraysMismatch
          ╭▸ 
        1 │ {{1,2},{3}}
          ╰╴       ━━━
        "#);
        assert_snapshot!(array("{{1},2}"), @r#"
        ARRAY
          L_CURLY "{"
          ARRAY
            L_CURLY "{"
            ELEMENT
              INT "1"
            R_CURLY "}"
          COMMA ","
          ELEMENT
            INT "2"
          R_CURLY "}"
        ---
        error: ArraySubArraysMismatch
          ╭▸ 
        1 │ {{1},2}
          ╰╴     ━
        "#);
        assert_snapshot!(array("{1,{2}}"), @r#"
        ARRAY
          L_CURLY "{"
          ELEMENT
            INT "1"
          COMMA ","
          ARRAY
            L_CURLY "{"
            ELEMENT
              INT "2"
            R_CURLY "}"
          R_CURLY "}"
        ---
        error: ArraySubArraysMismatch
          ╭▸ 
        1 │ {1,{2}}
          ╰╴   ━
        "#);
        assert_snapshot!(array("[1:2]={1,2,3}"), @r#"
        DIMENSION
          L_BRACK "["
          DIM_LOWER
            INT "1"
          COLON ":"
          DIM_UPPER
            INT "2"
          R_BRACK "]"
        EQ "="
        ARRAY
          L_CURLY "{"
          ELEMENT
            INT "1"
          COMMA ","
          ELEMENT
            INT "2"
          COMMA ","
          ELEMENT
            INT "3"
          R_CURLY "}"
        ---
        error: ArrayDimensionsMismatch
          ╭▸ 
        1 │ [1:2]={1,2,3}
          ╰╴      ━━━━━━━
        "#);
        assert_snapshot!(array("[1:2]={{1},{2}}"), @r#"
        DIMENSION
          L_BRACK "["
          DIM_LOWER
            INT "1"
          COLON ":"
          DIM_UPPER
            INT "2"
          R_BRACK "]"
        EQ "="
        ARRAY
          L_CURLY "{"
          ARRAY
            L_CURLY "{"
            ELEMENT
              INT "1"
            R_CURLY "}"
          COMMA ","
          ARRAY
            L_CURLY "{"
            ELEMENT
              INT "2"
            R_CURLY "}"
          R_CURLY "}"
        ---
        error: ArrayDimensionsMismatch
          ╭▸ 
        1 │ [1:2]={{1},{2}}
          ╰╴       ━
        "#);
        assert_snapshot!(array("[1:3]={}"), @r#"
        DIMENSION
          L_BRACK "["
          DIM_LOWER
            INT "1"
          COLON ":"
          DIM_UPPER
            INT "3"
          R_BRACK "]"
        EQ "="
        ARRAY
          L_CURLY "{"
          R_CURLY "}"
        ---
        error: ArrayDimensionsMismatch
          ╭▸ 
        1 │ [1:3]={}
          ╰╴      ━━
        "#);
    }

    #[test]
    fn multiple_errors() {
        assert_snapshot!(array("[1:]={1,,{2}} x"), @r#"
        BAD_DIMENSION
          L_BRACK "["
          DIM_LOWER
            INT "1"
          COLON ":"
          R_BRACK "]"
        EQ "="
        ARRAY
          L_CURLY "{"
          ELEMENT
            INT "1"
          COMMA ","
          COMMA ","
          ARRAY
            L_CURLY "{"
            ELEMENT
              INT "2"
            R_CURLY "}"
          R_CURLY "}"
        ERROR(ArrayJunkAfterEnd)
          TEXT "x"
        ---
        error: ArrayDimensionMissingValue
          ╭▸ 
        1 │ [1:]={1,,{2}} x
          ╰╴   ━
        error: ArrayUnexpectedDelimiter
          ╭▸ 
        1 │ [1:]={1,,{2}} x
          ╰╴        ━
        error: ArrayJunkAfterEnd
          ╭▸ 
        1 │ [1:]={1,,{2}} x
          ╰╴              ━
        "#);
    }
}
