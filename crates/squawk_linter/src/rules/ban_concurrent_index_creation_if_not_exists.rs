use std::iter;

use rustc_hash::FxHashSet;
use smallvec::SmallVec;
use squawk_syntax::ast::{self, AstNode};

use crate::{
    Linter, Rule, Violation,
    name::{Name, path_name},
};

#[derive(Default)]
pub(crate) struct DroppedIndexes {
    names: FxHashSet<SmallVec<[Name; 2]>>,
}

impl DroppedIndexes {
    pub(crate) fn update(&mut self, stmt: &ast::Stmt) {
        if let ast::Stmt::DropIndex(drop_index) = stmt {
            for path in drop_index.index_refs().filter_map(|index| index.path_ref()) {
                self.names.insert(path_name(path.segments()));
            }
        }
    }

    pub(crate) fn take(&mut self, create_index: &ast::CreateIndex) -> bool {
        index_name(create_index).is_some_and(|name| self.names.remove(&name))
    }
}

fn table_schema(create_index: &ast::CreateIndex) -> Option<ast::PathSegmentRef> {
    create_index
        .table_relation_name()?
        .table_name_ref()?
        .path_ref()?
        .qualifier()?
        .segment()
}

// An index is always created in the schema of its table, so that is the
// schema a matching `drop index` has to name.
fn index_name(create_index: &ast::CreateIndex) -> Option<SmallVec<[Name; 2]>> {
    let index = create_index.index()?.path()?.segment()?;
    Some(path_name(
        table_schema(create_index)
            .map(ast::AnyName::PathSegmentRef)
            .into_iter()
            .chain(iter::once(ast::AnyName::PathSegment(index))),
    ))
}

pub(crate) fn ban_concurrent_index_creation_if_not_exists(
    ctx: &mut Linter,
    file: &ast::SourceFile,
) {
    let mut dropped_indexes = DroppedIndexes::default();
    for stmt in file.stmts() {
        dropped_indexes.update(&stmt);
        if let ast::Stmt::CreateIndex(create_index) = stmt
            && create_index.concurrently_token().is_some()
            && let Some(if_not_exists) = create_index.if_not_exists()
            && !dropped_indexes.take(&create_index)
        {
            ctx.report(
                Violation::for_node(
                    Rule::BanConcurrentIndexCreationIfNotExists,
                    "if `create index concurrently` fails, it leaves behind an invalid index, which `if not exists` skips when the migration is rerun".into(),
                    if_not_exists.syntax(),
                )
                .help("drop the index with `drop index concurrently if exists` before creating it"),
            );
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
    fn if_not_exists_err() {
        let sql = "
create index concurrently if not exists email_idx on app_user (email);
";
        assert_snapshot!(lint_errors(sql, Rule::BanConcurrentIndexCreationIfNotExists), @"
        warning[ban-concurrent-index-creation-if-not-exists]: if `create index concurrently` fails, it leaves behind an invalid index, which `if not exists` skips when the migration is rerun
          ╭▸ 
        2 │ create index concurrently if not exists email_idx on app_user (email);
          │                           ━━━━━━━━━━━━━
          │
          ╰ help: drop the index with `drop index concurrently if exists` before creating it
        ");
    }

    #[test]
    fn unique_if_not_exists_err() {
        let sql = r#"
CREATE UNIQUE INDEX CONCURRENTLY IF NOT EXISTS "email_idx" ON "app_user" ("email");
"#;
        assert_snapshot!(lint_errors(sql, Rule::BanConcurrentIndexCreationIfNotExists), @r#"
        warning[ban-concurrent-index-creation-if-not-exists]: if `create index concurrently` fails, it leaves behind an invalid index, which `if not exists` skips when the migration is rerun
          ╭▸ 
        2 │ CREATE UNIQUE INDEX CONCURRENTLY IF NOT EXISTS "email_idx" ON "app_user" ("email");
          │                                  ━━━━━━━━━━━━━
          │
          ╰ help: drop the index with `drop index concurrently if exists` before creating it
        "#);
    }

    #[test]
    fn drop_after_create_err() {
        let sql = "
create index concurrently if not exists email_idx on app_user (email);
drop index concurrently if exists email_idx;
";
        assert_snapshot!(lint_errors(sql, Rule::BanConcurrentIndexCreationIfNotExists), @"
        warning[ban-concurrent-index-creation-if-not-exists]: if `create index concurrently` fails, it leaves behind an invalid index, which `if not exists` skips when the migration is rerun
          ╭▸ 
        2 │ create index concurrently if not exists email_idx on app_user (email);
          │                           ━━━━━━━━━━━━━
          │
          ╰ help: drop the index with `drop index concurrently if exists` before creating it
        ");
    }

    #[test]
    fn drop_other_index_err() {
        let sql = "
drop index concurrently if exists name_idx;
create index concurrently if not exists email_idx on app_user (email);
";
        assert_snapshot!(lint_errors(sql, Rule::BanConcurrentIndexCreationIfNotExists), @"
        warning[ban-concurrent-index-creation-if-not-exists]: if `create index concurrently` fails, it leaves behind an invalid index, which `if not exists` skips when the migration is rerun
          ╭▸ 
        3 │ create index concurrently if not exists email_idx on app_user (email);
          │                           ━━━━━━━━━━━━━
          │
          ╰ help: drop the index with `drop index concurrently if exists` before creating it
        ");
    }

    #[test]
    fn drop_index_in_other_schema_err() {
        let sql = "
drop index concurrently if exists email_idx;
create index concurrently if not exists email_idx on app.app_user (email);
";
        assert_snapshot!(lint_errors(sql, Rule::BanConcurrentIndexCreationIfNotExists), @"
        warning[ban-concurrent-index-creation-if-not-exists]: if `create index concurrently` fails, it leaves behind an invalid index, which `if not exists` skips when the migration is rerun
          ╭▸ 
        3 │ create index concurrently if not exists email_idx on app.app_user (email);
          │                           ━━━━━━━━━━━━━
          │
          ╰ help: drop the index with `drop index concurrently if exists` before creating it
        ");
    }

    #[test]
    fn second_create_after_single_drop_err() {
        let sql = "
drop index concurrently if exists email_idx;
create index concurrently if not exists email_idx on app_user (email);
create index concurrently if not exists email_idx on app_user (email);
";
        assert_snapshot!(lint_errors(sql, Rule::BanConcurrentIndexCreationIfNotExists), @"
        warning[ban-concurrent-index-creation-if-not-exists]: if `create index concurrently` fails, it leaves behind an invalid index, which `if not exists` skips when the migration is rerun
          ╭▸ 
        4 │ create index concurrently if not exists email_idx on app_user (email);
          │                           ━━━━━━━━━━━━━
          │
          ╰ help: drop the index with `drop index concurrently if exists` before creating it
        ");
    }

    #[test]
    fn create_index_concurrently_ok() {
        let sql = "
create index concurrently email_idx on app_user (email);
";
        lint_ok(sql, Rule::BanConcurrentIndexCreationIfNotExists);
    }

    #[test]
    fn create_index_if_not_exists_without_concurrently_ok() {
        let sql = "
create index if not exists email_idx on app_user (email);
";
        lint_ok(sql, Rule::BanConcurrentIndexCreationIfNotExists);
    }

    #[test]
    fn drop_before_create_ok() {
        let sql = "
drop index concurrently if exists email_idx;
create index concurrently email_idx on app_user (email);
";
        lint_ok(sql, Rule::BanConcurrentIndexCreationIfNotExists);
    }

    #[test]
    fn drop_before_create_if_not_exists_ok() {
        let sql = "
drop index concurrently if exists email_idx;
create unique index concurrently if not exists email_idx on app_user (email);
";
        lint_ok(sql, Rule::BanConcurrentIndexCreationIfNotExists);
    }

    #[test]
    fn drop_before_create_mixed_case_ok() {
        let sql = r#"
DROP INDEX CONCURRENTLY IF EXISTS "email_idx";
CREATE INDEX CONCURRENTLY IF NOT EXISTS Email_Idx ON app_user (email);
"#;
        lint_ok(sql, Rule::BanConcurrentIndexCreationIfNotExists);
    }

    #[test]
    fn drop_before_create_schema_qualified_ok() {
        let sql = r#"
drop index concurrently if exists APP."email_idx";
create index concurrently if not exists email_idx on app.app_user (email);
drop index concurrently if exists name_idx;
create index concurrently if not exists name_idx on public.app_user (name);
"#;
        lint_ok(sql, Rule::BanConcurrentIndexCreationIfNotExists);
    }

    #[test]
    fn drop_multiple_before_create_ok() {
        let sql = "
drop index if exists email_idx, name_idx;
create index concurrently if not exists email_idx on app_user (email);
create index concurrently if not exists name_idx on app_user (name);
";
        lint_ok(sql, Rule::BanConcurrentIndexCreationIfNotExists);
    }
}
