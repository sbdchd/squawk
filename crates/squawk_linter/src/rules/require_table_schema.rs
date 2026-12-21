use rustc_hash::FxHashSet;
use squawk_syntax::{
    SyntaxNode,
    ast::{self, AstNode},
};

use crate::name::Name;
use crate::{Linter, Rule, Violation};

pub(crate) fn require_table_schema(ctx: &mut Linter, file: &ast::SourceFile) {
    let mut temp_tables = FxHashSet::default();
    for stmt in file.stmts() {
        match stmt {
            ast::Stmt::CreateTable(create_table) => {
                let path = create_table.table_name().and_then(|table| table.path());
                if matches!(create_table.persistence(), Some(ast::Persistence::Temp(_))) {
                    add_temp_table(&mut temp_tables, path);
                    continue;
                }
                check_path(ctx, path);
            }
            ast::Stmt::CreateTableAs(create_table_as) => {
                let path = create_table_as.table_name().and_then(|table| table.path());
                if matches!(
                    create_table_as.persistence(),
                    Some(ast::Persistence::Temp(_))
                ) {
                    add_temp_table(&mut temp_tables, path);
                    continue;
                }
                check_path(ctx, path);
            }
            ast::Stmt::AlterTable(alter_table) => {
                if let Some(path) = alter_table
                    .table_relation_name()
                    .and_then(|relation| relation.table_name_ref())
                    .and_then(|table| table.path_ref())
                {
                    check_path_ref(ctx, &temp_tables, &path);
                }
            }
            ast::Stmt::DropTable(drop_table) => {
                for path in drop_table
                    .table_name_refs()
                    .filter_map(|table| table.path_ref())
                {
                    check_path_ref(ctx, &temp_tables, &path);
                    if path.qualifier().is_none()
                        && let Some(segment) = path.segment()
                    {
                        temp_tables.remove(&Name::from_node(&segment));
                    }
                }
            }
            _ => (),
        }
    }
}

fn add_temp_table(temp_tables: &mut FxHashSet<Name>, path: Option<ast::Path>) {
    if let Some(path) = path
        && path.qualifier().is_none()
        && let Some(segment) = path.segment()
    {
        temp_tables.insert(Name::from_node(&segment));
    }
}

fn check_path(ctx: &mut Linter, path: Option<ast::Path>) {
    if let Some(path) = path
        && path.qualifier().is_none()
    {
        report_missing_schema(ctx, path.syntax());
    }
}

fn check_path_ref(ctx: &mut Linter, temp_tables: &FxHashSet<Name>, path: &ast::PathRef) {
    if path.qualifier().is_none()
        && !path
            .segment()
            .is_some_and(|segment| temp_tables.contains(&Name::from_node(&segment)))
    {
        report_missing_schema(ctx, path.syntax());
    }
}

fn report_missing_schema(ctx: &mut Linter, node: &SyntaxNode) {
    ctx.report(
        Violation::for_node(
            Rule::RequireTableSchema,
            "table name is not schema-qualified".into(),
            node,
        )
        .help("qualify the name with its schema, e.g. `public.my_table`"),
    );
}

#[cfg(test)]
mod test {
    use insta::assert_snapshot;

    use crate::Rule;
    use crate::test_utils::{lint_errors, lint_ok};

    #[test]
    fn create_table_err() {
        let sql = r#"
CREATE TABLE my_table (id int);
"#;
        assert_snapshot!(lint_errors(sql, Rule::RequireTableSchema));
    }

    #[test]
    fn temp_table_alter_and_drop_ok() {
        let sql = r#"
create temp table tmp (id int);
alter table tmp add column name text;
drop table tmp;

create temp table tmp_as as
  select 1 as id;
drop table tmp_as;
"#;
        lint_ok(sql, Rule::RequireTableSchema);
    }

    #[test]
    fn alter_after_dropping_temp_table_err() {
        let sql = r#"
create temp table tmp (id int);
drop table tmp;
alter table tmp add column name text;
"#;
        assert_snapshot!(lint_errors(sql, Rule::RequireTableSchema));
    }

    #[test]
    fn create_table_ok() {
        let sql = r#"
CREATE TABLE public.my_table (id int);
"#;
        lint_ok(sql, Rule::RequireTableSchema);
    }

    #[test]
    fn alter_table_err() {
        let sql = r#"
ALTER TABLE my_table ADD COLUMN name text;
"#;
        assert_snapshot!(lint_errors(sql, Rule::RequireTableSchema));
    }

    #[test]
    fn alter_table_ok() {
        let sql = r#"
ALTER TABLE public.my_table ADD COLUMN name text;
"#;
        lint_ok(sql, Rule::RequireTableSchema);
    }

    #[test]
    fn drop_table_err() {
        let sql = r#"
DROP TABLE my_table;
"#;
        assert_snapshot!(lint_errors(sql, Rule::RequireTableSchema));
    }

    #[test]
    fn drop_table_ok() {
        let sql = r#"
DROP TABLE public.my_table;
"#;
        lint_ok(sql, Rule::RequireTableSchema);
    }

    #[test]
    fn create_table_as_err() {
        let sql = r#"
CREATE TABLE my_table AS SELECT 1;
"#;
        assert_snapshot!(lint_errors(sql, Rule::RequireTableSchema));
    }

    #[test]
    fn create_table_as_ok() {
        let sql = r#"
CREATE TABLE public.my_table AS SELECT 1;
"#;
        lint_ok(sql, Rule::RequireTableSchema);
    }

    #[test]
    fn create_temp_table_ok() {
        let sql = r#"
CREATE TEMP TABLE temp_mapping_table (id int4) ON COMMIT DROP;
CREATE TEMPORARY TABLE other_temp (id int4);
"#;
        lint_ok(sql, Rule::RequireTableSchema);
    }

    #[test]
    fn create_temp_table_as_ok() {
        let sql = r#"
CREATE TEMP TABLE temp_mapping_table AS SELECT 1;
"#;
        lint_ok(sql, Rule::RequireTableSchema);
    }
}
