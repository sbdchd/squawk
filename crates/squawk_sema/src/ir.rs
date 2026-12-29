use la_arena::Idx;
use smallvec::SmallVec;
use squawk_rowan::{TextRange, TextSize};
use squawk_syntax::{AstPtr, SyntaxNodePtr, ast, sql_body::SqlBody};

use crate::arena::{IdxRange, LayeredArena};
use crate::file::{InIrFile, IrFileId, IrFileRange};
use crate::interner::Name;
use squawk_literal::numeric::NumericTypeModifier;

pub(crate) type QueryId = Idx<Query>;
pub type ScopeId = Idx<Scope>;
pub(crate) type CteId = Idx<Cte>;
pub type SourceId = Idx<Source>;
pub type ColumnId = Idx<Column>;
pub type TableId = Idx<Table>;
pub(crate) type RefId = Idx<Reference>;
pub type FunctionId = Idx<Function>;
pub type ParamId = Idx<Param>;
pub type TypeId = Idx<Type>;
pub(crate) type MergeId = Idx<Merge>;
pub(crate) type BodyId = Idx<Body>;
pub(crate) type WindowId = Idx<Window>;
pub(crate) type JsonPathId = Idx<JsonPath>;
pub(crate) type IndexId = Idx<Index>;
pub(crate) type ConstraintId = Idx<Constraint>;
pub(crate) type TriggerId = Idx<Trigger>;
pub(crate) type RuleId = Idx<Rule>;
pub(crate) type RoleId = Idx<Role>;
pub(crate) type PolicyId = Idx<Policy>;
pub(crate) type AccessMethodId = Idx<AccessMethod>;
pub(crate) type EventTriggerId = Idx<EventTrigger>;
pub(crate) type LanguageId = Idx<Language>;
pub(crate) type ForeignDataWrapperId = Idx<ForeignDataWrapper>;
pub(crate) type ServerId = Idx<Server>;
pub(crate) type ConversionId = Idx<Conversion>;
pub(crate) type OperatorFamilyId = Idx<OperatorFamily>;
pub(crate) type OperatorFamilyMemberId = Idx<OperatorFamilyMember>;
pub(crate) type OperatorClassId = Idx<OperatorClass>;
pub(crate) type StatisticsId = Idx<Statistics>;
pub(crate) type TextSearchId = Idx<TextSearch>;
pub(crate) type PublicationId = Idx<Publication>;
pub(crate) type SubscriptionId = Idx<Subscription>;
pub(crate) type GraphElementId = Idx<GraphElement>;
pub(crate) type GraphLabelId = Idx<GraphLabel>;
pub(crate) type EnumLabelId = Idx<EnumLabel>;
pub(crate) type GraphPropertyId = Idx<GraphProperty>;
pub(crate) type CollationId = Idx<Collation>;
pub(crate) type SchemaId = Idx<Schema>;
pub(crate) type TablespaceId = Idx<Tablespace>;
pub(crate) type DatabaseId = Idx<Database>;
pub(crate) type ExtensionId = Idx<Extension>;
pub(crate) type OperatorId = Idx<Operator>;
pub(crate) type CastId = Idx<Cast>;
pub(crate) type TransformId = Idx<Transform>;
pub(crate) type SavepointId = Idx<Savepoint>;
pub(crate) type CursorId = Idx<Cursor>;
pub(crate) type TransactionId = Idx<Transaction>;
pub(crate) type PreparedTransactionId = Idx<PreparedTransaction>;
pub(crate) type PreparedStatementId = Idx<PreparedStatement>;
pub(crate) type ChannelId = Idx<Channel>;
pub(crate) type CaseId = Idx<Case>;
pub type StarId = Idx<Star>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableKind {
    Table,
    ForeignTable,
    View,
    MaterializedView,
    Sequence,
    PropertyGraph,
}

impl TableKind {
    pub fn label(self) -> &'static str {
        match self {
            TableKind::Table => "table",
            TableKind::ForeignTable => "foreign table",
            TableKind::View => "view",
            TableKind::MaterializedView => "materialized view",
            TableKind::Sequence => "sequence",
            TableKind::PropertyGraph => "property graph",
        }
    }

    pub fn row_type(self) -> RowType {
        match self {
            TableKind::Table
            | TableKind::ForeignTable
            | TableKind::View
            | TableKind::MaterializedView
            | TableKind::PropertyGraph => RowType::Present,
            TableKind::Sequence => RowType::Absent,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowType {
    Present,
    Absent,
}

impl std::fmt::Display for TableKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.label())
    }
}

#[derive(Debug)]
pub struct Table {
    pub kind: TableKind,
    pub schema: Name,
    pub name: Name,
    pub(crate) ptr: InIrFile<SyntaxNodePtr>,
    pub name_ptr: InIrFile<SyntaxNodePtr>,
    pub columns: Columns,
    pub(crate) constraints_complete: bool,
    pub(crate) partitioned: bool,
    pub(crate) unlogged: bool,
    pub(crate) sequence_owner: Option<SequenceOwner>,
    pub(crate) of_type: Option<TypeId>,
    pub(crate) array_name: Option<Name>,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct SequenceOwner {
    pub(crate) table: TableId,
    pub(crate) column: Name,
    pub(crate) identity: Option<IdentityKind>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum IdentityKind {
    Always,
    ByDefault,
}

impl From<ast::GeneratedWhen> for IdentityKind {
    fn from(when: ast::GeneratedWhen) -> IdentityKind {
        match when {
            ast::GeneratedWhen::GeneratedAlways(_) => IdentityKind::Always,
            ast::GeneratedWhen::GeneratedByDefault(_) => IdentityKind::ByDefault,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum IndexKey {
    Columns(IdxRange<Name>),
    WithExprs(IdxRange<Option<Name>>),
}

#[derive(Debug)]
pub struct Index {
    pub schema: Name,
    pub name: Name,
    pub table: Option<TableId>,
    pub(crate) key: Option<IndexKey>,
    pub(crate) columns: IdxRange<Name>,
    pub(crate) parent: Option<IndexId>,
    pub(crate) generated_name_part: Option<Name>,
    pub(crate) unique: bool,
    pub(crate) partial: bool,
    pub(crate) deferrable: bool,
    pub(crate) ptr: InIrFile<SyntaxNodePtr>,
    pub name_ptr: InIrFile<SyntaxNodePtr>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ConstraintKind {
    Check,
    NotNull { column: Name },
    PrimaryKey,
    Unique,
    ForeignKey,
    Exclude,
    DomainNotNull,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ConstraintOwner {
    Table(TableId),
    Domain(TypeId),
}

#[derive(Debug)]
pub struct Constraint {
    pub(crate) kind: ConstraintKind,
    pub name: Name,
    pub owner: ConstraintOwner,
    pub(crate) index: Option<IndexId>,
    pub(crate) no_inherit: bool,
    pub(crate) created_triggers: bool,
    pub(crate) ptr: InIrFile<SyntaxNodePtr>,
    pub name_ptr: InIrFile<SyntaxNodePtr>,
}

#[derive(Debug)]
pub struct Trigger {
    pub name: Name,
    pub table: TableId,
    pub constraint: bool,
    pub(crate) instead_of: InsteadOfEvents,
    pub(crate) level: TriggerLevel,
    #[expect(dead_code)]
    pub(crate) ptr: InIrFile<SyntaxNodePtr>,
    pub name_ptr: InIrFile<SyntaxNodePtr>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct InsteadOfEvents {
    pub(crate) insert: bool,
    pub(crate) update: bool,
    pub(crate) delete: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TriggerLevel {
    Statement,
    Row,
    RowWithTransitionTables,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RuleEvent {
    Select,
    Insert,
    Update,
    Delete,
}

impl std::fmt::Display for RuleEvent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            RuleEvent::Select => "select",
            RuleEvent::Insert => "insert",
            RuleEvent::Update => "update",
            RuleEvent::Delete => "delete",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RuleMode {
    Also,
    Instead,
    ConditionalInstead,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct RuleBehavior {
    pub(crate) event: RuleEvent,
    pub(crate) mode: RuleMode,
    pub(crate) has_actions: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReplicaIdentity {
    Index(IndexId),
    Full,
    Nothing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RuleEnabled {
    Origin,
    Always,
    Replica,
    Disabled,
}

#[derive(Debug)]
pub struct Rule {
    pub name: Name,
    pub table: TableId,
    pub(crate) behavior: RuleBehavior,
    pub(crate) enabled: RuleEnabled,
    #[expect(dead_code)]
    pub(crate) ptr: InIrFile<SyntaxNodePtr>,
    pub name_ptr: InIrFile<SyntaxNodePtr>,
}

#[derive(Debug)]
pub struct Collation {
    pub schema: Name,
    pub name: Name,
    pub(crate) deterministic: bool,
    pub(crate) ptr: InIrFile<SyntaxNodePtr>,
    pub name_ptr: InIrFile<AstPtr<ast::PathSegment>>,
}

#[derive(Debug)]
pub struct Schema {
    pub name: Name,
    pub(crate) ptr: InIrFile<AstPtr<ast::CreateSchema>>,
    pub name_ptr: InIrFile<SyntaxNodePtr>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AccessMethodKind {
    Table,
    Index,
}

#[derive(Debug)]
pub struct AccessMethod {
    pub name: Name,
    pub(crate) kind: AccessMethodKind,
    #[expect(dead_code)]
    pub(crate) ptr: InIrFile<SyntaxNodePtr>,
    pub name_ptr: InIrFile<SyntaxNodePtr>,
}

#[derive(Debug)]
pub struct EventTrigger {
    pub name: Name,
    #[expect(dead_code)]
    pub(crate) ptr: InIrFile<SyntaxNodePtr>,
    pub name_ptr: InIrFile<SyntaxNodePtr>,
}

#[derive(Debug)]
pub struct Language {
    pub name: Name,
    pub(crate) inline: bool,
    pub(crate) trusted: bool,
    #[expect(dead_code)]
    pub(crate) ptr: InIrFile<SyntaxNodePtr>,
    pub name_ptr: InIrFile<SyntaxNodePtr>,
}

#[derive(Debug)]
pub struct ForeignDataWrapper {
    pub name: Name,
    #[expect(dead_code)]
    pub(crate) ptr: InIrFile<SyntaxNodePtr>,
    pub name_ptr: InIrFile<SyntaxNodePtr>,
}

#[derive(Debug)]
pub struct Server {
    pub name: Name,
    #[expect(dead_code)]
    pub(crate) ptr: InIrFile<SyntaxNodePtr>,
    pub name_ptr: InIrFile<SyntaxNodePtr>,
}

#[derive(Debug)]
pub struct Conversion {
    pub schema: Name,
    pub name: Name,
    pub(crate) ptr: InIrFile<SyntaxNodePtr>,
    pub name_ptr: InIrFile<SyntaxNodePtr>,
}

#[derive(Debug)]
pub struct OperatorFamily {
    pub schema: Name,
    pub name: Name,
    pub access_method: Option<AccessMethodId>,
    pub(crate) ptr: InIrFile<SyntaxNodePtr>,
    pub name_ptr: InIrFile<SyntaxNodePtr>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MemberOwner {
    Class(OperatorClassId),
    Family(OperatorFamilyId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemberKind {
    Operator,
    Function,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Operands {
    pub(crate) left: Operand,
    pub(crate) right: Operand,
}

#[derive(Debug)]
pub struct OperatorFamilyMember {
    pub(crate) owner: MemberOwner,
    pub kind: MemberKind,
    pub(crate) number: Option<u16>,
    pub(crate) operands: Operands,
    pub(crate) operator: Option<OperatorId>,
    pub ptr: InIrFile<SyntaxNodePtr>,
}

#[derive(Debug)]
pub struct OperatorClass {
    pub schema: Name,
    pub name: Name,
    pub access_method: Option<AccessMethodId>,
    pub(crate) ty: Option<Ty>,
    pub(crate) default: bool,
    pub(crate) family: Option<OperatorFamilyId>,
    pub(crate) ptr: InIrFile<SyntaxNodePtr>,
    pub name_ptr: InIrFile<SyntaxNodePtr>,
}

#[derive(Debug)]
pub struct Statistics {
    pub schema: Name,
    pub name: Name,
    pub table: Option<TableId>,
    pub(crate) generated_name_part: Name,
    pub(crate) ptr: InIrFile<SyntaxNodePtr>,
    pub name_ptr: InIrFile<SyntaxNodePtr>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextSearchKind {
    Parser,
    Template,
    Dictionary,
    Configuration,
}

impl std::fmt::Display for TextSearchKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            TextSearchKind::Parser => "text search parser",
            TextSearchKind::Template => "text search template",
            TextSearchKind::Dictionary => "text search dictionary",
            TextSearchKind::Configuration => "text search configuration",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct UserMapping {
    pub(crate) server: ServerId,
    pub(crate) role: Name,
}

#[derive(Debug)]
pub struct TextSearch {
    pub kind: TextSearchKind,
    pub schema: Name,
    pub name: Name,
    pub(crate) ptr: InIrFile<SyntaxNodePtr>,
    pub name_ptr: InIrFile<SyntaxNodePtr>,
}

#[derive(Debug)]
pub struct Publication {
    pub name: Name,
    #[expect(dead_code)]
    pub(crate) ptr: InIrFile<SyntaxNodePtr>,
    pub name_ptr: InIrFile<SyntaxNodePtr>,
}

#[derive(Debug)]
pub struct Subscription {
    pub name: Name,
    #[expect(dead_code)]
    pub(crate) ptr: InIrFile<SyntaxNodePtr>,
    pub name_ptr: InIrFile<SyntaxNodePtr>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphElementKind {
    Vertex,
    Edge,
}

#[derive(Debug)]
pub struct GraphElement {
    pub graph: TableId,
    pub kind: GraphElementKind,
    pub alias: Name,
    pub(crate) table: Option<TableId>,
    pub(crate) source: Option<GraphElementId>,
    pub(crate) destination: Option<GraphElementId>,
    pub name_ptr: InIrFile<SyntaxNodePtr>,
}

#[derive(Debug)]
pub struct EnumLabel {
    pub ty: TypeId,
    pub name: Name,
    pub name_ptr: InIrFile<SyntaxNodePtr>,
}

#[derive(Debug)]
pub struct GraphLabel {
    pub(crate) element: GraphElementId,
    pub name: Name,
    pub name_ptr: InIrFile<SyntaxNodePtr>,
}

#[derive(Debug)]
pub struct GraphProperty {
    pub(crate) label: GraphLabelId,
    pub name: Name,
    pub column: ColumnId,
}

#[derive(Debug)]
pub struct Policy {
    pub name: Name,
    pub table: TableId,
    #[expect(dead_code)]
    pub(crate) ptr: InIrFile<SyntaxNodePtr>,
    pub name_ptr: InIrFile<SyntaxNodePtr>,
}

#[derive(Debug)]
pub struct Role {
    pub name: Name,
    #[expect(dead_code)]
    pub(crate) ptr: InIrFile<SyntaxNodePtr>,
    pub name_ptr: InIrFile<SyntaxNodePtr>,
}

#[derive(Debug)]
pub struct Tablespace {
    pub name: Name,
    pub(crate) ptr: InIrFile<AstPtr<ast::CreateTablespace>>,
    pub name_ptr: InIrFile<AstPtr<ast::Tablespace>>,
}

#[derive(Debug)]
pub struct Database {
    pub name: Name,
    pub(crate) ptr: InIrFile<AstPtr<ast::CreateDatabase>>,
    pub name_ptr: InIrFile<AstPtr<ast::Database>>,
}

#[derive(Debug)]
pub struct Extension {
    pub(crate) schema: Name,
    pub name: Name,
    #[expect(dead_code)]
    pub(crate) ptr: InIrFile<AstPtr<ast::CreateExtension>>,
    pub name_ptr: InIrFile<AstPtr<ast::Extension>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operand {
    None,
    Unknown,
    Ty(Ty),
}

impl Operand {
    pub(crate) fn matches(self, other: Operand) -> bool {
        match (self, other) {
            (Operand::None, Operand::None)
            | (Operand::Unknown, Operand::Unknown | Operand::Ty(_))
            | (Operand::Ty(_), Operand::Unknown) => true,
            (Operand::Ty(a), Operand::Ty(b)) => a == b,
            (Operand::None, Operand::Unknown | Operand::Ty(_))
            | (Operand::Unknown | Operand::Ty(_), Operand::None) => false,
        }
    }
}

#[derive(Debug)]
pub struct Operator {
    pub schema: Name,
    pub name: Name,
    pub left: Operand,
    pub right: Operand,
    pub function: Option<FunctionId>,
    pub(crate) negator: Option<OperatorId>,
    pub(crate) commutative: bool,
    pub(crate) ptr: InIrFile<AstPtr<ast::CreateOperator>>,
    pub name_range: IrFileRange,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct OperatorAttributes {
    pub(crate) function: Option<FunctionId>,
    pub(crate) negator: Option<OperatorId>,
    pub(crate) commutative: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CastContext {
    Implicit,
    Assignment,
    Explicit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CastMethod {
    Function,
    Binary,
    InOut,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct CastTypes {
    pub(crate) source: Ty,
    pub(crate) target: Ty,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct TransformKey {
    pub(crate) ty: Ty,
    pub(crate) language: LanguageId,
}

#[derive(Debug)]
pub(crate) struct Transform {
    pub(crate) key: TransformKey,
    #[expect(dead_code)]
    pub(crate) ptr: InIrFile<AstPtr<ast::CreateTransform>>,
}

#[derive(Debug)]
pub(crate) struct Cast {
    pub(crate) source: Ty,
    pub(crate) target: Ty,
    pub(crate) context: CastContext,
    pub(crate) method: CastMethod,
    pub(crate) function: Option<FunctionId>,
    #[expect(dead_code)]
    pub(crate) ptr: InIrFile<AstPtr<ast::CreateCast>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypeKind {
    Shell,
    Type,
    Domain,
    Enum,
    Range,
    Multirange,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Subscript {
    Array,
    RawArray,
}

#[derive(Clone, Copy)]
pub(crate) struct SubscriptResults {
    pub(crate) result: Option<Ty>,
    pub(crate) slice: Option<Ty>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ArrayOwner {
    Type(TypeId),
    Table(TableId),
}

impl ArrayOwner {
    pub(crate) fn resolution(self) -> Resolution {
        match self {
            ArrayOwner::Type(ty) => Resolution::Type(ty),
            ArrayOwner::Table(table) => Resolution::Table(table),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TypeStorage {
    Plain,
    External,
    Extended,
    Main,
}

impl TypeStorage {
    pub(crate) fn from_name(name: &str) -> Option<TypeStorage> {
        let storage = match name.to_ascii_lowercase().as_str() {
            "plain" => TypeStorage::Plain,
            "external" => TypeStorage::External,
            "extended" => TypeStorage::Extended,
            "main" => TypeStorage::Main,
            _ => return None,
        };
        Some(storage)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TypeCategory {
    Array,
    Bool,
    Composite,
    DateTime,
    Enum,
    Geometric,
    Network,
    Numeric,
    Pseudo,
    Range,
    String,
    Timespan,
    User,
    BitString,
    Unknown,
    Internal,
    Other(u8),
}

impl TypeCategory {
    pub(crate) fn from_code(code: u8) -> TypeCategory {
        match code {
            b'A' => TypeCategory::Array,
            b'B' => TypeCategory::Bool,
            b'C' => TypeCategory::Composite,
            b'D' => TypeCategory::DateTime,
            b'E' => TypeCategory::Enum,
            b'G' => TypeCategory::Geometric,
            b'I' => TypeCategory::Network,
            b'N' => TypeCategory::Numeric,
            b'P' => TypeCategory::Pseudo,
            b'R' => TypeCategory::Range,
            b'S' => TypeCategory::String,
            b'T' => TypeCategory::Timespan,
            b'U' => TypeCategory::User,
            b'V' => TypeCategory::BitString,
            b'X' => TypeCategory::Unknown,
            b'Z' => TypeCategory::Internal,
            code => TypeCategory::Other(code),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Ty {
    Type(TypeId),
    Table(TableId),
    Cte(CteId),
    Array(ElementTy),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Substitution {
    pub param: Ty,
    pub ty: Ty,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ElementTy {
    Type(TypeId),
    Table(TableId),
    Cte(CteId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum ColumnTypeRef {
    Table(TableId),
    Type(TypeId),
}

impl ColumnTypeRef {
    pub(crate) fn of(ty: Ty) -> Option<ColumnTypeRef> {
        match ty {
            Ty::Table(table) | Ty::Array(ElementTy::Table(table)) => {
                Some(ColumnTypeRef::Table(table))
            }
            Ty::Type(ty) | Ty::Array(ElementTy::Type(ty)) => Some(ColumnTypeRef::Type(ty)),
            Ty::Cte(_) | Ty::Array(ElementTy::Cte(_)) => None,
        }
    }

    pub(crate) fn in_columns(
        columns: &LayeredArena<Column>,
        range: IdxRange<Column>,
    ) -> impl Iterator<Item = ColumnTypeRef> + '_ {
        range
            .into_iter()
            .filter_map(|id| columns[id].ty.and_then(ColumnTypeRef::of))
    }
}

impl Ty {
    #[must_use]
    pub(crate) fn array(self) -> Ty {
        Ty::Array(match self {
            Ty::Type(ty) => ElementTy::Type(ty),
            Ty::Table(table) => ElementTy::Table(table),
            Ty::Cte(cte) => ElementTy::Cte(cte),
            Ty::Array(element) => element,
        })
    }

    pub(crate) fn element(self) -> Option<Ty> {
        match self {
            Ty::Array(element) => Some(element.into()),
            Ty::Type(_) | Ty::Table(_) | Ty::Cte(_) => None,
        }
    }
}

impl From<ElementTy> for Ty {
    fn from(element: ElementTy) -> Ty {
        match element {
            ElementTy::Type(ty) => Ty::Type(ty),
            ElementTy::Table(table) => Ty::Table(table),
            ElementTy::Cte(cte) => Ty::Cte(cte),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TypeModifier {
    Unknown,
    Unspecified,
    Numeric(NumericTypeModifier),
    Length(i32),
    Precision(i32),
    Interval(IntervalTypeModifier),
}

impl TypeModifier {
    pub(crate) fn numeric(self) -> Option<NumericTypeModifier> {
        match self {
            TypeModifier::Numeric(type_modifier) => Some(type_modifier),
            TypeModifier::Unknown
            | TypeModifier::Unspecified
            | TypeModifier::Length(_)
            | TypeModifier::Precision(_)
            | TypeModifier::Interval(_) => None,
        }
    }

    pub(crate) fn conflicts_with(self, other: TypeModifier) -> bool {
        self != other && self != TypeModifier::Unknown && other != TypeModifier::Unknown
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct IntervalTypeModifier {
    pub(crate) fields: Option<ast::IntervalFields>,
    pub(crate) precision: Option<i32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ColumnCollation {
    Unknown,
    Indeterminate,
    NotCollatable,
    Known(CollationId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ColumnType {
    pub(crate) ty: Option<Ty>,
    pub(crate) modifier: TypeModifier,
    pub(crate) collation: ColumnCollation,
}

impl ColumnType {
    pub(crate) fn common(ty: Option<Ty>, left: ColumnType, right: ColumnType) -> ColumnType {
        let modifier = match ty {
            Some(ty)
                if left.ty.is_some_and(|left| left != ty)
                    || right.ty.is_some_and(|right| right != ty) =>
            {
                TypeModifier::Unspecified
            }
            Some(_) if left.modifier == right.modifier => left.modifier,
            Some(_)
                if left.modifier != TypeModifier::Unknown
                    && right.modifier != TypeModifier::Unknown =>
            {
                TypeModifier::Unspecified
            }
            Some(_) | None => TypeModifier::Unknown,
        };
        let collation = if left.ty == ty && right.ty == ty && left.collation == right.collation {
            left.collation
        } else {
            ColumnCollation::Unknown
        };
        ColumnType {
            ty,
            modifier,
            collation,
        }
    }
}

#[derive(Debug)]
pub struct Type {
    pub kind: TypeKind,
    pub schema: Name,
    pub name: Name,
    pub(crate) ptr: InIrFile<SyntaxNodePtr>,
    pub name_ptr: InIrFile<SyntaxNodePtr>,
    pub shell_name_ptr: Option<InIrFile<SyntaxNodePtr>>,
    pub columns: Option<Columns>,
    pub base: Option<Ty>,
    pub(crate) modifier: TypeModifier,
    pub(crate) collation: ColumnCollation,
    pub(crate) element: Option<Ty>,
    pub subtype: Option<Ty>,
    pub(crate) range: Option<TypeId>,
    pub(crate) subscript: Option<Subscript>,
    pub(crate) subscript_result: Option<Ty>,
    pub(crate) slice_result: Option<Ty>,
    pub(crate) category: Option<TypeCategory>,
    pub(crate) preferred: bool,
    pub(crate) collatable: bool,
    pub(crate) delimiter: char,
    pub(crate) storage: TypeStorage,
    pub(crate) accepts_modifier: bool,
    pub(crate) array_name: Option<Name>,
}

impl Type {
    pub(crate) fn is_not_composite(&self) -> bool {
        if self.columns.is_some() {
            return false;
        }
        let kind = match self.kind {
            TypeKind::Type | TypeKind::Enum | TypeKind::Range | TypeKind::Multirange => true,
            TypeKind::Shell | TypeKind::Domain => false,
        };
        let category = match self.category {
            Some(TypeCategory::Composite | TypeCategory::Pseudo) => false,
            Some(
                TypeCategory::Array
                | TypeCategory::Bool
                | TypeCategory::DateTime
                | TypeCategory::Enum
                | TypeCategory::Geometric
                | TypeCategory::Network
                | TypeCategory::Numeric
                | TypeCategory::Range
                | TypeCategory::String
                | TypeCategory::Timespan
                | TypeCategory::User
                | TypeCategory::BitString
                | TypeCategory::Unknown
                | TypeCategory::Internal
                | TypeCategory::Other(_),
            )
            | None => true,
        };
        kind && category
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FunctionKind {
    Function,
    Aggregate,
    Procedure,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RoutineKind {
    Function,
    Aggregate,
    Procedure,
    Routine,
}

impl RoutineKind {
    pub(crate) fn matches(self, kind: FunctionKind) -> bool {
        match self {
            RoutineKind::Function => kind != FunctionKind::Procedure,
            RoutineKind::Aggregate => kind == FunctionKind::Aggregate,
            RoutineKind::Procedure => kind == FunctionKind::Procedure,
            RoutineKind::Routine => true,
        }
    }
}

#[derive(Debug)]
pub struct Function {
    pub kind: FunctionKind,
    pub(crate) window: bool,
    pub schema: Name,
    pub name: Name,
    pub ptr: InIrFile<SyntaxNodePtr>,
    pub name_ptr: InIrFile<AstPtr<ast::PathSegment>>,
    pub params: IdxRange<Param>,
    pub aggregate_kind: Option<AggregateKind>,
    pub ret: Option<Ty>,
    pub(crate) returns: ReturnKind,
    pub columns: Option<Columns>,
    pub(crate) native: bool,
    pub(crate) final_modifies_state: bool,
    pub(crate) volatility: Volatility,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Volatility {
    Immutable,
    Stable,
    Volatile,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AggregateKind {
    OrderedSet { direct: usize },
    Hypothetical { direct: usize },
}

impl AggregateKind {
    pub fn direct(self) -> usize {
        match self {
            AggregateKind::OrderedSet { direct } | AggregateKind::Hypothetical { direct } => direct,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReturnKind {
    Single,
    Set,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParamMode {
    In,
    Out,
    InOut,
    Variadic,
}

#[derive(Debug)]
pub struct Param {
    pub name: Option<Name>,
    pub mode: ParamMode,
    pub ty: Option<Ty>,
    pub has_default: bool,
    pub default_ty: Option<Ty>,
    pub ptr: InIrFile<SyntaxNodePtr>,
    pub name_ptr: Option<InIrFile<AstPtr<ast::ParamName>>>,
}

#[derive(Debug)]
pub struct Body {
    pub parent: IrFileId,
    pub sql: SqlBody,
}

#[derive(Debug)]
pub struct Cte {
    pub name: Name,
    #[expect(dead_code)]
    pub(crate) ptr: InIrFile<SyntaxNodePtr>,
    pub name_ptr: InIrFile<SyntaxNodePtr>,
    pub(crate) query: Option<QueryId>,
    pub columns: Columns,
}

#[derive(Debug)]
pub struct Window {
    pub name: Name,
    #[expect(dead_code)]
    pub(crate) ptr: InIrFile<AstPtr<ast::WindowDef>>,
    pub name_ptr: InIrFile<AstPtr<ast::Window>>,
    pub(crate) clauses: WindowClauses,
}

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct WindowClauses {
    pub(crate) partition_by: bool,
    pub(crate) order_by: bool,
    pub(crate) frame: bool,
}

#[derive(Debug)]
pub struct JsonPath {
    pub name: Name,
    pub name_ptr: InIrFile<AstPtr<ast::JsonPathName>>,
}

#[derive(Debug)]
pub struct Savepoint {
    pub name: Name,
    #[expect(dead_code)]
    pub(crate) ptr: InIrFile<AstPtr<ast::SavepointCreate>>,
    pub name_ptr: InIrFile<AstPtr<ast::Savepoint>>,
}

#[derive(Debug)]
pub struct Cursor {
    pub name: Name,
    pub hold: bool,
    pub(crate) no_scroll: bool,
    #[expect(dead_code)]
    pub(crate) ptr: InIrFile<AstPtr<ast::Declare>>,
    pub name_ptr: InIrFile<AstPtr<ast::Cursor>>,
}

#[derive(Debug)]
pub struct Transaction {
    pub begin: InIrFile<AstPtr<ast::Begin>>,
    pub end: Option<InIrFile<SyntaxNodePtr>>,
}

#[derive(Debug)]
pub struct PreparedTransaction {
    pub name: Name,
    #[expect(dead_code)]
    pub(crate) ptr: InIrFile<AstPtr<ast::PrepareTransaction>>,
    pub name_ptr: InIrFile<AstPtr<ast::Literal>>,
}

#[derive(Debug)]
pub struct PreparedStatement {
    pub name: Name,
    pub columns: Columns,
    pub(crate) params: IdxRange<Param>,
    pub(crate) param_count: usize,
    #[expect(dead_code)]
    pub(crate) ptr: InIrFile<AstPtr<ast::Prepare>>,
    pub name_ptr: InIrFile<AstPtr<ast::PreparedStatement>>,
}

#[derive(Debug)]
pub struct Case {
    pub case_range: IrFileRange,
}

#[derive(Debug)]
pub struct Star {
    pub columns: IdxRange<ColumnId>,
}

#[derive(Debug)]
pub struct Channel {
    pub name: Name,
    pub name_ptr: InIrFile<AstPtr<ast::Channel>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Columns {
    pub range: IdxRange<Column>,
    pub(crate) complete: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct Column {
    pub name: Option<Name>,
    pub ptr: InIrFile<SyntaxNodePtr>,
    pub ty: Option<Ty>,
    pub(crate) modifier: TypeModifier,
    pub(crate) collation: ColumnCollation,
    pub(crate) merge: Option<MergeId>,
}

impl Column {
    pub(crate) fn column_type(&self) -> ColumnType {
        ColumnType {
            ty: self.ty,
            modifier: self.modifier,
            collation: self.collation,
        }
    }

    pub(crate) fn set_type(
        &mut self,
        ColumnType {
            ty,
            modifier,
            collation,
        }: ColumnType,
    ) {
        self.ty = ty;
        self.modifier = modifier;
        self.collation = collation;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColumnOwner {
    Table(TableId),
    Type(TypeId),
    Cte(CteId),
    Function(FunctionId),
    PreparedStatement(PreparedStatementId),
    Anonymous,
}

#[derive(Debug)]
pub(crate) struct Merge {
    pub(crate) columns: IdxRange<Column>,
    pub(crate) plain: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum QueryKind {
    Select,
    Compound,
    Values,
    Table,
    Delete,
    Insert,
    Update,
    Merge,
    Index,
    Constraint,
    Trigger,
    Rule,
    Policy,
    Statistics,
    Publication,
    PropertyGraph,
    GraphTable,
    Copy,
}

#[derive(Debug)]
pub struct Query {
    pub(crate) kind: QueryKind,
    pub(crate) ptr: InIrFile<SyntaxNodePtr>,
    #[expect(dead_code)]
    pub(crate) parent: Option<QueryId>,
    pub sources: SmallVec<[SourceId; 2]>,
    pub(crate) aliased: Vec<SourceRange>,
    pub(crate) columns: Columns,
}

impl Query {
    pub(crate) fn next_position(&self) -> SourcePosition {
        SourcePosition(self.sources.len())
    }

    pub(crate) fn positions(&self) -> SourceRange {
        SourceRange::new(SourcePosition(0), self.next_position())
    }

    pub(crate) fn positions_from(&self, start: SourcePosition) -> SourceRange {
        SourceRange::new(start, self.next_position())
    }

    pub(crate) fn source_at(&self, position: SourcePosition) -> SourceId {
        self.sources[position.0]
    }

    pub(crate) fn sources_in(&self, range: SourceRange) -> &[SourceId] {
        &self.sources[range.start.0..range.end.0]
    }

    pub(crate) fn is_aliased(&self, position: SourcePosition) -> bool {
        self.aliased.iter().any(|range| range.contains(position))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub(crate) struct SourcePosition(usize);

impl SourcePosition {
    pub(crate) const fn new(index: usize) -> SourcePosition {
        SourcePosition(index)
    }

    pub(crate) fn next(self) -> SourcePosition {
        SourcePosition(self.0 + 1)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct SourceRange {
    pub(crate) start: SourcePosition,
    pub(crate) end: SourcePosition,
}

impl SourceRange {
    pub(crate) const fn new(start: SourcePosition, end: SourcePosition) -> SourceRange {
        SourceRange { start, end }
    }

    pub(crate) const fn up_to(end: SourcePosition) -> SourceRange {
        SourceRange::new(SourcePosition(0), end)
    }

    pub(crate) fn single(position: SourcePosition) -> SourceRange {
        SourceRange::new(position, position.next())
    }

    pub(crate) fn contains(self, position: SourcePosition) -> bool {
        self.start <= position && position < self.end
    }

    pub(crate) fn contains_range(self, other: SourceRange) -> bool {
        self.start <= other.start && other.end <= self.end
    }

    pub(crate) fn intersect(self, other: SourceRange) -> SourceRange {
        SourceRange::new(self.start.max(other.start), self.end.min(other.end))
    }

    pub(crate) fn iter(self) -> impl DoubleEndedIterator<Item = SourcePosition> + Clone {
        (self.start.0..self.end.0).map(SourcePosition)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceKind {
    Cte(CteId),
    Table(TableId),
    External,
    Subquery(QueryId),
    Function(FunctionId),
    Join,
    UsingAlias,
    Returning(SourceId),
    Excluded(SourceId),
    RuleRelation(SourceId),
    ElementVariable,
    Other,
}

impl SourceKind {
    pub fn is_qualified_only(self) -> bool {
        matches!(
            self,
            SourceKind::UsingAlias
                | SourceKind::Returning(_)
                | SourceKind::RuleRelation(_)
                | SourceKind::ElementVariable
        )
    }
}

#[derive(Debug, Clone)]
pub struct Scope {
    pub query: QueryId,
    pub parent: Option<ScopeId>,
    pub(crate) visible: SourceRange,
    pub(crate) hidden: Vec<SourceRange>,
    pub(crate) aliased: usize,
}

impl Scope {
    pub fn visible_sources<'a>(
        &'a self,
        query: &'a Query,
    ) -> impl Iterator<Item = SourceId> + Clone + 'a {
        self.visible_positions(query)
            .map(|pos| query.source_at(pos))
    }

    pub(crate) fn visible_positions<'a>(
        &'a self,
        query: &'a Query,
    ) -> impl Iterator<Item = SourcePosition> + Clone + 'a {
        self.visible
            .iter()
            .filter(move |&pos| !self.is_aliased(query, pos) && !self.is_hidden(pos))
    }

    pub(crate) fn hidden_positions<'a>(
        &'a self,
        query: &'a Query,
    ) -> impl Iterator<Item = SourcePosition> + 'a {
        self.hidden
            .iter()
            .flat_map(|range| range.intersect(self.visible).iter())
            .filter(move |&pos| !self.is_aliased(query, pos))
    }

    pub(crate) fn is_hidden(&self, position: SourcePosition) -> bool {
        self.hidden.iter().any(|range| range.contains(position))
    }

    pub(crate) fn is_aliased(&self, query: &Query, position: SourcePosition) -> bool {
        query.aliased[..self.aliased]
            .iter()
            .any(|range| range.contains(position))
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Source {
    pub name: Option<Name>,
    pub kind: SourceKind,
    pub ptr: InIrFile<SyntaxNodePtr>,
    pub alias_ptr: Option<InIrFile<AstPtr<ast::TableAlias>>>,
    pub columns: Columns,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SystemColumn {
    TableOid,
    Ctid,
    Xmin,
    Xmax,
    Cmin,
    Cmax,
}

impl SystemColumn {
    pub(crate) fn from_name(name: &str) -> Option<SystemColumn> {
        Some(match name {
            "tableoid" => SystemColumn::TableOid,
            "ctid" => SystemColumn::Ctid,
            "xmin" => SystemColumn::Xmin,
            "xmax" => SystemColumn::Xmax,
            "cmin" => SystemColumn::Cmin,
            "cmax" => SystemColumn::Cmax,
            _ => return None,
        })
    }

    pub(crate) fn type_name(self) -> &'static str {
        match self {
            SystemColumn::TableOid => "oid",
            SystemColumn::Ctid => "tid",
            SystemColumn::Xmin | SystemColumn::Xmax => "xid",
            SystemColumn::Cmin | SystemColumn::Cmax => "cid",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resolution {
    Column {
        source: Option<SourceId>,
        column: ColumnId,
    },
    SystemColumn {
        source: SourceId,
        column: SystemColumn,
    },
    Source(SourceId),
    Cte(CteId),
    Table(TableId),
    Function(FunctionId),
    Param(ParamId),
    Type(TypeId),
    Window(WindowId),
    JsonPath(JsonPathId),
    Index(IndexId),
    Constraint(ConstraintId),
    Trigger(TriggerId),
    Rule(RuleId),
    Role(RoleId),
    Policy(PolicyId),
    AccessMethod(AccessMethodId),
    EventTrigger(EventTriggerId),
    Language(LanguageId),
    ForeignDataWrapper(ForeignDataWrapperId),
    Server(ServerId),
    Conversion(ConversionId),
    OperatorFamily(OperatorFamilyId),
    OperatorClass(OperatorClassId),
    Statistics(StatisticsId),
    TextSearch(TextSearchId),
    Publication(PublicationId),
    Subscription(SubscriptionId),
    GraphElement(GraphElementId),
    GraphLabel(GraphLabelId),
    EnumLabel(EnumLabelId),
    GraphProperty(GraphPropertyId),
    Collation(CollationId),
    Schema(SchemaId),
    Tablespace(TablespaceId),
    Database(DatabaseId),
    Extension(ExtensionId),
    Operator(OperatorId),
    Savepoint(SavepointId),
    Cursor(CursorId),
    PreparedTransaction(PreparedTransactionId),
    PreparedStatement(PreparedStatementId),
    Channel(ChannelId),
    Unknown,
    Unresolved,
    Ambiguous,
}

impl Resolution {
    pub(crate) fn source(self) -> Option<SourceId> {
        match self {
            Resolution::Column {
                source: Some(source),
                ..
            }
            | Resolution::SystemColumn { source, .. }
            | Resolution::Source(source) => Some(source),
            Resolution::Column { source: None, .. }
            | Resolution::Cte(_)
            | Resolution::Table(_)
            | Resolution::Function(_)
            | Resolution::Param(_)
            | Resolution::Type(_)
            | Resolution::Window(_)
            | Resolution::JsonPath(_)
            | Resolution::Savepoint(_)
            | Resolution::Cursor(_)
            | Resolution::PreparedTransaction(_)
            | Resolution::PreparedStatement(_)
            | Resolution::Channel(_)
            | Resolution::Index(_)
            | Resolution::Constraint(_)
            | Resolution::Trigger(_)
            | Resolution::Rule(_)
            | Resolution::Role(_)
            | Resolution::Policy(_)
            | Resolution::AccessMethod(_)
            | Resolution::EventTrigger(_)
            | Resolution::Language(_)
            | Resolution::ForeignDataWrapper(_)
            | Resolution::Server(_)
            | Resolution::Conversion(_)
            | Resolution::OperatorFamily(_)
            | Resolution::OperatorClass(_)
            | Resolution::Statistics(_)
            | Resolution::TextSearch(_)
            | Resolution::Publication(_)
            | Resolution::Subscription(_)
            | Resolution::GraphElement(_)
            | Resolution::GraphLabel(_)
            | Resolution::EnumLabel(_)
            | Resolution::GraphProperty(_)
            | Resolution::Collation(_)
            | Resolution::Schema(_)
            | Resolution::Tablespace(_)
            | Resolution::Database(_)
            | Resolution::Extension(_)
            | Resolution::Operator(_)
            | Resolution::Unknown
            | Resolution::Unresolved
            | Resolution::Ambiguous => None,
        }
    }

    pub fn item(self) -> Option<Item> {
        Some(match self {
            Resolution::Column { column, .. } => Item::Column(column),
            Resolution::Source(source) => Item::Source(source),
            Resolution::Cte(cte) => Item::Cte(cte),
            Resolution::Table(table) => Item::Table(table),
            Resolution::Function(function) => Item::Function(function),
            Resolution::Param(param) => Item::Param(param),
            Resolution::Type(ty) => Item::Type(ty),
            Resolution::Window(window) => Item::Window(window),
            Resolution::JsonPath(path) => Item::JsonPath(path),
            Resolution::Index(index) => Item::Index(index),
            Resolution::Constraint(constraint) => Item::Constraint(constraint),
            Resolution::Trigger(trigger) => Item::Trigger(trigger),
            Resolution::Rule(rule) => Item::Rule(rule),
            Resolution::Role(role) => Item::Role(role),
            Resolution::Policy(policy) => Item::Policy(policy),
            Resolution::AccessMethod(access_method) => Item::AccessMethod(access_method),
            Resolution::EventTrigger(event_trigger) => Item::EventTrigger(event_trigger),
            Resolution::Language(language) => Item::Language(language),
            Resolution::ForeignDataWrapper(wrapper) => Item::ForeignDataWrapper(wrapper),
            Resolution::Server(server) => Item::Server(server),
            Resolution::Conversion(conversion) => Item::Conversion(conversion),
            Resolution::OperatorFamily(family) => Item::OperatorFamily(family),
            Resolution::OperatorClass(class) => Item::OperatorClass(class),
            Resolution::Statistics(statistics) => Item::Statistics(statistics),
            Resolution::TextSearch(text_search) => Item::TextSearch(text_search),
            Resolution::Publication(publication) => Item::Publication(publication),
            Resolution::Subscription(subscription) => Item::Subscription(subscription),
            Resolution::GraphElement(graph_element) => Item::GraphElement(graph_element),
            Resolution::GraphLabel(graph_label) => Item::GraphLabel(graph_label),
            Resolution::GraphProperty(graph_property) => Item::GraphProperty(graph_property),
            Resolution::EnumLabel(label) => Item::EnumLabel(label),
            Resolution::Collation(collation) => Item::Collation(collation),
            Resolution::Schema(schema) => Item::Schema(schema),
            Resolution::Tablespace(tablespace) => Item::Tablespace(tablespace),
            Resolution::Database(database) => Item::Database(database),
            Resolution::Extension(extension) => Item::Extension(extension),
            Resolution::Operator(operator) => Item::Operator(operator),
            Resolution::Savepoint(savepoint) => Item::Savepoint(savepoint),
            Resolution::Cursor(cursor) => Item::Cursor(cursor),
            Resolution::PreparedTransaction(prepared) => Item::PreparedTransaction(prepared),
            Resolution::PreparedStatement(prepared) => Item::PreparedStatement(prepared),
            Resolution::Channel(channel) => Item::Channel(channel),
            Resolution::SystemColumn { .. }
            | Resolution::Unknown
            | Resolution::Unresolved
            | Resolution::Ambiguous => return None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReferenceKind {
    Column,
    Relation,
    Table,
    Function(RoutineKind),
    Param,
    Type,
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
    TextSearch(TextSearchKind),
    Publication,
    Subscription,
    GraphElement,
    GraphLabel,
    EnumLabel,
    GraphProperty,
    Collation,
    Schema,
    Tablespace,
    Database,
    Extension,
    Operator,
    Savepoint,
    Cursor,
    PreparedTransaction,
    PreparedStatement,
    Channel,
}

impl ReferenceKind {
    pub(crate) fn may_be_provided_by_extension(self) -> bool {
        match self {
            ReferenceKind::Relation
            | ReferenceKind::Table
            | ReferenceKind::Function(_)
            | ReferenceKind::Type
            | ReferenceKind::AccessMethod
            | ReferenceKind::EventTrigger
            | ReferenceKind::Language
            | ReferenceKind::ForeignDataWrapper
            | ReferenceKind::Server
            | ReferenceKind::Conversion
            | ReferenceKind::OperatorFamily
            | ReferenceKind::OperatorClass
            | ReferenceKind::TextSearch(_)
            | ReferenceKind::Collation
            | ReferenceKind::Operator => true,
            ReferenceKind::Column
            | ReferenceKind::Param
            | ReferenceKind::Window
            | ReferenceKind::JsonPath
            | ReferenceKind::Index
            | ReferenceKind::Constraint
            | ReferenceKind::Trigger
            | ReferenceKind::Rule
            | ReferenceKind::Role
            | ReferenceKind::Policy
            | ReferenceKind::Statistics
            | ReferenceKind::Publication
            | ReferenceKind::Subscription
            | ReferenceKind::GraphElement
            | ReferenceKind::GraphLabel
            | ReferenceKind::EnumLabel
            | ReferenceKind::GraphProperty
            | ReferenceKind::Schema
            | ReferenceKind::Tablespace
            | ReferenceKind::Database
            | ReferenceKind::Extension
            | ReferenceKind::Savepoint
            | ReferenceKind::Cursor
            | ReferenceKind::PreparedTransaction
            | ReferenceKind::PreparedStatement
            | ReferenceKind::Channel => false,
        }
    }
}

#[derive(Debug)]
pub struct Reference {
    pub(crate) name: Name,
    pub(crate) kind: ReferenceKind,
    pub(crate) range: IrFileRange,
    pub resolution: Resolution,
    pub scope: Option<ScopeId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Item {
    Reference(RefId),
    Cte(CteId),
    Column(ColumnId),
    Source(SourceId),
    Table(TableId),
    Function(FunctionId),
    Param(ParamId),
    Type(TypeId),
    Window(WindowId),
    JsonPath(JsonPathId),
    Index(IndexId),
    Constraint(ConstraintId),
    Trigger(TriggerId),
    Rule(RuleId),
    Role(RoleId),
    Policy(PolicyId),
    AccessMethod(AccessMethodId),
    EventTrigger(EventTriggerId),
    Language(LanguageId),
    ForeignDataWrapper(ForeignDataWrapperId),
    Server(ServerId),
    Conversion(ConversionId),
    OperatorFamily(OperatorFamilyId),
    OperatorClass(OperatorClassId),
    Statistics(StatisticsId),
    TextSearch(TextSearchId),
    Publication(PublicationId),
    Subscription(SubscriptionId),
    GraphElement(GraphElementId),
    GraphLabel(GraphLabelId),
    EnumLabel(EnumLabelId),
    GraphProperty(GraphPropertyId),
    Collation(CollationId),
    Schema(SchemaId),
    Tablespace(TablespaceId),
    Database(DatabaseId),
    Extension(ExtensionId),
    Operator(OperatorId),
    Savepoint(SavepointId),
    Cursor(CursorId),
    PreparedTransaction(PreparedTransactionId),
    PreparedStatement(PreparedStatementId),
    Channel(ChannelId),
    TransactionBegin(TransactionId),
    TransactionEnd(TransactionId),
    CaseKeyword(CaseId),
    Star(StarId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemRange {
    pub range: TextRange,
    pub item: Item,
}

#[derive(Debug, Clone)]
pub(crate) struct SearchPathChange {
    pub(crate) start: TextSize,
    pub(crate) path: Box<[Name]>,
}
