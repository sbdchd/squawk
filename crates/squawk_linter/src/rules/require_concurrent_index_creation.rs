use squawk_syntax::ast::{self, AstNode};

use crate::{
    Linter, Rule, Violation,
    fixes::add_concurrently,
    transactions::{TablesCreatedInTransaction, TransactionState},
};

pub(crate) fn require_concurrent_index_creation(ctx: &mut Linter, file: &ast::SourceFile) {
    let mut tables_created = TablesCreatedInTransaction::new(ctx.settings.assume_in_transaction);
    let mut transaction = TransactionState::new(ctx.settings.assume_in_transaction);
    for stmt in file.stmts() {
        tables_created.update(&stmt);
        transaction.update(&stmt);
        if let ast::Stmt::CreateIndex(create_index) = stmt
            && let Some(table_name) = create_index
                .table_relation_name()
                .and_then(|relation| relation.table_name_ref())
                .and_then(|table| table.path_ref())
            && create_index.concurrently_token().is_none()
            && !tables_created.contains(&table_name)
        {
            let violation = Violation::for_node(
                Rule::RequireConcurrentIndexCreation,
                "during normal index creation, table updates are blocked, but reads are still allowed".into(),
                create_index.syntax(),
            );
            let violation = if transaction.inside_transaction() {
                violation.help("create the index `concurrently` outside of a transaction")
            } else {
                violation
                    .help("use `concurrently` to avoid blocking writes")
                    .fix(
                        create_index
                            .index_token()
                            .map(|token| add_concurrently(token.text_range().end())),
                    )
            };
            ctx.report(violation);
        }
    }
}

#[cfg(test)]
mod test {
    use insta::assert_snapshot;

    use crate::{
        LinterSettings, Rule,
        test_utils::{fix_sql, lint_errors, lint_ok},
    };

    fn lint_ok_with(sql: &str, settings: LinterSettings) {
        crate::test_utils::lint_ok_with(sql, settings, Rule::RequireConcurrentIndexCreation);
    }

    #[must_use]
    fn fix(sql: &str) -> String {
        fix_sql(sql, Rule::RequireConcurrentIndexCreation)
    }

    #[test]
    fn created_table_after_commit_err() {
        let sql = "begin;
select 1 as id into t;
commit;
create index on t (id);";
        assert_snapshot!(lint_errors(sql, Rule::RequireConcurrentIndexCreation), @"
        warning[require-concurrent-index-creation]: during normal index creation, table updates are blocked, but reads are still allowed
          ╭▸ 
        4 │ create index on t (id);
          │ ━━━━━━━━━━━━━━━━━━━━━━━
          │
          ├ help: use `concurrently` to avoid blocking writes
          ╭╴
        4 │ create index concurrently on t (id);
          ╰╴             ++++++++++++
        ");
    }

    #[test]
    fn created_table_in_another_schema_err() {
        let sql = "begin;
create table new.t (id int);
create index on existing.t (id);
commit;";
        assert_snapshot!(lint_errors(sql, Rule::RequireConcurrentIndexCreation), @"
        warning[require-concurrent-index-creation]: during normal index creation, table updates are blocked, but reads are still allowed
          ╭▸ 
        3 │ create index on existing.t (id);
          │ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
          │
          ╰ help: create the index `concurrently` outside of a transaction
        ");
    }

    #[test]
    fn created_table_qualified_names_ok() {
        let sql = r#"begin;
create table new.t (id int);
create index on NEW . "t" (id);
commit;"#;
        lint_ok(sql, Rule::RequireConcurrentIndexCreation);
    }

    #[test]
    fn fix_add_concurrently_named_index() {
        assert_snapshot!(fix("CREATE INDEX i ON t (c);"), @"CREATE INDEX concurrently i ON t (c);");
    }

    #[test]
    fn fix_add_concurrently_unnamed_index() {
        assert_snapshot!(fix("
CREATE INDEX ON t (a);
"), @"CREATE INDEX concurrently ON t (a);");
    }

    #[test]
    fn inside_transaction_err() {
        assert_snapshot!(lint_errors("
BEGIN;
CREATE INDEX idx ON t (a);
COMMIT;
", Rule::RequireConcurrentIndexCreation), @"
        warning[require-concurrent-index-creation]: during normal index creation, table updates are blocked, but reads are still allowed
          ╭▸ 
        3 │ CREATE INDEX idx ON t (a);
          │ ━━━━━━━━━━━━━━━━━━━━━━━━━━
          │
          ╰ help: create the index `concurrently` outside of a transaction
        ");
    }

    /// ```sql
    /// -- instead of
    /// CREATE INDEX "field_name_idx" ON "table_name" ("field_name");
    /// -- use CONCURRENTLY
    /// CREATE INDEX CONCURRENTLY "field_name_idx" ON "table_name" ("field_name");
    /// ```
    #[test]
    fn adding_index_non_concurrently_err() {
        let sql = r#"
-- instead of
CREATE INDEX "field_name_idx" ON "table_name" ("field_name");
        "#;
        assert_snapshot!(lint_errors(sql, Rule::RequireConcurrentIndexCreation));
    }

    #[test]
    fn adding_index_concurrently_ok() {
        let sql = r#"
-- use CONCURRENTLY
CREATE INDEX CONCURRENTLY "field_name_idx" ON "table_name" ("field_name");
        "#;
        lint_ok(sql, Rule::RequireConcurrentIndexCreation);
    }

    #[test]
    fn new_table_ok() {
        let sql = r#"
BEGIN;
CREATE TABLE "core_foo" (
"id" serial NOT NULL PRIMARY KEY,
"tenant_id" integer NULL
);
CREATE INDEX "core_foo_tenant_id_4d397ef9" ON "core_foo" ("tenant_id");
COMMIT;
        "#;
        lint_ok(sql, Rule::RequireConcurrentIndexCreation);
    }

    #[test]
    fn new_table_in_assume_transaction_ok() {
        let sql = r#"
CREATE TABLE "core_foo" (
"id" serial NOT NULL PRIMARY KEY,
"tenant_id" integer NULL
);
CREATE INDEX "core_foo_tenant_id_4d397ef9" ON "core_foo" ("tenant_id");
        "#;
        lint_ok_with(
            sql,
            LinterSettings {
                assume_in_transaction: true,
                ..Default::default()
            },
        );
    }
}
