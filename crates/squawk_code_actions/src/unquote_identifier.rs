use squawk_rowan::TextSize;
use squawk_syntax::ast::{self, AstNode};

use squawk_diagnostics::Edit;
use squawk_sema::file::InFile;
use squawk_syntax::quote::unquote_ident;

use squawk_ide_db::Db;
use squawk_ide_db::offsets::token_from_offset;

use super::{ActionKind, CodeAction};

pub(super) fn unquote_identifier(
    db: &dyn Db,
    position: InFile<TextSize>,
    actions: &mut Vec<CodeAction>,
) -> Option<()> {
    let token = token_from_offset(db, position)?;
    let parent = token.parent()?;

    let name_node = ast::AnyName::cast(parent)?.syntax().clone();

    let text = name_node.text().to_string();
    let unquoted = unquote_ident(&text)?;
    if unquoted == "operator" && name_node.parent().and_then(ast::CallExpr::cast).is_some() {
        return None;
    }

    actions.push(CodeAction {
        title: "Unquote identifier".to_owned(),
        edits: vec![Edit::replace(name_node.text_range(), unquoted.to_owned())],
        kind: ActionKind::RefactorRewrite,
    });

    Some(())
}

#[cfg(test)]
mod test {
    use insta::assert_snapshot;

    use crate::test_utils::{apply_code_action, code_action_not_applicable};

    use super::unquote_identifier;

    #[test]
    fn unquote_identifier_simple() {
        assert_snapshot!(apply_code_action(
            unquote_identifier,
            r#"select "x"$0 from t;"#),
            @"select x from t;"
        );
    }

    #[test]
    fn unquote_identifier_with_underscore() {
        assert_snapshot!(apply_code_action(
            unquote_identifier,
            r#"select "user_id"$0 from t;"#),
            @"select user_id from t;"
        );
    }

    #[test]
    fn unquote_identifier_with_digits() {
        assert_snapshot!(apply_code_action(
            unquote_identifier,
            r#"select "x123"$0 from t;"#),
            @"select x123 from t;"
        );
    }

    #[test]
    fn unquote_identifier_with_dollar() {
        assert_snapshot!(apply_code_action(
            unquote_identifier,
            r#"select "my_table$1"$0 from t;"#),
            @"select my_table$1 from t;"
        );
    }

    #[test]
    fn unquote_identifier_starts_with_underscore() {
        assert_snapshot!(apply_code_action(
            unquote_identifier,
            r#"select "_col"$0 from t;"#),
            @"select _col from t;"
        );
    }

    #[test]
    fn unquote_identifier_starts_with_unicode() {
        assert_snapshot!(apply_code_action(
            unquote_identifier,
            r#"select "é"$0 from t;"#),
            @"select é from t;"
        );
    }

    #[test]
    fn unquote_identifier_not_applicable() {
        // upper case
        assert!(code_action_not_applicable(
            unquote_identifier,
            r#"select "X"$0 from t;"#
        ));
        // upper case
        assert!(code_action_not_applicable(
            unquote_identifier,
            r#"select "Foo"$0 from t;"#
        ));
        // dash
        assert!(code_action_not_applicable(
            unquote_identifier,
            r#"select "my-col"$0 from t;"#
        ));
        // leading digits
        assert!(code_action_not_applicable(
            unquote_identifier,
            r#"select "123"$0 from t;"#
        ));
        // space
        assert!(code_action_not_applicable(
            unquote_identifier,
            r#"select "foo bar"$0 from t;"#
        ));
        // quotes
        assert!(code_action_not_applicable(
            unquote_identifier,
            r#"select "foo""bar"$0 from t;"#
        ));
        // already unquoted
        assert!(code_action_not_applicable(
            unquote_identifier,
            "select x$0 from t;"
        ));
        // brackets
        assert!(code_action_not_applicable(
            unquote_identifier,
            r#"select "my[col]"$0 from t;"#
        ));
        // curly brackets
        assert!(code_action_not_applicable(
            unquote_identifier,
            r#"select "my{}"$0 from t;"#
        ));
        // reserved word
        assert!(code_action_not_applicable(
            unquote_identifier,
            r#"select "select"$0 from t;"#
        ));
        // type or function name word
        assert!(code_action_not_applicable(
            unquote_identifier,
            r#"create table t ("left"$0 int);"#
        ));
    }

    #[test]
    fn unquote_identifier_on_role() {
        assert_snapshot!(apply_code_action(
            unquote_identifier,
            r#"create role "my_role"$0;"#),
            @"create role my_role;"
        );
    }

    #[test]
    fn unquote_identifier_on_name() {
        assert_snapshot!(apply_code_action(
            unquote_identifier,
            r#"create table T("x"$0 int);"#),
            @"create table T(x int);"
        );
    }

    #[test]
    fn unquote_identifier_not_applicable_col_name_keyword() {
        assert!(code_action_not_applicable(
            unquote_identifier,
            r#"select '1'::"char$0";"#
        ));
        assert!(code_action_not_applicable(
            unquote_identifier,
            r#"call "int$0"();"#
        ));
        assert!(code_action_not_applicable(
            unquote_identifier,
            r#"select "coalesce$0"(1);"#
        ));
    }

    #[test]
    fn unquote_identifier_not_applicable_operator_call() {
        assert!(code_action_not_applicable(
            unquote_identifier,
            r#"select "operator$0"(1);"#
        ));
    }

    #[test]
    fn unquote_identifier_qualified_operator_call() {
        assert_snapshot!(apply_code_action(
            unquote_identifier,
            r#"select s."operator$0"(1);"#),
            @"select s.operator(1);"
        );
    }
}
