// via https://github.com/rust-lang/rust-analyzer/blob/d8887c0758bbd2d5f752d5bd405d4491e90e7ed6/crates/syntax/src/ast/node_ext.rs
//
// Permission is hereby granted, free of charge, to any
// person obtaining a copy of this software and associated
// documentation files (the "Software"), to deal in the
// Software without restriction, including without
// limitation the rights to use, copy, modify, merge,
// publish, distribute, sublicense, and/or sell copies of
// the Software, and to permit persons to whom the Software
// is furnished to do so, subject to the following
// conditions:
//
// The above copyright notice and this permission notice
// shall be included in all copies or substantial portions
// of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF
// ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED
// TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A
// PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT
// SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
// CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
// OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR
// IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
// DEALINGS IN THE SOFTWARE.

use std::borrow::Cow;

use either::Either;
#[cfg(test)]
use insta::{assert_debug_snapshot, assert_snapshot};
use num_bigint::BigUint;
use smallvec::SmallVec;
use smol_str::SmolStr;
use squawk_line_index::{LineEnding, find_newline};
use squawk_rowan::{GreenNodeRef, GreenTokenRef, Language, NodeOrToken, TextRange, TextSize};

#[cfg(test)]
use crate::SourceFile;
use squawk_rowan::Direction;

use crate::ast;
use crate::ast::{AstNode, NameLike};
use crate::decoded_text::DecodedText;
use crate::quote::{
    dollar_quote_tag, strip_dollar_quotes, strip_prefixed_quotes, strip_quotes,
    strip_unicode_esc_prefix,
};
use crate::syntax_node::Sql;
use crate::unescape::{
    decode_esc_string, decode_plain_string, decode_unicode_esc_string, escape_unicode_esc_str,
    uescape_char,
};
use crate::{SyntaxElement, SyntaxKind, SyntaxNode, SyntaxToken};

use super::support;

fn children_either<L: AstNode, R: AstNode>(
    parent: &SyntaxNode,
) -> impl Iterator<Item = Either<L, R>> {
    parent.children().filter_map(|child| {
        L::cast(child.clone())
            .map(Either::Left)
            .or_else(|| R::cast(child).map(Either::Right))
    })
}

impl ast::Param {
    pub fn mode_and_name(&self) -> impl Iterator<Item = Either<ast::ParamMode, ast::ParamName>> {
        children_either(self.syntax())
    }
}

impl ast::Do {
    pub fn language_and_body(&self) -> impl Iterator<Item = Either<ast::DoLanguage, ast::Literal>> {
        children_either(self.syntax())
    }
}

impl ast::CustomOp {
    pub fn tokens(&self) -> impl Iterator<Item = SyntaxToken> + '_ {
        self.syntax()
            .children_with_tokens()
            .filter_map(|element| element.into_token())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntervalFields {
    Year,
    Month,
    YearToMonth,
    Day,
    Hour,
    DayToHour,
    Minute,
    DayToMinute,
    HourToMinute,
    Second,
    DayToSecond,
    HourToSecond,
    MinuteToSecond,
}

impl IntervalFields {
    pub fn label(self) -> &'static str {
        match self {
            IntervalFields::Year => "year",
            IntervalFields::Month => "month",
            IntervalFields::YearToMonth => "year to month",
            IntervalFields::Day => "day",
            IntervalFields::Hour => "hour",
            IntervalFields::DayToHour => "day to hour",
            IntervalFields::Minute => "minute",
            IntervalFields::DayToMinute => "day to minute",
            IntervalFields::HourToMinute => "hour to minute",
            IntervalFields::Second => "second",
            IntervalFields::DayToSecond => "day to second",
            IntervalFields::HourToSecond => "hour to second",
            IntervalFields::MinuteToSecond => "minute to second",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CastKind {
    Cast,
    DoubleColon,
    Treat,
    TypeLiteral,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleEventKind {
    Select,
    Insert,
    Update,
    Delete,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartitionStrategyKind {
    Hash,
    List,
    Range,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoleKind {
    Name,
    CurrentRole,
    CurrentUser,
    SessionUser,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SqlValueFunction {
    CurrentCatalog,
    CurrentDate,
    CurrentRole,
    CurrentSchema,
    CurrentTime,
    CurrentTimestamp,
    CurrentUser,
    Localtime,
    Localtimestamp,
    SessionUser,
    SystemUser,
    User,
}

impl SqlValueFunction {
    pub fn keyword(self) -> &'static str {
        match self {
            SqlValueFunction::CurrentCatalog => "current_catalog",
            SqlValueFunction::CurrentDate => "current_date",
            SqlValueFunction::CurrentRole => "current_role",
            SqlValueFunction::CurrentSchema => "current_schema",
            SqlValueFunction::CurrentTime => "current_time",
            SqlValueFunction::CurrentTimestamp => "current_timestamp",
            SqlValueFunction::CurrentUser => "current_user",
            SqlValueFunction::Localtime => "localtime",
            SqlValueFunction::Localtimestamp => "localtimestamp",
            SqlValueFunction::SessionUser => "session_user",
            SqlValueFunction::SystemUser => "system_user",
            SqlValueFunction::User => "user",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FunctionLikeKeyword {
    Coalesce,
    Greatest,
    Grouping,
    Least,
    MergeAction,
    Nullif,
    XmlConcat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RangeBoundKeyword {
    MinValue,
    MaxValue,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VertexOrEdgeKind {
    Vertex,
    Edge,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntegerRadix {
    Binary,
    Decimal,
    Hexadecimal,
    Octal,
}

impl IntegerRadix {
    pub fn base(self) -> u32 {
        match self {
            Self::Binary => 2,
            Self::Decimal => 10,
            Self::Hexadecimal => 16,
            Self::Octal => 8,
        }
    }

    pub fn prefix(self) -> &'static str {
        match self {
            Self::Binary => "0b",
            Self::Decimal => "",
            Self::Hexadecimal => "0x",
            Self::Octal => "0o",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Binary => "binary",
            Self::Decimal => "decimal",
            Self::Hexadecimal => "hexadecimal",
            Self::Octal => "octal",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LitKind {
    BitString(SyntaxToken),
    HexString(SyntaxToken),
    Default(SyntaxToken),
    DollarQuotedString(SyntaxToken),
    EscString(SyntaxToken),
    False(SyntaxToken),
    IntNumber(SyntaxToken),
    NationalString(SyntaxToken),
    Null(SyntaxToken),
    NumericNumber(SyntaxToken),
    Off(SyntaxToken),
    On(SyntaxToken),
    PositionalParam(SyntaxToken),
    String(SyntaxToken),
    True(SyntaxToken),
    UnicodeEscString(SyntaxToken),
}

impl LitKind {
    pub fn is_string(&self) -> bool {
        match self {
            LitKind::String(_)
            | LitKind::EscString(_)
            | LitKind::DollarQuotedString(_)
            | LitKind::UnicodeEscString(_)
            | LitKind::NationalString(_) => true,
            LitKind::BitString(_)
            | LitKind::HexString(_)
            | LitKind::Default(_)
            | LitKind::False(_)
            | LitKind::IntNumber(_)
            | LitKind::Null(_)
            | LitKind::NumericNumber(_)
            | LitKind::Off(_)
            | LitKind::On(_)
            | LitKind::PositionalParam(_)
            | LitKind::True(_) => false,
        }
    }
}

impl ast::SourceFile {
    pub fn line_ending(&self) -> LineEnding {
        find_newline(&self.syntax().text().to_string())
            .map(|(_, line_ending)| line_ending)
            .unwrap_or_default()
    }
}

impl ast::TransactionMode {
    pub fn comma_after(&self) -> Option<SyntaxToken> {
        for element in self.syntax().siblings_with_tokens(Direction::Next).skip(1) {
            match element {
                NodeOrToken::Token(token)
                    if matches!(token.kind(), SyntaxKind::COMMENT | SyntaxKind::WHITESPACE) => {}
                NodeOrToken::Token(token) if token.kind() == SyntaxKind::COMMA => {
                    return Some(token);
                }
                _ => return None,
            }
        }
        None
    }
}

impl ast::Type {
    pub fn arg_list(&self) -> Option<ast::ArgList> {
        match self {
            ast::Type::BitType(ty) => ty.arg_list(),
            ast::Type::BitVaryingType(ty) => ty.arg_list(),
            ast::Type::CharacterType(ty) => ty.arg_list(),
            ast::Type::PathType(ty) => ty.arg_list(),
            ast::Type::VarcharType(ty) => ty.arg_list(),
            ast::Type::SetofType(ty) => ty.ty()?.arg_list(),
            ast::Type::ArrayType(_)
            | ast::Type::DoubleType(_)
            | ast::Type::IntervalType(_)
            | ast::Type::TimeType(_)
            | ast::Type::TimestampType(_) => None,
        }
    }

    pub fn setof_token(&self) -> Option<SyntaxToken> {
        match self {
            ast::Type::SetofType(ty) => ty.setof_token(),
            ast::Type::ArrayType(_)
            | ast::Type::BitType(_)
            | ast::Type::BitVaryingType(_)
            | ast::Type::CharacterType(_)
            | ast::Type::DoubleType(_)
            | ast::Type::IntervalType(_)
            | ast::Type::PathType(_)
            | ast::Type::TimeType(_)
            | ast::Type::TimestampType(_)
            | ast::Type::VarcharType(_) => None,
        }
    }
}

impl ast::FuncType {
    pub fn setof_token(&self) -> Option<SyntaxToken> {
        match self {
            ast::FuncType::PercentType(ty) => ty.setof_token(),
            ast::FuncType::Type(ty) => ty.setof_token(),
        }
    }
}

impl ast::FuncArgExpr {
    pub fn expr(&self) -> Option<ast::Expr> {
        match self {
            ast::FuncArgExpr::Expr(expr) => Some(expr.clone()),
            ast::FuncArgExpr::NamedArg(named_arg) => named_arg.expr(),
        }
    }

    pub fn is_unknown_literal(&self) -> bool {
        self.expr().is_some_and(|expr| expr.is_unknown_literal())
    }
}

impl ast::Target {
    pub fn star(&self) -> Option<SyntaxToken> {
        if let Some(star) = self.star_token() {
            return Some(star);
        }
        if let ast::Expr::FieldExpr(field_expr) = self.expr()? {
            return field_expr.star_token();
        }
        None
    }
}

impl ast::Expr {
    #[must_use]
    pub fn unparen(&self) -> ast::Expr {
        let mut expr = self.clone();
        while let ast::Expr::ParenExpr(paren) = &expr
            && let Some(inner) = paren.expr()
        {
            expr = inner;
        }
        expr
    }

    pub fn subquery(&self) -> Option<ast::SelectVariant> {
        match self.unparen() {
            ast::Expr::ParenExpr(paren) => paren.select_variant(),
            _ => None,
        }
    }

    pub fn is_null(&self) -> bool {
        self.unparen()
            .as_literal()
            .is_some_and(|literal| literal.is_null())
    }

    pub fn as_literal(&self) -> Option<ast::Literal> {
        match self {
            ast::Expr::Literal(literal) => Some(literal.clone()),
            _ => None,
        }
    }

    pub fn as_name_ref(&self) -> Option<ast::NameRef> {
        let ast::Expr::NameRef(name_ref) = self.unparen() else {
            return None;
        };
        Some(name_ref)
    }

    pub fn column_name_ref(&self) -> Option<ast::NameRef> {
        match self.unparen() {
            ast::Expr::NameRef(name_ref) => Some(name_ref),
            ast::Expr::FieldExpr(field) if matches!(field.base(), Some(ast::Expr::NameRef(_))) => {
                field.field()
            }
            ast::Expr::ArrayExpr(_)
            | ast::Expr::BetweenExpr(_)
            | ast::Expr::BinExpr(_)
            | ast::Expr::CallExpr(_)
            | ast::Expr::CaseExpr(_)
            | ast::Expr::CastExpr(_)
            | ast::Expr::Collate(_)
            | ast::Expr::FieldExpr(_)
            | ast::Expr::IndexExpr(_)
            | ast::Expr::Literal(_)
            | ast::Expr::NonStandardParam(_)
            | ast::Expr::ParenExpr(_)
            | ast::Expr::PostfixExpr(_)
            | ast::Expr::PrefixExpr(_)
            | ast::Expr::SliceExpr(_)
            | ast::Expr::TupleExpr(_) => None,
        }
    }

    pub fn as_field_expr(&self) -> Option<ast::FieldExpr> {
        match self {
            ast::Expr::FieldExpr(field_expr) => Some(field_expr.clone()),
            _ => None,
        }
    }

    pub fn is_field_star(&self) -> bool {
        match self {
            ast::Expr::FieldExpr(field_expr) => field_expr.star_token().is_some(),
            _ => false,
        }
    }

    pub fn is_default(&self) -> bool {
        match self {
            ast::Expr::Literal(literal) => matches!(literal.kind(), Some(LitKind::Default(_))),
            _ => false,
        }
    }

    pub fn is_unknown_literal(&self) -> bool {
        let Some(literal) = self.unparen().as_literal() else {
            return false;
        };
        matches!(
            literal.kind(),
            Some(
                LitKind::String(_)
                    | LitKind::DollarQuotedString(_)
                    | LitKind::EscString(_)
                    | LitKind::UnicodeEscString(_)
                    | LitKind::Null(_)
            )
        )
    }

    pub fn binds_tighter_than_cast(&self) -> bool {
        matches!(
            self,
            ast::Expr::Literal(_)
                | ast::Expr::NameRef(_)
                | ast::Expr::FieldExpr(_)
                | ast::Expr::CallExpr(_)
                | ast::Expr::ParenExpr(_)
                | ast::Expr::CastExpr(_)
                | ast::Expr::ArrayExpr(_)
                | ast::Expr::IndexExpr(_)
        )
    }

    pub fn nested_array_lengths(&self) -> Option<SmallVec<[usize; 6]>> {
        let mut lengths = SmallVec::new();
        let mut expr = self.clone();
        while let ast::Expr::ArrayExpr(array) = expr {
            if array.select_variant().is_some() {
                return None;
            }
            let len = array.exprs().count();
            if len == 0 {
                return None;
            }
            lengths.push(len);
            expr = array.exprs().next()?;
        }
        if lengths.is_empty() {
            None
        } else {
            Some(lengths)
        }
    }

    pub fn row_width(&self) -> Option<usize> {
        match self {
            ast::Expr::TupleExpr(tuple) => Some(tuple.exprs().count()),
            _ => None,
        }
    }

    pub fn name_path_len(&self) -> Option<usize> {
        let mut len = 1;
        let mut expr = self.clone();
        while let ast::Expr::FieldExpr(field) = expr {
            len += 1;
            expr = field.base()?;
        }
        if let ast::Expr::NameRef(_) = expr {
            Some(len)
        } else {
            None
        }
    }

    pub fn is_name_path(&self) -> bool {
        match self {
            ast::Expr::NameRef(_) => true,
            ast::Expr::FieldExpr(field) => {
                field.star_token().is_none() && field.base().is_some_and(|base| base.is_name_path())
            }
            ast::Expr::ArrayExpr(_)
            | ast::Expr::BetweenExpr(_)
            | ast::Expr::BinExpr(_)
            | ast::Expr::CallExpr(_)
            | ast::Expr::CaseExpr(_)
            | ast::Expr::CastExpr(_)
            | ast::Expr::Collate(_)
            | ast::Expr::IndexExpr(_)
            | ast::Expr::Literal(_)
            | ast::Expr::NonStandardParam(_)
            | ast::Expr::ParenExpr(_)
            | ast::Expr::PostfixExpr(_)
            | ast::Expr::PrefixExpr(_)
            | ast::Expr::SliceExpr(_)
            | ast::Expr::TupleExpr(_) => false,
        }
    }
}

impl ast::Arg {
    pub fn expr(&self) -> Option<ast::Expr> {
        match self.func_arg_expr()? {
            ast::FuncArgExpr::Expr(expr) => Some(expr),
            ast::FuncArgExpr::NamedArg(_) => None,
        }
    }
}

impl ast::CastExpr {
    pub fn kind(&self) -> Option<CastKind> {
        if self.cast_token().is_some() {
            Some(CastKind::Cast)
        } else if self.treat_token().is_some() {
            Some(CastKind::Treat)
        } else if self.colon_colon().is_some() {
            Some(CastKind::DoubleColon)
        } else if self.ty().is_some() && self.literal().is_some() {
            Some(CastKind::TypeLiteral)
        } else {
            None
        }
    }
}

impl ast::Literal {
    pub fn kind(&self) -> Option<LitKind> {
        let token = self.syntax().first_child_or_token()?.into_token()?;
        let kind = match token.kind() {
            SyntaxKind::BIT_STRING => LitKind::BitString(token),
            SyntaxKind::HEX_STRING => LitKind::HexString(token),
            SyntaxKind::DEFAULT_KW => LitKind::Default(token),
            SyntaxKind::DOLLAR_QUOTED_STRING => LitKind::DollarQuotedString(token),
            SyntaxKind::ESC_STRING => LitKind::EscString(token),
            SyntaxKind::FALSE_KW => LitKind::False(token),
            SyntaxKind::INT_NUMBER => LitKind::IntNumber(token),
            SyntaxKind::NATIONAL_STRING => LitKind::NationalString(token),
            SyntaxKind::NULL_KW => LitKind::Null(token),
            SyntaxKind::NUMERIC_NUMBER => LitKind::NumericNumber(token),
            SyntaxKind::OFF_KW => LitKind::Off(token),
            SyntaxKind::ON_KW => LitKind::On(token),
            SyntaxKind::POSITIONAL_PARAM => LitKind::PositionalParam(token),
            SyntaxKind::STRING => LitKind::String(token),
            SyntaxKind::TRUE_KW => LitKind::True(token),
            SyntaxKind::UNICODE_ESC_STRING => LitKind::UnicodeEscString(token),
            _ => return None,
        };
        Some(kind)
    }

    pub fn positional_param_index(&self) -> Option<usize> {
        let LitKind::PositionalParam(token) = self.kind()? else {
            return None;
        };
        token
            .text()
            .strip_prefix('$')?
            .parse::<usize>()
            .ok()?
            .checked_sub(1)
    }

    pub fn integer_radix(&self) -> Option<IntegerRadix> {
        let LitKind::IntNumber(token) = self.kind()? else {
            return None;
        };
        Some(match token.text().as_bytes() {
            [b'0', b'b' | b'B', ..] => IntegerRadix::Binary,
            [b'0', b'o' | b'O', ..] => IntegerRadix::Octal,
            [b'0', b'x' | b'X', ..] => IntegerRadix::Hexadecimal,
            _ => IntegerRadix::Decimal,
        })
    }

    pub fn integer_value(&self) -> Option<BigUint> {
        let LitKind::IntNumber(token) = self.kind()? else {
            return None;
        };
        let radix = self.integer_radix()?;
        let text = token.text();
        let digits = match radix {
            IntegerRadix::Decimal => text,
            IntegerRadix::Binary | IntegerRadix::Hexadecimal | IntegerRadix::Octal => &text[2..],
        };
        BigUint::parse_bytes(digits.replace('_', "").as_bytes(), radix.base())
    }

    pub fn integer_value_u64(&self) -> Option<u64> {
        let LitKind::IntNumber(token) = self.kind()? else {
            return None;
        };
        let radix = self.integer_radix()?;
        let text = token.text();
        let digits = match radix {
            IntegerRadix::Decimal => text,
            IntegerRadix::Binary | IntegerRadix::Hexadecimal | IntegerRadix::Octal => &text[2..],
        };
        let base = radix.base();
        let mut value: u64 = 0;
        let mut has_digits = false;
        for c in digits.chars().filter(|&c| c != '_') {
            has_digits = true;
            value = value
                .checked_mul(base.into())?
                .checked_add(c.to_digit(base)?.into())?;
        }
        has_digits.then_some(value)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum StringDecoding {
    BitOrByte,
    EscString,
    UnicodeEscString,
}

impl ast::Literal {
    pub fn is_string(&self) -> bool {
        self.kind().is_some_and(|kind| kind.is_string())
    }

    pub fn is_null(&self) -> bool {
        matches!(self.kind(), Some(LitKind::Null(_)))
    }

    pub fn bool_value(&self) -> Option<bool> {
        option_bool_value(&self.syntax().first_token()?)
    }

    pub fn string_value(&self) -> Option<String> {
        if !self.is_string() {
            return None;
        }
        Some(self.decoded_value()?.into_text())
    }

    pub fn decoded_value(&self) -> Option<DecodedText> {
        let escape_char = self.unicode_escape_char();
        let mut out = DecodedText::new(self.syntax().text_range().start());
        let mut decoding: Option<StringDecoding> = None;

        for element in self.syntax().children_with_tokens() {
            let Some(token) = element.into_token() else {
                continue;
            };
            let start = token.text_range().start();
            match token.kind() {
                SyntaxKind::ESC_STRING => {
                    let inner = strip_prefixed_quotes(token.text(), ['e', 'E'])?;
                    let inner_start = start + TextSize::new(2);
                    decode_esc_string(inner, inner_start, &mut out);
                    out.mark_end(inner_start + TextSize::of(inner));
                    decoding = Some(StringDecoding::EscString);
                }
                SyntaxKind::UNICODE_ESC_STRING => {
                    let inner = strip_unicode_esc_prefix(token.text())?;
                    let inner_start = start + TextSize::new(3);
                    decode_unicode_esc_string(inner, inner_start, escape_char, &mut out);
                    out.mark_end(inner_start + TextSize::of(inner));
                    decoding = Some(StringDecoding::UnicodeEscString);
                }
                SyntaxKind::BIT_STRING => {
                    let inner = strip_prefixed_quotes(token.text(), ['b', 'B'])?;
                    out.push_str(inner, start + TextSize::new(2));
                    decoding = Some(StringDecoding::BitOrByte);
                }
                SyntaxKind::HEX_STRING => {
                    let inner = strip_prefixed_quotes(token.text(), ['x', 'X'])?;
                    out.push_str(inner, start + TextSize::new(2));
                    decoding = Some(StringDecoding::BitOrByte);
                }
                SyntaxKind::DOLLAR_QUOTED_STRING => {
                    let tag = dollar_quote_tag(token.text())?;
                    let inner = strip_dollar_quotes(token.text())?;
                    out.push_str(inner, start + TextSize::try_from(tag.len() + 2).unwrap());
                    return Some(out);
                }
                SyntaxKind::NATIONAL_STRING => {
                    let inner = strip_prefixed_quotes(token.text(), ['n', 'N'])?;
                    let inner_start = start + TextSize::new(2);
                    decode_plain_string(inner, inner_start, &mut out);
                    out.mark_end(inner_start + TextSize::of(inner));
                }
                SyntaxKind::STRING => {
                    let inner = strip_quotes(token.text())?;
                    let inner_start = start + TextSize::new(1);
                    match decoding {
                        Some(StringDecoding::EscString) => {
                            decode_esc_string(inner, inner_start, &mut out);
                        }
                        Some(StringDecoding::UnicodeEscString) => {
                            decode_unicode_esc_string(inner, inner_start, escape_char, &mut out);
                        }
                        Some(StringDecoding::BitOrByte) => out.push_str(inner, inner_start),
                        None => decode_plain_string(inner, inner_start, &mut out),
                    }
                    out.mark_end(inner_start + TextSize::of(inner));
                }
                SyntaxKind::UESCAPE_KW => break,
                _ => (),
            }
        }

        Some(out)
    }

    fn unicode_escape_char(&self) -> char {
        let mut seen_uescape = false;
        for element in self.syntax().children_with_tokens() {
            let Some(token) = element.into_token() else {
                continue;
            };
            match token.kind() {
                SyntaxKind::UESCAPE_KW => seen_uescape = true,
                SyntaxKind::STRING if seen_uescape => {
                    if let Some(ch) = uescape_char(token.text()) {
                        return ch;
                    }
                    return '\\';
                }
                _ => (),
            }
        }
        '\\'
    }
}

impl ast::BinOp {
    pub fn precedence(&self) -> Option<u8> {
        match self {
            ast::BinOp::Or(_) => Some(1),
            ast::BinOp::And(_) => Some(2),
            ast::BinOp::Is(_)
            | ast::BinOp::IsNot(_)
            | ast::BinOp::IsDistinctFrom(_)
            | ast::BinOp::IsNotDistinctFrom(_) => Some(4),
            ast::BinOp::Eq(_)
            | ast::BinOp::Gteq(_)
            | ast::BinOp::LAngle(_)
            | ast::BinOp::Lteq(_)
            | ast::BinOp::Neq(_)
            | ast::BinOp::Neqb(_)
            | ast::BinOp::RAngle(_) => Some(5),
            ast::BinOp::In(_)
            | ast::BinOp::NotIn(_)
            | ast::BinOp::Like(_)
            | ast::BinOp::NotLike(_)
            | ast::BinOp::Ilike(_)
            | ast::BinOp::NotIlike(_)
            | ast::BinOp::SimilarTo(_)
            | ast::BinOp::NotSimilarTo(_) => Some(6),
            ast::BinOp::CustomOp(_)
            | ast::BinOp::OperatorCall(_)
            | ast::BinOp::Overlaps(_)
            | ast::BinOp::Escape(_) => Some(7),
            ast::BinOp::Plus(_) | ast::BinOp::Minus(_) => Some(8),
            ast::BinOp::Star(_) | ast::BinOp::Slash(_) | ast::BinOp::Percent(_) => Some(9),
            ast::BinOp::Caret(_) => Some(10),
            ast::BinOp::AtTimeZone(_) => Some(11),
            ast::BinOp::ColonColon(_) => Some(15),
            ast::BinOp::ColonEq(_) | ast::BinOp::FatArrow(_) => None,
        }
    }

    pub fn operator_symbol(&self) -> Option<Cow<'_, str>> {
        match self {
            ast::BinOp::Caret(token)
            | ast::BinOp::Eq(token)
            | ast::BinOp::Gteq(token)
            | ast::BinOp::LAngle(token)
            | ast::BinOp::Lteq(token)
            | ast::BinOp::Minus(token)
            | ast::BinOp::Neq(token)
            | ast::BinOp::Neqb(token)
            | ast::BinOp::Percent(token)
            | ast::BinOp::Plus(token)
            | ast::BinOp::RAngle(token)
            | ast::BinOp::Slash(token)
            | ast::BinOp::Star(token) => Some(Cow::Borrowed(match token.text() {
                "!=" => "<>",
                text => text,
            })),
            ast::BinOp::CustomOp(custom_op) => Some(custom_op.operator_name()),
            ast::BinOp::And(_)
            | ast::BinOp::AtTimeZone(_)
            | ast::BinOp::ColonColon(_)
            | ast::BinOp::ColonEq(_)
            | ast::BinOp::Escape(_)
            | ast::BinOp::FatArrow(_)
            | ast::BinOp::Ilike(_)
            | ast::BinOp::In(_)
            | ast::BinOp::Is(_)
            | ast::BinOp::IsDistinctFrom(_)
            | ast::BinOp::IsNot(_)
            | ast::BinOp::IsNotDistinctFrom(_)
            | ast::BinOp::Like(_)
            | ast::BinOp::NotIlike(_)
            | ast::BinOp::NotIn(_)
            | ast::BinOp::NotLike(_)
            | ast::BinOp::NotSimilarTo(_)
            | ast::BinOp::OperatorCall(_)
            | ast::BinOp::Or(_)
            | ast::BinOp::Overlaps(_)
            | ast::BinOp::SimilarTo(_) => None,
        }
    }

    pub fn is_comparison(&self) -> bool {
        match self {
            ast::BinOp::Eq(_)
            | ast::BinOp::Neq(_)
            | ast::BinOp::Neqb(_)
            | ast::BinOp::LAngle(_)
            | ast::BinOp::RAngle(_)
            | ast::BinOp::Lteq(_)
            | ast::BinOp::Gteq(_)
            | ast::BinOp::IsDistinctFrom(_)
            | ast::BinOp::IsNotDistinctFrom(_)
            | ast::BinOp::In(_)
            | ast::BinOp::NotIn(_) => true,
            ast::BinOp::And(_)
            | ast::BinOp::AtTimeZone(_)
            | ast::BinOp::Caret(_)
            | ast::BinOp::ColonColon(_)
            | ast::BinOp::ColonEq(_)
            | ast::BinOp::CustomOp(_)
            | ast::BinOp::Escape(_)
            | ast::BinOp::FatArrow(_)
            | ast::BinOp::Ilike(_)
            | ast::BinOp::Is(_)
            | ast::BinOp::IsNot(_)
            | ast::BinOp::Like(_)
            | ast::BinOp::Minus(_)
            | ast::BinOp::NotIlike(_)
            | ast::BinOp::NotLike(_)
            | ast::BinOp::NotSimilarTo(_)
            | ast::BinOp::OperatorCall(_)
            | ast::BinOp::Or(_)
            | ast::BinOp::Overlaps(_)
            | ast::BinOp::Percent(_)
            | ast::BinOp::Plus(_)
            | ast::BinOp::SimilarTo(_)
            | ast::BinOp::Slash(_)
            | ast::BinOp::Star(_) => false,
        }
    }
}

impl ast::CallExpr {
    pub fn function_like_keyword(&self) -> Option<ast::FunctionLikeKeyword> {
        match self.expr()? {
            ast::Expr::NameRef(name_ref) => name_ref.function_like_keyword(),
            ast::Expr::ArrayExpr(_)
            | ast::Expr::BetweenExpr(_)
            | ast::Expr::BinExpr(_)
            | ast::Expr::CallExpr(_)
            | ast::Expr::CaseExpr(_)
            | ast::Expr::CastExpr(_)
            | ast::Expr::Collate(_)
            | ast::Expr::FieldExpr(_)
            | ast::Expr::IndexExpr(_)
            | ast::Expr::Literal(_)
            | ast::Expr::NonStandardParam(_)
            | ast::Expr::ParenExpr(_)
            | ast::Expr::PostfixExpr(_)
            | ast::Expr::PrefixExpr(_)
            | ast::Expr::SliceExpr(_)
            | ast::Expr::TupleExpr(_) => None,
        }
    }

    pub fn as_unnest(&self) -> Option<UnnestCall> {
        let name_ref = self.expr()?.as_name_ref()?;
        if name_ref.text() != "unnest"
            || self.over_clause().is_some()
            || self.filter_clause().is_some()
            || self.within_clause().is_some()
            || self.null_treatment().is_some()
        {
            return None;
        }
        let arg_list = self.arg_list()?;
        if arg_list.star_token().is_some()
            || matches!(
                arg_list.all_or_distinct(),
                Some(ast::AllOrDistinct::Distinct(_))
            )
        {
            return None;
        }
        let mut has_args = false;
        for arg in arg_list.args() {
            if arg.variadic_token().is_some()
                || arg.order_by_clause().is_some()
                || matches!(arg.func_arg_expr(), Some(ast::FuncArgExpr::NamedArg(_)))
            {
                return None;
            }
            has_args = true;
        }
        has_args.then(|| UnnestCall {
            name_ref,
            args: arg_list.args(),
        })
    }
}

pub struct UnnestCall {
    pub name_ref: ast::NameRef,
    pub args: ast::AstChildren<ast::Arg>,
}

impl ast::LikeClause {
    pub fn includes_indexes(&self) -> bool {
        self.includes(|property| matches!(property, ast::TableProperty::PropertyIndexes(_)))
    }

    pub fn includes_statistics(&self) -> bool {
        self.includes(|property| matches!(property, ast::TableProperty::PropertyStatistics(_)))
    }

    pub fn includes_generated(&self) -> bool {
        self.includes(|property| matches!(property, ast::TableProperty::PropertyGenerated(_)))
    }

    pub fn includes_constraints(&self) -> bool {
        self.includes(|property| matches!(property, ast::TableProperty::PropertyConstraints(_)))
    }

    pub fn includes_identity(&self) -> bool {
        self.includes(|property| matches!(property, ast::TableProperty::PropertyIdentity(_)))
    }

    fn includes(&self, matches: impl Fn(&ast::TableProperty) -> bool) -> bool {
        let mut includes = false;
        for option in self.like_options() {
            let (property, including) = match option {
                ast::LikeOption::IncludingProperty(property) => (property.table_property(), true),
                ast::LikeOption::ExcludingProperty(property) => (property.table_property(), false),
            };
            if let Some(property) = property
                && (matches!(property, ast::TableProperty::PropertyAll(_)) || matches(&property))
            {
                includes = including;
            }
        }
        includes
    }
}

impl ast::ConstraintOption {
    pub fn is_deferrable(&self) -> bool {
        match self {
            ast::ConstraintOption::DeferrableConstraintOption(_)
            | ast::ConstraintOption::InitiallyDeferredConstraintOption(_) => true,
            ast::ConstraintOption::NotDeferrableConstraintOption(_)
            | ast::ConstraintOption::InitiallyImmediateConstraintOption(_)
            | ast::ConstraintOption::NotValid(_)
            | ast::ConstraintOption::NoInherit(_)
            | ast::ConstraintOption::Inherit(_)
            | ast::ConstraintOption::NotEnforced(_)
            | ast::ConstraintOption::Enforced(_) => false,
        }
    }
}

impl ast::RoleNameRef {
    pub fn is_public(&self) -> bool {
        self.text() == "public"
    }
}

impl ast::Constraint {
    #[inline]
    pub fn constraint_name(&self) -> Option<ast::ConstraintName> {
        support::child::<ast::ConstraintNameClause>(self.syntax())
            .and_then(|clause| clause.constraint_name())
    }

    #[inline]
    pub fn constraint_options(&self) -> ast::AstChildren<ast::ConstraintOption> {
        match self {
            ast::Constraint::CheckConstraint(it) => it.constraint_options(),
            ast::Constraint::DefaultConstraint(it) => it.constraint_options(),
            ast::Constraint::ExcludeConstraint(it) => it.constraint_options(),
            ast::Constraint::ForeignKeyConstraint(it) => it.constraint_options(),
            ast::Constraint::GeneratedConstraint(it) => it.constraint_options(),
            ast::Constraint::NotNullConstraint(it) => it.constraint_options(),
            ast::Constraint::NullConstraint(it) => it.constraint_options(),
            ast::Constraint::PrimaryKeyConstraint(it) => it.constraint_options(),
            ast::Constraint::ReferencesConstraint(it) => it.constraint_options(),
            ast::Constraint::UniqueConstraint(it) => it.constraint_options(),
        }
    }

    pub fn is_no_inherit(&self) -> bool {
        let options = match self {
            ast::Constraint::CheckConstraint(it) => it.constraint_options(),
            ast::Constraint::NotNullConstraint(it) => it.constraint_options(),
            ast::Constraint::DefaultConstraint(_)
            | ast::Constraint::ExcludeConstraint(_)
            | ast::Constraint::ForeignKeyConstraint(_)
            | ast::Constraint::GeneratedConstraint(_)
            | ast::Constraint::NullConstraint(_)
            | ast::Constraint::PrimaryKeyConstraint(_)
            | ast::Constraint::ReferencesConstraint(_)
            | ast::Constraint::UniqueConstraint(_) => return false,
        };
        options
            .into_iter()
            .any(|option| matches!(option, ast::ConstraintOption::NoInherit(_)))
    }

    pub fn is_not_valid(&self) -> bool {
        self.constraint_options()
            .any(|option| matches!(option, ast::ConstraintOption::NotValid(_)))
    }

    pub fn is_not_enforced(&self) -> bool {
        self.constraint_options()
            .any(|option| matches!(option, ast::ConstraintOption::NotEnforced(_)))
    }
}

impl ast::CreateSchema {
    pub fn schema_name(&self) -> Option<SyntaxNode> {
        match self.create_schema_target()? {
            ast::CreateSchemaTarget::AuthorizationSchema(auth) => {
                Some(auth.role()?.syntax().clone())
            }
            ast::CreateSchemaTarget::NamedSchema(named) => Some(named.schema()?.syntax().clone()),
        }
    }
}

impl ast::AlterSetStatistics {
    pub fn literal(&self) -> Option<ast::Literal> {
        match self.expr()? {
            ast::Expr::Literal(literal) => Some(literal),
            _ => None,
        }
    }
}

impl ast::ExprFromItem {
    pub fn expr(&self) -> Option<ast::Expr> {
        self.call_expr()
            .map(ast::Expr::CallExpr)
            .or_else(|| self.cast_expr().map(ast::Expr::CastExpr))
            .or_else(|| self.name_ref().map(ast::Expr::NameRef))
    }
}

impl ast::RowsFromArg {
    pub fn expr(&self) -> Option<ast::Expr> {
        self.call_expr()
            .map(ast::Expr::CallExpr)
            .or_else(|| self.cast_expr().map(ast::Expr::CastExpr))
            .or_else(|| self.name_ref().map(ast::Expr::NameRef))
    }
}

impl ast::FromItem {
    pub fn alias(&self) -> Option<ast::FromAlias> {
        match self {
            ast::FromItem::ExprFromItem(it) => it.alias(),
            ast::FromItem::FunctionFromItem(it) => it.alias(),
            ast::FromItem::GraphTableFromItem(it) => it.alias(),
            ast::FromItem::JsonTableFromItem(it) => it.alias(),
            ast::FromItem::ParenFromItem(it) => it.alias(),
            ast::FromItem::RelationFromItem(it) => it.alias(),
            ast::FromItem::RowsFromItem(it) => it.alias(),
            ast::FromItem::XmlTableFromItem(it) => it.alias(),
        }
    }

    pub fn with_ordinality(&self) -> Option<ast::WithOrdinality> {
        match self {
            ast::FromItem::ExprFromItem(it) => it.with_ordinality(),
            ast::FromItem::FunctionFromItem(it) => it.with_ordinality(),
            ast::FromItem::RowsFromItem(it) => it.with_ordinality(),
            ast::FromItem::GraphTableFromItem(_)
            | ast::FromItem::JsonTableFromItem(_)
            | ast::FromItem::ParenFromItem(_)
            | ast::FromItem::RelationFromItem(_)
            | ast::FromItem::XmlTableFromItem(_) => None,
        }
    }
}

impl ast::RowList {
    pub fn trailing_comma_token(&self) -> Option<SyntaxToken> {
        self.syntax()
            .last_token()
            .filter(|token| token.kind() == SyntaxKind::COMMA)
    }
}

impl ast::TableAndColumnsList {
    pub fn trailing_comma_token(&self) -> Option<SyntaxToken> {
        self.syntax()
            .last_token()
            .filter(|token| token.kind() == SyntaxKind::COMMA)
    }
}

impl ast::GroupByList {
    pub fn trailing_comma_token(&self) -> Option<SyntaxToken> {
        self.syntax()
            .last_token()
            .filter(|token| token.kind() == SyntaxKind::COMMA)
    }
}

impl ast::SortByList {
    pub fn trailing_comma_token(&self) -> Option<SyntaxToken> {
        self.syntax()
            .last_token()
            .filter(|token| token.kind() == SyntaxKind::COMMA)
    }
}

impl ast::ColumnDefList {
    pub fn column_names(self) -> impl Iterator<Item = ast::ColumnName> {
        self.column_defs().filter_map(|column| column.name())
    }
}

impl ast::FromAliasColumns {
    pub fn column_names(self) -> impl Iterator<Item = ast::ColumnName> {
        match self {
            ast::FromAliasColumns::ColumnList(it) => Either::Left(it.column_names()),
            ast::FromAliasColumns::ColumnDefList(it) => Either::Right(it.column_names()),
        }
    }
}

impl ast::RelationFromItem {
    pub fn path_ref(&self) -> Option<ast::PathRef> {
        self.relation_name_ref()?.path_ref()
    }

    pub fn name_ref(&self) -> Option<ast::PathSegmentRef> {
        self.path_ref()?.segment()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BinOp {
    And(SyntaxToken),
    AtTimeZone(ast::AtTimeZone),
    Caret(SyntaxToken),
    ColonColon(ast::ColonColon),
    ColonEq(SyntaxToken),
    CustomOp(ast::CustomOp),
    Eq(SyntaxToken),
    Escape(SyntaxToken),
    FatArrow(SyntaxToken),
    Gteq(SyntaxToken),
    Ilike(SyntaxToken),
    In(SyntaxToken),
    Is(SyntaxToken),
    IsDistinctFrom(ast::IsDistinctFrom),
    IsNot(ast::IsNot),
    IsNotDistinctFrom(ast::IsNotDistinctFrom),
    LAngle(SyntaxToken),
    Like(SyntaxToken),
    Lteq(SyntaxToken),
    Minus(SyntaxToken),
    Neq(SyntaxToken),
    Neqb(SyntaxToken),
    NotIlike(ast::NotIlike),
    NotIn(ast::NotIn),
    NotLike(ast::NotLike),
    NotSimilarTo(ast::NotSimilarTo),
    OperatorCall(ast::OperatorCall),
    Or(SyntaxToken),
    Overlaps(SyntaxToken),
    Percent(SyntaxToken),
    Plus(SyntaxToken),
    RAngle(SyntaxToken),
    SimilarTo(ast::SimilarTo),
    Slash(SyntaxToken),
    Star(SyntaxToken),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PostfixOp {
    AtLocal(ast::AtLocal),
    IsDocument(ast::IsDocument),
    IsJson(ast::IsJson),
    IsJsonArray(ast::IsJsonArray),
    IsJsonObject(ast::IsJsonObject),
    IsJsonScalar(ast::IsJsonScalar),
    IsJsonValue(ast::IsJsonValue),
    IsNormalized(ast::IsNormalized),
    IsNotDocument(ast::IsNotDocument),
    IsNotJson(ast::IsNotJson),
    IsNotJsonArray(ast::IsNotJsonArray),
    IsNotJsonObject(ast::IsNotJsonObject),
    IsNotJsonScalar(ast::IsNotJsonScalar),
    IsNotJsonValue(ast::IsNotJsonValue),
    IsNotNormalized(ast::IsNotNormalized),
    IsNull(SyntaxToken),
    NotNull(SyntaxToken),
}

impl PostfixOp {
    pub fn syntax_element(&self) -> SyntaxElement {
        match self {
            PostfixOp::AtLocal(node) => node.syntax().clone().into(),
            PostfixOp::IsDocument(node) => node.syntax().clone().into(),
            PostfixOp::IsJson(node) => node.syntax().clone().into(),
            PostfixOp::IsJsonArray(node) => node.syntax().clone().into(),
            PostfixOp::IsJsonObject(node) => node.syntax().clone().into(),
            PostfixOp::IsJsonScalar(node) => node.syntax().clone().into(),
            PostfixOp::IsJsonValue(node) => node.syntax().clone().into(),
            PostfixOp::IsNormalized(node) => node.syntax().clone().into(),
            PostfixOp::IsNotDocument(node) => node.syntax().clone().into(),
            PostfixOp::IsNotJson(node) => node.syntax().clone().into(),
            PostfixOp::IsNotJsonArray(node) => node.syntax().clone().into(),
            PostfixOp::IsNotJsonObject(node) => node.syntax().clone().into(),
            PostfixOp::IsNotJsonScalar(node) => node.syntax().clone().into(),
            PostfixOp::IsNotJsonValue(node) => node.syntax().clone().into(),
            PostfixOp::IsNotNormalized(node) => node.syntax().clone().into(),
            PostfixOp::IsNull(token) => token.clone().into(),
            PostfixOp::NotNull(token) => token.clone().into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PrefixOp {
    CustomOp(ast::CustomOp),
    Minus(SyntaxToken),
    Not(SyntaxToken),
    OperatorCall(ast::OperatorCall),
    Plus(SyntaxToken),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InList {
    Single(ast::Expr),
    Tuple(ast::TupleExpr),
}

impl InList {
    pub fn exprs(&self) -> impl Iterator<Item = ast::Expr> + '_ {
        let (single, tuple) = match self {
            InList::Single(expr) => (Some(expr.clone()), None),
            InList::Tuple(tuple) => (None, Some(tuple)),
        };
        single
            .into_iter()
            .chain(tuple.into_iter().flat_map(ast::TupleExpr::exprs))
    }
}

impl ast::BinExpr {
    pub fn in_list(&self) -> Option<InList> {
        if !matches!(self.op(), Some(BinOp::In(_) | BinOp::NotIn(_))) {
            return None;
        }
        let rhs = self.rhs()?;
        if let ast::Expr::TupleExpr(tuple) = rhs {
            return Some(InList::Tuple(tuple));
        }
        if let ast::Expr::ParenExpr(paren) = rhs
            && paren.select_variant().is_none()
            && let Some(expr) = paren.expr()
        {
            return Some(InList::Single(expr));
        }
        None
    }

    #[inline]
    pub fn lhs(&self) -> Option<ast::Expr> {
        support::children(self.syntax()).next()
    }

    #[inline]
    pub fn rhs(&self) -> Option<ast::Expr> {
        support::children(self.syntax()).nth(1)
    }

    pub fn op(&self) -> Option<BinOp> {
        let lhs = self.lhs()?;
        for child in lhs.syntax().siblings_with_tokens(Direction::Next).skip(1) {
            match child {
                NodeOrToken::Token(token) => {
                    let op = match token.kind() {
                        SyntaxKind::AND_KW => BinOp::And(token),
                        SyntaxKind::CARET => BinOp::Caret(token),
                        SyntaxKind::COLON_EQ => BinOp::ColonEq(token),
                        SyntaxKind::EQ => BinOp::Eq(token),
                        SyntaxKind::ESCAPE_KW => BinOp::Escape(token),
                        SyntaxKind::FAT_ARROW => BinOp::FatArrow(token),
                        SyntaxKind::GTEQ => BinOp::Gteq(token),
                        SyntaxKind::ILIKE_KW => BinOp::Ilike(token),
                        SyntaxKind::IN_KW => BinOp::In(token),
                        SyntaxKind::IS_KW => BinOp::Is(token),
                        SyntaxKind::L_ANGLE => BinOp::LAngle(token),
                        SyntaxKind::LIKE_KW => BinOp::Like(token),
                        SyntaxKind::LTEQ => BinOp::Lteq(token),
                        SyntaxKind::MINUS => BinOp::Minus(token),
                        SyntaxKind::NEQ => BinOp::Neq(token),
                        SyntaxKind::NEQB => BinOp::Neqb(token),
                        SyntaxKind::OR_KW => BinOp::Or(token),
                        SyntaxKind::OVERLAPS_KW => BinOp::Overlaps(token),
                        SyntaxKind::PERCENT => BinOp::Percent(token),
                        SyntaxKind::PLUS => BinOp::Plus(token),
                        SyntaxKind::R_ANGLE => BinOp::RAngle(token),
                        SyntaxKind::SLASH => BinOp::Slash(token),
                        SyntaxKind::STAR => BinOp::Star(token),
                        _ => continue,
                    };
                    return Some(op);
                }
                NodeOrToken::Node(node) => {
                    let op = match node.kind() {
                        SyntaxKind::AT_TIME_ZONE => {
                            BinOp::AtTimeZone(ast::AtTimeZone { syntax: node })
                        }
                        SyntaxKind::COLON_COLON => {
                            BinOp::ColonColon(ast::ColonColon { syntax: node })
                        }
                        SyntaxKind::CUSTOM_OP => BinOp::CustomOp(ast::CustomOp { syntax: node }),
                        SyntaxKind::IS_DISTINCT_FROM => {
                            BinOp::IsDistinctFrom(ast::IsDistinctFrom { syntax: node })
                        }
                        SyntaxKind::IS_NOT => BinOp::IsNot(ast::IsNot { syntax: node }),
                        SyntaxKind::IS_NOT_DISTINCT_FROM => {
                            BinOp::IsNotDistinctFrom(ast::IsNotDistinctFrom { syntax: node })
                        }
                        SyntaxKind::NOT_ILIKE => BinOp::NotIlike(ast::NotIlike { syntax: node }),
                        SyntaxKind::NOT_IN => BinOp::NotIn(ast::NotIn { syntax: node }),
                        SyntaxKind::NOT_LIKE => BinOp::NotLike(ast::NotLike { syntax: node }),
                        SyntaxKind::NOT_SIMILAR_TO => {
                            BinOp::NotSimilarTo(ast::NotSimilarTo { syntax: node })
                        }
                        SyntaxKind::OPERATOR_CALL => {
                            BinOp::OperatorCall(ast::OperatorCall { syntax: node })
                        }
                        SyntaxKind::SIMILAR_TO => BinOp::SimilarTo(ast::SimilarTo { syntax: node }),
                        _ => continue,
                    };
                    return Some(op);
                }
            }
        }
        None
    }
}

impl ast::PrefixExpr {
    pub fn op(&self) -> Option<PrefixOp> {
        for child in self.syntax().children_with_tokens() {
            match child {
                NodeOrToken::Token(token) => {
                    let op = match token.kind() {
                        SyntaxKind::MINUS => PrefixOp::Minus(token),
                        SyntaxKind::NOT_KW => PrefixOp::Not(token),
                        SyntaxKind::PLUS => PrefixOp::Plus(token),
                        _ => continue,
                    };
                    return Some(op);
                }
                NodeOrToken::Node(node) => {
                    let op = match node.kind() {
                        SyntaxKind::CUSTOM_OP => PrefixOp::CustomOp(ast::CustomOp { syntax: node }),
                        SyntaxKind::OPERATOR_CALL => {
                            PrefixOp::OperatorCall(ast::OperatorCall { syntax: node })
                        }
                        _ => continue,
                    };
                    return Some(op);
                }
            }
        }
        None
    }
}

impl ast::PostfixExpr {
    pub fn op(&self) -> Option<PostfixOp> {
        for child in self.syntax().children_with_tokens() {
            match child {
                NodeOrToken::Token(token) => {
                    let op = match token.kind() {
                        SyntaxKind::ISNULL_KW => PostfixOp::IsNull(token),
                        SyntaxKind::NOTNULL_KW => PostfixOp::NotNull(token),
                        _ => continue,
                    };
                    return Some(op);
                }
                NodeOrToken::Node(node) => {
                    let op = match node.kind() {
                        SyntaxKind::AT_LOCAL => PostfixOp::AtLocal(ast::AtLocal { syntax: node }),
                        SyntaxKind::IS_DOCUMENT => {
                            PostfixOp::IsDocument(ast::IsDocument { syntax: node })
                        }
                        SyntaxKind::IS_NOT_DOCUMENT => {
                            PostfixOp::IsNotDocument(ast::IsNotDocument { syntax: node })
                        }
                        SyntaxKind::IS_JSON => PostfixOp::IsJson(ast::IsJson { syntax: node }),
                        SyntaxKind::IS_JSON_ARRAY => {
                            PostfixOp::IsJsonArray(ast::IsJsonArray { syntax: node })
                        }
                        SyntaxKind::IS_JSON_OBJECT => {
                            PostfixOp::IsJsonObject(ast::IsJsonObject { syntax: node })
                        }
                        SyntaxKind::IS_JSON_SCALAR => {
                            PostfixOp::IsJsonScalar(ast::IsJsonScalar { syntax: node })
                        }
                        SyntaxKind::IS_JSON_VALUE => {
                            PostfixOp::IsJsonValue(ast::IsJsonValue { syntax: node })
                        }
                        SyntaxKind::IS_NORMALIZED => {
                            PostfixOp::IsNormalized(ast::IsNormalized { syntax: node })
                        }
                        SyntaxKind::IS_NOT_JSON => {
                            PostfixOp::IsNotJson(ast::IsNotJson { syntax: node })
                        }
                        SyntaxKind::IS_NOT_JSON_ARRAY => {
                            PostfixOp::IsNotJsonArray(ast::IsNotJsonArray { syntax: node })
                        }
                        SyntaxKind::IS_NOT_JSON_OBJECT => {
                            PostfixOp::IsNotJsonObject(ast::IsNotJsonObject { syntax: node })
                        }
                        SyntaxKind::IS_NOT_JSON_SCALAR => {
                            PostfixOp::IsNotJsonScalar(ast::IsNotJsonScalar { syntax: node })
                        }
                        SyntaxKind::IS_NOT_JSON_VALUE => {
                            PostfixOp::IsNotJsonValue(ast::IsNotJsonValue { syntax: node })
                        }
                        SyntaxKind::IS_NOT_NORMALIZED => {
                            PostfixOp::IsNotNormalized(ast::IsNotNormalized { syntax: node })
                        }
                        _ => continue,
                    };
                    return Some(op);
                }
            }
        }

        None
    }
}

impl ast::FieldExpr {
    // We have NameRef as a variant of Expr which complicates things (and it
    // might not be worth it).
    // Rust analyzer doesn't do this so it doesn't have to special case this.
    #[inline]
    pub fn base(&self) -> Option<ast::Expr> {
        support::children(self.syntax()).next()
    }
    #[inline]
    pub fn field(&self) -> Option<ast::NameRef> {
        support::children(self.syntax()).last()
    }
}

impl ast::IndexAccessor {
    #[inline]
    pub fn index(&self) -> Option<ast::Expr> {
        support::child(self.syntax())
    }
}

impl ast::SliceAccessor {
    #[inline]
    pub fn start(&self) -> Option<ast::Expr> {
        let colon = self.colon_token()?;
        support::children(self.syntax())
            .find(|expr: &ast::Expr| expr.syntax().text_range().end() <= colon.text_range().start())
    }

    #[inline]
    pub fn end(&self) -> Option<ast::Expr> {
        let colon = self.colon_token()?;
        support::children(self.syntax())
            .find(|expr: &ast::Expr| expr.syntax().text_range().start() >= colon.text_range().end())
    }
}

impl ast::IndexExpr {
    #[inline]
    pub fn base(&self) -> Option<ast::Expr> {
        support::children(&self.syntax).next()
    }
    #[inline]
    pub fn index(&self) -> Option<ast::Expr> {
        support::children(&self.syntax).nth(1)
    }
}

impl ast::SliceExpr {
    #[inline]
    pub fn base(&self) -> Option<ast::Expr> {
        support::children(&self.syntax).next()
    }

    #[inline]
    pub fn start(&self) -> Option<ast::Expr> {
        // With `select x[1:]`, we have two exprs, `x` and `1`.
        // We skip over the first one, and then we want the second one, but we
        // want to make sure we don't choose the end expr if instead we had:
        // `select x[:1]`
        let colon = self.colon_token()?;
        support::children(&self.syntax)
            .skip(1)
            .find(|expr: &ast::Expr| expr.syntax().text_range().end() <= colon.text_range().start())
    }

    #[inline]
    pub fn end(&self) -> Option<ast::Expr> {
        // We want to make sure we get the last expr after the `:` which is the
        // end of the slice, i.e., `2` in: `select x[:2]`
        let colon = self.colon_token()?;
        support::children(&self.syntax)
            .find(|expr: &ast::Expr| expr.syntax().text_range().start() >= colon.text_range().end())
    }
}

impl ast::RenameValue {
    #[inline]
    pub fn from(&self) -> Option<ast::Literal> {
        support::children(&self.syntax).nth(0)
    }
    #[inline]
    pub fn to(&self) -> Option<ast::Literal> {
        support::children(&self.syntax).nth(1)
    }
}

impl ast::ForeignKeyConstraint {
    #[inline]
    pub fn from_columns(&self) -> Option<ast::ForeignKeyColumnList> {
        support::children(&self.syntax).nth(0)
    }
    #[inline]
    pub fn to_columns(&self) -> Option<ast::ForeignKeyColumnList> {
        support::children(&self.syntax).nth(1)
    }
}

fn second_minus_token(node: &SyntaxNode) -> Option<SyntaxToken> {
    node.children_with_tokens()
        .filter_map(|element| element.into_token())
        .filter(|token| token.kind() == SyntaxKind::MINUS)
        .nth(1)
}

impl ast::EdgeAny {
    pub fn end_minus_token(&self) -> Option<SyntaxToken> {
        second_minus_token(self.syntax())
    }
}

impl ast::EdgeLeft {
    pub fn end_minus_token(&self) -> Option<SyntaxToken> {
        second_minus_token(self.syntax())
    }
}

impl ast::EdgeRight {
    pub fn end_minus_token(&self) -> Option<SyntaxToken> {
        second_minus_token(self.syntax())
    }
}

impl ast::XmlPiFn {
    #[inline]
    pub fn target(&self) -> Option<ast::XmlPiTarget> {
        support::child(&self.syntax)
    }
}

impl ast::BetweenExpr {
    #[inline]
    pub fn target(&self) -> Option<ast::Expr> {
        support::children(&self.syntax).nth(0)
    }
    #[inline]
    pub fn start(&self) -> Option<ast::Expr> {
        support::children(&self.syntax).nth(1)
    }
    #[inline]
    pub fn end(&self) -> Option<ast::Expr> {
        support::children(&self.syntax).nth(2)
    }
}

impl ast::FrameBetween {
    #[inline]
    pub fn start(&self) -> Option<ast::FrameBound> {
        support::children(&self.syntax).nth(0)
    }
    #[inline]
    pub fn end(&self) -> Option<ast::FrameBound> {
        support::children(&self.syntax).nth(1)
    }
}

impl ast::WhenClause {
    #[inline]
    pub fn condition(&self) -> Option<ast::Expr> {
        support::children(&self.syntax).next()
    }
    #[inline]
    pub fn then(&self) -> Option<ast::Expr> {
        support::children(&self.syntax).nth(1)
    }
}

impl ast::ReturningOption {
    #[inline]
    pub fn name(&self) -> Option<ast::TableAlias> {
        match self {
            ast::ReturningOption::ReturningOld(it) => it.name(),
            ast::ReturningOption::ReturningNew(it) => it.name(),
        }
    }
}

impl ast::PlpgsqlDiagItem {
    #[inline]
    pub fn target(&self) -> Option<ast::PlpgsqlDiagTarget> {
        support::child(self.syntax())
    }
}

impl ast::PlpgsqlAssertStmt {
    #[inline]
    pub fn cond(&self) -> Option<ast::PlpgsqlExpr> {
        support::children(&self.syntax).next()
    }

    #[inline]
    pub fn message(&self) -> Option<ast::PlpgsqlExpr> {
        support::children(&self.syntax).nth(1)
    }
}

impl ast::PlpgsqlForRange {
    #[inline]
    pub fn lower(&self) -> Option<ast::PlpgsqlExpr> {
        support::children(&self.syntax).next()
    }

    #[inline]
    pub fn upper(&self) -> Option<ast::PlpgsqlExpr> {
        support::children(&self.syntax).nth(1)
    }

    #[inline]
    pub fn step(&self) -> Option<ast::PlpgsqlExpr> {
        support::children(&self.syntax).nth(2)
    }
}

impl ast::CompoundSelect {
    #[inline]
    pub fn lhs_operand(&self) -> Option<ast::CompoundSelectOperand> {
        support::children(&self.syntax).next()
    }

    #[inline]
    pub fn rhs_operand(&self) -> Option<ast::CompoundSelectOperand> {
        support::children(&self.syntax).nth(1)
    }

    #[inline]
    pub fn lhs(&self) -> Option<ast::SelectVariant> {
        self.lhs_operand()?.select_variant()
    }
    #[inline]
    pub fn rhs(&self) -> Option<ast::SelectVariant> {
        self.rhs_operand()?.select_variant()
    }
    #[inline]
    pub fn op(&self) -> Option<ast::CompoundOp> {
        support::child(&self.syntax)
    }
}

impl ast::CompoundSelectOperand {
    /// The select this operand ultimately wraps, looking through any
    /// parenthesized expressions the parser tagged as `ParenExpr`.
    pub fn select_variant(&self) -> Option<ast::SelectVariant> {
        match self {
            ast::CompoundSelectOperand::SelectVariant(select) => Some(select.clone()),
            ast::CompoundSelectOperand::ParenExpr(paren) => {
                ast::Expr::ParenExpr(paren.clone()).subquery()
            }
        }
    }
}

impl ast::ParenExpr {
    pub fn select_variant(&self) -> Option<ast::SelectVariant> {
        self.syntax().children().find_map(ast::SelectVariant::cast)
    }
}

impl ast::NameRef {
    #[inline]
    pub fn text(&self) -> Cow<'_, str> {
        normalize_name_node(self.syntax())
    }

    #[inline]
    pub fn is_quoted(&self) -> bool {
        is_quoted_name_node(self.syntax())
    }

    fn first_token_kind(&self) -> Option<SyntaxKind> {
        self.syntax().first_token().map(|token| token.kind())
    }

    pub fn sql_value_function(&self) -> Option<SqlValueFunction> {
        let function = match self.first_token_kind()? {
            SyntaxKind::CURRENT_CATALOG_KW => SqlValueFunction::CurrentCatalog,
            SyntaxKind::CURRENT_DATE_KW => SqlValueFunction::CurrentDate,
            SyntaxKind::CURRENT_ROLE_KW => SqlValueFunction::CurrentRole,
            SyntaxKind::CURRENT_SCHEMA_KW => SqlValueFunction::CurrentSchema,
            SyntaxKind::CURRENT_TIME_KW => SqlValueFunction::CurrentTime,
            SyntaxKind::CURRENT_TIMESTAMP_KW => SqlValueFunction::CurrentTimestamp,
            SyntaxKind::CURRENT_USER_KW => SqlValueFunction::CurrentUser,
            SyntaxKind::LOCALTIME_KW => SqlValueFunction::Localtime,
            SyntaxKind::LOCALTIMESTAMP_KW => SqlValueFunction::Localtimestamp,
            SyntaxKind::SESSION_USER_KW => SqlValueFunction::SessionUser,
            SyntaxKind::SYSTEM_USER_KW => SqlValueFunction::SystemUser,
            SyntaxKind::USER_KW => SqlValueFunction::User,
            _ => return None,
        };
        Some(function)
    }

    pub fn range_bound_keyword(&self) -> Option<RangeBoundKeyword> {
        match self.first_token_kind()? {
            SyntaxKind::MINVALUE_KW => Some(RangeBoundKeyword::MinValue),
            SyntaxKind::MAXVALUE_KW => Some(RangeBoundKeyword::MaxValue),
            _ => None,
        }
    }

    pub fn function_like_keyword(&self) -> Option<FunctionLikeKeyword> {
        let keyword = match self.first_token_kind()? {
            SyntaxKind::COALESCE_KW => FunctionLikeKeyword::Coalesce,
            SyntaxKind::GREATEST_KW => FunctionLikeKeyword::Greatest,
            SyntaxKind::GROUPING_KW => FunctionLikeKeyword::Grouping,
            SyntaxKind::LEAST_KW => FunctionLikeKeyword::Least,
            SyntaxKind::MERGE_ACTION_KW => FunctionLikeKeyword::MergeAction,
            SyntaxKind::NULLIF_KW => FunctionLikeKeyword::Nullif,
            SyntaxKind::XMLCONCAT_KW => FunctionLikeKeyword::XmlConcat,
            _ => return None,
        };
        Some(keyword)
    }
}

impl ast::RuleEvent {
    pub fn kind(&self) -> Option<RuleEventKind> {
        if self.select_token().is_some() {
            Some(RuleEventKind::Select)
        } else if self.insert_token().is_some() {
            Some(RuleEventKind::Insert)
        } else if self.update_token().is_some() {
            Some(RuleEventKind::Update)
        } else if self.delete_token().is_some() {
            Some(RuleEventKind::Delete)
        } else {
            None
        }
    }
}

impl ast::PartitionStrategy {
    pub fn kind(&self) -> Option<PartitionStrategyKind> {
        if self.range_token().is_some() {
            return Some(PartitionStrategyKind::Range);
        }
        let ident = self.ident_token()?;
        let text = ident.text();
        if text.eq_ignore_ascii_case("hash") {
            Some(PartitionStrategyKind::Hash)
        } else if text.eq_ignore_ascii_case("list") {
            Some(PartitionStrategyKind::List)
        } else {
            None
        }
    }
}

impl ast::Role {
    pub fn kind(&self) -> Option<RoleKind> {
        if self.current_role_token().is_some() {
            Some(RoleKind::CurrentRole)
        } else if self.current_user_token().is_some() {
            Some(RoleKind::CurrentUser)
        } else if self.session_user_token().is_some() {
            Some(RoleKind::SessionUser)
        } else if self.syntax().first_token().is_some() {
            Some(RoleKind::Name)
        } else {
            None
        }
    }
}

impl ast::VertexOrEdge {
    pub fn kind(&self) -> Option<VertexOrEdgeKind> {
        if self.vertex_token().is_some() || self.node_token().is_some() {
            Some(VertexOrEdgeKind::Vertex)
        } else if self.edge_token().is_some() || self.relationship_token().is_some() {
            Some(VertexOrEdgeKind::Edge)
        } else {
            None
        }
    }
}

impl ast::ColumnName {
    #[inline]
    pub fn text(&self) -> Cow<'_, str> {
        normalize_name_node(self.syntax())
    }

    #[inline]
    pub fn is_quoted(&self) -> bool {
        is_quoted_name_node(self.syntax())
    }
}

impl ast::PathSegment {
    #[inline]
    pub fn text(&self) -> Cow<'_, str> {
        normalize_name_node(self.syntax())
    }

    #[inline]
    pub fn is_quoted(&self) -> bool {
        is_quoted_name_node(self.syntax())
    }
}

impl ast::PathSegmentRef {
    #[inline]
    pub fn text(&self) -> Cow<'_, str> {
        normalize_name_node(self.syntax())
    }

    #[inline]
    pub fn is_quoted(&self) -> bool {
        is_quoted_name_node(self.syntax())
    }
}

pub fn is_quoted_name_node(node: &SyntaxNode) -> bool {
    let mut first = None;
    let mut second = None;
    node.text().for_each_chunk(|chunk| {
        if second.is_some() {
            return;
        }
        for ch in chunk.chars() {
            if first.is_none() {
                first = Some(ch);
            } else {
                second = Some(ch);
                break;
            }
        }
    });
    matches!(
        (first, second),
        (Some('u' | 'U'), Some('"')) | (Some('"'), Some(_))
    )
}

pub struct LanguageName {
    pub name: SmolStr,
    pub range: TextRange,
}

fn language_name(
    language_ref: Option<ast::LanguageRef>,
    literal: Option<ast::Literal>,
) -> Option<LanguageName> {
    if let Some(language_ref) = language_ref {
        return Some(LanguageName {
            name: SmolStr::new(normalize_name_node(language_ref.syntax())),
            range: language_ref.syntax().text_range(),
        });
    }

    let literal = literal?;
    Some(LanguageName {
        name: SmolStr::new(literal.decoded_value()?.text()),
        range: literal.syntax().text_range(),
    })
}

impl ast::TransactionModeList {
    pub fn read_only(&self) -> Option<bool> {
        self.transaction_modes()
            .filter_map(|mode| match mode {
                ast::TransactionMode::ReadOnly(_) => Some(true),
                ast::TransactionMode::ReadWrite(_) => Some(false),
                ast::TransactionMode::Deferrable(_)
                | ast::TransactionMode::NotDeferrable(_)
                | ast::TransactionMode::ReadCommitted(_)
                | ast::TransactionMode::ReadUncommitted(_)
                | ast::TransactionMode::RepeatableRead(_)
                | ast::TransactionMode::Serializable(_) => None,
            })
            .last()
    }
}

impl ast::Stmt {
    pub fn is_dml(&self) -> bool {
        matches!(
            self,
            ast::Stmt::Insert(_)
                | ast::Stmt::Update(_)
                | ast::Stmt::Delete(_)
                | ast::Stmt::Merge(_)
        )
    }

    pub fn dml_target(&self) -> Option<ast::PathRef> {
        if let ast::Stmt::Insert(insert) = self {
            insert.relation_name_ref().and_then(|name| name.path_ref())
        } else if let ast::Stmt::Update(update) = self {
            update
                .relation_name()
                .and_then(|name| name.relation_name_ref())
                .and_then(|name| name.path_ref())
        } else if let ast::Stmt::Delete(delete) = self {
            delete
                .relation_name()
                .and_then(|name| name.relation_name_ref())
                .and_then(|name| name.path_ref())
        } else if let ast::Stmt::Merge(merge) = self {
            merge
                .table_relation_name()
                .and_then(|name| name.table_name_ref())
                .and_then(|name| name.path_ref())
        } else {
            None
        }
    }
}

impl ast::FdwOptionList {
    pub fn handler(&self) -> Option<bool> {
        self.fdw_options()
            .filter_map(|option| match option {
                ast::FdwOption::OptionHandler(_) => Some(true),
                ast::FdwOption::OptionNoHandler(_) => Some(false),
                ast::FdwOption::OptionValidator(_)
                | ast::FdwOption::OptionNoValidator(_)
                | ast::FdwOption::OptionConnection(_)
                | ast::FdwOption::OptionNoConnection(_)
                | ast::FdwOption::OptionAlterOptionList(_) => None,
            })
            .last()
    }
}

impl ast::FuncOptionList {
    pub fn volatility(&self) -> Option<ast::VolatilityFuncOption> {
        self.options().find_map(|option| match option {
            ast::FuncOption::VolatilityFuncOption(volatility) => Some(volatility),
            ast::FuncOption::AsFuncOption(_)
            | ast::FuncOption::CalledOnNullInputFuncOption(_)
            | ast::FuncOption::CostFuncOption(_)
            | ast::FuncOption::LanguageFuncOption(_)
            | ast::FuncOption::LeakproofFuncOption(_)
            | ast::FuncOption::NotLeakproofFuncOption(_)
            | ast::FuncOption::ParallelFuncOption(_)
            | ast::FuncOption::ResetFuncOption(_)
            | ast::FuncOption::ReturnsNullOnNullInputFuncOption(_)
            | ast::FuncOption::RowsFuncOption(_)
            | ast::FuncOption::SecurityDefinerFuncOption(_)
            | ast::FuncOption::SecurityInvokerFuncOption(_)
            | ast::FuncOption::SetFuncOption(_)
            | ast::FuncOption::StrictFuncOption(_)
            | ast::FuncOption::SupportFuncOption(_)
            | ast::FuncOption::TransformFuncOption(_)
            | ast::FuncOption::WindowFuncOption(_) => None,
        })
    }
}

impl ast::LanguageFuncOption {
    pub fn language_name(&self) -> Option<LanguageName> {
        language_name(self.language_ref(), self.literal())
    }
}

impl ast::DoLanguage {
    pub fn language_name(&self) -> Option<LanguageName> {
        language_name(self.language_ref(), self.literal())
    }
}

// TODO: return a NewType wrapper around String?
pub fn normalize_name_node(node: &SyntaxNode) -> Cow<'_, str> {
    let mut tokens = node
        .green()
        .children()
        .filter_map(NodeOrToken::into_token)
        .filter(|t| !Sql::kind_from_raw(t.kind()).is_trivia());

    let Some(mut ident_token) = tokens.next() else {
        return Cow::Borrowed("");
    };
    // Support some deprecated syntax where you can plop a `group` keyword
    // before a role name.
    if node.kind() == SyntaxKind::ROLE_REF
        && Sql::kind_from_raw(ident_token.kind()) == SyntaxKind::GROUP_KW
    {
        let Some(role_name) = tokens.next() else {
            return Cow::Borrowed("");
        };
        ident_token = role_name;
    }
    let raw = ident_token.text();

    let unicode_inner = raw
        .strip_prefix(['u', 'U'])
        .and_then(|s| s.strip_prefix("&\""))
        .and_then(|s| s.strip_suffix('"'));

    if let Some(inner) = unicode_inner {
        let mut escape_char = '\\';
        if let Some(uesc) = tokens.next()
            && Sql::kind_from_raw(uesc.kind()) == SyntaxKind::UESCAPE_KW
            && let Some(token) = tokens.next()
            && let Some(ch) = uescape_char(token.text())
        {
            escape_char = ch;
        }

        let inner = unescape_quoted_ident(inner);
        let mut result = String::with_capacity(inner.len());
        escape_unicode_esc_str(&inner, escape_char, |_range, r| {
            if let Ok(ch) = r {
                result.push(ch);
            }
        });
        return Cow::Owned(result);
    }

    if let Some(inner) = raw.strip_prefix('"').and_then(|t| t.strip_suffix('"')) {
        return unescape_quoted_ident(inner);
    }

    if raw.bytes().any(|b| b.is_ascii_uppercase()) {
        Cow::Owned(raw.to_ascii_lowercase())
    } else {
        Cow::Borrowed(raw)
    }
}

fn unescape_quoted_ident(inner: &str) -> Cow<'_, str> {
    if inner.contains(r#""""#) {
        Cow::Owned(inner.replace(r#""""#, "\""))
    } else {
        Cow::Borrowed(inner)
    }
}

impl ast::PlpgsqlOptionValue {
    #[inline]
    pub fn text(&self) -> Cow<'_, str> {
        normalize_name_node(self.syntax())
    }
}

impl ast::VarcharType {
    #[inline]
    pub fn text(&self) -> &str {
        text_of_first_token(self.syntax())
    }
}

impl ast::CharacterType {
    #[inline]
    pub fn text(&self) -> &str {
        text_of_first_token(self.syntax())
    }
}

fn string_literal_contents(token: &SyntaxToken) -> Option<&str> {
    match token.kind() {
        SyntaxKind::STRING => token.text().strip_prefix('\'')?.strip_suffix('\''),
        SyntaxKind::ESC_STRING | SyntaxKind::NATIONAL_STRING => {
            token.text().get(2..)?.strip_suffix('\'')
        }
        SyntaxKind::UNICODE_ESC_STRING => token.text().get(3..)?.strip_suffix('\''),
        SyntaxKind::DOLLAR_QUOTED_STRING => {
            let text = token.text();
            let rest = text.strip_prefix('$')?;
            let tag_len = rest.find('$')?;
            let delimiter = text.get(..=tag_len + 1)?;
            text.get(delimiter.len()..)?.strip_suffix(delimiter)
        }
        _ => None,
    }
}

fn option_bool_value(token: &SyntaxToken) -> Option<bool> {
    match token.kind() {
        SyntaxKind::TRUE_KW | SyntaxKind::ON_KW | SyntaxKind::YES_KW => Some(true),
        SyntaxKind::FALSE_KW | SyntaxKind::OFF_KW | SyntaxKind::NO_KW => Some(false),
        SyntaxKind::INT_NUMBER => match token.text() {
            "1" => Some(true),
            "0" => Some(false),
            _ => None,
        },
        SyntaxKind::STRING
        | SyntaxKind::ESC_STRING
        | SyntaxKind::NATIONAL_STRING
        | SyntaxKind::UNICODE_ESC_STRING
        | SyntaxKind::DOLLAR_QUOTED_STRING => {
            let text = string_literal_contents(token)?;
            if text.eq_ignore_ascii_case("true") || text.eq_ignore_ascii_case("on") {
                Some(true)
            } else if text.eq_ignore_ascii_case("false") || text.eq_ignore_ascii_case("off") {
                Some(false)
            } else {
                None
            }
        }
        _ => None,
    }
}

impl ast::Path {
    pub fn segments(&self) -> impl Iterator<Item = ast::AnyName> + use<> {
        self.qualifier()
            .into_iter()
            .flat_map(|qualifier| qualifier.segments())
            .map(ast::AnyName::PathSegmentRef)
            .chain(self.segment().map(ast::AnyName::PathSegment))
    }
}

impl ast::PathRef {
    pub fn unqualified_segment(&self) -> Option<ast::PathSegmentRef> {
        if self.qualifier().is_some() {
            return None;
        }
        self.segment()
    }

    pub fn segments(&self) -> impl Iterator<Item = ast::PathSegmentRef> + use<> {
        let last = self.syntax().clone();
        let mut first = self.clone();
        while let Some(qualifier) = first.qualifier() {
            first = qualifier;
        }
        std::iter::successors(Some(first), move |path| {
            if path.syntax() == &last {
                None
            } else {
                path.syntax().parent().and_then(ast::PathRef::cast)
            }
        })
        .filter_map(|path| path.segment())
    }
}

impl ast::Column {
    pub fn collate(&self) -> Option<ast::Collate> {
        self.clauses().find_map(|clause| match clause {
            ast::ColumnClause::Collate(collate) => Some(collate),
            ast::ColumnClause::AlterOptionList(_)
            | ast::ColumnClause::ColumnConstraint(_)
            | ast::ColumnClause::CompressionMethod(_)
            | ast::ColumnClause::Storage(_)
            | ast::ColumnClause::WithOptions(_) => None,
        })
    }
}

impl ast::AddColumn {
    pub fn collate(&self) -> Option<ast::Collate> {
        self.clauses().find_map(|clause| match clause {
            ast::ColumnClause::Collate(collate) => Some(collate),
            ast::ColumnClause::AlterOptionList(_)
            | ast::ColumnClause::ColumnConstraint(_)
            | ast::ColumnClause::CompressionMethod(_)
            | ast::ColumnClause::Storage(_)
            | ast::ColumnClause::WithOptions(_) => None,
        })
    }

    pub fn constraints(&self) -> impl Iterator<Item = ast::Constraint> {
        self.clauses().filter_map(|clause| match clause {
            ast::ColumnClause::ColumnConstraint(constraint) => Some(constraint.into()),
            ast::ColumnClause::AlterOptionList(_)
            | ast::ColumnClause::Collate(_)
            | ast::ColumnClause::CompressionMethod(_)
            | ast::ColumnClause::Storage(_)
            | ast::ColumnClause::WithOptions(_) => None,
        })
    }
}

impl ast::CreateDomain {
    pub fn collate(&self) -> Option<ast::Collate> {
        self.domain_qualifiers()
            .find_map(|qualifier| match qualifier {
                ast::DomainQualifier::Collate(collate) => Some(collate),
                ast::DomainQualifier::Constraint(_) => None,
            })
    }
}

impl ast::IntervalQualifier {
    pub fn fields(&self) -> IntervalFields {
        match self {
            ast::IntervalQualifier::IntervalYear(_) => IntervalFields::Year,
            ast::IntervalQualifier::IntervalMonth(month) => match month.year_token() {
                Some(_) => IntervalFields::YearToMonth,
                None => IntervalFields::Month,
            },
            ast::IntervalQualifier::IntervalDay(_) => IntervalFields::Day,
            ast::IntervalQualifier::IntervalHour(hour) => match hour.day_token() {
                Some(_) => IntervalFields::DayToHour,
                None => IntervalFields::Hour,
            },
            ast::IntervalQualifier::IntervalMinute(minute) => {
                if minute.day_token().is_some() {
                    IntervalFields::DayToMinute
                } else if minute.hour_token().is_some() {
                    IntervalFields::HourToMinute
                } else {
                    IntervalFields::Minute
                }
            }
            ast::IntervalQualifier::IntervalSecond(second) => {
                if second.day_token().is_some() {
                    IntervalFields::DayToSecond
                } else if second.hour_token().is_some() {
                    IntervalFields::HourToSecond
                } else if second.minute_token().is_some() {
                    IntervalFields::MinuteToSecond
                } else {
                    IntervalFields::Second
                }
            }
        }
    }
}

impl ast::Type {
    pub fn element_type(&self) -> Option<ast::Type> {
        let mut ty = self.clone();
        while let ast::Type::ArrayType(array_type) = ty {
            ty = array_type.ty()?;
        }
        Some(ty)
    }

    pub fn path_ref(&self) -> Option<ast::PathRef> {
        match self {
            ast::Type::PathType(path_type) => path_type.path_ref(),
            _ => None,
        }
    }

    pub fn builtin_type_name(&self) -> Option<&'static str> {
        match self {
            ast::Type::ArrayType(_) | ast::Type::SetofType(_) => None,
            ast::Type::PathType(path_type) => path_type.keyword_type_name(),
            ast::Type::BitType(_) => Some("bit"),
            ast::Type::BitVaryingType(_) => Some("varbit"),
            ast::Type::CharacterType(_) => Some("bpchar"),
            ast::Type::DoubleType(_) => Some("float8"),
            ast::Type::IntervalType(_) => Some("interval"),
            ast::Type::TimeType(time) => match time.timezone() {
                Some(ast::Timezone::WithTimezone(_)) => Some("timetz"),
                Some(ast::Timezone::WithoutTimezone(_)) | None => Some("time"),
            },
            ast::Type::TimestampType(timestamp) => match timestamp.timezone() {
                Some(ast::Timezone::WithTimezone(_)) => Some("timestamptz"),
                Some(ast::Timezone::WithoutTimezone(_)) | None => Some("timestamp"),
            },
            ast::Type::VarcharType(_) => Some("varchar"),
        }
    }

    pub fn serial_type_name(&self) -> Option<&'static str> {
        let segment = self.path_ref()?.unqualified_segment()?;
        match segment.text().as_ref() {
            "smallserial" | "serial2" => Some("int2"),
            "serial" | "serial4" => Some("int4"),
            "bigserial" | "serial8" => Some("int8"),
            _ => None,
        }
    }
}

pub const KEYWORD_TYPE_NAMES: &[&str] = &[
    "int", "integer", "smallint", "bigint", "real", "float", "dec", "decimal", "numeric",
    "boolean", "json",
];

impl ast::PathType {
    pub fn keyword_type_name(&self) -> Option<&'static str> {
        let segment = self.path_ref()?.unqualified_segment()?;
        if segment.ident_token().is_some() {
            return None;
        }
        let name = match segment.text().as_ref() {
            "int" | "integer" => "int4",
            "smallint" => "int2",
            "bigint" => "int8",
            "real" => "float4",
            "float" => {
                let precision = self
                    .arg_list()
                    .and_then(|args| args.args().next())
                    .and_then(|arg| {
                        u32::try_from(arg.expr()?.as_literal()?.integer_value_u64()?).ok()
                    });
                if precision.is_some_and(|precision| precision <= 24) {
                    "float4"
                } else {
                    "float8"
                }
            }
            "dec" | "decimal" | "numeric" => "numeric",
            "boolean" => "bool",
            "json" => "json",
            _ => return None,
        };
        Some(name)
    }
}

impl ast::PathPattern {
    pub fn primaries(&self) -> impl Iterator<Item = ast::PathPrimary> + use<> {
        let mut stack = SmallVec::<[ast::AstChildren<ast::PathFactor>; 1]>::new();
        stack.push(self.path_factors());
        std::iter::from_fn(move || {
            loop {
                let factors = stack.last_mut()?;
                let Some(factor) = factors.next() else {
                    stack.pop();
                    continue;
                };
                let Some(primary) = factor.path_primary() else {
                    continue;
                };
                if let ast::PathPrimary::ParenGraphPattern(paren) = &primary
                    && let Some(inner) = paren.path_pattern()
                {
                    stack.push(inner.path_factors());
                }
                return Some(primary);
            }
        })
    }
}

impl ast::PathPrimary {
    pub fn where_clause(&self) -> Option<ast::WhereClause> {
        match self {
            ast::PathPrimary::VertexPattern(vertex) => vertex.where_clause(),
            ast::PathPrimary::EdgeAny(edge) => edge.where_clause(),
            ast::PathPrimary::EdgeLeft(edge) => edge.where_clause(),
            ast::PathPrimary::EdgeRight(edge) => edge.where_clause(),
            ast::PathPrimary::ParenGraphPattern(paren) => paren.where_clause(),
        }
    }
}

impl ast::AlterColumn {
    pub fn is_set_type(&self) -> bool {
        matches!(self.option(), Some(ast::AlterColumnOption::SetType(_)))
    }
}

impl ast::ExplainMode {
    pub fn is_analyze(&self) -> bool {
        match self {
            ast::ExplainMode::ExplainAnalyze(_) => true,
            ast::ExplainMode::ExplainOptionList(list) => list
                .explain_options()
                .filter(|option| {
                    option
                        .explain_option_name()
                        .is_some_and(|name| matches!(name.text().as_ref(), "analyze" | "analyse"))
                })
                .last()
                .is_some_and(|option| {
                    option
                        .explain_option_value()
                        .is_none_or(|value| value.bool_value() != Some(false))
                }),
            ast::ExplainMode::ExplainVerbose(_) => false,
        }
    }
}

impl ast::VacuumOptionValue {
    pub fn bool_value(&self) -> Option<bool> {
        option_bool_value(&self.syntax().first_token()?)
    }
}

impl ast::ExplainOptionValue {
    pub fn bool_value(&self) -> Option<bool> {
        option_bool_value(&self.syntax().first_token()?)
    }
}

impl ast::ReindexTarget {
    pub fn concurrently_token(&self) -> Option<SyntaxToken> {
        match self {
            ast::ReindexTarget::ReindexTargetDatabase(it) => it.concurrently_token(),
            ast::ReindexTarget::ReindexTargetIndex(it) => it.concurrently_token(),
            ast::ReindexTarget::ReindexTargetSchema(it) => it.concurrently_token(),
            ast::ReindexTarget::ReindexTargetSystem(it) => it.concurrently_token(),
            ast::ReindexTarget::ReindexTargetTable(it) => it.concurrently_token(),
        }
    }
}

impl ast::Reindex {
    pub fn is_concurrently(&self) -> bool {
        self.concurrently_range().is_some()
    }

    pub fn concurrently_range(&self) -> Option<TextRange> {
        if let Some(token) = self
            .reindex_target()
            .and_then(|target| target.concurrently_token())
        {
            return Some(token.text_range());
        }
        self.reindex_option_list()?
            .reindex_options()
            .find_map(|option| match option {
                ast::ReindexOption::ReindexOptionConcurrently(option) => option
                    .expr()
                    .is_none_or(|expr| {
                        !matches!(expr, ast::Expr::Literal(literal) if literal.bool_value() == Some(false))
                    })
                    .then(|| option.syntax().text_range()),
                ast::ReindexOption::ReindexOptionTablespace(_)
                | ast::ReindexOption::ReindexOptionVerbose(_) => None,
            })
    }
}

impl ast::Vacuum {
    pub fn is_full(&self) -> bool {
        self.full_token().is_some()
            // TODO: we need a better way of handling option lists
            || self.vacuum_option_list().is_some_and(|opt_list| {
                opt_list.vacuum_options().any(|opt| {
                    opt.vacuum_option_name().is_some_and(|name| {
                        name.syntax()
                            .first_token()
                            .is_some_and(|token| token.text().eq_ignore_ascii_case("full"))
                    }) && opt
                        .vacuum_option_value()
                        .is_none_or(|value| value.bool_value() != Some(false))
                })
            })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpSigOperand {
    None(SyntaxToken),
    Type(ast::Type),
}

impl OpSigOperand {
    pub fn syntax(&self) -> SyntaxElement {
        match self {
            OpSigOperand::None(token) => token.clone().into(),
            OpSigOperand::Type(ty) => ty.syntax().clone().into(),
        }
    }
}

impl ast::OpSig {
    pub fn lhs(&self) -> Option<OpSigOperand> {
        self.operand(false)
    }

    pub fn rhs(&self) -> Option<OpSigOperand> {
        self.operand(true)
    }

    fn operand(&self, right: bool) -> Option<OpSigOperand> {
        let mut after_comma = false;
        for element in self.syntax().children_with_tokens() {
            match element {
                NodeOrToken::Token(token) if token.kind() == SyntaxKind::COMMA => {
                    after_comma = true;
                }
                NodeOrToken::Token(token)
                    if token.kind() == SyntaxKind::NONE_KW && after_comma == right =>
                {
                    return Some(OpSigOperand::None(token));
                }
                NodeOrToken::Node(node) if after_comma == right => {
                    if let Some(ty) = ast::Type::cast(node) {
                        return Some(OpSigOperand::Type(ty));
                    }
                }
                NodeOrToken::Token(_) | NodeOrToken::Node(_) => {}
            }
        }
        None
    }
}

fn operator_name(
    node: &SyntaxNode,
    range: TextRange,
    tokens: impl Iterator<Item = SyntaxToken>,
) -> Cow<'_, str> {
    let text = &node.green().text()[range - node.text_range().start()];
    let mut owned: Option<String> = None;
    for token in tokens {
        if token.kind().is_trivia() {
            if owned.is_none() {
                let end = token.text_range().start() - range.start();
                owned = Some(text[..usize::from(end)].to_owned());
            }
        } else if let Some(owned) = &mut owned {
            owned.push_str(token.text());
        }
    }
    let text = match owned {
        Some(owned) => Cow::Owned(owned),
        None => Cow::Borrowed(text),
    };
    if text == "!=" {
        Cow::Borrowed("<>")
    } else {
        text
    }
}

impl ast::Op {
    pub fn operator_name_range(&self) -> TextRange {
        let range = self.syntax().text_range();
        match self.path_ref() {
            Some(path) => TextRange::new(path.syntax().text_range().end(), range.end()),
            None => range,
        }
    }

    pub fn operator_name(&self) -> Cow<'_, str> {
        let range = self.operator_name_range();
        operator_name(
            self.syntax(),
            range,
            self.syntax()
                .descendants_with_tokens()
                .filter_map(|element| element.into_token())
                .filter(|token| range.contains_range(token.text_range())),
        )
    }
}

impl ast::CustomOp {
    pub fn operator_name(&self) -> Cow<'_, str> {
        operator_name(self.syntax(), self.syntax().text_range(), self.tokens())
    }
}

impl ast::AttributeValue {
    pub fn text(&self) -> String {
        match self.literal().and_then(|literal| literal.string_value()) {
            Some(text) => text,
            None => self.syntax().text().to_string(),
        }
    }

    pub fn operator_name(&self) -> Cow<'_, str> {
        operator_name(
            self.syntax(),
            self.syntax().text_range(),
            self.syntax()
                .descendants_with_tokens()
                .filter_map(|element| element.into_token()),
        )
    }
}

impl ast::CastSig {
    #[inline]
    pub fn lhs(&self) -> Option<ast::Type> {
        support::children(self.syntax()).next()
    }

    #[inline]
    pub fn rhs(&self) -> Option<ast::Type> {
        support::children(self.syntax()).nth(1)
    }
}

impl ast::ObjectOperator {
    #[inline]
    pub fn lhs(&self) -> Option<ast::Type> {
        support::children(self.syntax()).next()
    }

    #[inline]
    pub fn rhs(&self) -> Option<ast::Type> {
        support::children(self.syntax()).nth(1)
    }
}

impl ast::OpClassOptionOperator {
    #[inline]
    pub fn lhs(&self) -> Option<ast::Type> {
        support::children(self.syntax()).next()
    }

    #[inline]
    pub fn rhs(&self) -> Option<ast::Type> {
        support::children(self.syntax()).nth(1)
    }
}

impl ast::CreateConversion {
    /// The source encoding.
    #[inline]
    pub fn for_(&self) -> Option<ast::Literal> {
        support::children(self.syntax()).next()
    }

    /// The destination encoding.
    #[inline]
    pub fn to(&self) -> Option<ast::Literal> {
        support::children(self.syntax()).nth(1)
    }
}

impl ast::ExtractFieldName {
    pub fn text(&self) -> Cow<'_, str> {
        normalize_name_node(self.syntax())
    }
}

impl ast::JsonNullOnNull {
    #[inline]
    pub fn on_null_token(&self) -> Option<SyntaxToken> {
        self.syntax()
            .children_with_tokens()
            .filter_map(|element| element.into_token())
            .filter(|token| token.kind() == SyntaxKind::NULL_KW)
            .nth(1)
    }
}

impl ast::JsonTable {
    pub fn document_expr(&self) -> Option<ast::Expr> {
        support::children(self.syntax()).next()
    }

    pub fn path_expr(&self) -> Option<ast::Expr> {
        support::children(self.syntax()).nth(1)
    }
}

impl ast::JsonTablePlanJoin {
    pub fn lhs(&self) -> Option<ast::JsonTablePlan> {
        support::children(self.syntax()).next()
    }

    pub fn rhs(&self) -> Option<ast::JsonTablePlan> {
        support::children(self.syntax()).nth(1)
    }
}

impl ast::JsonExistsFn {
    #[inline]
    pub fn document(&self) -> Option<ast::Expr> {
        support::children(self.syntax()).next()
    }

    #[inline]
    pub fn path(&self) -> Option<ast::Expr> {
        support::children(self.syntax()).nth(1)
    }
}

impl ast::JsonQueryFn {
    #[inline]
    pub fn document(&self) -> Option<ast::Expr> {
        support::children(self.syntax()).next()
    }

    #[inline]
    pub fn path(&self) -> Option<ast::Expr> {
        support::children(self.syntax()).nth(1)
    }
}

impl ast::JsonValueFn {
    #[inline]
    pub fn document(&self) -> Option<ast::Expr> {
        support::children(self.syntax()).next()
    }

    #[inline]
    pub fn path(&self) -> Option<ast::Expr> {
        support::children(self.syntax()).nth(1)
    }
}

impl ast::PositionFn {
    #[inline]
    pub fn pos(&self) -> Option<ast::Expr> {
        support::children(self.syntax()).next()
    }

    #[inline]
    pub fn string(&self) -> Option<ast::Expr> {
        support::children(self.syntax()).nth(1)
    }
}

impl ast::SubstringForFrom {
    #[inline]
    pub fn string(&self) -> Option<ast::Expr> {
        support::children(self.syntax()).next()
    }

    #[inline]
    pub fn count(&self) -> Option<ast::Expr> {
        support::children(self.syntax()).nth(1)
    }

    #[inline]
    pub fn start(&self) -> Option<ast::Expr> {
        support::children(self.syntax()).nth(2)
    }
}

impl ast::SubstringFromFor {
    #[inline]
    pub fn string(&self) -> Option<ast::Expr> {
        support::children(self.syntax()).next()
    }

    #[inline]
    pub fn start(&self) -> Option<ast::Expr> {
        support::children(self.syntax()).nth(1)
    }

    #[inline]
    pub fn count(&self) -> Option<ast::Expr> {
        support::children(self.syntax()).nth(2)
    }
}

impl ast::SubstringSimilarEscape {
    #[inline]
    pub fn string(&self) -> Option<ast::Expr> {
        support::children(self.syntax()).next()
    }

    #[inline]
    pub fn pattern(&self) -> Option<ast::Expr> {
        support::children(self.syntax()).nth(1)
    }

    #[inline]
    pub fn escape(&self) -> Option<ast::Expr> {
        support::children(self.syntax()).nth(2)
    }
}

impl ast::OverlayPlacing {
    #[inline]
    pub fn string(&self) -> Option<ast::Expr> {
        support::children(self.syntax()).next()
    }

    #[inline]
    pub fn placing(&self) -> Option<ast::Expr> {
        support::children(self.syntax()).nth(1)
    }

    #[inline]
    pub fn from(&self) -> Option<ast::Expr> {
        support::children(self.syntax()).nth(2)
    }

    #[inline]
    pub fn for_(&self) -> Option<ast::Expr> {
        support::children(self.syntax()).nth(3)
    }
}

impl ast::PartitionForValuesFrom {
    #[inline]
    pub fn from(&self) -> Option<ast::PartitionFromValues> {
        support::child(self.syntax())
    }

    #[inline]
    pub fn to(&self) -> Option<ast::PartitionToValues> {
        support::child(self.syntax())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartitionBoundList {
    In,
    From,
    To,
}

pub struct PartitionBoundExpr {
    pub list: PartitionBoundList,
    pub key_position: usize,
    pub expr: ast::Expr,
}

impl ast::PartitionType {
    pub fn exprs(&self) -> impl Iterator<Item = PartitionBoundExpr> {
        let (values, from, to) = match self {
            ast::PartitionType::PartitionForValuesIn(values_in) => {
                (Some(values_in.exprs()), None, None)
            }
            ast::PartitionType::PartitionForValuesFrom(from_to) => (
                None,
                from_to.from().map(|from| from.exprs()),
                from_to.to().map(|to| to.exprs()),
            ),
            ast::PartitionType::PartitionForValuesWith(_)
            | ast::PartitionType::PartitionDefault(_) => (None, None, None),
        };
        let values = values.into_iter().flatten().map(|expr| PartitionBoundExpr {
            list: PartitionBoundList::In,
            key_position: 0,
            expr,
        });
        let from = from
            .into_iter()
            .flatten()
            .enumerate()
            .map(|(key_position, expr)| PartitionBoundExpr {
                list: PartitionBoundList::From,
                key_position,
                expr,
            });
        let to = to
            .into_iter()
            .flatten()
            .enumerate()
            .map(|(key_position, expr)| PartitionBoundExpr {
                list: PartitionBoundList::To,
                key_position,
                expr,
            });
        values.chain(from).chain(to)
    }
}

impl ast::PortionFromTo {
    #[inline]
    pub fn from(&self) -> Option<ast::Expr> {
        support::children(self.syntax()).next()
    }

    #[inline]
    pub fn to(&self) -> Option<ast::Expr> {
        support::children(self.syntax()).nth(1)
    }
}

impl ast::ReplaceDictionary {
    #[inline]
    pub fn before(&self) -> Option<ast::TextSearchDictionaryRef> {
        support::children(self.syntax()).next()
    }

    #[inline]
    pub fn after(&self) -> Option<ast::TextSearchDictionaryRef> {
        support::children(self.syntax()).nth(1)
    }
}

impl ast::Reassign {
    #[inline]
    pub fn before(&self) -> Option<ast::RoleRefList> {
        support::children(self.syntax()).next()
    }

    #[inline]
    pub fn after(&self) -> Option<ast::RoleRefList> {
        support::children(self.syntax()).nth(1)
    }
}

impl ast::AsObjFile {
    #[inline]
    pub fn obj_file(&self) -> Option<ast::Literal> {
        support::children(self.syntax()).next()
    }

    #[inline]
    pub fn link_symbol(&self) -> Option<ast::Literal> {
        support::children(self.syntax()).nth(1)
    }
}

impl ast::ColumnConstraint {
    #[inline]
    pub fn constraint_name(&self) -> Option<ast::ConstraintName> {
        match self {
            ast::ColumnConstraint::CheckConstraint(check_constraint) => check_constraint
                .constraint_name_clause()
                .and_then(|clause| clause.constraint_name()),
            ast::ColumnConstraint::DefaultConstraint(default_constraint) => default_constraint
                .constraint_name_clause()
                .and_then(|clause| clause.constraint_name()),
            ast::ColumnConstraint::ExcludeConstraint(exclude_constraint) => exclude_constraint
                .constraint_name_clause()
                .and_then(|clause| clause.constraint_name()),
            ast::ColumnConstraint::GeneratedConstraint(generated_constraint) => {
                generated_constraint
                    .constraint_name_clause()
                    .and_then(|clause| clause.constraint_name())
            }
            ast::ColumnConstraint::NotNullConstraint(not_null_constraint) => not_null_constraint
                .constraint_name_clause()
                .and_then(|clause| clause.constraint_name()),
            ast::ColumnConstraint::NullConstraint(null_constraint) => null_constraint
                .constraint_name_clause()
                .and_then(|clause| clause.constraint_name()),
            ast::ColumnConstraint::PrimaryKeyConstraint(primary_key_constraint) => {
                primary_key_constraint
                    .constraint_name_clause()
                    .and_then(|clause| clause.constraint_name())
            }
            ast::ColumnConstraint::ReferencesConstraint(references_constraint) => {
                references_constraint
                    .constraint_name_clause()
                    .and_then(|clause| clause.constraint_name())
            }
            ast::ColumnConstraint::UniqueConstraint(unique_constraint) => unique_constraint
                .constraint_name_clause()
                .and_then(|clause| clause.constraint_name()),
        }
    }
}

impl ast::TableConstraint {
    #[inline]
    pub fn constraint_name(&self) -> Option<ast::ConstraintName> {
        match self {
            ast::TableConstraint::CheckConstraint(check_constraint) => check_constraint
                .constraint_name_clause()
                .and_then(|clause| clause.constraint_name()),
            ast::TableConstraint::ExcludeConstraint(exclude_constraint) => exclude_constraint
                .constraint_name_clause()
                .and_then(|clause| clause.constraint_name()),
            ast::TableConstraint::ForeignKeyConstraint(foreign_key_constraint) => {
                foreign_key_constraint
                    .constraint_name_clause()
                    .and_then(|clause| clause.constraint_name())
            }
            ast::TableConstraint::NotNullConstraint(not_null_constraint) => not_null_constraint
                .constraint_name_clause()
                .and_then(|clause| clause.constraint_name()),
            ast::TableConstraint::PrimaryKeyConstraint(primary_key_constraint) => {
                primary_key_constraint
                    .constraint_name_clause()
                    .and_then(|clause| clause.constraint_name())
            }
            ast::TableConstraint::UniqueConstraint(unique_constraint) => unique_constraint
                .constraint_name_clause()
                .and_then(|clause| clause.constraint_name()),
        }
    }
}

pub(crate) fn text_of_first_token(node: &SyntaxNode) -> &str {
    fn first_token(green_ref: GreenNodeRef<'_>) -> GreenTokenRef<'_> {
        green_ref
            .children()
            .next()
            .and_then(NodeOrToken::into_token)
            .unwrap()
    }

    first_token(node.green()).text()
}

impl ast::WithQuery {
    #[inline]
    pub fn with_clause(&self) -> Option<ast::WithClause> {
        support::child(self.syntax())
    }
}

impl ast::CreateTableAsQuery {
    #[inline]
    pub fn select_variant(&self) -> Option<ast::SelectVariant> {
        match self {
            ast::CreateTableAsQuery::Execute(_) => None,
            ast::CreateTableAsQuery::SelectVariant(select_variant) => Some(select_variant.clone()),
        }
    }
}

impl ast::Values {
    pub fn has_extra_clauses(&self) -> bool {
        self.with_clause().is_some() || self.tail_clauses().next().is_some()
    }
}

impl ast::ParenSelect {
    pub fn has_extra_clauses(&self) -> bool {
        self.with_clause().is_some() || self.tail_clauses().next().is_some()
    }
}

impl ast::SelectVariant {
    #[must_use]
    pub fn unparen(&self) -> ast::SelectVariant {
        let mut select = self.clone();
        while let ast::SelectVariant::ParenSelect(paren) = &select
            && let Some(inner) = paren.select()
        {
            select = inner;
        }
        select
    }

    pub fn leftmost_output_expr(&self, position: usize) -> Option<ast::Expr> {
        match self {
            ast::SelectVariant::CompoundSelect(compound) => {
                compound.lhs()?.leftmost_output_expr(position)
            }
            ast::SelectVariant::ParenSelect(paren) => {
                paren.select()?.leftmost_output_expr(position)
            }
            ast::SelectVariant::Select(_)
            | ast::SelectVariant::SelectInto(_)
            | ast::SelectVariant::Table(_)
            | ast::SelectVariant::Values(_) => self.nth_output_expr(position),
        }
    }

    pub fn is_values(&self) -> bool {
        match self {
            ast::SelectVariant::Values(_) => true,
            ast::SelectVariant::ParenSelect(paren) => {
                paren.select().is_some_and(|inner| inner.is_values())
            }
            ast::SelectVariant::Select(_)
            | ast::SelectVariant::CompoundSelect(_)
            | ast::SelectVariant::SelectInto(_)
            | ast::SelectVariant::Table(_) => false,
        }
    }

    pub fn nth_output_expr(&self, position: usize) -> Option<ast::Expr> {
        match self {
            ast::SelectVariant::Select(select) => select
                .select_clause()?
                .target_list()?
                .targets()
                .nth(position)?
                .expr(),
            ast::SelectVariant::Values(values) => {
                values.row_list()?.rows().next()?.exprs().nth(position)
            }
            ast::SelectVariant::ParenSelect(paren) => paren.select()?.nth_output_expr(position),
            ast::SelectVariant::CompoundSelect(_)
            | ast::SelectVariant::SelectInto(_)
            | ast::SelectVariant::Table(_) => None,
        }
    }

    #[inline]
    pub fn target_list(&self) -> Option<ast::TargetList> {
        match self {
            ast::SelectVariant::Select(select) => {
                return select.select_clause()?.target_list();
            }
            ast::SelectVariant::SelectInto(select_into) => {
                return select_into.select_clause()?.target_list();
            }
            ast::SelectVariant::ParenSelect(paren_select) => {
                return paren_select.select()?.target_list();
            }
            _ => return None,
        }
    }
}

impl ast::ParamList {
    pub fn all_params(&self) -> impl Iterator<Item = ast::Param> {
        self.params().chain(
            self.aggregate_order_by()
                .into_iter()
                .flat_map(|order_by| order_by.params()),
        )
    }
}

impl ast::HasParamList {
    #[inline]
    pub fn param_list(&self) -> Option<ast::ParamList> {
        support::child(self.syntax())
    }
    #[inline]
    pub fn path(&self) -> Option<ast::Path> {
        match self {
            ast::HasParamList::CreateFunction(function) => function.name()?.path(),
            ast::HasParamList::CreateProcedure(procedure) => procedure.name()?.path(),
            _ => support::child(self.syntax()),
        }
    }
    #[inline]
    pub fn path_ref(&self) -> Option<ast::PathRef> {
        match self {
            ast::HasParamList::FunctionSig(signature) => signature.function_name_ref()?.path_ref(),
            ast::HasParamList::ProcedureSig(signature) => {
                signature.procedure_name_ref()?.path_ref()
            }
            ast::HasParamList::RoutineSig(signature) => signature.routine_name_ref()?.path_ref(),
            _ => support::child(self.syntax()),
        }
    }
}

impl<T> ast::NameLike for T
where
    T: AstNode,
    ast::AnyName: From<T>,
{
    #[inline]
    fn text(&self) -> Cow<'_, str> {
        normalize_name_node(self.syntax())
    }

    #[inline]
    fn is_quoted(&self) -> bool {
        is_quoted_name_node(self.syntax())
    }
}

impl ast::HasPathRef for ast::Aggregate {}
impl ast::HasPathRef for ast::CollationRef {}
impl ast::HasPathRef for ast::ConfigParameterRef {}
impl ast::HasPathRef for ast::ConstraintNameRef {}
impl ast::HasPathRef for ast::ConversionRef {}
impl ast::HasPathRef for ast::DomainRef {}
impl ast::HasPathRef for ast::FunctionNameRef {}
impl ast::HasPathRef for ast::IndexRef {}
impl ast::HasPathRef for ast::Op {}
impl ast::HasPathRef for ast::OpClassRef {}
impl ast::HasPathRef for ast::OpFamilyRef {}
impl ast::HasPathRef for ast::PathType {}
impl ast::HasPathRef for ast::PercentType {}
impl ast::HasPathRef for ast::ProcedureNameRef {}
impl ast::HasPathRef for ast::PropertyGraphRef {}
impl ast::HasPathRef for ast::QualifiedColumnNameRef {}
impl ast::HasPathRef for ast::RelationNameRef {}
impl ast::HasPathRef for ast::RoutineNameRef {}
impl ast::HasPathRef for ast::SequenceRef {}
impl ast::HasPathRef for ast::StatisticsRef {}
impl ast::HasPathRef for ast::TableNameRef {}
impl ast::HasPathRef for ast::TextSearchConfigurationRef {}
impl ast::HasPathRef for ast::TextSearchDictionaryRef {}
impl ast::HasPathRef for ast::TextSearchParserRef {}
impl ast::HasPathRef for ast::TextSearchTemplateRef {}
impl ast::HasPathRef for ast::TypeNameRef {}
impl ast::HasPathRef for ast::ViewRef {}

impl ast::HasSelectTail for ast::Select {}
impl ast::HasSelectTail for ast::SelectInto {}
impl ast::HasSelectTail for ast::ParenSelect {}
impl ast::HasSelectTail for ast::CompoundSelect {}
impl ast::HasSelectTail for ast::Values {}
impl ast::HasSelectTail for ast::Table {}

impl ast::HasWithClause for ast::Select {}
impl ast::HasWithClause for ast::SelectInto {}
impl ast::HasWithClause for ast::CompoundSelect {}
impl ast::HasWithClause for ast::Insert {}
impl ast::HasWithClause for ast::Update {}
impl ast::HasWithClause for ast::Delete {}

impl ast::HasCreateTable for ast::CreateTable {}
impl ast::HasCreateTable for ast::CreateForeignTable {}
impl ast::HasCreateTable for ast::CreateTableLike {}

#[test]
fn name() {
    assert_snapshot!(extract_name("select 1 foo"), @"foo");
    assert_snapshot!(extract_name("select 1 FOO"), @"foo");
    assert_snapshot!(extract_name(r#"select 1 "foo""#), @"foo");
    assert_snapshot!(extract_name(r#"select 1 "Foo""#), @"Foo");
    assert_snapshot!(extract_name(r#"select 1 "FOO""#), @"FOO");
    assert_snapshot!(extract_name(r#"select 1 "foo""bar""#), @r#"foo"bar"#);
    assert_snapshot!(extract_name(r#"select 1 U&"\0066\006f\006f""#), @"foo");
    assert_snapshot!(extract_name(r#"select 1 U&"@0066@006f@006f" uescape '@'"#), @"foo");

    fn extract_name(source_code: &str) -> String {
        let parse = SourceFile::parse(source_code);
        assert!(parse.errors().is_empty());
        let stmt = parse.tree().stmts().next().unwrap();
        let ast::Stmt::Select(select) = stmt else {
            unreachable!()
        };
        let name = select
            .select_clause()
            .unwrap()
            .target_list()
            .unwrap()
            .targets()
            .next()
            .unwrap()
            .as_name()
            .unwrap()
            .name()
            .unwrap();
        name.text().into_owned()
    }
}

#[test]
fn name_ref() {
    assert_snapshot!(extract_name_ref("select foo"), @"foo");
    assert_snapshot!(extract_name_ref("select ((foo));"), @"foo");
    assert_snapshot!(extract_name_ref("select FOO"), @"foo");
    assert_snapshot!(extract_name_ref(r#"select "foo""#), @"foo");
    assert_snapshot!(extract_name_ref(r#"select "Foo""#), @"Foo");
    assert_snapshot!(extract_name_ref(r#"select "FOO""#), @"FOO");
    assert_snapshot!(extract_name_ref(r#"select U&"\0066\006f\006f""#), @"foo");
    assert_snapshot!(extract_name_ref(r#"select U&"@0066@006f@006f" uescape '@'"#), @"foo");

    fn extract_name_ref(source_code: &str) -> String {
        let parse = SourceFile::parse(source_code);
        assert!(parse.errors().is_empty());
        let stmt = parse.tree().stmts().next().unwrap();
        let ast::Stmt::Select(select) = stmt else {
            unreachable!()
        };
        let select_clause = select.select_clause().unwrap();
        let target = select_clause
            .target_list()
            .unwrap()
            .targets()
            .next()
            .unwrap();
        let name_ref = target.expr().unwrap().as_name_ref().unwrap();
        name_ref.text().into_owned()
    }
}

#[test]
fn unicode_quoted_name_keeps_doubled_single_quotes() {
    let parse = SourceFile::parse(r#"select 1 U&"a''b""#);
    assert!(parse.errors().is_empty());
    let stmt = parse.tree().stmts().next().unwrap();
    let ast::Stmt::Select(select) = stmt else {
        unreachable!()
    };
    let name = select
        .select_clause()
        .unwrap()
        .target_list()
        .unwrap()
        .targets()
        .next()
        .unwrap()
        .as_name()
        .unwrap()
        .name()
        .unwrap();

    assert_snapshot!(name.text(), @"a''b");
}

#[test]
fn index_expr() {
    let source_code = "
        select foo[bar];
    ";
    let parse = SourceFile::parse(source_code);
    assert!(parse.errors().is_empty());
    let stmt = parse.tree().stmts().next().unwrap();
    let ast::Stmt::Select(select) = stmt else {
        unreachable!()
    };
    let select_clause = select.select_clause().unwrap();
    let target = select_clause
        .target_list()
        .unwrap()
        .targets()
        .next()
        .unwrap();
    let ast::Expr::IndexExpr(index_expr) = target.expr().unwrap() else {
        unreachable!()
    };
    let base = index_expr.base().unwrap();
    let index = index_expr.index().unwrap();
    assert_eq!(base.syntax().text(), "foo");
    assert_eq!(index.syntax().text(), "bar");
}

#[test]
fn slice_expr() {
    use insta::assert_snapshot;
    let source_code = "
        select x[1:2], x[2:], x[:3], x[:];
    ";
    let parse = SourceFile::parse(source_code);
    assert!(parse.errors().is_empty());
    let stmt = parse.tree().stmts().next().unwrap();
    let ast::Stmt::Select(select) = stmt else {
        unreachable!()
    };
    let select_clause = select.select_clause().unwrap();
    let mut targets = select_clause.target_list().unwrap().targets();

    let ast::Expr::SliceExpr(slice) = targets.next().unwrap().expr().unwrap() else {
        unreachable!()
    };
    assert_snapshot!(slice.syntax(), @"x[1:2]");
    assert_eq!(slice.base().unwrap().syntax().text(), "x");
    assert_eq!(slice.start().unwrap().syntax().text(), "1");
    assert_eq!(slice.end().unwrap().syntax().text(), "2");

    let ast::Expr::SliceExpr(slice) = targets.next().unwrap().expr().unwrap() else {
        unreachable!()
    };
    assert_snapshot!(slice.syntax(), @"x[2:]");
    assert_eq!(slice.base().unwrap().syntax().text(), "x");
    assert_eq!(slice.start().unwrap().syntax().text(), "2");
    assert!(slice.end().is_none());

    let ast::Expr::SliceExpr(slice) = targets.next().unwrap().expr().unwrap() else {
        unreachable!()
    };
    assert_snapshot!(slice.syntax(), @"x[:3]");
    assert_eq!(slice.base().unwrap().syntax().text(), "x");
    assert!(slice.start().is_none());
    assert_eq!(slice.end().unwrap().syntax().text(), "3");

    let ast::Expr::SliceExpr(slice) = targets.next().unwrap().expr().unwrap() else {
        unreachable!()
    };
    assert_snapshot!(slice.syntax(), @"x[:]");
    assert_eq!(slice.base().unwrap().syntax().text(), "x");
    assert!(slice.start().is_none());
    assert!(slice.end().is_none());
}

#[test]
fn field_expr() {
    let source_code = "
        select foo.bar;
    ";
    let parse = SourceFile::parse(source_code);
    assert!(parse.errors().is_empty());
    let stmt = parse.tree().stmts().next().unwrap();
    let ast::Stmt::Select(select) = stmt else {
        unreachable!()
    };
    let select_clause = select.select_clause().unwrap();
    let target = select_clause
        .target_list()
        .unwrap()
        .targets()
        .next()
        .unwrap();
    let ast::Expr::FieldExpr(field_expr) = target.expr().unwrap() else {
        unreachable!()
    };
    let base = field_expr.base().unwrap();
    let field = field_expr.field().unwrap();
    assert_eq!(base.syntax().text(), "foo");
    assert_eq!(field.syntax().text(), "bar");
}

#[test]
fn between_expr() {
    let source_code = "
        select 2 between 1 and 3;
    ";
    let parse = SourceFile::parse(source_code);
    assert!(parse.errors().is_empty());
    let stmt = parse.tree().stmts().next().unwrap();
    let ast::Stmt::Select(select) = stmt else {
        unreachable!()
    };
    let select_clause = select.select_clause().unwrap();
    let target = select_clause
        .target_list()
        .unwrap()
        .targets()
        .next()
        .unwrap();
    let ast::Expr::BetweenExpr(between_expr) = target.expr().unwrap() else {
        unreachable!()
    };
    let target = between_expr.target().unwrap();
    let start = between_expr.start().unwrap();
    let end = between_expr.end().unwrap();
    assert_eq!(target.syntax().text(), "2");
    assert_eq!(start.syntax().text(), "1");
    assert_eq!(end.syntax().text(), "3");
}

#[test]
fn cast_expr() {
    use insta::assert_snapshot;

    let cast = extract_expr("select cast('123' as int)");
    assert_eq!(cast.kind(), Some(CastKind::Cast));
    assert!(cast.expr().is_some());
    assert_snapshot!(cast.expr().unwrap().syntax(), @"'123'");
    assert!(cast.ty().is_some());
    assert_snapshot!(cast.ty().unwrap().syntax(), @"int");

    let cast = extract_expr("select cast('123' as pg_catalog.int4)");
    assert!(cast.expr().is_some());
    assert_snapshot!(cast.expr().unwrap().syntax(), @"'123'");
    assert!(cast.ty().is_some());
    assert_snapshot!(cast.ty().unwrap().syntax(), @"pg_catalog.int4");

    let cast = extract_expr("select treat('123' as int)");
    assert_eq!(cast.kind(), Some(CastKind::Treat));

    let cast = extract_expr("select int '123'");
    assert_eq!(cast.kind(), Some(CastKind::TypeLiteral));
    assert!(cast.expr().is_some());
    assert_snapshot!(cast.expr().unwrap().syntax(), @"'123'");
    assert!(cast.ty().is_some());
    assert_snapshot!(cast.ty().unwrap().syntax(), @"int");

    let cast = extract_expr("select pg_catalog.int4 '123'");
    assert!(cast.expr().is_some());
    assert_snapshot!(cast.expr().unwrap().syntax(), @"'123'");
    assert!(cast.ty().is_some());
    assert_snapshot!(cast.ty().unwrap().syntax(), @"pg_catalog.int4");

    let cast = extract_expr("select '123'::int");
    assert_eq!(cast.kind(), Some(CastKind::DoubleColon));
    assert!(cast.expr().is_some());
    assert_snapshot!(cast.expr().unwrap().syntax(), @"'123'");
    assert!(cast.ty().is_some());
    assert_snapshot!(cast.ty().unwrap().syntax(), @"int");

    let cast = extract_expr("select '123'::int4");
    assert!(cast.expr().is_some());
    assert_snapshot!(cast.expr().unwrap().syntax(), @"'123'");
    assert!(cast.ty().is_some());
    assert_snapshot!(cast.ty().unwrap().syntax(), @"int4");

    let cast = extract_expr("select '123'::pg_catalog.int4");
    assert!(cast.expr().is_some());
    assert_snapshot!(cast.expr().unwrap().syntax(), @"'123'");
    assert!(cast.ty().is_some());
    assert_snapshot!(cast.ty().unwrap().syntax(), @"pg_catalog.int4");

    let cast = extract_expr("select '{123}'::pg_catalog.varchar(10)[]");
    assert!(cast.expr().is_some());
    assert_snapshot!(cast.expr().unwrap().syntax(), @"'{123}'");
    assert!(cast.ty().is_some());
    assert_snapshot!(cast.ty().unwrap().syntax(), @"pg_catalog.varchar(10)[]");

    let cast = extract_expr("select cast('{123}' as pg_catalog.varchar(10)[])");
    assert!(cast.expr().is_some());
    assert_snapshot!(cast.expr().unwrap().syntax(), @"'{123}'");
    assert!(cast.ty().is_some());
    assert_snapshot!(cast.ty().unwrap().syntax(), @"pg_catalog.varchar(10)[]");

    let cast = extract_expr("select pg_catalog.varchar(10) '{123}'");
    assert!(cast.expr().is_some());
    assert_snapshot!(cast.expr().unwrap().syntax(), @"'{123}'");
    assert!(cast.ty().is_some());
    assert_snapshot!(cast.ty().unwrap().syntax(), @"pg_catalog.varchar(10)");

    let cast = extract_expr("select interval '1' month");
    assert!(cast.expr().is_some());
    assert_snapshot!(cast.expr().unwrap().syntax(), @"'1'");
    assert!(cast.ty().is_some());
    assert_snapshot!(cast.ty().unwrap().syntax(), @"interval");

    fn extract_expr(sql: &str) -> ast::CastExpr {
        let parse = SourceFile::parse(sql);
        assert!(parse.errors().is_empty());
        let node = parse
            .tree()
            .stmts()
            .map(|x| match x {
                ast::Stmt::Select(select) => select
                    .select_clause()
                    .unwrap()
                    .target_list()
                    .unwrap()
                    .targets()
                    .next()
                    .unwrap()
                    .expr()
                    .unwrap(),
                _ => unreachable!(),
            })
            .next()
            .unwrap();
        match node {
            ast::Expr::CastExpr(cast) => cast,
            _ => unreachable!(),
        }
    }
}

#[test]
fn op_sig() {
    let source_code = "
      alter operator p.+ (int4, int8) 
        owner to u;
    ";
    let parse = SourceFile::parse(source_code);
    assert!(parse.errors().is_empty());
    let stmt = parse.tree().stmts().next().unwrap();
    let ast::Stmt::AlterOperator(alter_op) = stmt else {
        unreachable!()
    };
    let op_sig = alter_op.op_sig().unwrap();
    let lhs = op_sig.lhs().unwrap();
    let rhs = op_sig.rhs().unwrap();
    assert_snapshot!(lhs.syntax(), @"int4");
    assert_snapshot!(rhs.syntax(), @"int8");
}

#[test]
fn op_sig_none() {
    let source_code = "
      drop operator - (none, int4), ! (int4, none);
    ";
    let parse = SourceFile::parse(source_code);
    let stmt = parse.tree().stmts().next().unwrap();
    let ast::Stmt::DropOperator(drop_op) = stmt else {
        unreachable!()
    };
    let mut sigs = drop_op.op_sig_list().unwrap().op_sigs();
    let prefix = sigs.next().unwrap();
    assert!(matches!(prefix.lhs(), Some(ast::OpSigOperand::None(_))));
    assert_snapshot!(prefix.rhs().unwrap().syntax(), @"int4");
    let postfix = sigs.next().unwrap();
    assert_snapshot!(postfix.lhs().unwrap().syntax(), @"int4");
    assert!(matches!(postfix.rhs(), Some(ast::OpSigOperand::None(_))));
}

#[test]
fn keyword_type_names() {
    for name in KEYWORD_TYPE_NAMES {
        let parse = SourceFile::parse(&format!("drop cast (text as {name});"));
        assert!(parse.errors().is_empty());
        let stmt = parse.tree().stmts().next().unwrap();
        let ast::Stmt::DropCast(drop_cast) = stmt else {
            unreachable!()
        };
        let Some(ast::Type::PathType(path_type)) = drop_cast.cast_sig().unwrap().rhs() else {
            unreachable!()
        };
        assert!(path_type.keyword_type_name().is_some(), "{name}");
    }
}

#[test]
fn cast_sig() {
    let source_code = "
      drop cast (text as int);
    ";
    let parse = SourceFile::parse(source_code);
    assert!(parse.errors().is_empty());
    let stmt = parse.tree().stmts().next().unwrap();
    let ast::Stmt::DropCast(alter_op) = stmt else {
        unreachable!()
    };
    let cast_sig = alter_op.cast_sig().unwrap();
    let lhs = cast_sig.lhs().unwrap();
    let rhs = cast_sig.rhs().unwrap();
    assert_snapshot!(lhs.syntax().text(), @"text");
    assert_snapshot!(rhs.syntax().text(), @"int");
}

#[cfg(test)]
fn extract_vacuum(sql: &str) -> ast::Vacuum {
    let parse = SourceFile::parse(sql);
    assert!(parse.errors().is_empty());
    let stmt = parse.tree().stmts().next().unwrap();
    let ast::Stmt::Vacuum(vacuum) = stmt else {
        unreachable!()
    };
    vacuum
}

#[test]
fn vacuum_full_is_full() {
    assert!(extract_vacuum("VACUUM FULL foo;").is_full());
}

#[test]
fn vacuum_option_list_full_is_full() {
    assert!(extract_vacuum("VACUUM (FULL) foo;").is_full());
}

#[test]
fn vacuum_full_true_is_full() {
    assert!(extract_vacuum("VACUUM (FULL TRUE) foo;").is_full());
}

#[test]
fn vacuum_full_on_is_full() {
    assert!(extract_vacuum("VACUUM (FULL ON) foo;").is_full());
}

#[test]
fn vacuum_full_1_is_full() {
    assert!(extract_vacuum("VACUUM (FULL 1) foo;").is_full());
}

#[test]
fn vacuum_no_full_is_not_full() {
    assert!(!extract_vacuum("VACUUM foo;").is_full());
}

#[test]
fn vacuum_other_option_is_not_full() {
    assert!(!extract_vacuum("VACUUM (FREEZE) foo;").is_full());
}

#[test]
fn vacuum_full_false_is_not_full() {
    assert!(!extract_vacuum("VACUUM (FULL FALSE) foo;").is_full());
}

#[test]
fn vacuum_full_off_is_not_full() {
    assert!(!extract_vacuum("VACUUM (FULL OFF) foo;").is_full());
}

#[test]
fn vacuum_full_no_is_not_full() {
    assert!(!extract_vacuum("VACUUM (FULL NO) foo;").is_full());
}

#[test]
fn vacuum_full_quoted_off_is_not_full() {
    assert!(!extract_vacuum("VACUUM (FULL 'off') foo;").is_full());
}

#[test]
fn vacuum_full_escaped_string_off_is_not_full() {
    assert!(!extract_vacuum("VACUUM (FULL E'off') foo;").is_full());
}

#[test]
fn vacuum_full_unicode_escaped_string_off_is_not_full() {
    assert!(!extract_vacuum("VACUUM (FULL U&'off') foo;").is_full());
}

#[test]
fn vacuum_full_dollar_quoted_off_is_not_full() {
    assert!(!extract_vacuum("VACUUM (FULL $$off$$) t;").is_full());
}

#[test]
fn vacuum_full_0_is_not_full() {
    assert!(!extract_vacuum("VACUUM (FULL 0) foo;").is_full());
}

#[cfg(test)]
fn extract_literal(sql: &str) -> ast::Literal {
    let parse = SourceFile::parse(sql);
    assert!(parse.errors().is_empty(), "{:?}", parse.errors());
    parse
        .tree()
        .syntax()
        .descendants()
        .find_map(ast::Literal::cast)
        .unwrap()
}

#[test]
fn integer_value() {
    assert_eq!(
        extract_literal("select 42").integer_value(),
        Some(42u8.into())
    );
    assert_eq!(
        extract_literal("select 1_000").integer_value(),
        Some(1_000u16.into())
    );
    assert_eq!(
        extract_literal("select 0b1010").integer_value(),
        Some(10u8.into())
    );
    assert_eq!(
        extract_literal("select 0o12").integer_value(),
        Some(10u8.into())
    );
    assert_eq!(
        extract_literal("select 0xA").integer_value(),
        Some(10u8.into())
    );
    assert_eq!(extract_literal("select 1.0").integer_value(), None);
}

#[test]
fn integer_value_without_digits() {
    for sql in ["select 0x", "select 0b", "select 0o", "select 0x_"] {
        let literal = SourceFile::parse(sql)
            .tree()
            .syntax()
            .descendants()
            .find_map(ast::Literal::cast)
            .unwrap();
        assert_eq!(literal.integer_value(), None, "{sql}");
        assert_eq!(literal.integer_value_u64(), None, "{sql}");
    }
}

#[cfg(test)]
fn decode_literal(sql: &str) -> String {
    let parse = SourceFile::parse(sql);
    assert!(parse.errors().is_empty(), "{:?}", parse.errors());
    decode_literal_allowing_errors(sql)
}

#[cfg(test)]
fn decode_literal_allowing_errors(sql: &str) -> String {
    let parse = SourceFile::parse(sql);
    let literal = parse
        .tree()
        .syntax()
        .descendants()
        .find_map(ast::Literal::cast)
        .unwrap();
    let decoded = literal.decoded_value().unwrap();
    let text = decoded.text();

    let offsets = text
        .char_indices()
        .map(|(i, _)| i)
        .chain(std::iter::once(text.len()));

    use std::fmt::Write as _;

    let mut out = format!("{text:?}\n");
    for offset in offsets {
        let pos = usize::from(decoded.source_pos(TextSize::try_from(offset).unwrap()));
        let at = sql[pos..].chars().next();
        writeln!(out, "  {offset} -> {pos} {at:?}").unwrap();
    }
    out
}

#[test]
fn decoded_value_maps_doubled_quotes() {
    assert_snapshot!(decode_literal("select 'a''b';"), @r#"
    "a'b"
      0 -> 8 Some('a')
      1 -> 9 Some('\'')
      2 -> 11 Some('b')
      3 -> 12 Some('\'')
    "#);
}

#[test]
fn decoded_value_escape_string_continuation() {
    assert_snapshot!(
        extract_literal("select E'a'\n'\\'b';")
            .string_value()
            .unwrap(),
        @"a'b"
    );
}

#[test]
fn decoded_value_maps_escape_string() {
    assert_snapshot!(decode_literal(r"select E'a\nb';"), @r#"
    "a\nb"
      0 -> 9 Some('a')
      1 -> 10 Some('\\')
      2 -> 12 Some('b')
      3 -> 13 Some('\'')
    "#);
}

#[test]
fn decoded_value_maps_multibyte_escape() {
    assert_snapshot!(decode_literal(r"select E'a\xc3\xa9b';"), @r#"
    "aéb"
      0 -> 9 Some('a')
      1 -> 10 Some('\\')
      3 -> 18 Some('b')
      4 -> 19 Some('\'')
    "#);
}

#[test]
fn decoded_value_maps_unicode_escape() {
    assert_snapshot!(decode_literal(r"select U&'a\0062c';"), @r#"
    "abc"
      0 -> 10 Some('a')
      1 -> 11 Some('\\')
      2 -> 16 Some('c')
      3 -> 17 Some('\'')
    "#);
}

#[test]
fn decoded_value_maps_doubled_quote_before_unicode_escape() {
    assert_snapshot!(decode_literal(r"select U&'a''b\0063';"), @r#"
    "a'bc"
      0 -> 10 Some('a')
      1 -> 11 Some('\'')
      2 -> 13 Some('b')
      3 -> 14 Some('\\')
      4 -> 19 Some('\'')
    "#);
}

#[test]
fn decoded_value_maps_escape_that_produces_nothing() {
    assert_snapshot!(decode_literal_allowing_errors(r"select E'ab\udb99';"), @r#"
    "ab"
      0 -> 9 Some('a')
      1 -> 10 Some('b')
      2 -> 17 Some('\'')
    "#);
}

#[test]
fn decoded_value_maps_end_past_a_trailing_escape() {
    assert_snapshot!(decode_literal(r"select E'null;\n';"), @r#"
    "null;\n"
      0 -> 9 Some('n')
      1 -> 10 Some('u')
      2 -> 11 Some('l')
      3 -> 12 Some('l')
      4 -> 13 Some(';')
      5 -> 14 Some('\\')
      6 -> 16 Some('\'')
    "#);
}

#[test]
fn decoded_value_maps_end_past_a_trailing_doubled_quote() {
    assert_snapshot!(decode_literal("select 'ab''';"), @r#"
    "ab'"
      0 -> 8 Some('a')
      1 -> 9 Some('b')
      2 -> 10 Some('\'')
      3 -> 12 Some('\'')
    "#);
}

#[test]
fn decoded_value_maps_string_continuation() {
    assert_snapshot!(decode_literal("select 'ab'\n'cd';"), @r#"
    "abcd"
      0 -> 8 Some('a')
      1 -> 9 Some('b')
      2 -> 13 Some('c')
      3 -> 14 Some('d')
      4 -> 15 Some('\'')
    "#);
}

#[test]
fn binary_operator_precedence() {
    let parsed = ast::SourceFile::parse("select a or b and c = d + e * f;");
    assert!(parsed.errors().is_empty());
    let precedences: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::BinExpr::cast)
        .map(|expr| expr.op().unwrap().precedence())
        .collect();
    assert_eq!(precedences, [Some(1), Some(2), Some(5), Some(8), Some(9)]);
}

#[test]
fn decoded_value_maps_dollar_quoted() {
    assert_snapshot!(decode_literal("select $tag$ab$tag$;"), @r#"
    "ab"
      0 -> 12 Some('a')
      1 -> 13 Some('b')
      2 -> 14 Some('$')
    "#);
}

#[test]
fn in_list() {
    let parsed = ast::SourceFile::parse(
        "select x in (1);
select x not in (1, 2);
select x in ((1));
select x in (select y from t);
select x = (1, 2);",
    );
    assert!(parsed.errors().is_empty());
    let lists: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::BinExpr::cast)
        .map(|bin| {
            bin.in_list().map(|list| {
                list.exprs()
                    .map(|expr| expr.syntax().text().to_string())
                    .collect::<Vec<_>>()
            })
        })
        .collect();
    assert_debug_snapshot!(lists, @r#"
    [
        Some(
            [
                "1",
            ],
        ),
        Some(
            [
                "1",
                "2",
            ],
        ),
        Some(
            [
                "(1)",
            ],
        ),
        None,
        None,
    ]
    "#);
}

#[test]
fn path_pattern_primaries() {
    let parsed = ast::SourceFile::parse(
        "select *
from graph_table(g match (a)-[e]->((b)-[f]->(c))-[h]->(d) columns (a.id));",
    );
    assert!(parsed.errors().is_empty());
    let pattern = parsed
        .tree()
        .syntax()
        .descendants()
        .find_map(ast::PathPattern::cast)
        .unwrap();
    let primaries: Vec<_> = pattern
        .primaries()
        .map(|primary| primary.syntax().text().to_string())
        .collect();
    assert_debug_snapshot!(primaries, @r#"
    [
        "(a)",
        "-[e]->",
        "((b)-[f]->(c))",
        "(b)",
        "-[f]->",
        "(c)",
        "-[h]->",
        "(d)",
    ]
    "#);
}

#[test]
fn path_segments() {
    let parsed = ast::SourceFile::parse(
        "create table a.b.c (id int);
create table t (id int);",
    );
    assert!(parsed.errors().is_empty());
    let segments: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::Path::cast)
        .map(|path| {
            path.segments()
                .map(|segment| segment.text().into_owned())
                .collect::<Vec<_>>()
                .join(".")
        })
        .collect();
    assert_debug_snapshot!(segments, @r#"
    [
        "a.b.c",
        "t",
    ]
    "#);
}

#[test]
fn path_ref_segments() {
    let parsed = ast::SourceFile::parse("alter table a.b.c rename to d;");
    assert!(parsed.errors().is_empty());
    let segments: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::PathRef::cast)
        .map(|path| {
            path.segments()
                .map(|segment| segment.text().into_owned())
                .collect::<Vec<_>>()
                .join(".")
        })
        .collect();
    assert_eq!(segments, ["a.b.c", "a.b", "a"]);
}
