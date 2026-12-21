use std::ops::Range;

use rustc_hash::FxHashMap;

use gen_lsp_types::{
    CodeAction, CodeActionKind, FoldingRange, FoldingRangeKind as LspFoldingRangeKind, Location,
    SemanticToken, TextDocumentContentChangeEvent, WorkspaceEdit,
};
use log::warn;
use squawk_ide::code_actions::ActionKind;
use squawk_ide::db::{Db, line_index, original_file};
use squawk_ide::folding_ranges::{Fold, FoldKind};
use squawk_ide::semantic_tokens::{SemanticTokenModifier, SemanticTokenType};
use squawk_line_index::{LineIndex, TextRange, TextSize, WideEncoding, WideLineCol, find_newline};
use squawk_sema::file::FileId;
use squawk_sema::file::InFile;
use url::Url;

use crate::global_state::Snapshot;
use crate::semantic_tokens;

pub(crate) fn text_range(index: &LineIndex, range: gen_lsp_types::Range) -> Option<TextRange> {
    let start = text_size(index, range.start)?;
    let end = text_size(index, range.end)?;
    if end >= start {
        Some(TextRange::new(start, end))
    } else {
        warn!(
            "Invalid range: start {} > end {}",
            u32::from(start),
            u32::from(end)
        );
        None
    }
}

fn text_size(index: &LineIndex, position: gen_lsp_types::Position) -> Option<TextSize> {
    let line_range = index.line(position.line)?;
    let col = match index.to_utf8(
        WideEncoding::Utf16,
        WideLineCol {
            line: position.line,
            col: position.character,
        },
    ) {
        Some(line_col) => TextSize::from(line_col.col),
        None => line_range.len(),
    };
    let clamped_len = col.min(line_range.len());

    if clamped_len < col {
        warn!(
            "Position line {}, col {} exceeds line length {}, clamping it",
            position.line,
            position.character,
            u32::from(line_range.len())
        );
    }

    let offset = line_range.start() + clamped_len;
    if index.try_line_col(offset).is_none() {
        warn!(
            "Position line {}, col {} falls inside a multi-byte character",
            position.line, position.character
        );
        return None;
    }

    Some(offset)
}

pub(crate) fn offset(
    db: &dyn Db,
    file: FileId,
    position: gen_lsp_types::Position,
) -> Option<InFile<TextSize>> {
    let line_index = line_index(db, file);
    let offset = text_size(line_index, position)?;
    Some(InFile::new(file, offset))
}

pub(crate) fn code_action(
    line_index: &LineIndex,
    uri: Url,
    action: squawk_ide::code_actions::CodeAction,
) -> gen_lsp_types::CodeAction {
    let kind = match action.kind {
        ActionKind::QuickFix => CodeActionKind::QuickFix,
        ActionKind::RefactorRewrite => CodeActionKind::RefactorRewrite,
    };

    CodeAction {
        title: action.title,
        kind: Some(kind),
        edit: Some(WorkspaceEdit {
            changes: Some({
                let mut changes = FxHashMap::default();
                let edits = action
                    .edits
                    .into_iter()
                    .map(|edit| gen_lsp_types::TextEdit {
                        range: range(line_index, edit.text_range),
                        new_text: edit.text.unwrap_or_default().into_owned(),
                    })
                    .collect();
                changes.insert(uri, edits);
                changes.into_iter().collect()
            }),
            ..Default::default()
        }),
        is_preferred: Some(true),
        ..Default::default()
    }
}

pub(crate) fn completion_item(
    item: squawk_ide::completion::CompletionItem,
) -> gen_lsp_types::CompletionItem {
    use squawk_ide::completion::{CompletionInsertTextFormat, CompletionItemKind};

    let kind = match item.kind {
        CompletionItemKind::Schema => gen_lsp_types::CompletionItemKind::Module,
        CompletionItemKind::Keyword => gen_lsp_types::CompletionItemKind::Keyword,
        CompletionItemKind::Table => gen_lsp_types::CompletionItemKind::Struct,
        CompletionItemKind::Column => gen_lsp_types::CompletionItemKind::Field,
        CompletionItemKind::Function => gen_lsp_types::CompletionItemKind::Function,
        CompletionItemKind::Type => gen_lsp_types::CompletionItemKind::Class,
        CompletionItemKind::Snippet => gen_lsp_types::CompletionItemKind::Snippet,
        CompletionItemKind::Operator => gen_lsp_types::CompletionItemKind::Operator,
    };

    let sort_text = Some(item.sort_text());

    let insert_text_format = item.insert_text_format.map(|x| match x {
        CompletionInsertTextFormat::PlainText => gen_lsp_types::InsertTextFormat::PlainText,
        CompletionInsertTextFormat::Snippet => gen_lsp_types::InsertTextFormat::Snippet,
    });

    let command = if item.trigger_completion_after_insert {
        Some(gen_lsp_types::Command {
            title: "Trigger Completion".to_owned(),
            tooltip: None,
            command: "editor.action.triggerSuggest".to_owned(),
            arguments: None,
        })
    } else {
        None
    };

    let label_details = item
        .detail
        .map(|detail| gen_lsp_types::CompletionItemLabelDetails {
            detail: None,
            // Use description instead of detail so VSCode puts it to the right
            // of the item's name instead of smushing them together.
            description: Some(detail),
        });

    gen_lsp_types::CompletionItem {
        label: item.label,
        kind: Some(kind),
        // We use label_details instead of detail so that VSCode shows the type
        // info / function signature when the completion list is open, instead
        // of waiting until you select the given field.
        detail: None,
        label_details,
        insert_text: item.insert_text,
        insert_text_format,
        sort_text,
        command,
        ..Default::default()
    }
}

pub(crate) fn try_position(
    line_index: &LineIndex,
    offset: TextSize,
) -> Option<gen_lsp_types::Position> {
    let line_col = line_index.try_line_col(offset)?;
    let wide = line_index.to_wide(WideEncoding::Utf16, line_col)?;
    Some(gen_lsp_types::Position::new(wide.line, wide.col))
}

pub(crate) fn position(line_index: &LineIndex, offset: TextSize) -> gen_lsp_types::Position {
    try_position(line_index, offset).expect("invalid offset")
}

pub(crate) fn range(line_index: &LineIndex, range: TextRange) -> gen_lsp_types::Range {
    gen_lsp_types::Range::new(
        position(line_index, range.start()),
        position(line_index, range.end()),
    )
}

pub(crate) fn folding_range(line_index: &LineIndex, fold: &Fold) -> FoldingRange {
    let start = position(line_index, fold.range.start());
    let end = position(line_index, fold.range.end());
    let kind = match fold.kind {
        FoldKind::Comment => Some(LspFoldingRangeKind::Comment),
        _ => Some(LspFoldingRangeKind::Region),
    };
    FoldingRange {
        start_line: start.line,
        start_character: Some(start.character),
        end_line: end.line,
        end_character: Some(end.character),
        kind,
        collapsed_text: None,
    }
}

// based on rust-analyzer's
// see: https://github.com/rust-lang/rust-analyzer/blob/3816d0ae53c19fe75532a8b41d8c546d94246b53/crates/rust-analyzer/src/lsp/utils.rs#L168C1-L168C1
pub(crate) fn apply_incremental_changes(
    content: &str,
    mut content_changes: Vec<TextDocumentContentChangeEvent>,
) -> String {
    // If at least one of the changes is a full document change, use the last
    // of them as the starting point and ignore all previous changes.
    let (mut text, content_changes) = match content_changes.iter().rposition(|change| {
        matches!(
            change,
            TextDocumentContentChangeEvent::TextDocumentContentChangeWholeDocument(_)
        )
    }) {
        Some(idx) => {
            let tail = content_changes.split_off(idx + 1);
            let TextDocumentContentChangeEvent::TextDocumentContentChangeWholeDocument(whole) =
                content_changes.pop().expect("idx is a valid index")
            else {
                unreachable!("checked above via rposition")
            };
            (whole.text, tail)
        }
        None => (content.to_owned(), content_changes),
    };

    if content_changes.is_empty() {
        return text;
    }

    let mut line_index = LineIndex::new(&text);

    // The changes we got must be applied sequentially, but can cross lines so we
    // have to keep our line index updated.
    // Some clients (e.g. Code) sort the ranges in reverse. As an optimization, we
    // remember the last valid line in the index and only rebuild it if needed.
    let mut index_valid = !0u32;
    for change in content_changes {
        // The whole-document case can't happen as we have handled it above already
        let TextDocumentContentChangeEvent::TextDocumentContentChangePartial(partial) = change
        else {
            continue;
        };
        let range = partial.range;
        if index_valid <= range.end.line {
            line_index = LineIndex::new(&text);
        }
        index_valid = range.start.line;
        if let Some(range) = text_range(&line_index, range) {
            text.replace_range(Range::<usize>::from(range), &partial.text);
        }
    }

    text
}

pub(crate) fn to_location(
    snapshot: &Snapshot,
    loc: squawk_sema::file::InFile<squawk_rowan::TextRange>,
) -> Option<Location> {
    let db = snapshot.db();
    let file = original_file(db, loc.file_id);
    let uri = snapshot.uri(file)?;

    let line_index = line_index(db, loc.file_id);
    let range = range(line_index, loc.value);
    Some(Location { uri, range })
}

pub(crate) fn to_semantic_tokens(
    text: &str,
    line_index: &LineIndex,
    semantic_tokens: &[squawk_ide::semantic_tokens::SemanticToken],
) -> Vec<gen_lsp_types::SemanticToken> {
    let mut encoder = Encoder {
        tokens: Vec::with_capacity(semantic_tokens.len()),
        prev_line: 0,
        prev_start: 0,
    };

    // Duplicated in squawk-wasm, fyi
    for token in semantic_tokens {
        // Taken from rust-analyzer, this solves the case where we have a multi
        // line semantic token which isn't supported by the LSP spec.
        // see: https://github.com/rust-lang/rust-analyzer/blob/2efc80078029894eec0699f62ec8d5c1a56af763/crates/rust-analyzer/src/lsp/to_proto.rs#L781C28-L781C28
        for mut text_range in line_index.lines(token.range) {
            if let Some((index, _)) = find_newline(&text[text_range]) {
                text_range = TextRange::at(text_range.start(), TextSize::try_from(index).unwrap());
            }
            if text_range.is_empty() {
                continue;
            }
            let lsp_range = range(line_index, text_range);
            let len = lsp_range.end.character - lsp_range.start.character;
            encoder.push_token_at(lsp_range.start, len, token.token_type, token.modifiers);
        }
    }

    encoder.tokens
}

// Taken from Ty
// see: https://github.com/charliermarsh/ruff/blob/5011b253c1aca2a1906762cf45414d0fda1a088a/crates/ty_server/src/server/api/semantic_tokens.rs#L23C25-L23C25
struct Encoder {
    tokens: Vec<SemanticToken>,
    prev_line: u32,
    prev_start: u32,
}

impl Encoder {
    fn push_token_at(
        &mut self,
        start: gen_lsp_types::Position,
        length: u32,
        ty: SemanticTokenType,
        _modifiers: Option<SemanticTokenModifier>,
    ) {
        // LSP semantic tokens are encoded as deltas
        let delta_line = start.line - self.prev_line;
        let delta_start = if delta_line == 0 {
            start.character - self.prev_start
        } else {
            start.character
        };

        let token_type = to_token_type(ty);

        let token_index = semantic_tokens::type_index(&token_type);

        self.tokens.push(SemanticToken {
            delta_line,
            delta_start,
            length,
            token_type: token_index,
            // TODO: once we get modifiers going, we'll need to update this
            token_modifiers_bitset: 0,
        });

        self.prev_line = start.line;
        self.prev_start = start.character;
    }
}

fn to_token_type(ty: SemanticTokenType) -> gen_lsp_types::SemanticTokenTypes {
    match ty {
        SemanticTokenType::Keyword => gen_lsp_types::SemanticTokenTypes::Keyword,
        SemanticTokenType::String => gen_lsp_types::SemanticTokenTypes::String,
        SemanticTokenType::Bool => gen_lsp_types::SemanticTokenTypes::Keyword,
        SemanticTokenType::Number => gen_lsp_types::SemanticTokenTypes::Number,
        SemanticTokenType::Function => gen_lsp_types::SemanticTokenTypes::Function,
        SemanticTokenType::Operator => gen_lsp_types::SemanticTokenTypes::Operator,
        SemanticTokenType::Punctuation => semantic_tokens::PUNCTUATION,
        SemanticTokenType::Name => gen_lsp_types::SemanticTokenTypes::Variable,
        SemanticTokenType::NameRef => gen_lsp_types::SemanticTokenTypes::Variable,
        SemanticTokenType::Comment => gen_lsp_types::SemanticTokenTypes::Comment,
        SemanticTokenType::Type => gen_lsp_types::SemanticTokenTypes::Type,
        SemanticTokenType::PositionalParam | SemanticTokenType::Parameter => {
            gen_lsp_types::SemanticTokenTypes::Parameter
        }
        SemanticTokenType::Column
        | SemanticTokenType::Window
        | SemanticTokenType::JsonPath
        | SemanticTokenType::Index
        | SemanticTokenType::Constraint
        | SemanticTokenType::Trigger
        | SemanticTokenType::Rule
        | SemanticTokenType::Role
        | SemanticTokenType::Policy
        | SemanticTokenType::AccessMethod
        | SemanticTokenType::EventTrigger
        | SemanticTokenType::Language
        | SemanticTokenType::ForeignDataWrapper
        | SemanticTokenType::Server
        | SemanticTokenType::Conversion
        | SemanticTokenType::OperatorFamily
        | SemanticTokenType::OperatorClass
        | SemanticTokenType::Statistics
        | SemanticTokenType::TextSearch
        | SemanticTokenType::Publication
        | SemanticTokenType::Subscription
        | SemanticTokenType::Collation
        | SemanticTokenType::Tablespace
        | SemanticTokenType::Database
        | SemanticTokenType::Extension
        | SemanticTokenType::Savepoint
        | SemanticTokenType::Cursor
        | SemanticTokenType::PreparedTransaction
        | SemanticTokenType::PreparedStatement
        | SemanticTokenType::Channel
        | SemanticTokenType::EnumMember => gen_lsp_types::SemanticTokenTypes::Variable,
        SemanticTokenType::PropertyGraph | SemanticTokenType::Table => {
            gen_lsp_types::SemanticTokenTypes::Struct
        }
        SemanticTokenType::Schema => gen_lsp_types::SemanticTokenTypes::Namespace,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gen_lsp_types::{
        Position, Range, TextDocumentContentChangePartial, TextDocumentContentChangeWholeDocument,
    };
    use insta::assert_snapshot;

    fn partial_change(range: Range, text: &str) -> TextDocumentContentChangeEvent {
        TextDocumentContentChangeEvent::TextDocumentContentChangePartial(
            TextDocumentContentChangePartial {
                range,
                text: text.to_string(),
                ..Default::default()
            },
        )
    }

    fn whole_change(text: &str) -> TextDocumentContentChangeEvent {
        TextDocumentContentChangeEvent::TextDocumentContentChangeWholeDocument(
            TextDocumentContentChangeWholeDocument {
                text: text.to_string(),
            },
        )
    }

    #[test]
    fn semantic_tokens_skip_blank_lines() {
        use squawk_ide::semantic_tokens::{SemanticToken, SemanticTokenType};

        let text = "/* a\n\nb */";
        let line_index = LineIndex::new(text);
        let tokens = to_semantic_tokens(
            text,
            &line_index,
            &[SemanticToken {
                range: TextRange::new(0.into(), TextSize::of(text)),
                token_type: SemanticTokenType::Comment,
                modifiers: None,
            }],
        );
        assert!(tokens.iter().all(|token| token.length > 0));
        assert_eq!(tokens.len(), 2);
    }

    #[test]
    fn apply_incremental_changes_no_changes() {
        let content = "hello world";
        let changes = vec![];
        let result = apply_incremental_changes(content, changes);
        assert_eq!(result, "hello world");
    }

    #[test]
    fn apply_incremental_changes_full_document_change() {
        let content = "old content";
        let changes = vec![whole_change("new content")];
        let result = apply_incremental_changes(content, changes);
        assert_eq!(result, "new content");
    }

    #[test]
    fn apply_incremental_changes_single_line_edit() {
        let content = "hello world";
        let changes = vec![partial_change(
            Range::new(Position::new(0, 6), Position::new(0, 11)),
            "rust",
        )];
        let result = apply_incremental_changes(content, changes);
        assert_eq!(result, "hello rust");
    }

    #[test]
    fn apply_incremental_changes_multiple_edits() {
        let content = "line 1\nline 2\nline 3";
        let changes = vec![
            partial_change(
                Range::new(Position::new(0, 4), Position::new(0, 6)),
                " updated",
            ),
            partial_change(
                Range::new(Position::new(2, 4), Position::new(2, 6)),
                " also updated",
            ),
        ];
        let result = apply_incremental_changes(content, changes);
        assert_eq!(result, "line updated\nline 2\nline also updated");
    }

    #[test]
    fn apply_incremental_changes_insertion() {
        let content = "hello world";
        let changes = vec![partial_change(
            Range::new(Position::new(0, 5), Position::new(0, 5)),
            " foo",
        )];
        let result = apply_incremental_changes(content, changes);
        assert_eq!(result, "hello foo world");
    }

    #[test]
    fn apply_incremental_changes_deletion() {
        let content = "hello foo world";
        let changes = vec![partial_change(
            Range::new(Position::new(0, 5), Position::new(0, 9)),
            "",
        )];
        let result = apply_incremental_changes(content, changes);
        assert_eq!(result, "hello world");
    }

    #[test]
    fn apply_incremental_changes_multiline_edit() {
        let content = "line 1\nline 2\nline 3";
        let changes = vec![partial_change(
            Range::new(Position::new(0, 6), Position::new(1, 6)),
            " and\nreplaced",
        )];
        let result = apply_incremental_changes(content, changes);
        assert_eq!(result, "line 1 and\nreplaced\nline 3");
    }

    #[test]
    fn apply_incremental_changes_full_then_incremental() {
        let content = "original";
        let changes = vec![
            whole_change("hello world"),
            partial_change(
                Range::new(Position::new(0, 6), Position::new(0, 11)),
                "rust",
            ),
        ];
        let result = apply_incremental_changes(content, changes);
        assert_eq!(result, "hello rust");
    }

    #[test]
    fn apply_incremental_changes_invalid_range_ignored() {
        let content = "hello";
        let changes = vec![partial_change(
            Range::new(Position::new(10, 0), Position::new(10, 5)),
            "invalid",
        )];
        let result = apply_incremental_changes(content, changes);
        assert_eq!(result, "hello");
    }

    #[test]
    fn apply_incremental_changes_with_invalid_line_no() {
        let content = "hello world";
        let changes = vec![partial_change(
            Range::new(Position::new(10, 0), Position::new(10, 5)),
            "invalid",
        )];
        let result = apply_incremental_changes(content, changes);
        assert_eq!(result, "hello world");
    }

    #[test]
    fn apply_incremental_changes_column_clamping() {
        let content = "short\nlong line";
        let changes = vec![partial_change(
            Range::new(Position::new(0, 3), Position::new(0, 100)),
            " extended",
        )];
        let result = apply_incremental_changes(content, changes);
        assert_eq!(result, "sho extendedlong line");
    }

    fn edit_third_line(line_ending: &str) -> String {
        let content = ["line 1", "line 2", "line 3"].join(line_ending);
        let changes = vec![partial_change(
            Range::new(Position::new(2, 0), Position::new(2, 6)),
            "replaced",
        )];
        apply_incremental_changes(&content, changes).replace('\r', "<CR>")
    }

    #[test]
    fn apply_incremental_changes_lf_line_endings() {
        assert_snapshot!(edit_third_line("\n"), @"
        line 1
        line 2
        replaced
        ");
    }

    #[test]
    fn apply_incremental_changes_crlf_line_endings() {
        assert_snapshot!(edit_third_line("\r\n"), @"
        line 1<CR>
        line 2<CR>
        replaced
        ");
    }

    #[test]
    fn apply_incremental_changes_cr_line_endings() {
        assert_snapshot!(edit_third_line("\r"), @"line 1<CR>line 2<CR>replaced");
    }

    #[test]
    fn apply_incremental_changes_utf16_two_byte_char() {
        let content = "select 'é';";
        let changes = vec![partial_change(
            Range::new(Position::new(0, 9), Position::new(0, 9)),
            "x",
        )];
        let result = apply_incremental_changes(content, changes);
        assert_eq!(result, "select 'éx';");
    }

    #[test]
    fn apply_incremental_changes_utf16_surrogate_pair() {
        let content = "select '🦀';";
        let inserted = apply_incremental_changes(
            content,
            vec![partial_change(
                Range::new(Position::new(0, 10), Position::new(0, 10)),
                "x",
            )],
        );
        assert_eq!(inserted, "select '🦀x';");

        let replaced = apply_incremental_changes(
            content,
            vec![partial_change(
                Range::new(Position::new(0, 8), Position::new(0, 10)),
                "ok",
            )],
        );
        assert_eq!(replaced, "select 'ok';");

        let mid_surrogate = apply_incremental_changes(
            content,
            vec![partial_change(
                Range::new(Position::new(0, 9), Position::new(0, 9)),
                "x",
            )],
        );
        assert_eq!(mid_surrogate, content);
    }

    #[test]
    fn apply_incremental_changes_utf16_max_column_clamping() {
        let content = "select 'é';";
        let result = apply_incremental_changes(
            content,
            vec![partial_change(
                Range::new(Position::new(0, 9), Position::new(0, u32::MAX)),
                "';",
            )],
        );
        assert_eq!(result, "select 'é';");
    }

    #[test]
    fn utf16_range_and_text_range_roundtrip() {
        let content = "select 'é', '🦀', a;";
        let index = LineIndex::new(content);
        let a_start = TextSize::try_from(content.rfind('a').unwrap()).unwrap();
        let a_range = TextRange::at(a_start, TextSize::new(1));
        let lsp_range = range(&index, a_range);
        assert_eq!(
            lsp_range,
            Range::new(Position::new(0, 18), Position::new(0, 19))
        );
        assert_eq!(text_range(&index, lsp_range), Some(a_range));
    }
}
