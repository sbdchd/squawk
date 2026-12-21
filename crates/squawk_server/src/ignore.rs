use squawk_diagnostics::Edit;
use squawk_lexer::BOM;
use squawk_line_index::{LineEnding, LineIndex, TextSize};
use squawk_linter::{
    Rule, Violation,
    ignore::{IGNORE_FILE_TEXT, IGNORE_LINE_TEXT, IgnoreKind, ignore_rule_info},
};
use squawk_syntax::{Parse, SourceFile, SyntaxKind, ast::AstNode};

const UNSUPPORTED_RULES: &[Rule] = &[Rule::UnusedIgnore];

pub(crate) fn ignore_line_edit(
    violation: &Violation,
    line_index: &LineIndex,
    parse: &Parse<SourceFile>,
    line_ending: LineEnding,
) -> Option<Edit> {
    if UNSUPPORTED_RULES.contains(&violation.code) {
        return None;
    }
    let tree = parse.tree();
    let rule_name = violation.code.to_string();

    let violation_line = line_index.line_col(violation.text_range.start());
    if let Some(previous_line) = violation_line.line.checked_sub(1)
        && let Some(previous_line_range) = line_index.line(previous_line)
        && let Some(previous_line_token) = tree
            .syntax()
            .token_at_offset(previous_line_range.start())
            .right_biased()
        && previous_line_token.kind() == SyntaxKind::COMMENT
        && let Some((_, ignore_comment_range, IgnoreKind::Line)) =
            ignore_rule_info(&previous_line_token)
    {
        return Some(Edit::insert(
            format!(" {rule_name},"),
            ignore_comment_range.start(),
        ));
    }

    let line_start = if violation_line.line == 0 {
        start_after_bom(&tree)
    } else {
        line_index.line(violation_line.line)?.start()
    };
    // TODO: we need to handle indenting correctly
    Some(Edit::insert(
        format!("-- {IGNORE_LINE_TEXT} {rule_name}{}", line_ending.as_str()),
        line_start,
    ))
}

pub(crate) fn ignore_file_edit(
    violation: &Violation,
    _line_index: &LineIndex,
    parse: &Parse<SourceFile>,
    line_ending: LineEnding,
) -> Option<Edit> {
    if UNSUPPORTED_RULES.contains(&violation.code) {
        return None;
    }
    let rule_name = violation.code.to_string();
    Some(Edit::insert(
        format!("-- {IGNORE_FILE_TEXT} {rule_name}{}", line_ending.as_str()),
        start_after_bom(&parse.tree()),
    ))
}

fn start_after_bom(tree: &SourceFile) -> TextSize {
    match tree.syntax().first_token() {
        Some(token) if token.text() == BOM => token.text_range().end(),
        _ => TextSize::new(0),
    }
}

#[cfg(test)]
mod test {
    use squawk_ide::db::Database;

    use crate::{diagnostic::AssociatedDiagnosticData, lint::lint};
    use insta::assert_snapshot;

    #[test]
    fn ignore_line() {
        let sql = "
create table a (
  a int
);

-- an existing comment that shouldn't get in the way of us adding a new ignore
create table b (
  b int
);

-- squawk-ignore prefer-text-field
create table c (
  b int
);
";
        assert_snapshot!(apply_text_edits(sql, ignore_line_edits(sql)), @r"
        -- squawk-ignore prefer-robust-stmts
        create table a (
        -- squawk-ignore prefer-bigint-over-int
          a int
        );

        -- an existing comment that shouldn't get in the way of us adding a new ignore
        -- squawk-ignore prefer-robust-stmts
        create table b (
        -- squawk-ignore prefer-bigint-over-int
          b int
        );

        -- squawk-ignore prefer-robust-stmts, prefer-text-field
        create table c (
        -- squawk-ignore prefer-bigint-over-int
          b int
        );
        ");
    }

    #[test]
    fn ignore_line_on_first_line() {
        let sql = "create table a (a text);\n";
        assert_snapshot!(apply_text_edits(sql, ignore_line_edits(sql)), @"
        -- squawk-ignore prefer-robust-stmts
        create table a (a text);
        ");

        let sql = "\u{feff}create table a (a text);\n";
        assert_eq!(
            apply_text_edits(sql, ignore_line_edits(sql)),
            "\u{feff}-- squawk-ignore prefer-robust-stmts\ncreate table a (a text);\n"
        );
    }

    #[test]
    fn ignore_line_after_ignore_file_comment() {
        let sql = "-- squawk-ignore-file prefer-bigint-over-int\ncreate table a (a text);\n";
        assert_snapshot!(apply_text_edits(sql, ignore_line_edits(sql)), @"
        -- squawk-ignore-file prefer-bigint-over-int
        -- squawk-ignore prefer-robust-stmts
        create table a (a text);
        ");
    }

    fn ignore_line_edits(sql: &str) -> Vec<gen_lsp_types::TextEdit> {
        lint_sql(sql)
            .into_iter()
            .filter_map(|x| {
                let data = x.data?;
                let associated_data: AssociatedDiagnosticData =
                    serde_json::from_value(data).unwrap();
                associated_data.ignore_line_edit
            })
            .collect()
    }

    #[test]
    fn ignore_file() {
        let sql = "
-- some existing comment
create table a (
  a int
);

create table b (
  b int
);

create table c (
  b int
);
";
        let ignore_line_edits = lint_sql(sql)
            .into_iter()
            .filter_map(|x| {
                let data = x.data?;
                let associated_data: AssociatedDiagnosticData =
                    serde_json::from_value(data).unwrap();
                associated_data.ignore_file_edit
            })
            .collect::<Vec<_>>();
        assert_snapshot!(apply_text_edits(sql, ignore_line_edits), @r"
        -- squawk-ignore-file prefer-bigint-over-int
        -- squawk-ignore-file prefer-robust-stmts
        -- squawk-ignore-file prefer-bigint-over-int
        -- squawk-ignore-file prefer-robust-stmts
        -- squawk-ignore-file prefer-bigint-over-int
        -- squawk-ignore-file prefer-robust-stmts

        -- some existing comment
        create table a (
          a int
        );

        create table b (
          b int
        );

        create table c (
          b int
        );
        ");
    }

    #[test]
    fn ignore_file_after_bom() {
        let sql = "\u{feff}create table a (a int);\n";
        let edits = lint_sql(sql)
            .into_iter()
            .filter_map(|x| {
                let data = x.data?;
                let associated_data: AssociatedDiagnosticData =
                    serde_json::from_value(data).unwrap();
                associated_data.ignore_file_edit
            })
            .take(1)
            .collect::<Vec<_>>();
        assert_eq!(
            apply_text_edits(sql, edits),
            "\u{feff}-- squawk-ignore-file prefer-robust-stmts\ncreate table a (a int);\n"
        );
    }

    fn apply_text_edits(sql: &str, mut edits: Vec<gen_lsp_types::TextEdit>) -> String {
        use squawk_line_index::LineIndex;

        edits.sort_by(|a, b| {
            b.range
                .start
                .line
                .cmp(&a.range.start.line)
                .then_with(|| b.range.start.character.cmp(&a.range.start.character))
        });

        let line_index = LineIndex::new(sql);
        let mut result = sql.to_string();

        for edit in edits {
            let range = crate::lsp_utils::text_range(&line_index, edit.range).unwrap();
            result.replace_range(std::ops::Range::<usize>::from(range), &edit.new_text);
        }

        result
    }

    fn lint_sql(sql: &str) -> Vec<gen_lsp_types::Diagnostic> {
        let mut db = Database::default();
        let file = db.add_file(sql.into());
        lint(&db, file.into())
    }

    fn ignore_line_edits_with_line_ending(line_ending: &str) -> String {
        use squawk_line_index::{LineIndex, find_newline};
        use squawk_linter::Linter;
        use squawk_syntax::SourceFile;

        let sql = [
            "create table a (",
            "  a int",
            ");",
            "",
            "-- squawk-ignore prefer-text-field",
            "create table b (",
            "  b text",
            ");",
            "",
        ]
        .join(line_ending);

        let parse = SourceFile::parse(&sql);
        let line_index = LineIndex::new(&sql);
        let detected = find_newline(&sql)
            .map(|(_, ending)| ending)
            .unwrap_or_default();
        let mut edits = Linter::with_default_rules()
            .lint(&parse, &sql)
            .iter()
            .filter_map(|v| super::ignore_line_edit(v, &line_index, &parse, detected))
            .collect::<Vec<_>>();

        edits.sort_by_key(|e| std::cmp::Reverse(e.text_range.start()));

        let mut result = sql;
        for edit in edits {
            let start: usize = edit.text_range.start().into();
            let end: usize = edit.text_range.end().into();
            result.replace_range(start..end, &edit.text.unwrap_or_default());
        }
        result.replace('\r', "<CR>")
    }

    #[test]
    fn ignore_line_with_lf_line_endings() {
        assert_snapshot!(ignore_line_edits_with_line_ending("\n"), @"
        -- squawk-ignore prefer-robust-stmts
        create table a (
        -- squawk-ignore prefer-bigint-over-int
          a int
        );

        -- squawk-ignore prefer-robust-stmts, prefer-text-field
        create table b (
          b text
        );
        ");
    }

    #[test]
    fn ignore_line_with_crlf_line_endings() {
        assert_snapshot!(ignore_line_edits_with_line_ending("\r\n"), @"
        -- squawk-ignore prefer-robust-stmts<CR>
        create table a (<CR>
        -- squawk-ignore prefer-bigint-over-int<CR>
          a int<CR>
        );<CR>
        <CR>
        -- squawk-ignore prefer-robust-stmts, prefer-text-field<CR>
        create table b (<CR>
          b text<CR>
        );<CR>
        ");
    }

    #[test]
    fn ignore_line_with_cr_line_endings() {
        assert_snapshot!(ignore_line_edits_with_line_ending("\r"), @"-- squawk-ignore prefer-robust-stmts<CR>create table a (<CR>-- squawk-ignore prefer-bigint-over-int<CR>  a int<CR>);<CR><CR>-- squawk-ignore prefer-robust-stmts, prefer-text-field<CR>create table b (<CR>  b text<CR>);<CR>");
    }
}
