use gen_lsp_types::{SemanticTokens, SemanticTokensParams, SemanticTokensRangeParams};

use squawk_ide::db::{line_index, original_file};
use squawk_ide::semantic_tokens::semantic_tokens;

use crate::global_state::Snapshot;
use crate::lsp_utils;

pub(crate) fn handle_semantic_tokens_full(
    snapshot: &Snapshot,
    params: SemanticTokensParams,
) -> SemanticTokens {
    let uri = params.text_document.uri;
    let db = snapshot.db();
    let Some(file) = snapshot.file(&uri) else {
        return SemanticTokens::default();
    };
    let line_index = line_index(db, file);
    let text = original_file(db, file).content(db);
    let tokens = semantic_tokens(db, file, None);
    SemanticTokens {
        result_id: None,
        data: lsp_utils::to_semantic_tokens(text, line_index, &tokens),
    }
}

pub(crate) fn handle_semantic_tokens_range(
    snapshot: &Snapshot,
    params: SemanticTokensRangeParams,
) -> SemanticTokens {
    let uri = params.text_document.uri;
    let db = snapshot.db();
    let Some(file) = snapshot.file(&uri) else {
        return SemanticTokens::default();
    };
    let line_index = line_index(db, file);
    let range_to_highlight = lsp_utils::text_range(line_index, params.range);
    let tokens = semantic_tokens(db, file, range_to_highlight);
    let text = original_file(db, file).content(db);
    SemanticTokens {
        result_id: None,
        data: lsp_utils::to_semantic_tokens(text, line_index, &tokens),
    }
}
