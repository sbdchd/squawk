use std::borrow::Cow;
use std::ops::Deref;

use rustc_hash::FxHashMap;
use smallvec::SmallVec;
use squawk_diagnostics::Fix;
use squawk_syntax::SyntaxNodePtr;
use squawk_syntax::ast::{self, AstNode};

use crate::arena::{IdxRange, LayeredArena};
use crate::constraint_index::ConstraintIndex;
use crate::extension_index::ExtensionIndex;
use crate::file::{FileId, FileRange, InFile, InIrFile, IrFileId, IrFileRange};
use crate::index_index::IndexIndex;
use crate::interner::{Interner, Name};
use crate::ir::{
    Body, Case, Channel, Column, ColumnId, ColumnOwner, Cte, Cursor, ElementTy, EnumLabel,
    EnumLabelId, FunctionId, Item, ItemRange, JsonPath, Merge, Param, ParamId, PreparedStatement,
    PreparedTransaction, Query, RefId, Reference, Savepoint, Scope, SearchPathChange, Source,
    SourceId, SourceKind, Star, Subscript, Substitution, TableId, Transaction, Transform, Ty,
    TypeId, TypeKind, TypeModifier, TypeStorage, Window,
};
use crate::keyed_index::{
    AccessMethodIndex, CastIndex, DatabaseIndex, EventTriggerIndex, ForeignDataWrapperIndex,
    GraphElementIndex, GraphLabelIndex, GraphPropertyIndex, LanguageIndex,
    OperatorFamilyMemberIndex, PolicyIndex, PublicationIndex, RoleIndex, RuleIndex, SchemaIndex,
    ServerIndex, SubscriptionIndex, TablespaceIndex, TriggerIndex,
};
use crate::qualified_index::{
    CollationIndex, ConversionIndex, FunctionIndex, OperatorClassIndex, OperatorFamilyIndex,
    OperatorIndex, TextSearchIndex,
};
use crate::sema_error::{ErrorArg, ErrorCandidate, ErrorParam, ForeignKeyPair, SemaError, TyName};
use crate::statistics_index::StatisticsIndex;
use crate::table_index::TableIndex;
use crate::type_index::TypeIndex;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DiagnosticKind {
    UnresolvedColumn,
    UnresolvedRelation,
    UnresolvedTable,
    AmbiguousColumn,
    AmbiguousFunction,
    AmbiguousOperator,
    UnresolvedParam,
    UnresolvedFunction,
    UnresolvedType,
    UnresolvedWindow,
    UnresolvedJsonPath,
    UnresolvedIndex,
    UnresolvedConstraint,
    UnresolvedTrigger,
    UnresolvedRule,
    UnresolvedRole,
    UnresolvedPolicy,
    UnresolvedAccessMethod,
    UnresolvedEventTrigger,
    UnresolvedLanguage,
    UnresolvedForeignDataWrapper,
    UnresolvedServer,
    UnresolvedConversion,
    UnresolvedOperatorFamily,
    UnresolvedOperatorClass,
    UnresolvedStatistics,
    UnresolvedTextSearch,
    UnresolvedPublication,
    UnresolvedSubscription,
    UnresolvedGraphElement,
    UnresolvedGraphLabel,
    UnresolvedEnumLabel,
    UnresolvedGraphProperty,
    UnresolvedCollation,
    UnresolvedSchema,
    InvalidSchemaDefinition,
    UnresolvedTablespace,
    UnresolvedDatabase,
    UnresolvedExtension,
    UnresolvedOperator,
    UnresolvedCast,
    UnresolvedTransform,
    UnresolvedSavepoint,
    UnresolvedCursor,
    UnresolvedPreparedTransaction,
    UnresolvedPreparedStatement,
    DuplicatePreparedStatement,
    DuplicateCursor,
    DependentObjectsStillExist,
    RequiredBySystem,
    TypedTableAlter,
    InvalidDomainConstraint,
    DuplicateRelation,
    DuplicateType,
    DuplicateColumn,
    ColumnCountMismatch,
    ArgumentCountMismatch,
    InvalidArgument,
    GroupingError,
    WindowingError,
    MisplacedMergeAction,
    DuplicateAssignment,
    DuplicateCte,
    DuplicateSource,
    DuplicateWindow,
    DuplicateParam,
    MultiplePrimaryKeys,
    InvalidForeignKey,
    InvalidConflictArbiter,
    MissingReturning,
    MissingColumnDefList,
    UnexpectedColumnDefList,
    MissingUniqueIndex,
    UniqueIndexNotSupported,
    DuplicateFunction,
    DuplicateConstraint,
    DuplicateTrigger,
    ReplaceConstraintTrigger,
    IncompatibleReplacement,
    GeneratedColumnWrite,
    DuplicateRule,
    DropReturnRule,
    RenameSelectRule,
    NotIdentityColumn,
    NotGeneratedColumn,
    ColumnDefaultNotAllowed,
    WrongTypeKind,
    TypeMismatch,
    WrongRelationKind,
    WrongRoutineKind,
    CannotChangeDatabase,
    CircularInheritance,
    CompositeMemberOfItself,
    DuplicateRole,
    DuplicatePolicy,
    DuplicateAccessMethod,
    AccessMethodKindMismatch,
    DuplicateEventTrigger,
    DuplicateLanguage,
    DuplicateForeignDataWrapper,
    DuplicateServer,
    DuplicateConversion,
    DuplicateOperatorFamily,
    DuplicateOperatorClass,
    DuplicateStatistics,
    DuplicateTextSearch,
    DuplicatePublication,
    DuplicateSubscription,
    DuplicateGraphElement,
    DuplicateGraphLabel,
    DuplicateEnumLabel,
    DuplicateGraphProperty,
    DuplicateCollation,
    DuplicateSchema,
    DuplicateTablespace,
    DuplicateDatabase,
    DuplicateExtension,
    DuplicateOperator,
    DuplicateTransform,
    MissingArrayType,
    InvalidTypeModifier,
    MissingDefaultOperatorClass,
    IndeterminateType,
    MissingShellType,
    InvalidOrdinal,
    InvalidLiteral,
    ValueOutOfRange,
    WrongReturnType,
    ConflictingNullability,
    FeatureNotSupported,
    InvalidColumnReference,
    InvalidTableDefinition,
    InvalidFunctionDefinition,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Diagnostic {
    pub range: FileRange,
    pub kind: DiagnosticKind,
    pub message: Cow<'static, str>,
    pub help: Option<Cow<'static, str>>,
    pub notes: Vec<Cow<'static, str>>,
    pub suggestion: Option<Suggestion>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Suggestion {
    pub message: Cow<'static, str>,
    pub fix: Fix,
}

#[derive(Debug)]
struct ErrorEntry {
    range: FileRange,
    error: SemaError,
}

#[derive(Clone, Copy)]
pub(crate) struct ErrorsCheckpoint(usize);

#[derive(Debug, Default)]
pub(crate) struct Errors {
    entries: Vec<ErrorEntry>,
    pub(crate) args: LayeredArena<ErrorArg>,
    pub(crate) candidates: LayeredArena<ErrorCandidate>,
    pub(crate) params: LayeredArena<ErrorParam>,
    pub(crate) names: LayeredArena<Name>,
    pub(crate) foreign_key_pairs: LayeredArena<ForeignKeyPair>,
}

impl Errors {
    pub(crate) fn push(&mut self, range: FileRange, error: SemaError) {
        self.entries.push(ErrorEntry { range, error });
    }

    pub(crate) fn checkpoint(&self) -> ErrorsCheckpoint {
        ErrorsCheckpoint(self.entries.len())
    }

    pub(crate) fn any_since(&self, checkpoint: ErrorsCheckpoint) -> bool {
        self.entries.len() > checkpoint.0
    }

    pub(crate) fn rollback(&mut self, checkpoint: ErrorsCheckpoint) {
        self.entries.truncate(checkpoint.0);
    }

    pub(crate) fn set_empty_array_cast(&mut self, range: FileRange, ty: TyName) {
        if let Some(entry) = self.entries.iter_mut().rev().find(|entry| {
            entry.range == range && matches!(entry.error, SemaError::EmptyArrayType { .. })
        }) {
            entry.error = SemaError::EmptyArrayType { cast: Some(ty) };
        }
    }

    pub(crate) fn shrink_to_fit(&mut self) {
        self.entries.shrink_to_fit();
        self.args.shrink_to_fit();
        self.candidates.shrink_to_fit();
        self.params.shrink_to_fit();
        self.names.shrink_to_fit();
        self.foreign_key_pairs.shrink_to_fit();
    }
}

pub struct TypeName<'a> {
    index: &'a IndexData,
    ty: Ty,
    as_of: AsOf,
}

impl std::fmt::Display for TypeName<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let TyName { name, array } = self.index.ty_name(self.ty);
        let element = match self.ty {
            Ty::Array(element) => element,
            Ty::Type(id) => ElementTy::Type(id),
            Ty::Table(id) => ElementTy::Table(id),
            Ty::Cte(id) => ElementTy::Cte(id),
        };
        let name = match element {
            ElementTy::Type(id) => {
                let current = ObjectName {
                    schema: self.index.types[id].schema,
                    name,
                };
                self.index
                    .object_name_at(Item::Type(id), current, self.as_of)
                    .name
            }
            ElementTy::Table(id) => {
                let current = ObjectName {
                    schema: self.index.tables[id].schema,
                    name,
                };
                self.index
                    .object_name_at(Item::Table(id), current, self.as_of)
                    .name
            }
            ElementTy::Cte(_) => name,
        };
        let suffix = if array { "[]" } else { "" };
        write!(f, "{}{suffix}", self.index.names.resolve(name))
    }
}

#[derive(Debug)]
pub struct SemanticIndex {
    // Wrap IndexData so we don't expose a mutable version of the SemanticIndex.
    // All mutation of it happens during lowering.
    data: IndexData,
}

impl From<IndexData> for SemanticIndex {
    fn from(data: IndexData) -> SemanticIndex {
        SemanticIndex { data }
    }
}

impl Deref for SemanticIndex {
    type Target = IndexData;

    fn deref(&self) -> &IndexData {
        &self.data
    }
}

#[derive(Debug)]
pub struct IndexData {
    pub names: Interner,
    pub tables: TableIndex,
    pub types: TypeIndex,
    pub functions: FunctionIndex,
    pub params: LayeredArena<Param>,
    pub ctes: LayeredArena<Cte>,
    pub queries: LayeredArena<Query>,
    pub scopes: LayeredArena<Scope>,
    pub sources: LayeredArena<Source>,
    pub columns: LayeredArena<Column>,
    pub(crate) column_owners: FxHashMap<ColumnId, ColumnOwner>,
    pub literal_types: FxHashMap<FileRange, Ty>,
    pub call_types: FxHashMap<RefId, Option<Ty>>,
    pub substitutions: LayeredArena<Substitution>,
    pub call_substitutions: FxHashMap<RefId, IdxRange<Substitution>>,
    pub(crate) merges: LayeredArena<Merge>,
    pub references: LayeredArena<Reference>,
    pub bodies: LayeredArena<Body>,
    pub windows: LayeredArena<Window>,
    pub json_paths: LayeredArena<JsonPath>,
    pub indexes: IndexIndex,
    pub constraints: ConstraintIndex,
    pub triggers: TriggerIndex,
    pub rules: RuleIndex,
    pub roles: RoleIndex,
    pub policies: PolicyIndex,
    pub access_methods: AccessMethodIndex,
    pub event_triggers: EventTriggerIndex,
    pub languages: LanguageIndex,
    pub foreign_data_wrappers: ForeignDataWrapperIndex,
    pub servers: ServerIndex,
    pub conversions: ConversionIndex,
    pub operator_families: OperatorFamilyIndex,
    pub operator_family_members: OperatorFamilyMemberIndex,
    pub operator_classes: OperatorClassIndex,
    pub statistics: StatisticsIndex,
    pub text_search: TextSearchIndex,
    pub publications: PublicationIndex,
    pub subscriptions: SubscriptionIndex,
    pub graph_elements: GraphElementIndex,
    pub graph_labels: GraphLabelIndex,
    pub enum_labels: LayeredArena<EnumLabel>,
    pub graph_properties: GraphPropertyIndex,
    pub collations: CollationIndex,
    pub schemas: SchemaIndex,
    pub tablespaces: TablespaceIndex,
    pub databases: DatabaseIndex,
    pub extensions: ExtensionIndex,
    pub operators: OperatorIndex,
    pub(crate) casts: CastIndex,
    pub(crate) transforms: LayeredArena<Transform>,
    pub savepoints: LayeredArena<Savepoint>,
    pub cursors: LayeredArena<Cursor>,
    pub transactions: LayeredArena<Transaction>,
    pub prepared_transactions: LayeredArena<PreparedTransaction>,
    pub prepared_statements: LayeredArena<PreparedStatement>,
    pub channels: LayeredArena<Channel>,
    pub cases: LayeredArena<Case>,
    pub stars: LayeredArena<Star>,
    pub star_columns: LayeredArena<ColumnId>,
    pub(crate) builtins: Option<&'static SemanticIndex>,
    pub(crate) items: Vec<InFile<ItemRange>>,
    pub(crate) search_paths: Vec<InFile<SearchPathChange>>,
    pub(crate) errors: Errors,
    pub(crate) renames: FxHashMap<Item, SmallVec<[NameVersion; 1]>>,
    pub(crate) object_names: FxHashMap<Item, SmallVec<[ObjectNameVersion; 1]>>,
    pub(crate) table_columns: FxHashMap<TableId, SmallVec<[ColumnsVersion; 1]>>,
    pub(crate) param_functions: FxHashMap<ParamId, FunctionId>,
    pub(crate) comments: FxHashMap<Item, Box<str>>,
    pub(crate) type_enum_labels: FxHashMap<TypeId, SmallVec<[EnumLabelId; 4]>>,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct NameVersion {
    pub(crate) until: RefId,
    pub(crate) name: IrFileRange,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObjectName {
    pub schema: Name,
    pub name: Name,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct ObjectNameVersion {
    pub(crate) until: RefId,
    pub(crate) name: ObjectName,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct ColumnsVersion {
    pub(crate) until: RefId,
    pub(crate) columns: IdxRange<Column>,
}

#[derive(Clone, Copy)]
pub enum AsOf {
    Ref(RefId),
    Def(FileRange),
    Latest,
}

impl IndexData {
    pub(crate) fn base_type(&self, mut ty: Ty) -> Option<Ty> {
        while let Ty::Type(id) = ty
            && self.types[id].kind == TypeKind::Domain
        {
            ty = self.types[id].base?;
        }
        Some(ty)
    }

    pub(crate) fn domain_type_modifier(&self, mut ty: Ty) -> TypeModifier {
        let mut modifier = TypeModifier::Unspecified;
        while let Ty::Type(id) = ty
            && self.types[id].kind == TypeKind::Domain
        {
            modifier = self.types[id].modifier;
            let Some(base) = self.types[id].base else {
                break;
            };
            ty = base;
        }
        modifier
    }

    pub(crate) fn is_toastable(&self, ty: Ty) -> Option<bool> {
        match self.base_type(ty)? {
            Ty::Type(id) => match self.types[id].kind {
                TypeKind::Shell => None,
                TypeKind::Type
                | TypeKind::Enum
                | TypeKind::Range
                | TypeKind::Multirange
                | TypeKind::Domain => Some(self.types[id].storage != TypeStorage::Plain),
            },
            Ty::Array(_) | Ty::Table(_) | Ty::Cte(_) => Some(true),
        }
    }

    pub(crate) fn is_collatable(&self, ty: Ty) -> Option<bool> {
        match self.base_type(ty)? {
            Ty::Type(id) => Some(self.types[id].collatable),
            Ty::Array(ElementTy::Type(id)) => self.is_collatable(Ty::Type(id)),
            Ty::Array(ElementTy::Table(_) | ElementTy::Cte(_)) | Ty::Table(_) | Ty::Cte(_) => {
                Some(false)
            }
        }
    }

    pub fn type_name(&self, ty: Ty) -> TypeName<'_> {
        self.type_name_at(ty, AsOf::Latest)
    }

    pub fn type_name_at(&self, ty: Ty, as_of: AsOf) -> TypeName<'_> {
        TypeName {
            index: self,
            ty,
            as_of,
        }
    }

    pub fn object_name_at(&self, item: Item, current: ObjectName, as_of: AsOf) -> ObjectName {
        let AsOf::Ref(reference) = as_of else {
            return current;
        };
        self.object_names
            .get(&item)
            .and_then(|versions| versions.iter().find(|version| reference < version.until))
            .map_or(current, |version| version.name)
    }

    pub fn table_columns_at(&self, table: TableId, as_of: AsOf) -> IdxRange<Column> {
        let current = self.tables[table].columns.range;
        let AsOf::Ref(reference) = as_of else {
            return current;
        };
        self.table_columns
            .get(&table)
            .and_then(|versions| versions.iter().find(|version| reference < version.until))
            .map_or(current, |version| version.columns)
    }

    pub(crate) fn ty_name(&self, ty: Ty) -> TyName {
        let (element, array) = match ty {
            Ty::Type(id) => (ElementTy::Type(id), false),
            Ty::Table(id) => (ElementTy::Table(id), false),
            Ty::Cte(id) => (ElementTy::Cte(id), false),
            Ty::Array(element) => (element, true),
        };
        let name = match element {
            ElementTy::Type(id) => self.types[id].name,
            ElementTy::Table(id) => self.tables[id].name,
            ElementTy::Cte(id) => self.ctes[id].name,
        };
        TyName { name, array }
    }

    pub(crate) fn element_type(&self, ty: Ty) -> Option<Ty> {
        match ty {
            Ty::Array(element) => Some(element.into()),
            Ty::Type(id) => {
                let ty = &self.types[id];
                ty.element
                    .filter(|_| ty.subscript == Some(Subscript::Array))
            }
            Ty::Table(_) | Ty::Cte(_) => None,
        }
    }

    pub fn name_at(&self, item: Item, current: IrFileRange, as_of: AsOf) -> IrFileRange {
        let Some(versions) = self.renames.get(&item) else {
            return current;
        };
        match as_of {
            AsOf::Ref(reference) => versions
                .iter()
                .find(|version| reference < version.until)
                .map_or(current, |version| version.name),
            AsOf::Def(def) => versions
                .iter()
                .find(|version| self.range(version.name) == def)
                .map_or(current, |version| version.name),
            AsOf::Latest => current,
        }
    }

    pub fn item_at_range(&self, range: FileRange) -> Option<InFile<ItemRange>> {
        if range.file_id == FileId::Builtins
            && let Some(builtins) = self.builtins
        {
            return builtins.item_at_range(range);
        }
        let idx = self.items.partition_point(|item| {
            (item.file_id, item.value.range.start()) <= (range.file_id, range.value.start())
        });
        let item = *self.items.get(idx.checked_sub(1)?)?;
        (item.file_id == range.file_id && item.value.range.contains_range(range.value))
            .then_some(item)
    }

    pub fn query_column_name(&self, file_id: FileId, select: &ast::SelectVariant) -> Option<Name> {
        let ptr = InIrFile::new(IrFileId::from(file_id), SyntaxNodePtr::new(select.syntax()));
        let (_, query) = self
            .queries
            .iter_local()
            .find(|(_, query)| query.ptr == ptr)?;
        let column = query.columns.range.iter().next()?;
        self.columns[column].name
    }

    pub fn search_path_at(&self, range: FileRange) -> Option<&[Name]> {
        let idx = self.search_paths.partition_point(|change| {
            (change.file_id, change.value.start) <= (range.file_id, range.value.start())
        });
        let change = self.search_paths.get(idx.checked_sub(1)?)?;
        (change.file_id == range.file_id).then_some(&*change.value.path)
    }

    pub fn items_at_range(&self, range: FileRange) -> impl Iterator<Item = Item> + '_ {
        let start = self.items.partition_point(|item| {
            (item.file_id, item.value.range.start()) < (range.file_id, range.value.start())
        });
        self.items[start..]
            .iter()
            .take_while(move |item| {
                item.file_id == range.file_id && item.value.range.start() == range.value.start()
            })
            .filter(move |item| item.value.range == range.value)
            .map(|item| item.value.item)
    }

    pub fn file(&self, mut file_id: IrFileId) -> FileId {
        loop {
            match file_id {
                IrFileId::File(file_id) => return file_id,
                IrFileId::Body(body) => file_id = self.bodies[body].parent,
            }
        }
    }

    pub fn range(&self, mut range: IrFileRange) -> FileRange {
        loop {
            match range.file_id {
                IrFileId::File(file_id) => return InFile::new(file_id, range.value),
                IrFileId::Body(body) => {
                    let body = &self.bodies[body];
                    range = InIrFile::new(body.parent, body.sql.source_range(range.value));
                }
            }
        }
    }

    pub fn column_owner(&self, column: ColumnId) -> ColumnOwner {
        self.column_owners
            .get(&column)
            .or_else(|| {
                self.builtins
                    .and_then(|builtins| builtins.column_owners.get(&column))
            })
            .copied()
            .unwrap_or(ColumnOwner::Anonymous)
    }

    pub fn comment(&self, item: Item) -> Option<&str> {
        self.comments
            .get(&item)
            .or_else(|| {
                self.builtins
                    .and_then(|builtins| builtins.comments.get(&item))
            })
            .map(|comment| &**comment)
    }

    pub fn param_function(&self, param: ParamId) -> Option<FunctionId> {
        self.param_functions
            .get(&param)
            .or_else(|| {
                self.builtins
                    .and_then(|builtins| builtins.param_functions.get(&param))
            })
            .copied()
    }

    pub fn enum_labels(&self, ty: TypeId) -> impl Iterator<Item = EnumLabelId> + '_ {
        self.builtins
            .and_then(|builtins| builtins.type_enum_labels.get(&ty))
            .into_iter()
            .chain(self.type_enum_labels.get(&ty))
            .flatten()
            .copied()
    }

    pub fn merged_columns(&self, column: ColumnId) -> IdxRange<Column> {
        match self.columns[column].merge {
            Some(merge) => self.merges[merge].columns,
            None => IdxRange::single(column),
        }
    }

    pub fn source_type(&self, source: SourceId) -> Option<Ty> {
        match self.sources[source].kind {
            SourceKind::Table(table) => Some(Ty::Table(table)),
            SourceKind::Cte(cte) => Some(Ty::Cte(cte)),
            SourceKind::Returning(target)
            | SourceKind::Excluded(target)
            | SourceKind::RuleRelation(target) => self.source_type(target),
            SourceKind::External
            | SourceKind::Subquery(_)
            | SourceKind::Function(_)
            | SourceKind::Join
            | SourceKind::UsingAlias
            | SourceKind::ElementVariable
            | SourceKind::Other => None,
        }
    }

    pub fn file_items(&self, file_id: FileId) -> &[InFile<ItemRange>] {
        let start = self.items.partition_point(|item| item.file_id < file_id);
        let end = self.items.partition_point(|item| item.file_id <= file_id);
        &self.items[start..end]
    }

    pub fn items(&self) -> impl Iterator<Item = InFile<ItemRange>> + '_ {
        self.builtins
            .into_iter()
            .flat_map(|builtins| &builtins.items)
            .chain(&self.items)
            .copied()
    }

    pub fn diagnostics(&self) -> Vec<Diagnostic> {
        let mut diagnostics: Vec<Diagnostic> = self
            .errors
            .entries
            .iter()
            .map(|entry| Diagnostic {
                kind: entry.error.kind(),
                range: entry.range,
                message: entry.error.message(&self.names, &self.errors),
                help: entry.error.help(&self.errors).map(Cow::Borrowed),
                notes: entry.error.notes(&self.names, &self.errors),
                suggestion: entry
                    .error
                    .suggestion(entry.range.value, &self.names, &self.errors),
            })
            .collect();
        diagnostics.sort();
        diagnostics
    }
}

#[cfg(test)]
mod tests;
