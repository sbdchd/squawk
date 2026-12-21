use gen_lsp_types::{InlayHint, InlayHintKind, InlayHintLabelPart, InlayHintParams, Label};
use squawk_ide::db::line_index;
use squawk_ide::inlay_hints::inlay_hints;

use crate::global_state::Snapshot;
use crate::lsp_utils::{self, to_location};

pub(crate) fn handle_inlay_hints(snapshot: &Snapshot, params: InlayHintParams) -> Vec<InlayHint> {
    let uri = params.text_document.uri;

    let db = snapshot.db();
    let Some(file) = snapshot.file(&uri) else {
        return vec![];
    };
    let current_line_index = line_index(db, file);
    let Some(range) = lsp_utils::text_range(current_line_index, params.range) else {
        return vec![];
    };

    inlay_hints(db, file)
        .into_iter()
        .filter(|hint| range.contains_inclusive(hint.position))
        .map(|hint| {
            let position = lsp_utils::position(current_line_index, hint.position);

            let kind: InlayHintKind = match hint.kind {
                squawk_ide::inlay_hints::InlayHintKind::Parameter => InlayHintKind::Parameter,
                squawk_ide::inlay_hints::InlayHintKind::Type => InlayHintKind::Type,
            };

            let label = match hint.target.and_then(|target| to_location(snapshot, target)) {
                Some(location) => Label::InlayHintLabelPartList(vec![InlayHintLabelPart {
                    value: hint.label,
                    location: Some(location),
                    tooltip: None,
                    command: None,
                }]),
                None => Label::String(hint.label),
            };

            InlayHint {
                position,
                label,
                kind: Some(kind),
                text_edits: None,
                tooltip: None,
                padding_left: None,
                padding_right: None,
                data: None,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use gen_lsp_types::{InlayHint, InlayHintParams, Label};
    use serde_json::json;
    use squawk_ide::builtins::is_stub_url;
    use url::Url;

    use super::handle_inlay_hints;
    use crate::global_state::GlobalState;

    fn hints(sql: &str, start: (u32, u32), end: (u32, u32)) -> Vec<InlayHint> {
        let (sender, _receiver) = crossbeam_channel::unbounded();
        let mut state = GlobalState::new(sender);
        let uri = Url::parse("file:///test.sql").unwrap();
        state.set(uri, sql.to_string());
        let params: InlayHintParams = serde_json::from_value(json!({
            "textDocument": { "uri": "file:///test.sql" },
            "range": {
                "start": { "line": start.0, "character": start.1 },
                "end": { "line": end.0, "character": end.1 }
            }
        }))
        .unwrap();
        handle_inlay_hints(&state.snapshot(), params)
    }

    fn labels(sql: &str, start: (u32, u32), end: (u32, u32)) -> Vec<String> {
        hints(sql, start, end)
            .into_iter()
            .map(|hint| match hint.label {
                Label::String(label) => label,
                Label::InlayHintLabelPartList(parts) => {
                    parts.into_iter().map(|part| part.value).collect()
                }
            })
            .collect()
    }

    #[test]
    fn extension_function_parameter() {
        let sql = "
create extension h3;
select h3_get_num_cells(5);
";
        let hints = hints(sql, (0, 0), (3, 0));
        assert_eq!(hints.len(), 1);
        let Label::InlayHintLabelPartList(parts) = &hints[0].label else {
            panic!("expected label parts with target location");
        };
        assert_eq!(parts.len(), 1);
        assert_eq!(parts[0].value, "resolution: ");
        let location = parts[0].location.as_ref().unwrap();
        assert!(location.uri.path().ends_with("/h3.sql"));
        assert!(is_stub_url(&location.uri));
    }

    #[test]
    fn only_hints_in_range() {
        let sql = "
create function f(a int) returns int
  as 'select 1'
  language sql;
select f(1);
select f(2);
";
        assert_eq!(labels(sql, (0, 0), (6, 0)).len(), 2);
        assert_eq!(labels(sql, (5, 0), (6, 0)), vec!["a: "]);
    }
}
