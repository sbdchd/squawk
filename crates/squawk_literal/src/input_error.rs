use text_size::TextRange;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputErrorKind {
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
    ArrayMissingStart,
    ArrayMissingEquals,
    ArrayContentsMissingStart,
    ArrayDimensionMissing,
    ArrayDimensionMissingValue,
    ArrayDimensionMissingRBracket,
    ArrayBoundOutOfRange,
    ArrayUpperBelowLower,
    ArrayUpperTooLarge,
    ArraySizeTooLarge,
    ArrayTooManyDimensions,
    ArrayUnexpectedLCurly,
    ArrayUnexpectedRCurly,
    ArrayUnexpectedDelimiter,
    ArrayUnexpectedElement,
    ArrayIncorrectlyQuoted,
    ArrayDimensionsMismatch,
    ArraySubArraysMismatch,
    ArrayJunkAfterEnd,
    ArrayUnexpectedEnd,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InputError {
    pub kind: InputErrorKind,
    pub range: Option<TextRange>,
}
