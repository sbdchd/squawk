use squawk_syntax::ast::{self, AstNode};

use crate::transactions::TablesCreatedInTransaction;
use crate::{Linter, Rule, Violation};

pub(crate) fn changing_column_type(ctx: &mut Linter, file: &ast::SourceFile) {
    let mut tables_created = TablesCreatedInTransaction::new(ctx.settings.assume_in_transaction);
    for stmt in file.stmts() {
        tables_created.update(&stmt);
        let (actions, is_foreign) = match stmt {
            ast::Stmt::AlterTable(table) => {
                if let Some(table_name) = table
                    .table_relation_name()
                    .and_then(|relation| relation.table_name_ref())
                    .and_then(|table| table.path_ref())
                    && tables_created.contains(&table_name)
                {
                    continue;
                }
                (table.actions(), false)
            }
            ast::Stmt::AlterForeignTable(table) => (table.actions(), true),
            ast::Stmt::AlterType(ty) => {
                if let Some(ast::AlterTypeAction::AlterTypeAttributeActionList(list)) = ty.action()
                {
                    for action in list.actions() {
                        if let ast::AlterTypeAttributeAction::AlterAttribute(node) = action {
                            ctx.report(Violation::for_node(
                                Rule::ChangingColumnType,
                                "changing an attribute type may break existing clients".into(),
                                node.syntax(),
                            ));
                        }
                    }
                }
                continue;
            }
            _ => continue,
        };
        for action in actions {
            if let ast::AlterTableAction::AlterColumn(alter_column) = action
                && let Some(ast::AlterColumnOption::SetType(set_type)) = alter_column.option()
            {
                if is_foreign {
                    ctx.report(Violation::for_node(
                        Rule::ChangingColumnType,
                        "changing a column type may break existing clients".into(),
                        set_type.syntax(),
                    ));
                    continue;
                }
                ctx.report(Violation::for_node(
                        Rule::ChangingColumnType,
                        "changing a column type rewrites the table under an `access exclusive` lock".into(),
                        set_type.syntax(),
                    )
                    .note("the lock blocks reads and writes while the table is rewritten, and the new type may break other clients reading from the table"));
            }
        }
    }
}

#[cfg(test)]
mod test {
    use insta::assert_snapshot;

    use crate::test_utils::{lint_errors, lint_ok, lint_ok_with};
    use crate::{LinterSettings, Rule};

    #[test]
    fn err() {
        let sql = r#"
BEGIN;
--
-- Alter field edits on recipe
--
ALTER TABLE "core_recipe" ALTER COLUMN "edits" TYPE text USING "edits"::text;
COMMIT;
        "#;
        assert_snapshot!(lint_errors(sql, Rule::ChangingColumnType));
    }

    #[test]
    fn another_err() {
        let sql = r#"
BEGIN;
--
-- Alter field foo on recipe
--
ALTER TABLE "core_recipe" ALTER COLUMN "foo" TYPE varchar(255) USING "foo"::varchar(255);
ALTER TABLE "core_recipe" ALTER COLUMN "foo" TYPE text USING "foo"::text;
COMMIT;
        "#;
        assert_snapshot!(lint_errors(sql, Rule::ChangingColumnType));
    }

    #[test]
    fn other_column_types() {
        let sql = "ALTER TYPE composite ALTER ATTRIBUTE a TYPE text; ALTER FOREIGN TABLE ft ALTER COLUMN a TYPE text;";
        let errors = lint_errors(sql, Rule::ChangingColumnType);
        assert_eq!(errors.matches("warning[changing-column-type]").count(), 2);
    }

    #[test]
    fn foreign_table_err() {
        let sql = r#"
alter foreign table t alter column c type text;
        "#;
        assert_snapshot!(lint_errors(sql, Rule::ChangingColumnType), @"
        warning[changing-column-type]: changing a column type may break existing clients
          ╭▸ 
        2 │ alter foreign table t alter column c type text;
          ╰╴                                     ━━━━━━━━━
        ");
    }

    #[test]
    fn table_created_in_transaction_ok() {
        let sql = "
begin;
create table t (id bigint);
alter table t alter column id type text;
commit;
";
        lint_ok(sql, Rule::ChangingColumnType);
    }

    #[test]
    fn table_created_in_assume_transaction_ok() {
        let sql = "
create table t (id bigint);
alter table t alter column id type text;
";
        lint_ok_with(
            sql,
            LinterSettings {
                assume_in_transaction: true,
                ..Default::default()
            },
            Rule::ChangingColumnType,
        );
    }
}
