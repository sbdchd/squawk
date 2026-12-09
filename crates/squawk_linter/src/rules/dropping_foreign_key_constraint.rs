use squawk_syntax::ast::{self, AstNode};

use crate::{Linter, Rule, Violation};

/// Postgres names a foreign key `<table>_<column>_fkey` and appends a number
/// when that name is already taken, like `<table>_<column>_fkey1`.
///
/// Without the schema we can't tell for sure that a constraint is a foreign
/// key, so we go by the default name.
fn is_default_foreign_key_name(name: &str) -> bool {
    name.trim_end_matches(|c: char| c.is_ascii_digit())
        .strip_suffix("_fkey")
        .is_some_and(|prefix| !prefix.is_empty())
}

pub(crate) fn dropping_foreign_key_constraint(ctx: &mut Linter, file: &ast::SourceFile) {
    let message = "dropping a foreign key constraint requires an `access exclusive` lock on both tables, which blocks reads and writes to each table";
    let help = "set a short `lock_timeout` and retry the migration if the lock can't be acquired";
    for stmt in file.stmts() {
        let ast::Stmt::AlterTable(alter_table) = stmt else {
            continue;
        };
        for action in alter_table.actions() {
            if let ast::AlterTableAction::DropConstraint(drop_constraint) = action
                && let Some(name) = drop_constraint
                    .constraint_name_ref()
                    .and_then(|constraint| constraint.path_ref())
                    .and_then(|path| path.segment())
                && is_default_foreign_key_name(&name.text())
            {
                ctx.report(
                    Violation::for_node(
                        Rule::DroppingForeignKeyConstraint,
                        message.into(),
                        drop_constraint.syntax(),
                    )
                    .help(help),
                );
            }
        }
    }
}

#[cfg(test)]
mod test {
    use insta::assert_snapshot;

    use crate::{
        Rule,
        test_utils::{lint_errors, lint_ok},
    };

    #[test]
    fn err() {
        let sql = "ALTER TABLE table_x DROP CONSTRAINT table_x_table_y_column_fkey;";
        assert_snapshot!(lint_errors(sql, Rule::DroppingForeignKeyConstraint));
    }

    #[test]
    fn err_if_exists() {
        let sql = "ALTER TABLE table_x DROP CONSTRAINT IF EXISTS table_x_table_y_column_fkey;";
        assert_snapshot!(lint_errors(sql, Rule::DroppingForeignKeyConstraint));
    }

    #[test]
    fn err_numbered_default_name() {
        let sql = "ALTER TABLE t DROP CONSTRAINT t_c_fkey1;";
        let errors = lint_errors(sql, Rule::DroppingForeignKeyConstraint);
        assert_eq!(
            errors
                .matches("warning[dropping-foreign-key-constraint]")
                .count(),
            1
        );
    }

    #[test]
    fn err_name_forms() {
        let sql = r#"
            ALTER TABLE ONLY s.t DROP CONSTRAINT "t_c_fkey";
            ALTER TABLE t DROP CONSTRAINT T_C_FKEY;
            ALTER TABLE t DROP CONSTRAINT t_c1_c2_fkey CASCADE;
        "#;
        let errors = lint_errors(sql, Rule::DroppingForeignKeyConstraint);
        assert_eq!(
            errors
                .matches("warning[dropping-foreign-key-constraint]")
                .count(),
            3
        );
    }

    #[test]
    fn err_each_action_in_one_statement() {
        let sql = r#"
            ALTER TABLE t
                DROP CONSTRAINT a_fkey,
                DROP CONSTRAINT b_pkey,
                DROP CONSTRAINT c_fkey;
        "#;
        let errors = lint_errors(sql, Rule::DroppingForeignKeyConstraint);
        assert_eq!(
            errors
                .matches("warning[dropping-foreign-key-constraint]")
                .count(),
            2
        );
    }

    #[test]
    fn ok_other_default_names() {
        lint_ok(
            r#"
            ALTER TABLE t DROP CONSTRAINT t_pkey;
            ALTER TABLE t DROP CONSTRAINT t_c_key;
            ALTER TABLE t DROP CONSTRAINT t_c_check;
            ALTER TABLE t DROP CONSTRAINT t_c_excl;
            ALTER TABLE t DROP CONSTRAINT t_c_fkey_old;
            ALTER TABLE t DROP CONSTRAINT _fkey;
            ALTER TABLE t DROP CONSTRAINT fkey;
            ALTER TABLE t DROP CONSTRAINT "T_C_FKEY";
            "#,
            Rule::DroppingForeignKeyConstraint,
        );
    }

    #[test]
    fn ok_custom_name() {
        // We can't tell this is a foreign key without the schema.
        lint_ok(
            "ALTER TABLE t DROP CONSTRAINT fk_user;",
            Rule::DroppingForeignKeyConstraint,
        );
    }

    #[test]
    fn ok_not_dropping() {
        lint_ok(
            r#"
            ALTER TABLE t ADD CONSTRAINT t_c_fkey FOREIGN KEY (c) REFERENCES u (id) NOT VALID;
            ALTER TABLE t VALIDATE CONSTRAINT t_c_fkey;
            ALTER TABLE t RENAME CONSTRAINT t_c_fkey TO t_d_fkey;
            ALTER DOMAIN d DROP CONSTRAINT d_fkey;
            "#,
            Rule::DroppingForeignKeyConstraint,
        );
    }
}
