use gen_lsp_types::{LspRequestMethod, MessageDirection, Request};
use log::info;
use squawk_ide::db::parse;

use crate::global_state::Snapshot;

#[derive(serde::Deserialize, serde::Serialize)]
pub(crate) struct SyntaxTreeParams {
    #[serde(rename = "textDocument")]
    text_document: gen_lsp_types::TextDocumentIdentifier,
}

pub(crate) enum SyntaxTreeRequest {}

impl Request for SyntaxTreeRequest {
    type Params = SyntaxTreeParams;
    type Result = String;
    const METHOD: LspRequestMethod<'static> = LspRequestMethod::new("squawk/syntaxTree");
    const MESSAGE_DIRECTION: MessageDirection = MessageDirection::ClientToServer;
}

pub(crate) fn handle_syntax_tree(snapshot: &Snapshot, params: SyntaxTreeParams) -> String {
    let uri = params.text_document.uri;

    info!("Generating syntax tree for: {uri}");

    let db = snapshot.db();
    let Some(file) = snapshot.file(&uri) else {
        return String::new();
    };
    let parse = parse(db, file);
    let syntax_tree = format!("{:#?}", parse.syntax_node());

    syntax_tree
}
