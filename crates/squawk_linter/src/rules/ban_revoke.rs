use crate::{Linter, Rule, Violation};
use squawk_syntax::ast::{self, AstNode};

pub(crate) fn ban_revoke(ctx: &mut Linter, file: &ast::SourceFile) {
    for stmt in file.stmts() {
        for owner in stmt.syntax().descendants().filter_map(ast::OwnerTo::cast) {
            ctx.report(Violation::for_node(
                Rule::BanRevoke,
                "changing object ownership may break existing clients".into(),
                owner.syntax(),
            ));
        }
        match stmt {
            ast::Stmt::Revoke(node) => {
                ctx.report(Violation::for_node(
                    Rule::BanRevoke,
                    "revoking privileges may break existing clients".into(),
                    node.syntax(),
                ));
            }
            ast::Stmt::DropOwned(node) => ctx.report(Violation::for_node(
                Rule::BanRevoke,
                "dropping owned objects or privileges may break existing clients".into(),
                node.syntax(),
            )),
            ast::Stmt::Reassign(node) => ctx.report(Violation::for_node(
                Rule::BanRevoke,
                "reassigning owned objects may break existing clients".into(),
                node.syntax(),
            )),
            ast::Stmt::DropUser(node) => ctx.report(Violation::for_node(
                Rule::BanRevoke,
                "dropping a user may break existing clients".into(),
                node.syntax(),
            )),
            ast::Stmt::DropRole(node) => ctx.report(Violation::for_node(
                Rule::BanRevoke,
                "dropping a role may break existing clients".into(),
                node.syntax(),
            )),
            ast::Stmt::DropGroup(node) => ctx.report(Violation::for_node(
                Rule::BanRevoke,
                "dropping a group may break existing clients".into(),
                node.syntax(),
            )),
            ast::Stmt::AlterGroup(node) => {
                if let Some(ast::AlterGroupAction::DropUsers(users)) = node.action() {
                    ctx.report(Violation::for_node(
                        Rule::BanRevoke,
                        "removing role membership may break existing clients".into(),
                        users.syntax(),
                    ));
                }
            }
            ast::Stmt::AlterDefaultPrivileges(node) => {
                if matches!(
                    node.action(),
                    Some(ast::AlterDefaultPrivilegesAction::RevokeDefaultPrivileges(
                        _
                    ))
                ) {
                    ctx.report(Violation::for_node(
                        Rule::BanRevoke,
                        "revoking privileges may break existing clients".into(),
                        node.syntax(),
                    ));
                }
            }
            _ => (),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::{
        Rule,
        test_utils::{lint_errors, lint_ok},
    };
    use insta::assert_snapshot;
    #[test]
    fn err() {
        let sql = "REVOKE SELECT ON t FROM app; ALTER DEFAULT PRIVILEGES REVOKE SELECT ON TABLES FROM app;";
        assert_snapshot!(lint_errors(sql, Rule::BanRevoke));
    }
    #[test]
    fn ok() {
        lint_ok("GRANT SELECT ON t TO app;", Rule::BanRevoke);
    }

    #[test]
    fn group_membership_removal() {
        let sql = "ALTER GROUP writers DROP USER app, worker;";
        assert_eq!(
            lint_errors(sql, Rule::BanRevoke)
                .matches("warning[ban-revoke]")
                .count(),
            1
        );
        lint_ok(
            "ALTER GROUP writers ADD USER app; ALTER GROUP writers RENAME TO editors;",
            Rule::BanRevoke,
        );
    }

    #[test]
    fn drop_group() {
        assert_snapshot!(lint_errors("drop group writers;", Rule::BanRevoke), @"
        warning[ban-revoke]: dropping a group may break existing clients
          ╭▸ 
        1 │ drop group writers;
          ╰╴━━━━━━━━━━━━━━━━━━━
        ");
    }
}
