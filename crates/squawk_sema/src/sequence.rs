use squawk_syntax::ast::{self, NameLike};

use crate::sema_error::SequenceIntType;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SequenceType {
    Smallint,
    Integer,
    Bigint,
    Other,
}

impl SequenceType {
    pub(crate) fn from_ast(ty: &ast::Type) -> SequenceType {
        let ast::Type::PathType(path_type) = ty else {
            return SequenceType::Other;
        };
        if path_type.arg_list().is_some() {
            return SequenceType::Other;
        }
        let Some(path) = path_type.path_ref() else {
            return SequenceType::Other;
        };
        if path
            .qualifier()
            .and_then(|qualifier| qualifier.segment())
            .is_some_and(|qualifier| qualifier.text() != "pg_catalog")
        {
            return SequenceType::Other;
        }
        let segment = path.segment();
        let name = path_type
            .keyword_type_name()
            .map(std::borrow::Cow::Borrowed)
            .or_else(|| segment.as_ref().map(NameLike::text));
        match name.as_deref() {
            Some("int2" | "smallint") => SequenceType::Smallint,
            Some("int4" | "int" | "integer") => SequenceType::Integer,
            Some("int8" | "bigint") => SequenceType::Bigint,
            Some(_) | None => SequenceType::Other,
        }
    }

    pub(crate) fn range(self) -> Option<SequenceRange> {
        Some(match self {
            SequenceType::Smallint => SequenceRange {
                ty: SequenceIntType::Int2,
                min: i128::from(i16::MIN),
                max: i128::from(i16::MAX),
            },
            SequenceType::Integer => SequenceRange {
                ty: SequenceIntType::Int4,
                min: i128::from(i32::MIN),
                max: i128::from(i32::MAX),
            },
            SequenceType::Bigint => SequenceRange {
                ty: SequenceIntType::Int8,
                min: i128::from(i64::MIN),
                max: i128::from(i64::MAX),
            },
            SequenceType::Other => return None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SequenceRange {
    pub(crate) ty: SequenceIntType,
    pub(crate) min: i128,
    pub(crate) max: i128,
}

impl SequenceRange {
    pub(crate) fn contains(self, value: i128) -> bool {
        (self.min..=self.max).contains(&value)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SequenceState {
    pub(crate) ty: SequenceType,
    pub(crate) increment: i128,
    pub(crate) min: i128,
    pub(crate) max: i128,
    pub(crate) start: i128,
}
