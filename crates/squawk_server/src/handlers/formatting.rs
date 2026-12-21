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
    let formatted = squawk_fmt::fmt(
        &parse.tree(),
        line_ending,
        squawk_fmt::FormatOptions::default(),
    )?;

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
