use gen_lsp_types::{Location, ReferenceParams};
use squawk_ide::db::original_file;
use squawk_ide::find_references::find_references;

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

    let refs = find_references(db, position);
    let include_declaration = params.context.include_declaration;

    let locations: Vec<Location> = refs
        .into_iter()
        .filter(|loc| {
            if include_declaration {
                return true;
            }
            if original_file(db, loc.file_id) == original_file(db, file)
                && !loc.value.contains(position.value)
            {
                return true;
            }
            false
        })
        .filter_map(|loc| to_location(snapshot, loc))
        .collect();

    locations
}
