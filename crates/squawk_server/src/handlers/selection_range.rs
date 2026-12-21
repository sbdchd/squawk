use gen_lsp_types::{SelectionRange, SelectionRangeParams};
use squawk_ide::db::{line_index, parse};
use squawk_rowan::TextRange;

use crate::global_state::Snapshot;
use crate::lsp_utils;

pub(crate) fn handle_selection_range(
    snapshot: &Snapshot,
    params: SelectionRangeParams,
) -> Vec<SelectionRange> {
    let uri = params.text_document.uri;

    let db = snapshot.db();
    let Some(file) = snapshot.file(&uri) else {
        return vec![];
    };
    let parse = parse(db, file);
    let root = parse.syntax_node();
    let line_index = line_index(db, file);

    let mut selection_ranges = vec![];

    for position in params.positions {
        let Some(position) = lsp_utils::offset(db, file, position) else {
            continue;
        };
        let offset = position.value;

        let mut ranges = vec![];
        {
            let mut range = TextRange::new(offset, offset);
            loop {
                ranges.push(range);
                let next = squawk_ide::expand_selection::extend_selection(&root, range);
                if next == range {
                    break;
                } else {
                    range = next;
                }
            }
        }

        let mut range = gen_lsp_types::SelectionRange {
            range: lsp_utils::range(line_index, *ranges.last().unwrap()),
            parent: None,
        };
        for &r in ranges.iter().rev().skip(1) {
            range = gen_lsp_types::SelectionRange {
                range: lsp_utils::range(line_index, r),
                parent: Some(Box::new(range)),
            }
        }
        selection_ranges.push(range);
    }

    selection_ranges
}
