use squawk_rowan::{NodeOrToken, TextRange, TextSize, WalkEvent};
use squawk_syntax::{
    SyntaxKind, SyntaxNode, SyntaxToken,
    ast::{self, AstNode, NameLike},
    match_ast,
    quote::{
        dollar_quote_tag, strip_dollar_quotes, strip_prefixed_quotes, strip_quotes,
        strip_unicode_esc_prefix,
    },
};

use squawk_sema::file::{FileId, InFile, InIrFile, IrFileId};
use squawk_sema::ir::{Item, Resolution, TableId, TableKind};
use squawk_sema::semantic_index::SemanticIndex;

use squawk_ide_db::{Db, parse, semantic_index};

pub fn semantic_tokens(
    db: &dyn Db,
    file_id: FileId,
    range_to_highlight: Option<TextRange>,
) -> Vec<SemanticToken> {
    semantic_tokens_with_index(
        semantic_index(db, file_id),
        squawk_sema::file::InFile::new(file_id, &parse(db, file_id).tree()),
        range_to_highlight,
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SemanticToken {
    pub range: TextRange,
    pub token_type: SemanticTokenType,
    pub modifiers: Option<SemanticTokenModifier>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SemanticTokenModifier {
    Definition,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SemanticTokenType {
    Keyword,
    String,
    Bool,
    Number,
    Function,
    Operator,
    Punctuation,
    Name,
    NameRef,
    Comment,
    Column,
    Type,
    Parameter,
    PositionalParam,
    PropertyGraph,
    Table,
    Schema,
    Window,
    JsonPath,
    Index,
    Constraint,
    Trigger,
    Rule,
    Role,
    Policy,
    AccessMethod,
    EventTrigger,
    Language,
    ForeignDataWrapper,
    Server,
    Conversion,
    OperatorFamily,
    OperatorClass,
    Statistics,
    TextSearch,
    Publication,
    Subscription,
    Collation,
    Tablespace,
    Database,
    Extension,
    Savepoint,
    Cursor,
    PreparedTransaction,
    PreparedStatement,
    Channel,
    EnumMember,
}

pub(crate) fn semantic_tokens_with_index(
    index: &SemanticIndex,
    file: InFile<&ast::SourceFile>,
    range: Option<TextRange>,
) -> Vec<SemanticToken> {
    let root = file.value.syntax();
    let mut highlighter = Highlighter {
        index,
        range: range.unwrap_or_else(|| root.text_range()),
        tokens: vec![],
    };
    highlighter.items(file.file_id);
    highlighter.syntax(file.file_id.into(), root);
    for (body_id, body) in index.bodies.iter_local() {
        if index.file(body.parent) != file.file_id {
            continue;
        }
        highlighter.syntax(IrFileId::Body(body_id), &body.sql.syntax());
    }
    highlighter.finish()
}

struct Highlighter<'a> {
    index: &'a SemanticIndex,
    range: TextRange,
    tokens: Vec<SemanticToken>,
}

impl Highlighter<'_> {
    fn finish(mut self) -> Vec<SemanticToken> {
        self.tokens
            .sort_by_key(|token| (token.range.start(), token.range.end()));
        let mut end = TextSize::new(0);
        self.tokens.retain(|token| {
            let keep = token.range.start() >= end;
            if keep {
                end = token.range.end();
            }
            keep
        });
        self.tokens
    }

    fn items(&mut self, file_id: FileId) {
        let index = self.index;
        for item in index.file_items(file_id) {
            let Some(token_type) = self.item_type(item.value.item) else {
                continue;
            };
            let modifiers = if let Item::Reference(_) = item.value.item {
                None
            } else {
                Some(SemanticTokenModifier::Definition)
            };
            self.push(file_id.into(), item.value.range, token_type, modifiers);
        }
    }

    fn item_type(&self, item: Item) -> Option<SemanticTokenType> {
        match item {
            Item::Reference(reference) => {
                self.resolution_type(self.index.references[reference].resolution)
            }
            Item::Cte(_) | Item::Source(_) | Item::GraphElement(_) => {
                Some(SemanticTokenType::Table)
            }
            Item::Column(_) => Some(SemanticTokenType::Column),
            Item::Table(table) => Some(self.table_type(table)),
            Item::Function(_) => Some(SemanticTokenType::Function),
            Item::Param(_) => Some(SemanticTokenType::Parameter),
            Item::Type(_) => Some(SemanticTokenType::Type),
            Item::Schema(_) => Some(SemanticTokenType::Schema),
            Item::GraphLabel(_) | Item::GraphProperty(_) => Some(SemanticTokenType::Name),
            Item::Window(_) => Some(SemanticTokenType::Window),
            Item::JsonPath(_) => Some(SemanticTokenType::JsonPath),
            Item::Index(_) => Some(SemanticTokenType::Index),
            Item::Constraint(_) => Some(SemanticTokenType::Constraint),
            Item::Trigger(_) => Some(SemanticTokenType::Trigger),
            Item::Rule(_) => Some(SemanticTokenType::Rule),
            Item::Role(_) => Some(SemanticTokenType::Role),
            Item::Policy(_) => Some(SemanticTokenType::Policy),
            Item::AccessMethod(_) => Some(SemanticTokenType::AccessMethod),
            Item::EventTrigger(_) => Some(SemanticTokenType::EventTrigger),
            Item::Language(_) => Some(SemanticTokenType::Language),
            Item::ForeignDataWrapper(_) => Some(SemanticTokenType::ForeignDataWrapper),
            Item::Server(_) => Some(SemanticTokenType::Server),
            Item::Conversion(_) => Some(SemanticTokenType::Conversion),
            Item::OperatorFamily(_) => Some(SemanticTokenType::OperatorFamily),
            Item::OperatorClass(_) => Some(SemanticTokenType::OperatorClass),
            Item::Statistics(_) => Some(SemanticTokenType::Statistics),
            Item::TextSearch(_) => Some(SemanticTokenType::TextSearch),
            Item::Publication(_) => Some(SemanticTokenType::Publication),
            Item::Subscription(_) => Some(SemanticTokenType::Subscription),
            Item::Collation(_) => Some(SemanticTokenType::Collation),
            Item::Tablespace(_) => Some(SemanticTokenType::Tablespace),
            Item::Database(_) => Some(SemanticTokenType::Database),
            Item::Extension(_) => Some(SemanticTokenType::Extension),
            Item::Savepoint(_) => Some(SemanticTokenType::Savepoint),
            Item::Cursor(_) => Some(SemanticTokenType::Cursor),
            Item::PreparedTransaction(_) => Some(SemanticTokenType::PreparedTransaction),
            Item::PreparedStatement(_) => Some(SemanticTokenType::PreparedStatement),
            Item::Channel(_) => Some(SemanticTokenType::Channel),
            Item::EnumLabel(_) => Some(SemanticTokenType::EnumMember),
            Item::Operator(_) => Some(SemanticTokenType::Operator),
            Item::TransactionBegin(_)
            | Item::TransactionEnd(_)
            | Item::CaseKeyword(_)
            | Item::Star(_) => None,
        }
    }

    fn resolution_type(&self, resolution: Resolution) -> Option<SemanticTokenType> {
        match resolution {
            Resolution::Source(_) | Resolution::Cte(_) | Resolution::GraphElement(_) => {
                Some(SemanticTokenType::Table)
            }
            Resolution::Column { .. } | Resolution::SystemColumn { .. } => {
                Some(SemanticTokenType::Column)
            }
            Resolution::Table(table) => Some(self.table_type(table)),
            Resolution::Function(_) => Some(SemanticTokenType::Function),
            Resolution::Param(_) => Some(SemanticTokenType::Parameter),
            Resolution::Type(_) => Some(SemanticTokenType::Type),
            Resolution::Schema(_) => Some(SemanticTokenType::Schema),
            Resolution::GraphLabel(_) | Resolution::GraphProperty(_) => {
                Some(SemanticTokenType::Name)
            }
            Resolution::Window(_) => Some(SemanticTokenType::Window),
            Resolution::JsonPath(_) => Some(SemanticTokenType::JsonPath),
            Resolution::Index(_) => Some(SemanticTokenType::Index),
            Resolution::Constraint(_) => Some(SemanticTokenType::Constraint),
            Resolution::Trigger(_) => Some(SemanticTokenType::Trigger),
            Resolution::Rule(_) => Some(SemanticTokenType::Rule),
            Resolution::Role(_) => Some(SemanticTokenType::Role),
            Resolution::Policy(_) => Some(SemanticTokenType::Policy),
            Resolution::AccessMethod(_) => Some(SemanticTokenType::AccessMethod),
            Resolution::EventTrigger(_) => Some(SemanticTokenType::EventTrigger),
            Resolution::Language(_) => Some(SemanticTokenType::Language),
            Resolution::ForeignDataWrapper(_) => Some(SemanticTokenType::ForeignDataWrapper),
            Resolution::Server(_) => Some(SemanticTokenType::Server),
            Resolution::Conversion(_) => Some(SemanticTokenType::Conversion),
            Resolution::OperatorFamily(_) => Some(SemanticTokenType::OperatorFamily),
            Resolution::OperatorClass(_) => Some(SemanticTokenType::OperatorClass),
            Resolution::Statistics(_) => Some(SemanticTokenType::Statistics),
            Resolution::TextSearch(_) => Some(SemanticTokenType::TextSearch),
            Resolution::Publication(_) => Some(SemanticTokenType::Publication),
            Resolution::Subscription(_) => Some(SemanticTokenType::Subscription),
            Resolution::Collation(_) => Some(SemanticTokenType::Collation),
            Resolution::Tablespace(_) => Some(SemanticTokenType::Tablespace),
            Resolution::Database(_) => Some(SemanticTokenType::Database),
            Resolution::Extension(_) => Some(SemanticTokenType::Extension),
            Resolution::Savepoint(_) => Some(SemanticTokenType::Savepoint),
            Resolution::Cursor(_) => Some(SemanticTokenType::Cursor),
            Resolution::PreparedTransaction(_) => Some(SemanticTokenType::PreparedTransaction),
            Resolution::PreparedStatement(_) => Some(SemanticTokenType::PreparedStatement),
            Resolution::Channel(_) => Some(SemanticTokenType::Channel),
            Resolution::EnumLabel(_) => Some(SemanticTokenType::EnumMember),
            Resolution::Operator(_) => Some(SemanticTokenType::Operator),
            Resolution::Unknown | Resolution::Unresolved | Resolution::Ambiguous => None,
        }
    }

    fn table_type(&self, table: TableId) -> SemanticTokenType {
        match self.index.tables[table].kind {
            TableKind::PropertyGraph => SemanticTokenType::PropertyGraph,
            TableKind::Table
            | TableKind::ForeignTable
            | TableKind::View
            | TableKind::MaterializedView
            | TableKind::Sequence => SemanticTokenType::Table,
        }
    }

    fn syntax(&mut self, file_id: IrFileId, root: &SyntaxNode) {
        let mut preorder = root.preorder_with_tokens();
        while let Some(event) = preorder.next() {
            let WalkEvent::Enter(element) = event else {
                continue;
            };
            if self
                .original_range(file_id, element.text_range())
                .intersect(self.range)
                .is_none()
            {
                preorder.skip_subtree();
                continue;
            }
            match element {
                NodeOrToken::Node(node) => {
                    if let Some(literal) = ast::Literal::cast(node.clone())
                        && literal.is_sql_body()
                    {
                        self.sql_body_literal(file_id, &literal);
                        preorder.skip_subtree();
                        continue;
                    }
                    self.node(file_id, &node);
                }
                NodeOrToken::Token(token) => self.token(file_id, &token),
            }
        }
    }

    fn node(&mut self, file_id: IrFileId, node: &SyntaxNode) {
        match_ast! {
            match node {
                ast::Type(ty) => self.ty(file_id, ty),
                ast::ParamMode(mode) => self.param_mode(file_id, mode),
                ast::LikeClause(like_clause) => {
                    self.keyword(file_id, like_clause.like_token());
                },
                ast::NotNullConstraint(not_null_constraint) => {
                    self.keyword(file_id, not_null_constraint.not_token());
                },
                ast::PartitionForValuesIn(partition_for_values_in) => {
                    self.keyword(file_id, partition_for_values_in.in_token());
                },
                ast::RoleNameRef(name_ref) => {
                    if name_ref.is_public() {
                        self.keyword(file_id, name_ref.ident_token());
                    }
                },
                ast::ParallelFuncOption(option) => {
                    self.contextual_keyword(file_id, option.ident_token(), PARALLEL_MODES);
                },
                ast::AttributeOption(option) => {
                    if let Some(name) = option.name()
                        && let Some(words) = attribute_option_values(&name.text())
                        && let Some(ast::FuncType::Type(ast::Type::PathType(path_type))) =
                            option.attribute_value().and_then(|value| value.func_type())
                        && path_type.arg_list().is_none()
                        && let Some(path) = path_type.path_ref()
                        && path.qualifier().is_none()
                        && let Some(segment) = path.segment()
                    {
                        self.contextual_keyword(file_id, segment.ident_token(), words);
                    }
                },
                ast::StorageMode(mode) => {
                    self.contextual_keyword(file_id, mode.ident_token(), STORAGE_MODES);
                },
                ast::StatisticsKind(kind) => {
                    self.contextual_keyword(file_id, kind.ident_token(), STATISTICS_KINDS);
                },
                ast::AsPolicyType(policy_type) => {
                    self.contextual_keyword(file_id, policy_type.ident_token(), POLICY_TYPES);
                },
                ast::RoleOptionGeneric(option) => {
                    self.contextual_keyword(file_id, option.ident_token(), ROLE_OPTIONS);
                },
                ast::JsonEncoding(encoding) => {
                    self.contextual_keyword(file_id, encoding.ident_token(), JSON_ENCODINGS);
                },
                _ => (),
            }
        }
    }

    fn sql_body_literal(&mut self, file_id: IrFileId, literal: &ast::Literal) {
        let mut after_uescape = false;
        for element in literal.syntax().children_with_tokens() {
            let Some(token) = element.into_token() else {
                continue;
            };
            if token.kind() == SyntaxKind::UESCAPE_KW {
                after_uescape = true;
            }
            if !after_uescape && let Some(delimiters) = string_token_delimiters(&token) {
                self.push(file_id, delimiters.open, SemanticTokenType::String, None);
                self.push(file_id, delimiters.close, SemanticTokenType::String, None);
            } else {
                self.token(file_id, &token);
            }
        }
    }

    fn token(&mut self, file_id: IrFileId, token: &SyntaxToken) {
        if token.kind() == SyntaxKind::POSITIONAL_PARAM {
            self.push(
                file_id,
                token.text_range(),
                SemanticTokenType::PositionalParam,
                None,
            );
            return;
        }
        let Some(token_type) = lexical_token_type(token.kind()) else {
            return;
        };
        let token_type = if token_type == SemanticTokenType::Keyword && keyword_used_as_name(token)
        {
            SemanticTokenType::NameRef
        } else {
            token_type
        };
        self.push(file_id, token.text_range(), token_type, None);
    }

    fn param_mode(&mut self, file_id: IrFileId, mode: ast::ParamMode) {
        match mode {
            ast::ParamMode::ParamIn(param_in) => self.keyword(file_id, param_in.in_token()),
            ast::ParamMode::ParamInOut(param_in_out) => {
                self.keyword(file_id, param_in_out.in_token());
                self.keyword(file_id, param_in_out.inout_token());
                self.keyword(file_id, param_in_out.out_token());
            }
            ast::ParamMode::ParamOut(param_out) => self.keyword(file_id, param_out.out_token()),
            ast::ParamMode::ParamVariadic(param_variadic) => {
                self.keyword(file_id, param_variadic.variadic_token());
            }
        }
    }

    fn ty(&mut self, file_id: IrFileId, ty: ast::Type) {
        match ty {
            ast::Type::ArrayType(_) => {}
            ast::Type::SetofType(setof_type) => {
                self.type_keyword(file_id, setof_type.setof_token());
            }
            ast::Type::BitType(bit_type) => {
                self.type_keyword(file_id, bit_type.bit_token());
            }
            ast::Type::BitVaryingType(bit_varying_type) => {
                self.type_keyword(file_id, bit_varying_type.bit_token());
                self.type_keyword(file_id, bit_varying_type.varying_token());
            }
            ast::Type::VarcharType(varchar_type) => {
                self.type_keyword(file_id, varchar_type.national_token());
                self.type_keyword(
                    file_id,
                    varchar_type
                        .varchar_token()
                        .or_else(|| varchar_type.nchar_token())
                        .or_else(|| varchar_type.character_token())
                        .or_else(|| varchar_type.char_token()),
                );
                self.type_keyword(file_id, varchar_type.varying_token());
            }
            ast::Type::CharacterType(character_type) => {
                self.type_keyword(file_id, character_type.national_token());
                self.type_keyword(
                    file_id,
                    character_type
                        .nchar_token()
                        .or_else(|| character_type.character_token())
                        .or_else(|| character_type.char_token()),
                );
            }
            ast::Type::DoubleType(double_type) => {
                self.type_keyword(file_id, double_type.double_token());
                self.type_keyword(file_id, double_type.precision_token());
            }
            ast::Type::IntervalType(interval_type) => {
                self.type_keyword(file_id, interval_type.interval_token());
            }
            ast::Type::PathType(_) => {}
            ast::Type::TimeType(time_type) => {
                self.type_keyword(file_id, time_type.time_token());
                if let Some(timezone) = time_type.timezone() {
                    self.timezone(file_id, timezone);
                }
            }
            ast::Type::TimestampType(timestamp_type) => {
                self.type_keyword(file_id, timestamp_type.timestamp_token());
                if let Some(timezone) = timestamp_type.timezone() {
                    self.timezone(file_id, timezone);
                }
            }
        }
    }

    fn timezone(&mut self, file_id: IrFileId, timezone: ast::Timezone) {
        match timezone {
            ast::Timezone::WithTimezone(with_timezone) => {
                self.type_keyword(file_id, with_timezone.with_token());
                self.type_keyword(file_id, with_timezone.time_token());
                self.type_keyword(file_id, with_timezone.zone_token());
            }
            ast::Timezone::WithoutTimezone(without_timezone) => {
                self.type_keyword(file_id, without_timezone.without_token());
                self.type_keyword(file_id, without_timezone.time_token());
                self.type_keyword(file_id, without_timezone.zone_token());
            }
        }
    }

    fn contextual_keyword(
        &mut self,
        file_id: IrFileId,
        token: Option<SyntaxToken>,
        words: &[&str],
    ) {
        if let Some(token) = token
            && words
                .iter()
                .any(|word| token.text().eq_ignore_ascii_case(word))
        {
            self.keyword(file_id, Some(token));
        }
    }

    fn keyword(&mut self, file_id: IrFileId, token: Option<SyntaxToken>) {
        if let Some(token) = token {
            self.push(
                file_id,
                token.text_range(),
                SemanticTokenType::Keyword,
                None,
            );
        }
    }

    fn type_keyword(&mut self, file_id: IrFileId, token: Option<SyntaxToken>) {
        if let Some(token) = token {
            self.push(file_id, token.text_range(), SemanticTokenType::Type, None);
        }
    }

    fn push(
        &mut self,
        file_id: IrFileId,
        range: TextRange,
        token_type: SemanticTokenType,
        modifiers: Option<SemanticTokenModifier>,
    ) {
        let range = self.original_range(file_id, range);
        if range.is_empty() || range.intersect(self.range).is_none() {
            return;
        }
        self.tokens.push(SemanticToken {
            range,
            token_type,
            modifiers,
        });
    }

    fn original_range(&self, file_id: IrFileId, range: TextRange) -> TextRange {
        self.index.range(InIrFile::new(file_id, range)).value
    }
}

const PARALLEL_MODES: &[&str] = &["safe", "restricted", "unsafe"];

const STORAGE_MODES: &[&str] = &["plain", "external", "extended", "main"];

const FINALFUNC_MODIFY_MODES: &[&str] = &["read_only", "shareable", "read_write"];

const COLLATION_PROVIDERS: &[&str] = &["builtin", "icu", "libc"];

const STATISTICS_KINDS: &[&str] = &["ndistinct", "dependencies", "mcv"];

fn attribute_option_values(name: &str) -> Option<&'static [&'static str]> {
    match name {
        "parallel" => Some(PARALLEL_MODES),
        "storage" => Some(STORAGE_MODES),
        "finalfunc_modify" | "mfinalfunc_modify" => Some(FINALFUNC_MODIFY_MODES),
        "provider" => Some(COLLATION_PROVIDERS),
        _ => None,
    }
}

const POLICY_TYPES: &[&str] = &["permissive", "restrictive"];

const ROLE_OPTIONS: &[&str] = &[
    "superuser",
    "nosuperuser",
    "createrole",
    "nocreaterole",
    "replication",
    "noreplication",
    "createdb",
    "nocreatedb",
    "login",
    "nologin",
    "bypassrls",
    "nobypassrls",
    "noinherit",
];

const JSON_ENCODINGS: &[&str] = &["utf8", "utf16", "utf32"];

fn keyword_used_as_name(token: &SyntaxToken) -> bool {
    token.parent().is_some_and(|parent| {
        matches!(
            parent.kind(),
            SyntaxKind::ATTRIBUTE_NAME
                | SyntaxKind::ATTRIBUTE_NAMESPACE
                | SyntaxKind::COPY_OPTION_KEY
                | SyntaxKind::ELEMENT_TAG
                | SyntaxKind::EXPLAIN_OPTION_NAME
                | SyntaxKind::FOREIGN_OPTION_NAME
                | SyntaxKind::GRANT_ROLE_OPTION_NAME
                | SyntaxKind::OPTION_ITEM_KEY
                | SyntaxKind::VACUUM_OPTION_NAME
                | SyntaxKind::XML_PI_TARGET
        )
    })
}

struct StringDelimiters {
    open: TextRange,
    close: TextRange,
}

fn string_token_delimiters(token: &SyntaxToken) -> Option<StringDelimiters> {
    let range = token.text_range();
    let text = token.text();
    let (open_len, close_len) = match token.kind() {
        SyntaxKind::STRING => {
            strip_quotes(text)?;
            (TextSize::new(1), TextSize::new(1))
        }
        SyntaxKind::ESC_STRING => {
            strip_prefixed_quotes(text, ['e', 'E'])?;
            (TextSize::new(2), TextSize::new(1))
        }
        SyntaxKind::NATIONAL_STRING => {
            strip_prefixed_quotes(text, ['n', 'N'])?;
            (TextSize::new(2), TextSize::new(1))
        }
        SyntaxKind::UNICODE_ESC_STRING => {
            strip_unicode_esc_prefix(text)?;
            (TextSize::new(3), TextSize::new(1))
        }
        SyntaxKind::BIT_STRING => {
            strip_prefixed_quotes(text, ['b', 'B'])?;
            (TextSize::new(2), TextSize::new(1))
        }
        SyntaxKind::HEX_STRING => {
            strip_prefixed_quotes(text, ['x', 'X'])?;
            (TextSize::new(2), TextSize::new(1))
        }
        SyntaxKind::DOLLAR_QUOTED_STRING => {
            let tag = dollar_quote_tag(text)?;
            strip_dollar_quotes(text)?;
            let len = TextSize::try_from(tag.len() + 2).unwrap();
            (len, len)
        }
        _ => return None,
    };
    Some(StringDelimiters {
        open: TextRange::at(range.start(), open_len),
        close: TextRange::new(range.end() - close_len, range.end()),
    })
}

fn lexical_token_type(kind: SyntaxKind) -> Option<SemanticTokenType> {
    match kind {
        SyntaxKind::TRUE_KW | SyntaxKind::FALSE_KW => Some(SemanticTokenType::Bool),
        SyntaxKind::BIT_STRING
        | SyntaxKind::HEX_STRING
        | SyntaxKind::DOLLAR_QUOTED_STRING
        | SyntaxKind::ESC_STRING
        | SyntaxKind::NATIONAL_STRING
        | SyntaxKind::STRING
        | SyntaxKind::UNICODE_ESC_STRING => Some(SemanticTokenType::String),
        SyntaxKind::INT_NUMBER | SyntaxKind::NUMERIC_NUMBER => Some(SemanticTokenType::Number),
        SyntaxKind::COMMENT => Some(SemanticTokenType::Comment),
        SyntaxKind::IDENT => Some(SemanticTokenType::NameRef),
        _ if kind.is_keyword() => Some(SemanticTokenType::Keyword),
        _ if kind.is_punctuation() => Some(SemanticTokenType::Punctuation),
        _ if kind.is_operator() => Some(SemanticTokenType::Operator),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
