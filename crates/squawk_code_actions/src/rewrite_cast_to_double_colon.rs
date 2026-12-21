use squawk_diagnostics::Edit;
use squawk_rowan::TextSize;
use squawk_sema::file::InFile;
use squawk_syntax::ast::{self, AstNode};

use squawk_ide_db::Db;
use squawk_ide_db::offsets::token_from_offset;

use super::{
    ActionKind, CodeAction, explicit_cast::explicit_cast_type, index_element::is_index_element,
};

pub(super) fn rewrite_cast_to_double_colon(
    db: &dyn Db,
    position: InFile<TextSize>,
    actions: &mut Vec<CodeAction>,
) -> Option<()> {
    let token = token_from_offset(db, position)?;
    let cast_expr = token.parent_ancestors().find_map(ast::CastExpr::cast)?;

    if cast_expr.colon_colon().is_some() {
        return None;
    }

    let parent = cast_expr.syntax().parent()?;
    if ast::ExprFromItem::can_cast(parent.kind())
        || ast::RowsFromArg::can_cast(parent.kind())
        || is_index_element(cast_expr.syntax())
    {
        return None;
    }

    let expr = cast_expr.expr()?;

    let expr_text = expr.syntax().text();
    let type_text = explicit_cast_type(&cast_expr)?;

    let replacement = if expr.binds_tighter_than_cast() {
        format!("{expr_text}::{type_text}")
    } else {
        format!("({expr_text})::{type_text}")
    };

    actions.push(CodeAction {
        title: "Rewrite as cast operator `::`".to_owned(),
        edits: vec![Edit::replace(cast_expr.syntax().text_range(), replacement)],
        kind: ActionKind::RefactorRewrite,
    });

    Some(())
}

#[cfg(test)]
mod test {
    use insta::assert_snapshot;

    use crate::test_utils::{apply_code_action, code_action_not_applicable};

    use super::rewrite_cast_to_double_colon;

    #[test]
    fn rewrite_cast_to_double_colon_simple() {
        assert_snapshot!(apply_code_action(
            rewrite_cast_to_double_colon,
            "select ca$0st(foo as text) from t;"),
            @"select foo::text from t;"
        );
    }

    #[test]
    fn rewrite_cast_to_double_colon_prefix_expression() {
        assert_snapshot!(apply_code_action(
            rewrite_cast_to_double_colon,
            "select ca$0st(not a as text);"),
            @"select (not a)::text;"
        );
    }

    #[test]
    fn rewrite_cast_to_double_colon_on_column() {
        assert_snapshot!(apply_code_action(
            rewrite_cast_to_double_colon,
            "select cast(col_na$0me as int) from t;"),
            @"select col_name::int from t;"
        );
    }

    #[test]
    fn rewrite_cast_to_double_colon_on_type() {
        assert_snapshot!(apply_code_action(
            rewrite_cast_to_double_colon,
            "select cast(x as bigi$0nt) from t;"),
            @"select x::bigint from t;"
        );
    }

    #[test]
    fn rewrite_cast_to_double_colon_qualified_type() {
        assert_snapshot!(apply_code_action(
            rewrite_cast_to_double_colon,
            "select cast(x as pg_cata$0log.text) from t;"),
            @"select x::pg_catalog.text from t;"
        );
    }

    #[test]
    fn rewrite_cast_to_double_colon_expression() {
        assert_snapshot!(apply_code_action(
            rewrite_cast_to_double_colon,
            "select ca$0st(1 + 2 as bigint) from t;"),
            @"select (1 + 2)::bigint from t;"
        );
    }

    #[test]
    fn rewrite_cast_to_double_colon_type_first_syntax() {
        assert_snapshot!(apply_code_action(
            rewrite_cast_to_double_colon,
            "select in$0t '1';"),
            @"select '1'::int;"
        );
    }

    #[test]
    fn rewrite_cast_to_double_colon_type_first_qualified() {
        assert_snapshot!(apply_code_action(
            rewrite_cast_to_double_colon,
            "select pg_catalog.int$04 '1';"),
            @"select '1'::pg_catalog.int4;"
        );
    }

    #[test]
    fn rewrite_cast_to_double_colon_not_applicable_already_double_colon() {
        assert!(code_action_not_applicable(
            rewrite_cast_to_double_colon,
            "select foo::te$0xt from t;"
        ));
    }

    #[test]
    fn rewrite_cast_to_double_colon_not_applicable_outside_cast() {
        assert!(code_action_not_applicable(
            rewrite_cast_to_double_colon,
            "select fo$0o from t;"
        ));
    }

    #[test]
    fn rewrite_typed_literal_without_length() {
        assert_snapshot!(apply_code_action(
            rewrite_cast_to_double_colon,
            r#"select ch$0ar 'abc';"#),
            @r#"select 'abc'::bpchar;"#
        );
        assert_snapshot!(apply_code_action(
            rewrite_cast_to_double_colon,
            r#"select na$0tional character 'abc';"#),
            @r#"select 'abc'::bpchar;"#
        );
        assert_snapshot!(apply_code_action(
            rewrite_cast_to_double_colon,
            r#"select ch$0ar(2) 'abc';"#),
            @r#"select 'abc'::char(2);"#
        );
        assert_snapshot!(apply_code_action(
            rewrite_cast_to_double_colon,
            r#"select bi$0t '101';"#),
            @r#"select '101'::"bit";"#
        );
        assert_snapshot!(apply_code_action(
            rewrite_cast_to_double_colon,
            r#"select va$0rchar 'abc';"#),
            @r#"select 'abc'::varchar;"#
        );
    }

    #[test]
    fn rewrite_cast_to_double_colon_not_applicable_func_expr() {
        assert!(code_action_not_applicable(
            rewrite_cast_to_double_colon,
            r#"select from ca$0st(e as e);"#
        ));
        assert!(code_action_not_applicable(
            rewrite_cast_to_double_colon,
            r#"select from rows from (ca$0st(1 as int));"#
        ));
        assert!(code_action_not_applicable(
            rewrite_cast_to_double_colon,
            r#"create index on t (ca$0st(b as text));"#
        ));
        assert!(code_action_not_applicable(
            rewrite_cast_to_double_colon,
            r#"create index on t (ca$0st(b as text) collate "C");"#
        ));
        assert!(code_action_not_applicable(
            rewrite_cast_to_double_colon,
            r#"insert into t values (1) on conflict (ca$0st(b as text)) do nothing;"#
        ));
        assert_snapshot!(apply_code_action(
            rewrite_cast_to_double_colon,
            r#"create index on t ((ca$0st(b as text)));"#),
            @r#"create index on t ((b::text));"#
        );
    }
}
