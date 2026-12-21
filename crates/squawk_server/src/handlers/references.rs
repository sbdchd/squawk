use gen_lsp_types::{Location, ReferenceParams};
use squawk_ide::find_references::{Declarations, find_references};

use crate::global_state::Snapshot;
use crate::lsp_utils::{self, to_location};

pub(crate) fn handle_references(snapshot: &Snapshot, params: ReferenceParams) -> Vec<Location> {
    let uri = params.text_document_position_params.text_document.uri;
    let position = params.text_document_position_params.position;

    let db = snapshot.db();
    let Some(file) = snapshot.file(&uri) else {
        return vec![];
    };
    let Some(position) = lsp_utils::offset(db, file, position) else {
        return vec![];
    };

    let declarations = if params.context.include_declaration {
        Declarations::Include
    } else {
        Declarations::Exclude
    };
    find_references(db, position, declarations)
        .into_iter()
        .filter_map(|loc| to_location(snapshot, loc))
        .collect()
}
