use anyhow::Result;
use gen_lsp_types::{
    CancelParams, DidChangeTextDocumentParams, DidCloseTextDocumentParams,
    DidOpenTextDocumentParams, Id, Notification as _, PublishDiagnosticsNotification,
    PublishDiagnosticsParams,
};
use lsp_server::{Message, Notification};
use squawk_ide::db::original_file;

use crate::global_state::GlobalState;
use crate::lsp_utils;

pub(crate) fn handle_cancel(state: &mut GlobalState, params: CancelParams) {
    let id: lsp_server::RequestId = match params.id {
        Id::Int(id) => id.into(),
        Id::String(id) => id.into(),
    };
    state.cancel(id);
}

pub(crate) fn handle_did_open(state: &mut GlobalState, params: DidOpenTextDocumentParams) {
    let uri = params.text_document.uri;
    let content = params.text_document.text;

    state.set(uri, content);
}

pub(crate) fn handle_did_change(state: &mut GlobalState, params: DidChangeTextDocumentParams) {
    let uri = params.text_document.text_document_identifier.uri;

    let db = state.db();
    let Some(file) = state.file(&uri) else {
        return;
    };
    let content = original_file(db, file).content(db);

    let updated_content = lsp_utils::apply_incremental_changes(content, params.content_changes);

    state.set(uri, updated_content);
}

pub(crate) fn handle_did_close(
    state: &mut GlobalState,
    params: DidCloseTextDocumentParams,
) -> Result<()> {
    let uri = params.text_document.uri;

    state.remove(&uri);

    let publish_params = PublishDiagnosticsParams {
        uri,
        diagnostics: vec![],
        version: None,
    };

    let notification = Notification {
        method: PublishDiagnosticsNotification::METHOD.to_string(),
        params: serde_json::to_value(publish_params)?,
    };

    state.send(Message::Notification(notification));

    Ok(())
}

#[cfg(test)]
mod tests {
    use gen_lsp_types::DidChangeTextDocumentParams;
    use serde_json::json;

    use super::handle_did_change;
    use crate::global_state::GlobalState;

    #[test]
    fn did_change_for_unopened_file() {
        let (sender, _receiver) = crossbeam_channel::unbounded();
        let mut state = GlobalState::new(sender);
        let params: DidChangeTextDocumentParams = serde_json::from_value(json!({
            "textDocument": { "uri": "file:///unopened.sql", "version": 1 },
            "contentChanges": [{ "text": "select 1;" }]
        }))
        .unwrap();

        handle_did_change(&mut state, params);

        assert!(
            state
                .file(&"file:///unopened.sql".parse().unwrap())
                .is_none()
        );
    }
}
