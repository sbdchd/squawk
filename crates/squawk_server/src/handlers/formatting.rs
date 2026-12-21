use anyhow::Result;
use gen_lsp_types::{DocumentFormattingParams, TextEdit};
use squawk_ide::db::{line_index, original_file, parse};
use squawk_line_index::find_newline;
use squawk_rowan::{TextRange, TextSize};

use crate::global_state::Snapshot;
use crate::lsp_utils;

pub(crate) fn handle_formatting(
    snapshot: &Snapshot,
    params: &DocumentFormattingParams,
) -> Result<Option<Vec<TextEdit>>> {
    let db = snapshot.db();
    let Some(file) = snapshot.file(&params.text_document.uri) else {
        return Ok(None);
    };
    let content = original_file(db, file).content(db);
    let line_ending = find_newline(content)
        .map(|(_, ending)| ending)
        .unwrap_or_default();
    let parse = parse(db, file);
    if !parse.errors().is_empty() {
        return Ok(Some(Vec::new()));
    }
    let mut options = squawk_fmt::FormatOptions::default();
    if let Ok(indent) = usize::try_from(params.options.tab_size)
        && indent > 0
    {
        options.indent = indent;
    }
    let formatted = squawk_fmt::fmt(&parse.tree(), line_ending, options)?;

    if formatted == content.as_ref() {
        return Ok(Some(Vec::new()));
    }

    let range = TextRange::new(TextSize::default(), TextSize::try_from(content.len())?);
    let range = lsp_utils::range(line_index(db, file), range);

    Ok(Some(vec![TextEdit {
        range,
        new_text: formatted,
    }]))
}

#[cfg(test)]
mod tests {
    use gen_lsp_types::{DocumentFormattingParams, TextEdit};
    use serde_json::json;
    use url::Url;

    use super::handle_formatting;
    use crate::global_state::GlobalState;

    fn format(sql: &str, tab_size: u32) -> Vec<TextEdit> {
        let (sender, _receiver) = crossbeam_channel::unbounded();
        let mut state = GlobalState::new(sender);
        let uri = Url::parse("file:///test.sql").unwrap();
        state.set(uri, sql.to_string());
        let params: DocumentFormattingParams = serde_json::from_value(json!({
            "textDocument": { "uri": "file:///test.sql" },
            "options": { "tabSize": tab_size, "insertSpaces": true }
        }))
        .unwrap();
        handle_formatting(&state.snapshot(), &params)
            .unwrap()
            .unwrap()
    }

    #[test]
    fn uses_requested_indentation() {
        let sql = "create table t (\n  id int,\n  name text\n);\n";
        for tab_size in [1, 4, 8] {
            let edits = format(sql, tab_size);
            let indent = " ".repeat(usize::try_from(tab_size).unwrap());
            let expected = format!("create table t (\n{indent}id int,\n{indent}name text\n);\n");
            assert_eq!(edits.len(), 1);
            assert_eq!(edits[0].new_text, expected);
        }
    }

    #[test]
    fn zero_tab_size_uses_default_indentation() {
        let edits = format("create table t(id int, name text);", 0);
        assert_eq!(edits.len(), 1);
        assert_eq!(
            edits[0].new_text,
            "create table t (\n  id int,\n  name text\n);"
        );
    }

    #[test]
    fn already_formatted_with_requested_indentation() {
        let sql = "create table t (\n    id int,\n    name text\n);\n";
        assert!(format(sql, 4).is_empty());
    }

    #[test]
    fn preserves_crlf_with_requested_indentation() {
        let edits = format("create table t(id int,\r\nname text);\r\n", 4);
        assert_eq!(edits.len(), 1);
        assert_eq!(
            edits[0].new_text,
            "create table t (\r\n    id int,\r\n    name text\r\n);\r\n"
        );
    }
}
