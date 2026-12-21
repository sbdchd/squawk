use std::borrow::Cow;
use std::fmt::Write as _;

use log::info;
use serde::{Deserialize, Serialize};
use squawk_ide::db::{self, Database, original_file};
use squawk_ide::find_references::{Declarations, find_references};
use squawk_ide::folding_ranges::{FoldKind, folding_ranges};
use squawk_ide::semantic_tokens::{SemanticTokenType, semantic_tokens};
use squawk_line_index::{LineIndex, find_newline};
use squawk_rowan::{TextRange, TextSize};
use squawk_sema::extensions::BundledExtension;
use squawk_sema::file::{FileId, FileIndex, InFile};
use squawk_syntax::ast::AstNode;
use wasm_bindgen::prelude::*;
use web_sys::js_sys::Error;

const SEMANTIC_TOKEN_TYPES: &[&str] = &[
    "comment",
    "function",
    "keyword",
    "namespace",
    "number",
    "operator",
    "parameter",
    "property",
    "string",
    "struct",
    "type",
    "variable",
    "punctuation",
];

const SEMANTIC_TOKEN_MODIFIERS: &[&str] = &["declaration", "definition", "readonly"];

fn semantic_token_type_name(ty: SemanticTokenType) -> &'static str {
    match ty {
        SemanticTokenType::Bool | SemanticTokenType::Keyword => "keyword",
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
        | SemanticTokenType::EnumMember => "variable",
        SemanticTokenType::Comment => "comment",
        SemanticTokenType::Function => "function",
        SemanticTokenType::Name | SemanticTokenType::NameRef => "variable",
        SemanticTokenType::Number => "number",
        SemanticTokenType::Operator => "operator",
        SemanticTokenType::Punctuation => "punctuation",
        SemanticTokenType::Parameter | SemanticTokenType::PositionalParam => "parameter",
        SemanticTokenType::Schema => "namespace",
        SemanticTokenType::String => "string",
        SemanticTokenType::PropertyGraph | SemanticTokenType::Table => "struct",
        SemanticTokenType::Type => "type",
    }
}

fn semantic_token_type_index(ty: SemanticTokenType) -> u32 {
    let name = semantic_token_type_name(ty);
    u32::try_from(
        SEMANTIC_TOKEN_TYPES
            .iter()
            .position(|it| *it == name)
            .unwrap(),
    )
    .unwrap()
}

#[derive(Clone, Copy)]
struct EncodedSemanticToken {
    line: u32,
    start: u32,
    length: u32,
    token_type: SemanticTokenType,
    modifiers: u32,
}

struct SemanticTokenEncoder {
    data: Vec<u32>,
    prev_line: u32,
    prev_start: u32,
}

impl SemanticTokenEncoder {
    fn with_capacity(token_count: usize) -> Self {
        Self {
            data: Vec::with_capacity(token_count * 5),
            prev_line: 0,
            prev_start: 0,
        }
    }

    fn push(&mut self, token: EncodedSemanticToken) {
        let delta_line = token.line - self.prev_line;
        let delta_start = if delta_line == 0 {
            token.start - self.prev_start
        } else {
            token.start
        };

        self.data.extend_from_slice(&[
            delta_line,
            delta_start,
            token.length,
            semantic_token_type_index(token.token_type),
            token.modifiers,
        ]);

        self.prev_line = token.line;
        self.prev_start = token.start;
    }

    fn finish(self) -> Vec<u32> {
        self.data
    }
}

fn encode_semantic_tokens(db: &Database, file: FileId) -> Vec<u32> {
    let line_index = db::line_index(db, file);
    let content = original_file(db, file).content(db);
    let tokens = semantic_tokens(db, file, None);

    let mut encoder = SemanticTokenEncoder::with_capacity(tokens.len());

    // Duplicated from squawk-server, fyi
    for token in &tokens {
        // Taken from rust-analyzer, this solves the case where we have a
        // multi line semantic token which isn't supported by the LSP spec.
        // see: https://github.com/rust-lang/rust-analyzer/blob/2efc80078029894eec0699f62ec8d5c1a56af763/crates/rust-analyzer/src/lsp/to_proto.rs#L781C28-L781C28
        for mut text_range in line_index.lines(token.range) {
            if let Some((index, _)) = find_newline(&content[text_range]) {
                text_range = TextRange::at(text_range.start(), TextSize::try_from(index).unwrap());
            }
            if text_range.is_empty() {
                continue;
            }
            let start_lc = line_index.line_col(text_range.start());
            let end_lc = line_index.line_col(text_range.end());
            let start_wide = line_index
                .to_wide(squawk_line_index::WideEncoding::Utf16, start_lc)
                .unwrap();
            let end_wide = line_index
                .to_wide(squawk_line_index::WideEncoding::Utf16, end_lc)
                .unwrap();

            encoder.push(EncodedSemanticToken {
                line: start_wide.line,
                start: start_wide.col,
                length: end_wide.col - start_wide.col,
                token_type: token.token_type,
                // TODO: once we get modifiers going, we'll need to update this
                modifiers: 0,
            });
        }
    }

    encoder.finish()
}

#[wasm_bindgen(start)]
pub fn run() {
    use log::Level;

    // When the `console_error_panic_hook` feature is enabled, we can call the
    // `set_panic_hook` function at least once during initialization, and then
    // we will get better error messages if our code ever panics.
    //
    // For more details see
    // https://github.com/rustwasm/console_error_panic_hook#readme
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();
    console_log::init_with_level(Level::Debug).expect("Initializing logger went wrong.");
    info!("init!");
}

#[wasm_bindgen]
pub struct SquawkDatabase {
    db: Database,
    file: Option<FileIndex>,
    formatted_file: Option<FileIndex>,
}

#[wasm_bindgen]
#[allow(clippy::new_without_default)]
impl SquawkDatabase {
    #[wasm_bindgen(constructor)]
    pub fn new() -> SquawkDatabase {
        SquawkDatabase {
            db: Database::default(),
            file: None,
            formatted_file: None,
        }
    }

    pub fn open_file(&mut self, content: String) {
        let file = self.db.add_file(content.into());
        self.file = Some(file);
    }

    pub fn update_file(&mut self, content: String) {
        if let Some(file) = self.file {
            self.db.set_file_content(file, content.into());
        }
    }

    fn file(&self) -> Result<FileId, Error> {
        self.file
            .map(FileId::from)
            .ok_or_else(|| Error::new("No file open. Call open_file first."))
    }

    fn position(&self, line: u32, col: u32) -> Result<InFile<squawk_rowan::TextSize>, Error> {
        position_to_offset(&self.db, self.file()?, line, col)
    }

    fn locations(
        &self,
        locations: impl IntoIterator<Item = InFile<TextRange>>,
    ) -> Result<JsValue, Error> {
        let locations: Vec<LocationRange> = locations
            .into_iter()
            .map(|loc| location_range(&self.db, loc))
            .collect();

        serde_wasm_bindgen::to_value(&locations).map_err(into_error)
    }

    pub fn dump_cst(&self) -> Result<String, Error> {
        let file = self.file()?;
        let parse = db::parse(&self.db, file);
        Ok(format!("{:#?}", parse.syntax_node()))
    }

    pub fn dump_tokens(&self) -> Result<String, Error> {
        let file = self.file()?;
        let content = original_file(&self.db, file).content(&self.db);
        let tokens = squawk_lexer::tokenize(content);
        let mut start = 0;
        let mut out = String::new();
        for token in tokens {
            let end = start + token.len;
            let text = &content[start as usize..(end) as usize];
            writeln!(out, "{:?}@{start}..{end} {:?}", token.kind, text).unwrap();
            start += token.len;
        }
        Ok(out)
    }

    pub fn format(&self) -> Result<String, Error> {
        let file = self.file()?;
        let content = original_file(&self.db, file).content(&self.db);
        let line_ending = find_newline(content)
            .map(|(_, ending)| ending)
            .unwrap_or_default();
        let parse = db::parse(&self.db, file);
        if !parse.errors().is_empty() {
            return Err(Error::new("Cannot format SQL with syntax errors."));
        }
        squawk_fmt::fmt(
            &parse.tree(),
            line_ending,
            squawk_fmt::FormatOptions::default(),
        )
        .map_err(into_error)
    }

    pub fn lint(&self) -> Result<JsValue, Error> {
        let file = self.file()?;
        let content = original_file(&self.db, file).content(&self.db);
        let mut linter = squawk_linter::Linter::with_default_rules();
        let parse = db::parse(&self.db, file);
        let parse_errors = parse.errors();

        let line_index = db::line_index(&self.db, file);

        let parse_errors = parse_errors.iter().map(|x| {
            let range_start = x.range().start();
            let range_end = x.range().end();
            let start = line_index.line_col(range_start);
            let end = line_index.line_col(range_end);
            let start = line_index
                .to_wide(squawk_line_index::WideEncoding::Utf16, start)
                .unwrap();
            let end = line_index
                .to_wide(squawk_line_index::WideEncoding::Utf16, end)
                .unwrap();
            LintError {
                severity: Severity::Error,
                code: "syntax-error".to_string(),
                message: x.message().to_owned().into(),
                start_line_number: start.line,
                start_column: start.col,
                end_line_number: end.line,
                end_column: end.col,
                range_start: range_start.into(),
                range_end: range_end.into(),
                messages: x
                    .help()
                    .map(|help| SubMessage::new(SubMessageLabel::Help, help.to_owned()))
                    .into_iter()
                    .collect(),
                fix: None,
            }
        });

        let lint_errors = linter.lint(&parse, content);
        let errors = lint_errors.into_iter().map(|x| {
            let start = line_index.line_col(x.text_range.start());
            let end = line_index.line_col(x.text_range.end());
            let start = line_index
                .to_wide(squawk_line_index::WideEncoding::Utf16, start)
                .unwrap();
            let end = line_index
                .to_wide(squawk_line_index::WideEncoding::Utf16, end)
                .unwrap();

            let messages = x
                .note
                .map(|note| SubMessage::new(SubMessageLabel::Note, note))
                .into_iter()
                .chain(
                    x.help
                        .map(|help| SubMessage::new(SubMessageLabel::Help, help)),
                )
                .collect();

            let fix = x.fix.map(|fix| convert_fix(line_index, fix));

            LintError {
                code: x.code.to_string(),
                range_start: x.text_range.start().into(),
                range_end: x.text_range.end().into(),
                message: x.message,
                messages,
                severity: Severity::Warning,
                start_line_number: start.line,
                start_column: start.col,
                end_line_number: end.line,
                end_column: end.col,
                fix,
            }
        });

        let semantic_errors = squawk_ide::diagnostics::diagnostics(&self.db, file)
            .into_iter()
            .map(|x| {
                let range = x.range.value;
                let start = line_index.line_col(range.start());
                let end = line_index.line_col(range.end());
                let start = line_index
                    .to_wide(squawk_line_index::WideEncoding::Utf16, start)
                    .unwrap();
                let end = line_index
                    .to_wide(squawk_line_index::WideEncoding::Utf16, end)
                    .unwrap();

                let (suggestion_message, fix) = match x.suggestion {
                    Some(suggestion) => (
                        Some(SubMessage::new(SubMessageLabel::Help, suggestion.message)),
                        Some(convert_fix(line_index, suggestion.fix)),
                    ),
                    None => (None, None),
                };
                let messages = x
                    .notes
                    .into_iter()
                    .map(|note| SubMessage::new(SubMessageLabel::Note, note))
                    .chain(
                        x.help
                            .map(|help| SubMessage::new(SubMessageLabel::Help, help)),
                    )
                    .chain(suggestion_message)
                    .collect();

                LintError {
                    severity: Severity::Error,
                    code: "semantic-error".to_string(),
                    message: x.message,
                    start_line_number: start.line,
                    start_column: start.col,
                    end_line_number: end.line,
                    end_column: end.col,
                    range_start: range.start().into(),
                    range_end: range.end().into(),
                    messages,
                    fix,
                }
            });

        let mut errors_to_dump = errors
            .chain(parse_errors)
            .chain(semantic_errors)
            .collect::<Vec<_>>();
        errors_to_dump.sort_by_key(|k| (k.start_line_number, k.start_column));

        serde_wasm_bindgen::to_value(&errors_to_dump).map_err(into_error)
    }

    pub fn goto_definition(&self, line: u32, col: u32) -> Result<JsValue, Error> {
        let position = self.position(line, col)?;
        self.locations(squawk_ide::goto_definition::goto_definition(
            &self.db, position,
        ))
    }

    pub fn goto_type_definition(&self, line: u32, col: u32) -> Result<JsValue, Error> {
        let position = self.position(line, col)?;
        let response = squawk_ide::goto_type_definition::goto_type_definition(&self.db, position)
            .map(|loc| location_range(&self.db, loc));

        serde_wasm_bindgen::to_value(&response).map_err(into_error)
    }

    pub fn hover(&self, line: u32, col: u32) -> Result<JsValue, Error> {
        let position = self.position(line, col)?;
        let result = squawk_ide::hover::hover(&self.db, position);

        let converted = result.map(|hover| WasmHover {
            snippet: hover.snippet,
            substitutions: hover.substitutions,
            comment: hover.comment,
        });

        serde_wasm_bindgen::to_value(&converted).map_err(into_error)
    }

    pub fn find_references(&self, line: u32, col: u32) -> Result<JsValue, Error> {
        let position = self.position(line, col)?;
        self.locations(find_references(&self.db, position, Declarations::Include))
    }

    pub fn document_symbols(&self) -> Result<JsValue, Error> {
        let file = self.file()?;
        let line_index = db::line_index(&self.db, file);
        let symbols = squawk_ide::document_symbols::document_symbols(&self.db, file);

        let converted: Vec<WasmDocumentSymbol> = symbols
            .into_iter()
            .map(|s| convert_document_symbol(line_index, s))
            .collect();

        serde_wasm_bindgen::to_value(&converted).map_err(into_error)
    }

    pub fn code_actions(&self, line: u32, col: u32) -> Result<JsValue, Error> {
        let file = self.file()?;
        let line_index = db::line_index(&self.db, file);
        let position = position_to_offset(&self.db, file, line, col)?;
        let actions = squawk_ide::code_actions::code_actions(&self.db, position);

        let converted = actions.map(|actions| {
            actions
                .into_iter()
                .map(|action| {
                    let edits = action
                        .edits
                        .into_iter()
                        .map(|edit| {
                            let start_pos = line_index.line_col(edit.text_range.start());
                            let end_pos = line_index.line_col(edit.text_range.end());
                            let start_wide = line_index
                                .to_wide(squawk_line_index::WideEncoding::Utf16, start_pos)
                                .unwrap();
                            let end_wide = line_index
                                .to_wide(squawk_line_index::WideEncoding::Utf16, end_pos)
                                .unwrap();

                            TextEdit {
                                start_line_number: start_wide.line,
                                start_column: start_wide.col,
                                end_line_number: end_wide.line,
                                end_column: end_wide.col,
                                text: edit.text.unwrap_or_default(),
                            }
                        })
                        .collect();

                    WasmCodeAction {
                        title: action.title,
                        edits,
                        kind: match action.kind {
                            squawk_ide::code_actions::ActionKind::QuickFix => "quickfix",
                            squawk_ide::code_actions::ActionKind::RefactorRewrite => {
                                "refactor.rewrite"
                            }
                        }
                        .to_string(),
                    }
                })
                .collect::<Vec<_>>()
        });

        serde_wasm_bindgen::to_value(&converted).map_err(into_error)
    }

    pub fn inlay_hints(&self) -> Result<JsValue, Error> {
        let file = self.file()?;
        let line_index = db::line_index(&self.db, file);
        let hints = squawk_ide::inlay_hints::inlay_hints(&self.db, file);

        let converted: Vec<WasmInlayHint> = hints
            .into_iter()
            .map(|hint| {
                let position = line_index.line_col(hint.position);
                let position_wide = line_index
                    .to_wide(squawk_line_index::WideEncoding::Utf16, position)
                    .unwrap();

                WasmInlayHint {
                    line: position_wide.line,
                    column: position_wide.col,
                    label: hint.label,
                    kind: match hint.kind {
                        squawk_ide::inlay_hints::InlayHintKind::Type => "type",
                        squawk_ide::inlay_hints::InlayHintKind::Parameter => "parameter",
                    }
                    .to_string(),
                }
            })
            .collect();

        serde_wasm_bindgen::to_value(&converted).map_err(into_error)
    }

    pub fn folding_ranges(&self) -> Result<JsValue, Error> {
        let file = self.file()?;
        let line_index = db::line_index(&self.db, file);
        let folds = folding_ranges(&self.db, file);

        let converted: Vec<WasmFoldingRange> = folds
            .into_iter()
            .map(|fold| {
                let start = line_index.line_col(fold.range.start());
                let end = line_index.line_col(fold.range.end());
                let start_wide = line_index
                    .to_wide(squawk_line_index::WideEncoding::Utf16, start)
                    .unwrap();
                let end_wide = line_index
                    .to_wide(squawk_line_index::WideEncoding::Utf16, end)
                    .unwrap();

                WasmFoldingRange {
                    start_line: start_wide.line,
                    end_line: end_wide.line,
                    kind: match fold.kind {
                        FoldKind::Comment => "comment",
                        _ => "region",
                    }
                    .to_string(),
                }
            })
            .collect();

        serde_wasm_bindgen::to_value(&converted).map_err(into_error)
    }

    pub fn selection_ranges(&self, positions: Vec<JsValue>) -> Result<JsValue, Error> {
        let file = self.file()?;
        let parse = db::parse(&self.db, file);
        let line_index = db::line_index(&self.db, file);
        let tree = parse.tree();
        let root = tree.syntax();

        let mut results: Vec<Vec<WasmSelectionRange>> = vec![];

        for pos in positions {
            let pos: Position = serde_wasm_bindgen::from_value(pos).map_err(into_error)?;
            let offset = position_to_offset(&self.db, file, pos.line, pos.column)?.value;

            let mut ranges = vec![];
            let mut range = TextRange::new(offset, offset);

            for _ in 0..20 {
                let next = squawk_ide::expand_selection::extend_selection(root, range);
                if next == range {
                    break;
                }

                let start = line_index.line_col(next.start());
                let end = line_index.line_col(next.end());
                let start_wide = line_index
                    .to_wide(squawk_line_index::WideEncoding::Utf16, start)
                    .unwrap();
                let end_wide = line_index
                    .to_wide(squawk_line_index::WideEncoding::Utf16, end)
                    .unwrap();

                ranges.push(WasmSelectionRange {
                    start_line: start_wide.line,
                    start_column: start_wide.col,
                    end_line: end_wide.line,
                    end_column: end_wide.col,
                });

                range = next;
            }

            results.push(ranges);
        }

        serde_wasm_bindgen::to_value(&results).map_err(into_error)
    }

    pub fn semantic_tokens(&self) -> Result<Vec<u32>, Error> {
        let file = self.file()?;
        Ok(encode_semantic_tokens(&self.db, file))
    }

    pub fn formatted_semantic_tokens(&mut self, content: String) -> Vec<u32> {
        let file = match self.formatted_file {
            Some(file) => {
                self.db.set_file_content(file, content.into());
                file
            }
            None => {
                let file = self.db.add_file(content.into());
                self.formatted_file = Some(file);
                file
            }
        };
        encode_semantic_tokens(&self.db, file.into())
    }

    pub fn semantic_tokens_legend() -> Result<JsValue, Error> {
        let legend = SemanticTokensLegend {
            token_types: SEMANTIC_TOKEN_TYPES.to_vec(),
            token_modifiers: SEMANTIC_TOKEN_MODIFIERS.to_vec(),
        };
        serde_wasm_bindgen::to_value(&legend).map_err(into_error)
    }

    pub fn extension_sql(name: &str) -> Option<String> {
        BundledExtension::from_name(name).map(|extension| extension.sql().to_string())
    }

    pub fn completion(&self, line: u32, col: u32) -> Result<JsValue, Error> {
        let position = self.position(line, col)?;
        let items = squawk_ide::completion::completion(&self.db, position);

        let converted: Vec<WasmCompletionItem> = items
            .into_iter()
            .map(|item| WasmCompletionItem {
                label: item.label,
                kind: match item.kind {
                    squawk_ide::completion::CompletionItemKind::Keyword => "keyword",
                    squawk_ide::completion::CompletionItemKind::Table => "table",
                    squawk_ide::completion::CompletionItemKind::Column => "column",
                    squawk_ide::completion::CompletionItemKind::Function => "function",
                    squawk_ide::completion::CompletionItemKind::Schema => "schema",
                    squawk_ide::completion::CompletionItemKind::Type => "type",
                    squawk_ide::completion::CompletionItemKind::Snippet => "snippet",
                    squawk_ide::completion::CompletionItemKind::Operator => "operator",
                }
                .to_string(),
                detail: item.detail,
                insert_text: item.insert_text,
                insert_text_format: item.insert_text_format.map(|fmt| {
                    match fmt {
                        squawk_ide::completion::CompletionInsertTextFormat::PlainText => {
                            "plainText"
                        }
                        squawk_ide::completion::CompletionInsertTextFormat::Snippet => "snippet",
                    }
                    .to_string()
                }),
                trigger_completion_after_insert: item.trigger_completion_after_insert,
            })
            .collect();

        serde_wasm_bindgen::to_value(&converted).map_err(into_error)
    }
}

fn file_string(file_id: FileId) -> Cow<'static, str> {
    match file_id {
        FileId::Builtins => Cow::Borrowed("builtins"),
        FileId::Extension(extension) => Cow::Owned(format!("extension:{}", extension.name())),
        FileId::File(_) | FileId::Completion { .. } => Cow::Borrowed("current"),
    }
}

fn into_error<E: std::fmt::Display>(err: E) -> Error {
    Error::new(&err.to_string())
}

fn location_range(db: &Database, loc: InFile<TextRange>) -> LocationRange {
    let line_index = db::line_index(db, loc.file_id);
    let start = line_index.line_col(loc.value.start());
    let end = line_index.line_col(loc.value.end());
    let start_wide = line_index
        .to_wide(squawk_line_index::WideEncoding::Utf16, start)
        .unwrap();
    let end_wide = line_index
        .to_wide(squawk_line_index::WideEncoding::Utf16, end)
        .unwrap();

    LocationRange {
        file: file_string(loc.file_id).into_owned(),
        start_line: start_wide.line,
        start_column: start_wide.col,
        end_line: end_wide.line,
        end_column: end_wide.col,
    }
}

fn position_to_offset(
    db: &Database,
    file: FileId,
    line: u32,
    col: u32,
) -> Result<InFile<squawk_rowan::TextSize>, Error> {
    let line_index = db::line_index(db, file);
    let offset = utf16_position_offset(line_index, line, col)
        .ok_or_else(|| Error::new("Invalid position"))?;
    Ok(InFile::new(file, offset))
}

fn utf16_position_offset(line_index: &LineIndex, line: u32, col: u32) -> Option<TextSize> {
    let line_range = line_index.line(line)?;
    let col = line_index
        .to_utf8(
            squawk_line_index::WideEncoding::Utf16,
            squawk_line_index::WideLineCol { line, col },
        )
        .map_or(line_range.len(), |line_col| TextSize::from(line_col.col));
    let offset = line_range.start() + col.min(line_range.len());
    line_index.try_line_col(offset)?;
    Some(offset)
}

fn convert_document_symbol(
    line_index: &LineIndex,
    symbol: squawk_ide::document_symbols::DocumentSymbol,
) -> WasmDocumentSymbol {
    let full_start = line_index.line_col(symbol.full_range.start());
    let full_end = line_index.line_col(symbol.full_range.end());
    let full_start_wide = line_index
        .to_wide(squawk_line_index::WideEncoding::Utf16, full_start)
        .unwrap();
    let full_end_wide = line_index
        .to_wide(squawk_line_index::WideEncoding::Utf16, full_end)
        .unwrap();

    let focus_start = line_index.line_col(symbol.focus_range.start());
    let focus_end = line_index.line_col(symbol.focus_range.end());
    let focus_start_wide = line_index
        .to_wide(squawk_line_index::WideEncoding::Utf16, focus_start)
        .unwrap();
    let focus_end_wide = line_index
        .to_wide(squawk_line_index::WideEncoding::Utf16, focus_end)
        .unwrap();

    WasmDocumentSymbol {
        name: symbol.name,
        detail: symbol.detail,
        kind: match symbol.kind {
            squawk_ide::document_symbols::DocumentSymbolKind::Schema => "schema",
            squawk_ide::document_symbols::DocumentSymbolKind::Table => "table",
            squawk_ide::document_symbols::DocumentSymbolKind::View => "view",
            squawk_ide::document_symbols::DocumentSymbolKind::MaterializedView => {
                "materialized_view"
            }
            squawk_ide::document_symbols::DocumentSymbolKind::Function => "function",
            squawk_ide::document_symbols::DocumentSymbolKind::Aggregate => "aggregate",
            squawk_ide::document_symbols::DocumentSymbolKind::Procedure => "procedure",
            squawk_ide::document_symbols::DocumentSymbolKind::EventTrigger => "event_trigger",
            squawk_ide::document_symbols::DocumentSymbolKind::Role => "role",
            squawk_ide::document_symbols::DocumentSymbolKind::Rule => "rule",
            squawk_ide::document_symbols::DocumentSymbolKind::Policy => "policy",
            squawk_ide::document_symbols::DocumentSymbolKind::PropertyGraph => "property_graph",
            squawk_ide::document_symbols::DocumentSymbolKind::Type => "type",
            squawk_ide::document_symbols::DocumentSymbolKind::Enum => "enum",
            squawk_ide::document_symbols::DocumentSymbolKind::Index => "index",
            squawk_ide::document_symbols::DocumentSymbolKind::Domain => "domain",
            squawk_ide::document_symbols::DocumentSymbolKind::Sequence => "sequence",
            squawk_ide::document_symbols::DocumentSymbolKind::Statistics => "statistics",
            squawk_ide::document_symbols::DocumentSymbolKind::Trigger => "trigger",
            squawk_ide::document_symbols::DocumentSymbolKind::Tablespace => "tablespace",
            squawk_ide::document_symbols::DocumentSymbolKind::Database => "database",
            squawk_ide::document_symbols::DocumentSymbolKind::Server => "server",
            squawk_ide::document_symbols::DocumentSymbolKind::Extension => "extension",
            squawk_ide::document_symbols::DocumentSymbolKind::OperatorClass => "operator_class",
            squawk_ide::document_symbols::DocumentSymbolKind::OperatorFamily => "operator_family",
            squawk_ide::document_symbols::DocumentSymbolKind::Operator => "operator",
            squawk_ide::document_symbols::DocumentSymbolKind::Publication => "publication",
            squawk_ide::document_symbols::DocumentSymbolKind::Subscription => "subscription",
            squawk_ide::document_symbols::DocumentSymbolKind::Column => "column",
            squawk_ide::document_symbols::DocumentSymbolKind::Variant => "variant",
            squawk_ide::document_symbols::DocumentSymbolKind::Cursor => "cursor",
            squawk_ide::document_symbols::DocumentSymbolKind::PreparedStatement => {
                "prepared_statement"
            }
            squawk_ide::document_symbols::DocumentSymbolKind::Channel => "channel",
            squawk_ide::document_symbols::DocumentSymbolKind::Savepoint => "savepoint",
        }
        .to_string(),
        start_line: full_start_wide.line,
        start_column: full_start_wide.col,
        end_line: full_end_wide.line,
        end_column: full_end_wide.col,
        selection_start_line: focus_start_wide.line,
        selection_start_column: focus_start_wide.col,
        selection_end_line: focus_end_wide.line,
        selection_end_column: focus_end_wide.col,
        children: symbol
            .children
            .into_iter()
            .map(|child| convert_document_symbol(line_index, child))
            .collect(),
    }
}

fn convert_fix(line_index: &LineIndex, fix: squawk_diagnostics::Fix) -> Fix {
    let edits = fix
        .edits
        .into_iter()
        .map(|edit| {
            let start_pos = line_index.line_col(edit.text_range.start());
            let end_pos = line_index.line_col(edit.text_range.end());
            let start_wide = line_index
                .to_wide(squawk_line_index::WideEncoding::Utf16, start_pos)
                .unwrap();
            let end_wide = line_index
                .to_wide(squawk_line_index::WideEncoding::Utf16, end_pos)
                .unwrap();

            TextEdit {
                start_line_number: start_wide.line,
                start_column: start_wide.col,
                end_line_number: end_wide.line,
                end_column: end_wide.col,
                text: edit.text.unwrap_or_default(),
            }
        })
        .collect();

    Fix {
        title: fix.title,
        edits,
    }
}

#[expect(unused)]
#[derive(Serialize)]
enum Severity {
    Hint,
    Info,
    Warning,
    Error,
}

#[derive(Serialize)]
struct LintError {
    severity: Severity,
    code: String,
    message: Cow<'static, str>,
    start_line_number: u32,
    start_column: u32,
    end_line_number: u32,
    end_column: u32,
    range_start: usize,
    range_end: usize,
    messages: Vec<SubMessage>,
    fix: Option<Fix>,
}

#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
enum SubMessageLabel {
    Help,
    Note,
}

#[derive(Serialize)]
struct SubMessage {
    label: SubMessageLabel,
    text: Cow<'static, str>,
}

impl SubMessage {
    fn new(label: SubMessageLabel, text: impl Into<Cow<'static, str>>) -> Self {
        SubMessage {
            label,
            text: text.into(),
        }
    }
}

#[derive(Serialize)]
struct Fix {
    title: Cow<'static, str>,
    edits: Vec<TextEdit>,
}

#[derive(Serialize)]
struct TextEdit {
    start_line_number: u32,
    start_column: u32,
    end_line_number: u32,
    end_column: u32,
    text: Cow<'static, str>,
}

#[derive(Serialize)]
struct LocationRange {
    file: String,
    start_line: u32,
    start_column: u32,
    end_line: u32,
    end_column: u32,
}

#[derive(Serialize)]
struct WasmCodeAction {
    title: String,
    edits: Vec<TextEdit>,
    kind: String,
}

#[derive(Serialize)]
struct WasmHover {
    snippet: String,
    substitutions: Option<String>,
    comment: Option<String>,
}

#[derive(Serialize)]
struct WasmDocumentSymbol {
    name: String,
    detail: Option<String>,
    kind: String,
    start_line: u32,
    start_column: u32,
    end_line: u32,
    end_column: u32,
    selection_start_line: u32,
    selection_start_column: u32,
    selection_end_line: u32,
    selection_end_column: u32,
    children: Vec<WasmDocumentSymbol>,
}

#[derive(Serialize)]
struct WasmInlayHint {
    line: u32,
    column: u32,
    label: String,
    kind: String,
}

#[derive(Serialize)]
struct WasmFoldingRange {
    start_line: u32,
    end_line: u32,
    kind: String,
}

#[derive(Serialize)]
struct WasmSelectionRange {
    start_line: u32,
    start_column: u32,
    end_line: u32,
    end_column: u32,
}

#[derive(Serialize)]
struct SemanticTokensLegend {
    #[serde(rename = "tokenTypes")]
    token_types: Vec<&'static str>,
    #[serde(rename = "tokenModifiers")]
    token_modifiers: Vec<&'static str>,
}

#[derive(Serialize)]
struct WasmCompletionItem {
    label: String,
    kind: String,
    detail: Option<String>,
    insert_text: Option<String>,
    insert_text_format: Option<String>,
    trigger_completion_after_insert: bool,
}

#[derive(Deserialize)]
struct Position {
    line: u32,
    column: u32,
}

#[cfg(test)]
mod tests {
    use squawk_ide::db::Database;
    use squawk_line_index::{LineIndex, UniversalNewlines};
    use squawk_rowan::TextSize;
    use squawk_sema::file::InFile;

    use super::{SquawkDatabase, location_range, utf16_position_offset};

    #[test]
    fn position_inside_surrogate_pair() {
        let line_index = LineIndex::new("select '🦀';");
        assert_eq!(
            utf16_position_offset(&line_index, 0, 8),
            Some(TextSize::new(8))
        );
        assert_eq!(utf16_position_offset(&line_index, 0, 9), None);
        assert_eq!(
            utf16_position_offset(&line_index, 0, 10),
            Some(TextSize::new(12))
        );
    }

    #[test]
    fn position_past_end_of_line() {
        let line_index = LineIndex::new("select 1;\nselect 2;");
        assert_eq!(
            utf16_position_offset(&line_index, 0, 100),
            Some(TextSize::new(10))
        );
        assert_eq!(
            utf16_position_offset(&line_index, 1, 100),
            Some(TextSize::new(19))
        );
        assert_eq!(utf16_position_offset(&line_index, 2, 0), None);
    }

    #[test]
    fn goto_definition_extension_function() {
        let mut db = Database::default();
        let sql = "create extension h3;\nselect h3_get_num_cells(5);\n";
        let file = db.add_file(sql.into());
        let offset = TextSize::try_from(sql.find("h3_get_num_cells").unwrap()).unwrap();
        let locations =
            squawk_ide::goto_definition::goto_definition(&db, InFile::new(file, offset));
        let [loc] = locations.as_slice() else {
            panic!("expected single definition, got {locations:?}");
        };
        let range = location_range(&db, *loc);
        assert_eq!(range.file, "extension:h3");
        let ext_sql = SquawkDatabase::extension_sql("h3").unwrap();
        let line = ext_sql
            .universal_newlines()
            .nth(range.start_line as usize)
            .unwrap();
        assert!(
            line.as_str().contains("h3_get_num_cells"),
            "got line: {}",
            line.as_str()
        );
    }
}
