use rustc_hash::FxHashSet;

use squawk_rowan::{NodeOrToken, TextRange, TextSize};
use squawk_syntax::ast::{self, AstToken};
use squawk_syntax::{SyntaxKind, SyntaxNode, SyntaxToken};

use crate::{Linter, Rule, Violation};

#[derive(Debug)]
pub enum IgnoreKind {
    File,
    Line,
}

#[derive(Debug)]
pub struct Ignore {
    pub range: TextRange,
    pub violation_names: FxHashSet<Rule>,
    pub ignore_all: bool,
    pub kind: IgnoreKind,
}

/// ```sql
/// squawk-ignore ban-drop-column -- we don't need to worry about this
/// ```
/// becomes
/// ```sql
/// squawk-ignore ban-drop-column
/// ```
pub(crate) fn trim_trailing_comment(text: &str) -> &str {
    let trimmed = text.trim();
    trimmed
        .find("--")
        .map_or(trimmed, |idx| trimmed[..idx].trim_end())
}

// TODO: maybe in a future version we can rename this to squawk-ignore-line
pub const IGNORE_LINE_TEXT: &str = "squawk-ignore";
pub const IGNORE_FILE_TEXT: &str = "squawk-ignore-file";

pub fn ignore_rule_info(token: &SyntaxToken) -> Option<(&str, TextRange, IgnoreKind)> {
    let comment = ast::Comment::cast(token.clone())?;
    if let Some(range) = comment.content_range() {
        let relative_range = range - token.text_range().start();
        let comment_body = &token.text()[std::ops::Range::<usize>::from(relative_range)];
        let without_start = comment_body.trim_start();
        let trim_start_size = comment_body.len() - without_start.len();

        let without_end = trim_trailing_comment(without_start);
        let trim_end_size = without_start.len() - without_end.len();

        for (prefix, kind) in [
            (IGNORE_FILE_TEXT, IgnoreKind::File),
            (IGNORE_LINE_TEXT, IgnoreKind::Line),
        ] {
            if let Some(without_prefix) = without_end.strip_prefix(prefix)
                && without_prefix
                    .chars()
                    .next()
                    .is_none_or(|c| c.is_whitespace() || c == ',')
            {
                let start =
                    range.start() + TextSize::try_from(trim_start_size + prefix.len()).unwrap();
                let end = range.end() - TextSize::try_from(trim_end_size).unwrap();

                let range = TextRange::new(start, end);
                return Some((without_prefix, range, kind));
            }
        }
    }
    None
}

pub(crate) fn find_ignores(ctx: &mut Linter, file: &SyntaxNode) {
    for event in file.preorder_with_tokens() {
        match event {
            squawk_rowan::WalkEvent::Enter(NodeOrToken::Token(token))
                if token.kind() == SyntaxKind::COMMENT =>
            {
                if let Some((rule_names, range, kind)) = ignore_rule_info(&token) {
                    let mut set = FxHashSet::default();
                    let mut offset = 0usize;
                    // We have a specific check instead of going off of empty
                    // rules in case we have invalid rule names specified in the
                    // ignore.
                    let ignore_all = rule_names.trim().is_empty();

                    // we need to keep track of our offset and report specific
                    // ranges for any unknown names we encounter, which makes
                    // this more complicated
                    for x in rule_names.split(',') {
                        let segment_offset = offset;
                        offset += x.len() + 1;
                        if x.trim().is_empty() {
                            continue;
                        }
                        if let Ok(violation_name) = Rule::try_from(x.trim()) {
                            set.insert(violation_name);
                            set.extend(violation_name.expands_to());
                        } else {
                            let without_start = x.trim_start();
                            let trim_start_size = x.len() - without_start.len();
                            let trimmed = without_start.trim_end();

                            let start = range.start()
                                + TextSize::try_from(segment_offset + trim_start_size).unwrap();
                            let end = start + TextSize::of(trimmed);
                            let range = TextRange::new(start, end);

                            ctx.report(Violation::for_range(
                                Rule::UnusedIgnore,
                                format!("unknown name `{trimmed}`").into(),
                                range,
                            ));
                        }
                    }
                    ctx.ignore(Ignore {
                        range,
                        violation_names: set,
                        ignore_all,
                        kind,
                    });
                }
            }
            _ => (),
        }
    }
}

const DISABLE_ASSUME_IN_TRANSACTION: &str = "squawk-disable-assume-in-transaction";

pub fn has_disable_assume_in_transaction(file: &SyntaxNode) -> bool {
    for event in file.preorder_with_tokens() {
        match event {
            squawk_rowan::WalkEvent::Enter(NodeOrToken::Token(token))
                if token.kind() == SyntaxKind::COMMENT =>
            {
                if let Some(comment) = ast::Comment::cast(token)
                    && let Some(body) = comment.content()
                    && trim_trailing_comment(body) == DISABLE_ASSUME_IN_TRANSACTION
                {
                    return true;
                }
            }
            _ => (),
        }
    }
    false
}

#[cfg(test)]
mod test {

    use insta::{assert_debug_snapshot, assert_snapshot};

    use super::IgnoreKind;
    use crate::test_utils::lint_errors;
    use crate::{Linter, Rule, find_ignores};

    #[test]
    fn single_ignore() {
        let sql = r#"
-- squawk-ignore ban-drop-column
alter table t drop column c cascade;
        "#;
        let parse = squawk_syntax::SourceFile::parse(sql);

        let mut linter = Linter::from([]);
        find_ignores(&mut linter, &parse.syntax_node());

        assert_eq!(linter.ignores.len(), 1);
        let ignore = &linter.ignores[0];
        assert!(ignore.violation_names.contains(&Rule::BanDropColumn));
    }

    #[test]
    fn multiple_sql_comments_with_ignore_is_ok() {
        let sql = "
-- fooo bar
-- buzz
-- squawk-ignore prefer-robust-stmts, require-timeout-settings
create table x();

select 1;
";

        let parse = squawk_syntax::SourceFile::parse(sql);
        let mut linter = Linter::with_default_rules();
        find_ignores(&mut linter, &parse.syntax_node());

        assert_eq!(linter.ignores.len(), 1);
        let ignore = &linter.ignores[0];
        assert!(
            ignore.violation_names.contains(&Rule::PreferRobustStmts),
            "Make sure we picked up the ignore"
        );

        let errors = linter.lint(&parse, sql);

        assert_eq!(
            errors,
            vec![],
            "We shouldn't have any errors because we have the ignore setup"
        );
    }

    #[test]
    fn single_ignore_c_style_comment() {
        let sql = r#"
/* squawk-ignore ban-drop-column */
alter table t drop column c cascade;
        "#;
        let parse = squawk_syntax::SourceFile::parse(sql);

        let mut linter = Linter::from([]);

        find_ignores(&mut linter, &parse.syntax_node());

        assert_eq!(linter.ignores.len(), 1);
        let ignore = &linter.ignores[0];
        assert!(ignore.violation_names.contains(&Rule::BanDropColumn));
    }

    #[test]
    fn multi_ignore() {
        let sql = r#"
-- squawk-ignore ban-drop-column, renaming-column,ban-drop-database
alter table t drop column c cascade;
        "#;
        let parse = squawk_syntax::SourceFile::parse(sql);

        let mut linter = Linter::from([]);

        find_ignores(&mut linter, &parse.syntax_node());

        assert_eq!(linter.ignores.len(), 1);
        let ignore = &linter.ignores[0];
        assert!(ignore.violation_names.contains(&Rule::BanDropColumn));
        assert!(ignore.violation_names.contains(&Rule::RenamingColumn));
        assert!(ignore.violation_names.contains(&Rule::BanDropDatabase));
    }

    #[test]
    fn multi_ignore_c_style_comment() {
        let sql = r#"
/* squawk-ignore ban-drop-column, renaming-column,ban-drop-database */
alter table t drop column c cascade;
        "#;
        let parse = squawk_syntax::SourceFile::parse(sql);

        let mut linter = Linter::from([]);

        find_ignores(&mut linter, &parse.syntax_node());

        assert_eq!(linter.ignores.len(), 1);
        let ignore = &linter.ignores[0];
        assert!(ignore.violation_names.contains(&Rule::BanDropColumn));
        assert!(ignore.violation_names.contains(&Rule::RenamingColumn));
        assert!(ignore.violation_names.contains(&Rule::BanDropDatabase));
    }

    #[test]
    fn ignore_multiple_stmts() {
        let mut linter = Linter::with_default_rules();
        let sql = r#"
-- squawk-ignore ban-char-field,prefer-robust-stmts,require-timeout-settings
alter table t add column c char;

ALTER TABLE foo
-- squawk-ignore adding-field-with-default,prefer-robust-stmts,ban-alter-generated-expression
ADD COLUMN bar numeric GENERATED 
  ALWAYS AS (bar + baz) STORED;

-- squawk-ignore prefer-robust-stmts
create table users (
);
"#;

        let parse = squawk_syntax::SourceFile::parse(sql);
        let errors = linter.lint(&parse, sql);
        assert_eq!(errors.len(), 0);
    }

    #[test]
    fn starting_line_aka_zero() {
        let mut linter = Linter::with_default_rules();
        let sql = r#"alter table t add column c char;"#;

        let parse = squawk_syntax::SourceFile::parse(sql);
        let errors = linter.lint(&parse, sql);
        assert_debug_snapshot!(errors, @r#"
        [
            Violation {
                code: RequireLockTimeout,
                message: "missing `set lock_timeout` before potentially slow `access exclusive` lock operations",
                text_range: 0..32,
                note: Some(
                    "statement requires: `access exclusive` lock; blocking: reads, writes, schema changes",
                ),
                help: Some(
                    "configure a `lock_timeout` before this statement",
                ),
                fix: Some(
                    Fix {
                        title: "Add lock timeout",
                        edits: [
                            Edit {
                                text_range: 0..0,
                                text: Some(
                                    "set lock_timeout = '1s';\n",
                                ),
                            },
                        ],
                    },
                ),
            },
            Violation {
                code: RequireStatementTimeout,
                message: "missing `set statement_timeout` before potentially slow operations",
                text_range: 0..32,
                note: None,
                help: Some(
                    "configure a `statement_timeout` before this statement",
                ),
                fix: Some(
                    Fix {
                        title: "Add statement timeout",
                        edits: [
                            Edit {
                                text_range: 0..0,
                                text: Some(
                                    "set statement_timeout = '5s';\n",
                                ),
                            },
                        ],
                    },
                ),
            },
            Violation {
                code: PreferRobustStmts,
                message: "missing `if not exists`, the migration can't be rerun if it fails part way through",
                text_range: 14..31,
                note: None,
                help: None,
                fix: Some(
                    Fix {
                        title: "Insert `if not exists`",
                        edits: [
                            Edit {
                                text_range: 24..24,
                                text: Some(
                                    " if not exists",
                                ),
                            },
                        ],
                    },
                ),
            },
            Violation {
                code: BanCharField,
                message: "using `character` is likely a mistake and should almost always be replaced by `text` or `varchar`",
                text_range: 27..31,
                note: None,
                help: None,
                fix: Some(
                    Fix {
                        title: "Replace with `text`",
                        edits: [
                            Edit {
                                text_range: 27..31,
                                text: Some(
                                    "text",
                                ),
                            },
                        ],
                    },
                ),
            },
        ]
        "#);
    }

    #[test]
    fn ignore_timeout_settings_alias_covers_granular_rules() {
        let sql = r#"
-- squawk-ignore require-timeout-settings
alter table t add column c boolean;
        "#;
        let parse = squawk_syntax::SourceFile::parse(sql);

        let mut linter = Linter::from([Rule::RequireLockTimeout, Rule::RequireStatementTimeout]);
        let errors = linter.lint(&parse, sql);
        assert_eq!(errors, vec![]);
    }

    #[test]
    fn ignore_granular_timeout_rule() {
        let sql = r#"
-- squawk-ignore require-lock-timeout
alter table t add column c boolean;
        "#;
        let parse = squawk_syntax::SourceFile::parse(sql);

        let mut linter = Linter::from([Rule::RequireLockTimeout, Rule::RequireStatementTimeout]);
        let errors: Vec<_> = linter
            .lint(&parse, sql)
            .into_iter()
            .map(|x| x.code)
            .collect();
        assert_eq!(errors, vec![Rule::RequireStatementTimeout]);
    }

    #[test]
    fn regression_unknown_name() {
        let mut linter = Linter::with_default_rules();
        let sql = r#"
-- squawk-ignore prefer-robust-stmts, require-timeout-settings
create table test_table (
  -- squawk-ignore prefer-timestamp-tz
  created_at timestamp default current_timestamp,
  other_field text
);
        "#;

        let parse = squawk_syntax::SourceFile::parse(sql);
        let errors = linter.lint(&parse, sql);
        assert_debug_snapshot!(errors, @"[]");
        assert_eq!(errors.len(), 0);
    }

    #[test]
    fn file_single_rule() {
        let sql = r#"
-- squawk-ignore-file ban-drop-column
alter table t drop column c cascade;
        "#;
        let parse = squawk_syntax::SourceFile::parse(sql);

        let mut linter = Linter::from([]);
        find_ignores(&mut linter, &parse.syntax_node());

        assert_eq!(linter.ignores.len(), 1);
        let ignore = &linter.ignores[0];
        assert!(ignore.violation_names.contains(&Rule::BanDropColumn));
        assert!(matches!(ignore.kind, IgnoreKind::File));
    }

    #[test]
    fn file_ignore_with_all_rules() {
        let sql = r#"
-- squawk-ignore-file
alter table t drop column c cascade;
        "#;
        let parse = squawk_syntax::SourceFile::parse(sql);

        let mut linter = Linter::from([]);
        find_ignores(&mut linter, &parse.syntax_node());

        assert_eq!(linter.ignores.len(), 1);
        let ignore = &linter.ignores[0];
        assert!(matches!(ignore.kind, IgnoreKind::File));
        assert!(ignore.violation_names.is_empty());

        assert!(linter.lint(&parse, sql).is_empty());
    }

    #[test]
    fn file_ignore_with_multiple_rules() {
        let sql = r#"
-- squawk-ignore-file ban-drop-column, renaming-column
alter table t drop column c cascade;
        "#;
        let parse = squawk_syntax::SourceFile::parse(sql);

        let mut linter = Linter::from([]);
        find_ignores(&mut linter, &parse.syntax_node());

        assert_eq!(linter.ignores.len(), 1);
        let ignore = &linter.ignores[0];
        assert!(ignore.violation_names.contains(&Rule::BanDropColumn));
        assert!(ignore.violation_names.contains(&Rule::RenamingColumn));
        assert!(matches!(ignore.kind, IgnoreKind::File));
    }

    #[test]
    fn file_ignore_anywhere_works() {
        let sql = r#"
alter table t add column x int;
-- squawk-ignore-file ban-drop-column
alter table t drop column c cascade;
        "#;
        let parse = squawk_syntax::SourceFile::parse(sql);

        let mut linter = Linter::from([]);
        find_ignores(&mut linter, &parse.syntax_node());

        assert_eq!(linter.ignores.len(), 1);
        let ignore = &linter.ignores[0];
        assert!(ignore.violation_names.contains(&Rule::BanDropColumn));
        assert!(matches!(ignore.kind, IgnoreKind::File));
    }

    #[test]
    fn file_ignore_c_style_comment() {
        let sql = r#"
/* squawk-ignore-file ban-drop-column */
alter table t drop column c cascade;
        "#;
        let parse = squawk_syntax::SourceFile::parse(sql);

        let mut linter = Linter::from([]);
        find_ignores(&mut linter, &parse.syntax_node());

        assert_eq!(linter.ignores.len(), 1);
        let ignore = &linter.ignores[0];
        assert!(ignore.violation_names.contains(&Rule::BanDropColumn));
        assert!(matches!(ignore.kind, IgnoreKind::File));
    }

    #[test]
    fn file_level_only_ignores_specific_rules() {
        let mut linter = Linter::with_default_rules();
        let sql = r#"
-- squawk-ignore-file ban-drop-column
alter table t drop column c cascade;
alter table t2 drop column c2 cascade;
        "#;

        let parse = squawk_syntax::SourceFile::parse(sql);
        let errors: Vec<_> = linter
            .lint(&parse, sql)
            .into_iter()
            .map(|x| x.code)
            .collect();

        assert_debug_snapshot!(errors, @"
        [
            RequireLockTimeout,
            RequireStatementTimeout,
            PreferRobustStmts,
            PreferRobustStmts,
        ]
        ");
    }

    #[test]
    fn file_ignore_at_end_of_file_is_fine() {
        let mut linter = Linter::with_default_rules();
        let sql = r#"
alter table t drop column c cascade;
alter table t2 drop column c2 cascade;
-- squawk-ignore-file ban-drop-column
        "#;

        let parse = squawk_syntax::SourceFile::parse(sql);
        let errors: Vec<_> = linter
            .lint(&parse, sql)
            .into_iter()
            .map(|x| x.code)
            .collect();

        assert_debug_snapshot!(errors, @"
        [
            RequireLockTimeout,
            RequireStatementTimeout,
            PreferRobustStmts,
            PreferRobustStmts,
        ]
        ");
    }

    #[test]
    fn file_ignore_with_invalid_rules() {
        let mut linter = Linter::with_default_rules();
        let sql = r#"
-- squawk-ignore-file ban-ban-ban-drop-column ignore-something hmm
alter table t drop column c cascade;
alter table t2 drop column c2 cascade;
        "#;

        let parse = squawk_syntax::SourceFile::parse(sql);
        let errors = linter.lint(&parse, sql);
        let errors: Vec<_> = errors.iter().map(|x| (&x.code, &x.message)).collect();

        assert_debug_snapshot!(errors, @r#"
        [
            (
                UnusedIgnore,
                "unknown name `ban-ban-ban-drop-column ignore-something hmm`",
            ),
            (
                RequireLockTimeout,
                "missing `set lock_timeout` before potentially slow `access exclusive` lock operations",
            ),
            (
                RequireStatementTimeout,
                "missing `set statement_timeout` before potentially slow operations",
            ),
            (
                BanDropColumn,
                "dropping a column may break existing clients",
            ),
            (
                PreferRobustStmts,
                "missing `if exists`, the migration can't be rerun if it fails part way through",
            ),
            (
                BanDropColumn,
                "dropping a column may break existing clients",
            ),
            (
                PreferRobustStmts,
                "missing `if exists`, the migration can't be rerun if it fails part way through",
            ),
        ]
        "#);
    }

    #[test]
    fn file_ignore_with_trailing_comment() {
        let mut linter = Linter::with_default_rules();
        let sql = r#"
-- squawk-ignore-file ban-drop-column -- some comment here
alter table t drop column c cascade;
alter table t2 drop column c2 cascade;
        "#;

        let parse = squawk_syntax::SourceFile::parse(sql);
        let errors: Vec<_> = linter
            .lint(&parse, sql)
            .into_iter()
            .map(|x| x.code)
            .collect();

        assert_debug_snapshot!(errors, @"
        [
            RequireLockTimeout,
            RequireStatementTimeout,
            PreferRobustStmts,
            PreferRobustStmts,
        ]
        ");
    }

    #[test]
    fn line_ignore_with_trailing_comment() {
        let mut linter = Linter::with_default_rules();
        let sql = r#"
-- squawk-ignore ban-drop-column,prefer-robust-stmts -- drop is intentional
alter table t drop column c cascade;
        "#;

        let parse = squawk_syntax::SourceFile::parse(sql);
        let errors: Vec<_> = linter
            .lint(&parse, sql)
            .into_iter()
            .map(|x| x.code)
            .collect();

        assert_debug_snapshot!(errors, @"
        [
            RequireLockTimeout,
            RequireStatementTimeout,
        ]
        ");
    }

    #[test]
    fn disable_assume_in_transaction() {
        use super::has_disable_assume_in_transaction;
        let sql = "-- squawk-disable-assume-in-transaction\nSELECT 1;";
        let parse = squawk_syntax::SourceFile::parse(sql);
        assert!(has_disable_assume_in_transaction(&parse.syntax_node()));
    }

    #[test]
    fn disable_assume_in_transaction_c_style_comment() {
        use super::has_disable_assume_in_transaction;
        let sql = "/* squawk-disable-assume-in-transaction */\nSELECT 1;";
        let parse = squawk_syntax::SourceFile::parse(sql);
        assert!(has_disable_assume_in_transaction(&parse.syntax_node()));
    }

    #[test]
    fn disable_assume_in_transaction_with_trailing_comment() {
        use super::has_disable_assume_in_transaction;
        let sql = "-- squawk-disable-assume-in-transaction -- not in a transaction\nSELECT 1;";
        let parse = squawk_syntax::SourceFile::parse(sql);
        assert!(has_disable_assume_in_transaction(&parse.syntax_node()));
    }

    #[test]
    fn transaction_override_none_when_absent() {
        use super::has_disable_assume_in_transaction;
        let sql = "SELECT 1;";
        let parse = squawk_syntax::SourceFile::parse(sql);
        assert!(!has_disable_assume_in_transaction(&parse.syntax_node()));
    }

    fn lint_line_ignore(line_ending: &str) -> Vec<Rule> {
        let sql = [
            "-- squawk-ignore ban-drop-column",
            "alter table t drop column c cascade;",
            "alter table u drop column d cascade;",
            "",
        ]
        .join(line_ending);

        let parse = squawk_syntax::SourceFile::parse(&sql);
        let mut linter = Linter::from([Rule::BanDropColumn]);
        linter
            .lint(&parse, &sql)
            .into_iter()
            .map(|x| x.code)
            .collect()
    }

    #[test]
    fn line_ignore_with_lf_line_endings() {
        assert_debug_snapshot!(lint_line_ignore("\n"), @"
        [
            BanDropColumn,
        ]
        ");
    }

    #[test]
    fn line_ignore_with_crlf_line_endings() {
        assert_debug_snapshot!(lint_line_ignore("\r\n"), @"
        [
            BanDropColumn,
        ]
        ");
    }

    #[test]
    fn line_ignore_with_cr_line_endings() {
        assert_debug_snapshot!(lint_line_ignore("\r"), @"
        [
            BanDropColumn,
        ]
        ");
    }

    #[test]
    fn ignore_empty_segment_preserves_utf8_range() {
        let sql = r#"
-- squawk-ignore,é
select 1;
"#;
        assert_snapshot!(lint_errors(sql, Rule::UnusedIgnore), @"
        warning[unused-ignore]: unknown name `é`
          ╭▸ 
        2 │ -- squawk-ignore,é
          ╰╴                 ━
        "
        );
    }

    #[test]
    fn ignore_multiple_empty_segments_preserve_range() {
        let sql = r#"
-- squawk-ignore,,,é
select 1;
"#;
        assert_snapshot!(lint_errors(sql, Rule::UnusedIgnore), @"
        warning[unused-ignore]: unknown name `é`
          ╭▸ 
        2 │ -- squawk-ignore,,,é
          ╰╴                   ━
        "
        );
    }

    #[test]
    fn line_ignore_bare_ignores_all_rules() {
        let sql = "
-- squawk-ignore
alter table t drop column c;
";
        let parse = squawk_syntax::SourceFile::parse(sql);
        let mut linter = Linter::with_default_rules();
        assert_eq!(linter.lint(&parse, sql), vec![]);
    }

    #[test]
    fn multiple_line_ignores_on_same_line_merge() {
        let sql = "
/* squawk-ignore ban-drop-column */ /* squawk-ignore prefer-robust-stmts */ alter table t drop column c;
";
        let parse = squawk_syntax::SourceFile::parse(sql);
        let mut linter = Linter::from([Rule::BanDropColumn, Rule::PreferRobustStmts]);
        assert_eq!(linter.lint(&parse, sql), vec![]);
    }

    #[test]
    fn whitespace_only_comma_segment_is_ignored() {
        let sql = "
-- squawk-ignore , ban-drop-column
alter table t drop column c;
";
        let parse = squawk_syntax::SourceFile::parse(sql);
        let mut linter = Linter::from([Rule::BanDropColumn, Rule::UnusedIgnore]);
        assert_eq!(linter.lint(&parse, sql), vec![]);
    }

    #[test]
    fn non_directive_prefix_is_not_an_ignore() {
        let sql = "
-- squawk-ignore-next-line
-- squawk-ignored
-- squawk-ignore-file-extra
select 1;
";
        let parse = squawk_syntax::SourceFile::parse(sql);
        let mut linter = Linter::from([Rule::UnusedIgnore]);
        assert_eq!(linter.lint(&parse, sql), vec![]);
    }
}
