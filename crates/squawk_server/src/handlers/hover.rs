use gen_lsp_types::{Contents, Hover, HoverParams, MarkupContent, MarkupKind};
use squawk_ide::hover::hover;

use crate::global_state::Snapshot;
use crate::lsp_utils;

pub(crate) fn handle_hover(snapshot: &Snapshot, params: HoverParams) -> Option<Hover> {
    let uri = params.text_document_position_params.text_document.uri;
    let position = params.text_document_position_params.position;

    let db = snapshot.db();
    let file = snapshot.file(&uri)?;
    let position = lsp_utils::offset(db, file, position)?;

    let hover_info = hover(db, position);

    hover_info.map(|hover_info| Hover {
        contents: Contents::MarkupContent(MarkupContent {
            kind: MarkupKind::Markdown,
            value: hover_info.markdown(),
        }),
        range: None,
    })
}

#[cfg(test)]
mod tests {
    use gen_lsp_types::HoverParams;
    use serde_json::json;

    use super::handle_hover;
    use crate::global_state::GlobalState;

    #[test]
    fn hover_for_unopened_file() {
        let (sender, _receiver) = crossbeam_channel::unbounded();
        let state = GlobalState::new(sender);
        let params: HoverParams = serde_json::from_value(json!({
            "textDocument": { "uri": "file:///unopened.sql" },
            "position": { "line": 0, "character": 0 }
        }))
        .unwrap();

        assert!(handle_hover(&state.snapshot(), params).is_none());
    }
}
