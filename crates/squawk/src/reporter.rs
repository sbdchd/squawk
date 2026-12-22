use annotate_snippets::{AnnotationKind, Level, Patch, Renderer, Snippet, renderer::DecorStyle};
use anyhow::Result;
use console::style;
use log::info;
use rayon::prelude::*;
use serde::Serialize;
use squawk_diagnostics::Fix;
use squawk_lexer::BOM;
use squawk_line_index::LineIndex;
use squawk_line_index::TextRange;
use squawk_linter::{Linter, Rule, Version};
use squawk_syntax::SourceFile;
use std::borrow::Cow;
use std::hash::DefaultHasher;
use std::hash::Hash;
use std::hash::Hasher;
use std::io;
use std::process::ExitCode;
use std::sync::Arc;

use crate::cmd::Input;
use crate::{
    Reporter,
    file::{sql_from_path, sql_from_stdin},
};

fn check_sql(
    sql: &str,
    path: &str,
    included_rules: &[Rule],
    excluded_rules: &[Rule],
    pg_version: Option<Version>,
    assume_in_transaction: bool,
) -> CheckReport {
    let mut linter = Linter::with_rules(included_rules, excluded_rules);
    if let Some(pg_version) = pg_version {
        linter.settings.pg_version = pg_version;
    }
    linter.settings.assume_in_transaction = assume_in_transaction;
    let sql = sql.strip_prefix(BOM).unwrap_or(sql);
    let parse = SourceFile::parse(sql);
    let parse_errors = parse.errors();
    let line_index = LineIndex::new(sql);
    let path: Arc<str> = path.into();

    if !parse_errors.is_empty() {
        let violations = parse_errors
            .into_iter()
            .map(|e| {
                let range_start = e.range().start();
                let line_col = line_index.line_col(range_start);
                let range_end = e.range().end();
                let line_end = line_index.line_col(range_end);
                ReportViolation {
                    file: path.clone(),
                    line: line_col.line as usize,
                    line_end: line_end.line as usize,
                    column: line_col.col as usize,
                    column_end: line_end.col as usize,
                    level: ViolationLevel::Error,
                    note: None,
                    help: e.help().map(|help| help.to_owned().into()),
                    range: e.range(),
                    message: e.message().to_owned().into(),
                    rule_name: "syntax-error".to_string(),
                    fix: None,
                }
            })
            .collect();
        return CheckReport {
            path,
            sql: sql.into(),
            violations,
        };
    }

    let errors = linter.lint(&parse, sql);
    let violations = errors
        .into_iter()
        .map(|e| {
            let range_start = e.text_range.start();
            let line_col = line_index.line_col(range_start);
            let range_end = e.text_range.end();
            let line_end = line_index.line_col(range_end);
            ReportViolation {
                file: path.clone(),
                line: line_col.line as usize,
                line_end: line_end.line as usize,
                column: line_col.col as usize,
                column_end: line_end.col as usize,
                range: e.text_range,
                note: e.note,
                help: e.help,
                level: ViolationLevel::Warning,
                message: e.message,
                rule_name: e.code.to_string(),
                fix: e.fix,
            }
        })
        .collect();

    CheckReport {
        path,
        sql: sql.into(),
        violations,
    }
}

fn render_lint_error<W: std::io::Write>(
    f: &mut W,
    err: &ReportViolation,
    filename: &str,
    sql: &str,
    styled: bool,
) -> Result<()> {
    let renderer = if styled {
        Renderer::styled()
    } else {
        Renderer::plain()
    }
    .decor_style(DecorStyle::Unicode);
    let level = match err.level {
        ViolationLevel::Warning => Level::WARNING,
        ViolationLevel::Error => Level::ERROR,
    };

    let snippet = Snippet::source(sql)
        .path(filename)
        .fold(true)
        .annotation(AnnotationKind::Primary.span(err.range.into()));

    let mut title = level.primary_title(err.message.as_ref()).id(&err.rule_name);
    // annotate-snippets emits OSC 8 hyperlinks even with the plain renderer
    if styled {
        title = title.id_url(format!("https://squawkhq.com/docs/{}", err.rule_name));
    }
    let mut group = title.element(snippet);

    if let Some(note) = &err.note {
        group = group.element(Level::NOTE.message(note.as_ref()));
    }

    if let Some(help) = &err.help {
        group = group.element(Level::HELP.message(help.as_ref()));
    }

    if let Some(fix) = &err.fix {
        let patches = fix.edits.iter().map(|edit| {
            let start = edit.text_range.start().into();
            let end = edit.text_range.end().into();
            let replacement = edit
                .text
                .as_deref()
                .unwrap_or_default()
                .replace("\r\n", "\n")
                .replace('\r', "\n");

            Patch::new(start..end, replacement)
        });
        let patch_snippet = Snippet::source(sql)
            .path(filename)
            .fold(true)
            .patches(patches);

        group = group.element(patch_snippet);
    }

    writeln!(f, "{}", renderer.render(&[group]))?;
    Ok(())
}

pub(crate) struct LintArgs {
    pub(crate) input: Input,
    pub(crate) excluded_rules: Vec<Rule>,
    pub(crate) included_rules: Vec<Rule>,
    pub(crate) pg_version: Option<Version>,
    pub(crate) assume_in_transaction: bool,
    pub(crate) reporter: Reporter,
    pub(crate) github_annotations: bool,
}

pub(crate) fn lint_files(args: &LintArgs) -> Result<Vec<CheckReport>> {
    match &args.input {
        Input::Stdin(stdin) => {
            info!("reading content from stdin");
            let sql = sql_from_stdin()?;
            if sql.trim().is_empty() {
                info!("ignoring empty stdin");
                return Ok(vec![]);
            }
            let path = stdin.path.clone().unwrap_or_else(|| "stdin".into());
            let content = check_sql(
                &sql,
                &path,
                &args.included_rules,
                &args.excluded_rules,
                args.pg_version,
                args.assume_in_transaction,
            );
            Ok(vec![content])
        }
        Input::Paths(path_bufs) => {
            let mut reports: Vec<CheckReport> = path_bufs
                .par_iter()
                .map(|path| {
                    info!("checking file path: {}", path.display());
                    let sql = sql_from_path(path)?;
                    Ok(check_sql(
                        &sql,
                        path.to_str().unwrap(),
                        &args.included_rules,
                        &args.excluded_rules,
                        args.pg_version,
                        args.assume_in_transaction,
                    ))
                })
                .collect::<Result<Vec<_>>>()?;
            reports.sort_by(|a, b| a.path.cmp(&b.path));
            Ok(reports)
        }
    }
}

pub(crate) fn lint_and_report<W: io::Write>(f: &mut W, args: &LintArgs) -> Result<ExitCode> {
    let violations = lint_files(args)?;

    let ok = violations.iter().map(|x| x.violations.len()).sum::<usize>() == 0;

    print_violations(f, violations, args.reporter, args.github_annotations)?;

    Ok(if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

struct Summary {
    total_violations: usize,
    files_checked: usize,
    files_with_violations: usize,
}

impl Summary {
    fn from(violations: &[CheckReport]) -> Summary {
        let total_violations: usize = violations.iter().map(|x| x.violations.len()).sum();
        let files_checked = violations.len();
        let files_with_violations = violations
            .iter()
            .filter(|x| !x.violations.is_empty())
            .count();
        Summary {
            total_violations,
            files_checked,
            files_with_violations,
        }
    }
}

fn print_summary<W: io::Write>(f: &mut W, summary: &Summary) -> Result<()> {
    if summary.total_violations == 0 {
        writeln!(
            f,
            "\nFound 0 issues in {files_checked} {files} 🎉",
            files_checked = summary.files_checked,
            files = if summary.files_checked == 1 {
                "file"
            } else {
                "files"
            }
        )?;
    } else {
        writeln!(
            f,
            "\nFind detailed examples and solutions for each rule at {}",
            style("https://squawkhq.com/docs/rules").underlined()
        )?;
        writeln!(
            f,
            "Found {total_violations} issue{plural} in {files_with_violations} file{files_plural} (checked {files_checked} {files_checked_plural})",
            total_violations = summary.total_violations,
            plural = if summary.total_violations == 1 {
                ""
            } else {
                "s"
            },
            files_with_violations = summary.files_with_violations,
            files_plural = if summary.files_with_violations == 1 {
                ""
            } else {
                "s"
            },
            files_checked = summary.files_checked,
            files_checked_plural = if summary.files_checked == 1 {
                "source file"
            } else {
                "source files"
            }
        )?;
    }
    Ok(())
}

#[derive(Debug, Serialize)]
pub enum ViolationLevel {
    Warning,
    Error,
}

impl std::fmt::Display for ViolationLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let val = match self {
            Self::Warning => "warning",
            Self::Error => "error",
        };
        write!(f, "{val}")
    }
}

// TODO: don't use this for json dumps
#[derive(Debug, Serialize)]
pub(crate) struct ReportViolation {
    pub file: Arc<str>,
    pub line: usize,
    pub column: usize,
    #[serde(skip_serializing)]
    pub range: TextRange,
    pub level: ViolationLevel,
    pub message: Cow<'static, str>,
    pub note: Option<Cow<'static, str>>,
    pub help: Option<Cow<'static, str>>,
    pub rule_name: String,
    pub column_end: usize,
    pub line_end: usize,
    #[serde(skip_serializing)]
    pub fix: Option<Fix>,
}

fn fmt_gcc<W: io::Write>(f: &mut W, reports: &[CheckReport]) -> Result<()> {
    for report in reports {
        for violation in &report.violations {
            writeln!(
                f,
                "{}:{}:{}: {}: {} {}",
                violation.file,
                violation.line,
                violation.column,
                violation.level,
                violation.rule_name,
                violation.message,
            )?;
        }
    }
    Ok(())
}

pub(crate) fn fmt_tty_violation<W: io::Write>(
    f: &mut W,
    violation: &ReportViolation,
    filename: &str,
    sql: &str,
    styled: bool,
) -> Result<()> {
    render_lint_error(f, violation, filename, sql, styled)?;
    Ok(())
}

pub(crate) fn fmt_tty<W: io::Write>(f: &mut W, reports: &[CheckReport]) -> Result<()> {
    let summary = Summary::from(reports);
    for report in reports {
        for violation in &report.violations {
            fmt_tty_violation(f, violation, &report.path, &report.sql, true)?;
        }
    }
    print_summary(f, &summary)?;
    Ok(())
}

fn fmt_json<W: io::Write>(f: &mut W, reports: Vec<CheckReport>) -> Result<()> {
    let violations = reports.into_iter().flat_map(|report| report.violations);
    let mut serializer = serde_json::Serializer::new(&mut *f);
    serde::Serializer::collect_seq(&mut serializer, violations)?;
    writeln!(f)?;
    Ok(())
}

pub(crate) fn fmt_github_annotations<W: io::Write>(
    f: &mut W,
    reports: &[CheckReport],
) -> Result<()> {
    for report in reports {
        for violation in &report.violations {
            let level = match violation.level {
                ViolationLevel::Warning => "warning",
                ViolationLevel::Error => "error",
            };

            writeln!(
                f,
                "::{level} file={file},line={line},col={col},endLine={line_end},endColumn={col_end},title={title}::{message}",
                file = violation.file,
                line = violation.line + 1,
                line_end = violation.line_end + 1,
                col = violation.column + 1,
                col_end = violation.column_end + 1,
                title = violation.rule_name,
                message = violation.message,
            )?;
        }
    }
    Ok(())
}

#[derive(Serialize)]
struct GitLabLines {
    begin: usize,
    end: usize,
}

#[derive(Serialize)]
struct GitLabLocation {
    path: Arc<str>,
    lines: GitLabLines,
}

#[derive(Serialize)]
struct GitLabIssue {
    description: String,
    severity: String,
    fingerprint: String,
    location: GitLabLocation,
    check_name: String,
}

impl From<&ViolationLevel> for String {
    fn from(level: &ViolationLevel) -> Self {
        match level {
            ViolationLevel::Warning => "minor".to_string(),
            ViolationLevel::Error => "major".to_string(),
        }
    }
}

fn make_fingerprint(v: &ReportViolation) -> String {
    let key = format!(
        "{}:{}-{}:{}:{}:{}",
        v.file, v.line, v.line_end, v.rule_name, v.message, v.level
    );
    let mut hasher = DefaultHasher::new();
    key.hash(&mut hasher);
    format!("{:x}", hasher.finish())
}

fn to_gitlab_issue(v: &ReportViolation) -> GitLabIssue {
    let mut desc = v.message.to_string();
    if let Some(note) = &v.note
        && !note.trim().is_empty()
    {
        desc.push_str(" Note: ");
        desc.push_str(note.trim());
    }
    if let Some(help) = &v.help
        && !help.trim().is_empty()
    {
        desc.push_str(" Suggestion: ");
        desc.push_str(help.trim());
    }

    let begin = v.line + 1;
    let end = if v.line_end >= v.line {
        v.line_end + 1
    } else {
        begin
    };

    GitLabIssue {
        description: desc,
        severity: String::from(&v.level),
        fingerprint: make_fingerprint(v),
        location: GitLabLocation {
            path: v.file.clone(),
            lines: GitLabLines { begin, end },
        },
        check_name: v.rule_name.clone(),
    }
}

fn fmt_gitlab<W: io::Write>(f: &mut W, reports: Vec<CheckReport>) -> Result<()> {
    let issues: Vec<GitLabIssue> = reports
        .into_iter()
        .flat_map(|r| r.violations.into_iter())
        .map(|v| to_gitlab_issue(&v))
        .collect();

    let json = serde_json::to_string(&issues)?;
    writeln!(f, "{json}")?;
    Ok(())
}

#[derive(Debug)]
pub(crate) struct CheckReport {
    pub path: Arc<str>,
    pub sql: String,
    pub violations: Vec<ReportViolation>,
}

pub(crate) fn print_violations<W: io::Write>(
    writer: &mut W,
    reports: Vec<CheckReport>,
    reporter: Reporter,
    github_annotations: bool,
) -> Result<()> {
    if github_annotations {
        fmt_github_annotations(writer, &reports)?;
    }
    match reporter {
        Reporter::Gcc => fmt_gcc(writer, &reports),
        Reporter::Json => fmt_json(writer, reports),
        Reporter::Tty => fmt_tty(writer, &reports),
        Reporter::Gitlab => fmt_gitlab(writer, reports),
    }
}

#[cfg(test)]
mod test_check_files {
    use super::check_sql;
    use crate::reporter::fmt_json;
    use insta::assert_snapshot;
    use serde_json::Value;

    #[test]
    fn check_files_invalid_syntax() {
        let sql = r"
select (;
        ";
        let mut buff = Vec::new();
        let res = check_sql(sql, "test.sql", &[], &[], None, false);
        fmt_json(&mut buff, vec![res]).unwrap();

        let val: Value = serde_json::from_slice(&buff).unwrap();
        assert_snapshot!(val);
    }

    #[test]
    fn skip_lint_on_syntax_error() {
        let error_sql = "ALTER TABLE foo ALTER CONSTRAINT bar RENAME TO quux;";
        let mut buff = vec![];
        let res = check_sql(error_sql, "test.sql", &[], &[], None, false);
        fmt_json(&mut buff, vec![res]).unwrap();
        assert_snapshot!(String::from_utf8_lossy(&buff), @r#"[{"file":"test.sql","line":0,"column":36,"level":"Error","message":"expected `,`, found `RENAME`","note":null,"help":null,"rule_name":"syntax-error","column_end":36,"line_end":0}]"#);
    }
}

#[cfg(test)]
mod test_reporter {
    use super::check_sql;
    use crate::reporter::{Reporter, print_violations};
    use console::strip_ansi_codes;
    use insta::{assert_debug_snapshot, assert_snapshot};

    #[test]
    fn display_violations_gcc() {
        let sql = r#" 
   ALTER TABLE "core_recipe" ADD COLUMN "foo" integer NOT NULL;
ALTER TABLE "core_foo" ADD COLUMN "bar" integer NOT NULL;
SELECT 1;
"#;

        let filename = "main.sql";

        let mut buff = Vec::new();

        let res = print_violations(
            &mut buff,
            vec![check_sql(sql, filename, &[], &[], None, false)],
            Reporter::Gcc,
            false,
        );
        assert!(res.is_ok());

        assert_snapshot!(String::from_utf8_lossy(&buff), @"
        main.sql:1:3: warning: require-lock-timeout missing `set lock_timeout` before potentially slow `access exclusive` lock operations
        main.sql:1:3: warning: require-statement-timeout missing `set statement_timeout` before potentially slow operations
        main.sql:1:29: warning: adding-required-field adding a new column that is `not null` and has no default value to an existing table effectively makes it required
        main.sql:1:29: warning: prefer-robust-stmts missing `if not exists`, the migration can't be rerun if it fails part way through
        main.sql:1:46: warning: prefer-bigint-over-int using 32-bit integer fields can result in hitting the max `int` limit
        main.sql:2:23: warning: adding-required-field adding a new column that is `not null` and has no default value to an existing table effectively makes it required
        main.sql:2:23: warning: prefer-robust-stmts missing `if not exists`, the migration can't be rerun if it fails part way through
        main.sql:2:40: warning: prefer-bigint-over-int using 32-bit integer fields can result in hitting the max `int` limit
        ");
    }

    #[test]
    fn display_violations_tty_and_github_annotations() {
        let sql = r#" 
   ALTER TABLE "core_recipe" ADD COLUMN "foo" integer NOT NULL;
-- multi line example
ALTER TABLE "core_foo" 
  ADD COLUMN "bar" 
    integer NOT NULL;
SELECT 1;
"#;
        let filename = "main.sql";
        let mut buff = Vec::new();

        let res = print_violations(
            &mut buff,
            vec![check_sql(sql, filename, &[], &[], None, false)],
            Reporter::Tty,
            true,
        );

        assert!(res.is_ok());
        // remove the color codes so tests behave in CI as they do locally
        assert_snapshot!(strip_ansi_codes(&String::from_utf8_lossy(&buff)));
    }

    #[test]
    fn display_violations_tty() {
        let sql = r#" 
   ALTER TABLE "core_recipe" ADD COLUMN "foo" integer NOT NULL;
ALTER TABLE "core_foo" ADD COLUMN "bar" integer NOT NULL;
SELECT 1;
"#;
        let filename = "main.sql";
        let mut buff = Vec::new();

        let res = print_violations(
            &mut buff,
            vec![check_sql(sql, filename, &[], &[], None, false)],
            Reporter::Tty,
            false,
        );

        assert!(res.is_ok());
        // remove the color codes so tests behave in CI as they do locally
        assert_snapshot!(strip_ansi_codes(&String::from_utf8_lossy(&buff)));
    }
    #[test]
    fn display_no_violations_tty() {
        let mut buff = Vec::new();
        let sql = "select 1;";

        let res = print_violations(
            &mut buff,
            vec![check_sql(sql, "main.sql", &[], &[], None, false)],
            Reporter::Tty,
            false,
        );

        assert!(res.is_ok());
        // remove the color codes so tests behave in CI as they do locally
        assert_snapshot!(strip_ansi_codes(&String::from_utf8_lossy(&buff)));
    }

    #[test]
    fn display_violations_json() {
        let sql = r#" 
   ALTER TABLE "core_recipe" ADD COLUMN "foo" integer NOT NULL;
ALTER TABLE "core_foo" ADD COLUMN "bar" integer NOT NULL;
SELECT 1;
"#;
        let filename = "main.sql";
        let mut buff = Vec::new();

        let res = print_violations(
            &mut buff,
            vec![check_sql(sql, filename, &[], &[], None, false)],
            Reporter::Json,
            false,
        );

        assert!(res.is_ok());
        assert_snapshot!(String::from_utf8_lossy(&buff), @r#"[{"file":"main.sql","line":1,"column":3,"level":"Warning","message":"missing `set lock_timeout` before potentially slow `access exclusive` lock operations","note":"statement requires: `access exclusive` lock; blocking: reads, writes, schema changes","help":"configure a `lock_timeout` before this statement","rule_name":"require-lock-timeout","column_end":63,"line_end":1},{"file":"main.sql","line":1,"column":3,"level":"Warning","message":"missing `set statement_timeout` before potentially slow operations","note":null,"help":"configure a `statement_timeout` before this statement","rule_name":"require-statement-timeout","column_end":63,"line_end":1},{"file":"main.sql","line":1,"column":29,"level":"Warning","message":"adding a new column that is `not null` and has no default value to an existing table effectively makes it required","note":null,"help":"make the field nullable or add a non-volatile default","rule_name":"adding-required-field","column_end":62,"line_end":1},{"file":"main.sql","line":1,"column":29,"level":"Warning","message":"missing `if not exists`, the migration can't be rerun if it fails part way through","note":null,"help":null,"rule_name":"prefer-robust-stmts","column_end":62,"line_end":1},{"file":"main.sql","line":1,"column":46,"level":"Warning","message":"using 32-bit integer fields can result in hitting the max `int` limit","note":null,"help":"use 64-bit integer values instead to prevent hitting this limit","rule_name":"prefer-bigint-over-int","column_end":53,"line_end":1},{"file":"main.sql","line":2,"column":23,"level":"Warning","message":"adding a new column that is `not null` and has no default value to an existing table effectively makes it required","note":null,"help":"make the field nullable or add a non-volatile default","rule_name":"adding-required-field","column_end":56,"line_end":2},{"file":"main.sql","line":2,"column":23,"level":"Warning","message":"missing `if not exists`, the migration can't be rerun if it fails part way through","note":null,"help":null,"rule_name":"prefer-robust-stmts","column_end":56,"line_end":2},{"file":"main.sql","line":2,"column":40,"level":"Warning","message":"using 32-bit integer fields can result in hitting the max `int` limit","note":null,"help":"use 64-bit integer values instead to prevent hitting this limit","rule_name":"prefer-bigint-over-int","column_end":47,"line_end":2}]"#);
    }

    #[test]
    fn display_violations_gitlab() {
        let sql = r#"
   ALTER TABLE "core_recipe" ADD COLUMN "foo" integer NOT NULL;
ALTER TABLE "core_foo" ADD COLUMN "bar" integer NOT NULL;
SELECT 1;
"#;
        let filename = "main.sql";
        let mut buff = Vec::new();

        let res = print_violations(
            &mut buff,
            vec![check_sql(sql, filename, &[], &[], None, false)],
            Reporter::Gitlab,
            false,
        );

        assert!(res.is_ok());

        assert_snapshot!(String::from_utf8_lossy(&buff), @r#"[{"description":"missing `set lock_timeout` before potentially slow `access exclusive` lock operations Note: statement requires: `access exclusive` lock; blocking: reads, writes, schema changes Suggestion: configure a `lock_timeout` before this statement","severity":"minor","fingerprint":"b1fae04be6aa946b","location":{"path":"main.sql","lines":{"begin":2,"end":2}},"check_name":"require-lock-timeout"},{"description":"missing `set statement_timeout` before potentially slow operations Suggestion: configure a `statement_timeout` before this statement","severity":"minor","fingerprint":"fb7c0a33e1af275c","location":{"path":"main.sql","lines":{"begin":2,"end":2}},"check_name":"require-statement-timeout"},{"description":"adding a new column that is `not null` and has no default value to an existing table effectively makes it required Suggestion: make the field nullable or add a non-volatile default","severity":"minor","fingerprint":"864644227e68c956","location":{"path":"main.sql","lines":{"begin":2,"end":2}},"check_name":"adding-required-field"},{"description":"missing `if not exists`, the migration can't be rerun if it fails part way through","severity":"minor","fingerprint":"3d59c4e6ac036bf0","location":{"path":"main.sql","lines":{"begin":2,"end":2}},"check_name":"prefer-robust-stmts"},{"description":"using 32-bit integer fields can result in hitting the max `int` limit Suggestion: use 64-bit integer values instead to prevent hitting this limit","severity":"minor","fingerprint":"6a58400572841968","location":{"path":"main.sql","lines":{"begin":2,"end":2}},"check_name":"prefer-bigint-over-int"},{"description":"adding a new column that is `not null` and has no default value to an existing table effectively makes it required Suggestion: make the field nullable or add a non-volatile default","severity":"minor","fingerprint":"50b70a65a67fe3d9","location":{"path":"main.sql","lines":{"begin":3,"end":3}},"check_name":"adding-required-field"},{"description":"missing `if not exists`, the migration can't be rerun if it fails part way through","severity":"minor","fingerprint":"aa585e94f7a9ef96","location":{"path":"main.sql","lines":{"begin":3,"end":3}},"check_name":"prefer-robust-stmts"},{"description":"using 32-bit integer fields can result in hitting the max `int` limit Suggestion: use 64-bit integer values instead to prevent hitting this limit","severity":"minor","fingerprint":"21fd7bc09f72b2e3","location":{"path":"main.sql","lines":{"begin":3,"end":3}},"check_name":"prefer-bigint-over-int"}]"#);
    }

    #[test]
    fn first_line_first_column_is_one_based_for_gitlab_and_github_annotations() {
        let sql = "alter table t drop column c;\n";
        let report = check_sql(sql, "stdin", &[], &[], None, false);

        let mut gitlab_buff = Vec::new();
        super::fmt_gitlab(&mut gitlab_buff, vec![report]).unwrap();
        let issues: serde_json::Value = serde_json::from_slice(&gitlab_buff).unwrap();
        let issues = issues.as_array().unwrap();
        assert!(!issues.is_empty());
        for issue in issues {
            assert_eq!(issue["location"]["lines"]["begin"], 1);
            assert_eq!(issue["location"]["lines"]["end"], 1);
        }

        let report = check_sql(sql, "stdin", &[], &[], None, false);
        let mut github_buff = Vec::new();
        super::fmt_github_annotations(&mut github_buff, &[report]).unwrap();
        let output = String::from_utf8(github_buff).unwrap();
        assert!(output.starts_with(
            "::warning file=stdin,line=1,col=1,endLine=1,endColumn=29,title=require-lock-timeout::"
        ));
    }

    #[test]
    fn span_offsets() {
        let sql = r#"

   ALTER TABLE "core_recipe" ADD COLUMN "foo" integer NOT NULL;
ALTER TABLE "core_foo" ADD COLUMN "bar" integer NOT NULL;
SELECT 1;
"#;
        let filename = "main.sql";
        assert_debug_snapshot!(check_sql(sql, filename, &[], &[], None, false));
    }

    fn sql_with_line_ending(line_ending: &str) -> String {
        [
            r#"ALTER TABLE "core_recipe" ADD COLUMN "foo" integer NOT NULL;"#,
            r#"ALTER TABLE "core_foo" ADD COLUMN "bar" integer NOT NULL;"#,
            "SELECT 1;",
            "",
        ]
        .join(line_ending)
    }

    fn report(sql: &str, reporter: Reporter) -> String {
        let mut buff = Vec::new();
        print_violations(
            &mut buff,
            vec![check_sql(sql, "main.sql", &[], &[], None, false)],
            reporter,
            false,
        )
        .unwrap();
        // make the carriage returns visible instead of mangling the snapshot
        strip_ansi_codes(&String::from_utf8_lossy(&buff)).replace('\r', "<CR>")
    }

    #[test]
    fn line_endings_lf_gcc() {
        assert_snapshot!(report(&sql_with_line_ending("\n"), Reporter::Gcc), @"
        main.sql:0:0: warning: require-lock-timeout missing `set lock_timeout` before potentially slow `access exclusive` lock operations
        main.sql:0:0: warning: require-statement-timeout missing `set statement_timeout` before potentially slow operations
        main.sql:0:26: warning: adding-required-field adding a new column that is `not null` and has no default value to an existing table effectively makes it required
        main.sql:0:26: warning: prefer-robust-stmts missing `if not exists`, the migration can't be rerun if it fails part way through
        main.sql:0:43: warning: prefer-bigint-over-int using 32-bit integer fields can result in hitting the max `int` limit
        main.sql:1:23: warning: adding-required-field adding a new column that is `not null` and has no default value to an existing table effectively makes it required
        main.sql:1:23: warning: prefer-robust-stmts missing `if not exists`, the migration can't be rerun if it fails part way through
        main.sql:1:40: warning: prefer-bigint-over-int using 32-bit integer fields can result in hitting the max `int` limit
        ");
    }

    #[test]
    fn line_endings_crlf_gcc() {
        assert_snapshot!(report(&sql_with_line_ending("\r\n"), Reporter::Gcc), @"
        main.sql:0:0: warning: require-lock-timeout missing `set lock_timeout` before potentially slow `access exclusive` lock operations
        main.sql:0:0: warning: require-statement-timeout missing `set statement_timeout` before potentially slow operations
        main.sql:0:26: warning: adding-required-field adding a new column that is `not null` and has no default value to an existing table effectively makes it required
        main.sql:0:26: warning: prefer-robust-stmts missing `if not exists`, the migration can't be rerun if it fails part way through
        main.sql:0:43: warning: prefer-bigint-over-int using 32-bit integer fields can result in hitting the max `int` limit
        main.sql:1:23: warning: adding-required-field adding a new column that is `not null` and has no default value to an existing table effectively makes it required
        main.sql:1:23: warning: prefer-robust-stmts missing `if not exists`, the migration can't be rerun if it fails part way through
        main.sql:1:40: warning: prefer-bigint-over-int using 32-bit integer fields can result in hitting the max `int` limit
        ");
    }

    #[test]
    fn line_endings_cr_gcc() {
        assert_snapshot!(report(&sql_with_line_ending("\r"), Reporter::Gcc), @"
        main.sql:0:0: warning: require-lock-timeout missing `set lock_timeout` before potentially slow `access exclusive` lock operations
        main.sql:0:0: warning: require-statement-timeout missing `set statement_timeout` before potentially slow operations
        main.sql:0:26: warning: adding-required-field adding a new column that is `not null` and has no default value to an existing table effectively makes it required
        main.sql:0:26: warning: prefer-robust-stmts missing `if not exists`, the migration can't be rerun if it fails part way through
        main.sql:0:43: warning: prefer-bigint-over-int using 32-bit integer fields can result in hitting the max `int` limit
        main.sql:1:23: warning: adding-required-field adding a new column that is `not null` and has no default value to an existing table effectively makes it required
        main.sql:1:23: warning: prefer-robust-stmts missing `if not exists`, the migration can't be rerun if it fails part way through
        main.sql:1:40: warning: prefer-bigint-over-int using 32-bit integer fields can result in hitting the max `int` limit
        ");
    }

    #[test]
    fn leading_bom_is_not_a_column() {
        assert_snapshot!(report("\u{feff}select (;\n", Reporter::Gcc), @"
        main.sql:0:8: error: syntax-error expected expression, found `;`
        main.sql:0:8: error: syntax-error expected `)`, found `;`
        ");
        assert_snapshot!(report("\u{feff}select (;\n", Reporter::Tty), @r"
        error[]8;;https://squawkhq.com/docs/syntax-error\syntax-error]8;;\]: expected expression, found `;`
          ╭▸ main.sql:1:9
          │
        1 │ select (;
          ╰╴        ━
        error[]8;;https://squawkhq.com/docs/syntax-error\syntax-error]8;;\]: expected `)`, found `;`
          ╭▸ main.sql:1:9
          │
        1 │ select (;
          ╰╴        ━

        Find detailed examples and solutions for each rule at https://squawkhq.com/docs/rules
        Found 2 issues in 1 file (checked 1 source file)
        ");
    }

    #[test]
    fn line_endings_lf_tty() {
        assert_snapshot!(report(&sql_with_line_ending("\n"), Reporter::Tty));
    }

    #[test]
    fn line_endings_crlf_tty() {
        assert_snapshot!(report(&sql_with_line_ending("\r\n"), Reporter::Tty));
    }

    #[test]
    fn line_endings_cr_tty() {
        assert_snapshot!(report(&sql_with_line_ending("\r"), Reporter::Tty));
    }
}
