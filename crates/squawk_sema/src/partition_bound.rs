use std::cmp::Ordering;

use jiff::civil::Date;
use smallvec::SmallVec;
use squawk_syntax::ast;

use crate::arena::IdxRange;
use crate::interner::{Interner, Name};
use crate::ir::{Ty, TypeModifier};
use crate::type_system::ArgType;

#[derive(Clone)]
pub(crate) struct PartitionScheme {
    pub(crate) strategy: ast::PartitionStrategyKind,
    pub(crate) keys: SmallVec<[PartitionKeyColumn; 2]>,
}

pub(crate) struct PartitionBoundValue {
    pub(crate) key_position: usize,
    pub(crate) expr: ast::Expr,
    pub(crate) value: ArgType,
}

#[derive(Clone, Copy)]
pub(crate) struct PartitionKeyColumn {
    pub(crate) column: Option<Name>,
    pub(crate) ty: Option<Ty>,
    pub(crate) modifier: TypeModifier,
}

#[derive(Clone, Copy)]
pub(crate) enum PartitionKey {
    Columns(IdxRange<Name>),
    Expressions(IdxRange<Name>),
}

impl PartitionKey {
    pub(crate) fn columns(self) -> IdxRange<Name> {
        match self {
            PartitionKey::Columns(columns) | PartitionKey::Expressions(columns) => columns,
        }
    }

    pub(crate) fn with_columns(self, columns: IdxRange<Name>) -> PartitionKey {
        match self {
            PartitionKey::Columns(_) => PartitionKey::Columns(columns),
            PartitionKey::Expressions(_) => PartitionKey::Expressions(columns),
        }
    }
}

#[derive(Clone)]
pub(crate) enum PartitionBound {
    Default,
    List(SmallVec<[ListValue; 4]>),
    Range {
        from: SmallVec<[RangeValue; 2]>,
        to: SmallVec<[RangeValue; 2]>,
    },
    Hash {
        modulus: u64,
        remainder: u64,
    },
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ListValue {
    Int(i128),
    Bool(bool),
    Text(Name),
    Null,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum RangeValue {
    MinValue,
    Int(i128),
    Text(Name),
    MaxValue,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum BoundKeyType {
    Int,
    Bool,
    Text,
    Date,
    Enum,
}

pub(crate) fn range_values(
    exprs: ast::AstChildren<ast::Expr>,
    key_types: &[BoundKeyType],
    names: &mut Interner,
) -> Option<SmallVec<[RangeValue; 2]>> {
    let mut values = SmallVec::with_capacity(key_types.len());
    let mut unbounded = None;
    for expr in exprs {
        let value = match key_types.get(values.len())? {
            BoundKeyType::Int => range_value(&expr)?,
            BoundKeyType::Date => date_range_value(&expr)?,
            BoundKeyType::Text => {
                if let Some(name_ref) = expr.as_name_ref() {
                    match name_ref.range_bound_keyword()? {
                        ast::RangeBoundKeyword::MinValue => RangeValue::MinValue,
                        ast::RangeBoundKeyword::MaxValue => RangeValue::MaxValue,
                    }
                } else {
                    let literal = expr.unparen().as_literal()?;
                    RangeValue::Text(names.intern(&literal.string_value()?))
                }
            }
            BoundKeyType::Bool | BoundKeyType::Enum => return None,
        };
        if let Some(unbounded) = unbounded
            && value != unbounded
        {
            return None;
        }
        match value {
            RangeValue::MinValue | RangeValue::MaxValue => unbounded = Some(value),
            RangeValue::Int(_) | RangeValue::Text(_) => {}
        }
        values.push(value);
    }
    if values.len() != key_types.len() {
        return None;
    }
    Some(values)
}

fn date_range_value(expr: &ast::Expr) -> Option<RangeValue> {
    if let Some(name_ref) = expr.as_name_ref() {
        return match name_ref.range_bound_keyword()? {
            ast::RangeBoundKeyword::MinValue => Some(RangeValue::MinValue),
            ast::RangeBoundKeyword::MaxValue => Some(RangeValue::MaxValue),
        };
    }
    date_value(expr).map(RangeValue::Int)
}

pub(crate) fn date_value(expr: &ast::Expr) -> Option<i128> {
    let ast::Expr::Literal(literal) = expr else {
        return None;
    };
    if !literal.is_string() {
        return None;
    }
    let date: Date = literal.decoded_value()?.text().trim().parse().ok()?;
    let days = date.since(Date::constant(1970, 1, 1)).ok()?.get_days();
    Some(i128::from(days))
}

pub(crate) fn range_value(expr: &ast::Expr) -> Option<RangeValue> {
    if let Some(name_ref) = expr.as_name_ref() {
        return match name_ref.range_bound_keyword()? {
            ast::RangeBoundKeyword::MinValue => Some(RangeValue::MinValue),
            ast::RangeBoundKeyword::MaxValue => Some(RangeValue::MaxValue),
        };
    }
    match expr {
        ast::Expr::PrefixExpr(prefix) => {
            let Some(ast::PrefixOp::Minus(_)) = prefix.op() else {
                return None;
            };
            match range_value(&prefix.expr()?)? {
                RangeValue::Int(value) => value.checked_neg().map(RangeValue::Int),
                RangeValue::MinValue | RangeValue::Text(_) | RangeValue::MaxValue => None,
            }
        }
        ast::Expr::Literal(literal) => match literal.kind()? {
            ast::LitKind::IntNumber(_) => {
                Some(RangeValue::Int(i128::from(literal.integer_value_u64()?)))
            }
            ast::LitKind::String(_) => {
                let value = literal.decoded_value()?.text().trim().parse().ok()?;
                Some(RangeValue::Int(value))
            }
            ast::LitKind::NumericNumber(token) => {
                let value = squawk_literal::numeric::round_to_i128(token.text())?;
                Some(RangeValue::Int(value))
            }
            _ => None,
        },
        _ => None,
    }
}

pub(crate) fn range_values_cmp(
    left: &[RangeValue],
    right: &[RangeValue],
    names: &Interner,
) -> Option<Ordering> {
    for (left, right) in left.iter().zip(right) {
        let ordering = match (left, right) {
            (RangeValue::MinValue, RangeValue::MinValue)
            | (RangeValue::MaxValue, RangeValue::MaxValue) => Ordering::Equal,
            (
                RangeValue::MinValue,
                RangeValue::Int(_) | RangeValue::Text(_) | RangeValue::MaxValue,
            )
            | (RangeValue::Int(_) | RangeValue::Text(_), RangeValue::MaxValue) => Ordering::Less,
            (
                RangeValue::MaxValue,
                RangeValue::Int(_) | RangeValue::Text(_) | RangeValue::MinValue,
            )
            | (RangeValue::Int(_) | RangeValue::Text(_), RangeValue::MinValue) => Ordering::Greater,
            (RangeValue::Int(left), RangeValue::Int(right)) => left.cmp(right),
            (RangeValue::Text(left), RangeValue::Text(right)) => {
                names.resolve(*left).cmp(names.resolve(*right))
            }
            (RangeValue::Int(_), RangeValue::Text(_))
            | (RangeValue::Text(_), RangeValue::Int(_)) => return None,
        };
        if ordering != Ordering::Equal {
            return Some(ordering);
        }
    }
    Some(left.len().cmp(&right.len()))
}

pub(crate) fn partition_bounds_overlap(
    new: &PartitionBound,
    existing: &PartitionBound,
    names: &Interner,
) -> bool {
    match (new, existing) {
        (PartitionBound::Default, PartitionBound::Default) => true,
        (PartitionBound::List(new), PartitionBound::List(existing)) => {
            new.iter().any(|value| existing.contains(value))
        }
        (
            PartitionBound::Range { from, to },
            PartitionBound::Range {
                from: existing_from,
                to: existing_to,
            },
        ) => {
            range_values_cmp(from, existing_to, names) == Some(Ordering::Less)
                && range_values_cmp(existing_from, to, names) == Some(Ordering::Less)
        }
        (
            PartitionBound::Hash { modulus, remainder },
            PartitionBound::Hash {
                modulus: existing_modulus,
                remainder: existing_remainder,
            },
        ) => {
            let (small, small_remainder, large_remainder) = if modulus <= existing_modulus {
                (modulus, remainder, existing_remainder)
            } else {
                (existing_modulus, existing_remainder, remainder)
            };
            large_remainder % small == *small_remainder
        }
        (
            PartitionBound::Default
            | PartitionBound::List(_)
            | PartitionBound::Range { .. }
            | PartitionBound::Hash { .. },
            _,
        ) => false,
    }
}
