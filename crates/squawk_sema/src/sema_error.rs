use std::borrow::Cow;
use std::fmt;

use crate::arena::IdxRange;
use crate::builtin_ty::BuiltinTy;
use crate::interner::{Interner, Name};
use crate::ir::{
    AccessMethodKind, FunctionKind, IntervalTypeModifier, ParamMode, ReferenceKind, Resolution,
    ReturnKind, RoutineKind, RuleEvent, TableKind, TextSearchKind, TypeKind, TypeModifier,
};
use squawk_diagnostics::{Edit, Fix};
use squawk_rowan::{TextRange, TextSize};
use squawk_syntax::ast;
use squawk_syntax::quote::{quote_ident, quote_string_literal};

use crate::expr_context::{ConditionKind, ExprContext};
use crate::lookup::TableLookup;
use crate::lower::OutputClause;
use crate::semantic_index::{DiagnosticKind, Errors, Suggestion};
use squawk_literal::float::FloatType;
use squawk_literal::input_error::InputErrorKind;
use squawk_literal::int::IntType;
use squawk_literal::json::JsonType;
use squawk_literal::numeric::NumericTypeModifier;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SimilarColumn {
    pub(crate) qualifier: Option<Name>,
    pub(crate) column: Name,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ConflictTargetKey {
    pub(crate) columns: IdxRange<Name>,
    pub(crate) insert_at: TextSize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SimilarType {
    Named(Name),
    Keyword(KeywordTypeName),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct KeywordTypeName(usize);

impl KeywordTypeName {
    pub(crate) fn all() -> impl Iterator<Item = KeywordTypeName> {
        (0..ast::KEYWORD_TYPE_NAMES.len()).map(KeywordTypeName)
    }

    pub(crate) fn as_str(self) -> &'static str {
        ast::KEYWORD_TYPE_NAMES[self.0]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BoolInput {
    True,
    False,
    Yes,
    No,
    On,
    Off,
}

impl BoolInput {
    pub(crate) const ALL: [BoolInput; 6] = [
        BoolInput::True,
        BoolInput::False,
        BoolInput::Yes,
        BoolInput::No,
        BoolInput::On,
        BoolInput::Off,
    ];

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            BoolInput::True => "true",
            BoolInput::False => "false",
            BoolInput::Yes => "yes",
            BoolInput::No => "no",
            BoolInput::On => "on",
            BoolInput::Off => "off",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Similar {
    Column(SimilarColumn),
    Table(Name),
    Alias { alias: Name, path_range: TextRange },
    Type(SimilarType),
    Window(Name),
    EnumLabel(Name),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct CollationName {
    pub(crate) schema: Option<Name>,
    pub(crate) name: Name,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TyName {
    pub(crate) name: Name,
    pub(crate) array: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TypedTableChange {
    Add,
    SetType,
    Drop,
    Rename,
}

impl TypedTableChange {
    fn text(self) -> &'static str {
        match self {
            TypedTableChange::Add => "add a column to",
            TypedTableChange::SetType => "change a column type of",
            TypedTableChange::Drop => "drop a column from",
            TypedTableChange::Rename => "rename a column of",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ColumnTypeName {
    pub(crate) ty: TyName,
    pub(crate) modifier: TypeModifier,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OperandName {
    Ty(TyName),
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OpReplacement {
    Concat,
    Equals,
}

impl OpReplacement {
    pub(crate) fn text(self) -> &'static str {
        match self {
            OpReplacement::Concat => "||",
            OpReplacement::Equals => "=",
        }
    }

    fn message(self) -> &'static str {
        match self {
            OpReplacement::Concat => "use `||` to concatenate strings",
            OpReplacement::Equals => "use `=` to compare for equality",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LookupKind {
    Call,
    Signature,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DirectArgs {
    Fixed,
    Variadic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ErrorArgs {
    List(IdxRange<ErrorArg>),
    Star,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ArgLabel {
    Position(usize),
    Name(Name),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct MissingOpType {
    pub(crate) ty: TyName,
    pub(crate) field: Option<MissingOpField>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct MissingOpField {
    pub(crate) name: Name,
    pub(crate) owner: TyName,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OpNeed {
    Equality,
    Ordering,
    Hashing,
}

impl fmt::Display for OpNeed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            OpNeed::Equality => "equality",
            OpNeed::Ordering => "ordering",
            OpNeed::Hashing => "hashable equality",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OpClause {
    GroupBy,
    Distinct,
    PartitionBy,
    SetOp(CompoundOp),
    OrderBy,
    RecursiveUnion,
    DistinctAggregate,
    GinIndex,
}

impl OpClause {
    pub(crate) fn need(self) -> OpNeed {
        match self {
            OpClause::GroupBy | OpClause::Distinct | OpClause::SetOp(_) => OpNeed::Equality,
            OpClause::OrderBy
            | OpClause::PartitionBy
            | OpClause::DistinctAggregate
            | OpClause::GinIndex => OpNeed::Ordering,
            OpClause::RecursiveUnion => OpNeed::Hashing,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OpCallee {
    Function(Name),
    Operator(Name),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ErrorParam {
    pub(crate) name: Option<Name>,
    pub(crate) position: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ErrorReturnType {
    pub(crate) ty: TyName,
    pub(crate) kind: ReturnKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct OutsideSearchPath {
    pub(crate) schema: Name,
    pub(crate) others: usize,
    pub(crate) qualify_at: Option<TextSize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AmbiguousCandidates {
    Columns(IdxRange<Name>),
    Routines(ErrorCandidates),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ErrorCandidates {
    pub(crate) shown: IdxRange<ErrorCandidate>,
    pub(crate) total: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct AssignmentCast {
    pub(crate) parens: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AssignmentKind {
    Value,
    Default,
    Generated,
    PartitionBound,
    DomainDefault,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ForeignKeyPair {
    pub(crate) column: Name,
    pub(crate) referenced_column: Name,
    pub(crate) ty: TyName,
    pub(crate) referenced_ty: TyName,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ErrorCandidate {
    pub(crate) args: ErrorArgs,
    pub(crate) reason: Option<CandidateReason>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CandidateReason {
    ArgType {
        position: usize,
        expected: TyName,
        found: TyName,
    },
    ArgCount {
        min: usize,
        max: usize,
        supplied: usize,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ErrorArg {
    pub(crate) name: Option<Name>,
    pub(crate) ty: OperandName,
    pub(crate) mode: ParamMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ColumnDependent {
    pub(crate) kind: ColumnDependentKind,
    pub(crate) name: Name,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ColumnDependentKind {
    View,
    Trigger,
    Rule,
    Policy,
    Function,
    Constraint,
    Index,
    Statistics,
    Publication,
    GeneratedColumn,
}

impl fmt::Display for ColumnDependentKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            ColumnDependentKind::View => "view",
            ColumnDependentKind::Trigger => "trigger",
            ColumnDependentKind::Rule => "rule",
            ColumnDependentKind::Policy => "policy",
            ColumnDependentKind::Function => "function",
            ColumnDependentKind::Constraint => "constraint",
            ColumnDependentKind::Index => "index",
            ColumnDependentKind::Statistics => "statistics object",
            ColumnDependentKind::Publication => "publication",
            ColumnDependentKind::GeneratedColumn => "generated column",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ObjectKind {
    Relation,
    Type,
    Role,
    AccessMethod,
    ForeignDataWrapper,
    Server,
    Statistics,
    Publication,
    Subscription,
    GraphElement,
    GraphProperty,
    GraphLabel,
    Conversion,
    Language,
    EventTrigger,
    Schema,
    Tablespace,
    Database,
    Operator,
    OperatorFamily,
    OperatorClass,
    Collation,
    Extension,
    PreparedStatement,
    Cursor,
    EnumLabel,
    Function,
    TextSearch(TextSearchKind),
    Table(TableKind),
}

impl fmt::Display for ObjectKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            ObjectKind::Relation => "relation",
            ObjectKind::Type => "type",
            ObjectKind::Role => "role",
            ObjectKind::AccessMethod => "access method",
            ObjectKind::ForeignDataWrapper => "foreign-data wrapper",
            ObjectKind::Server => "server",
            ObjectKind::Statistics => "statistics object",
            ObjectKind::Publication => "publication",
            ObjectKind::Subscription => "subscription",
            ObjectKind::GraphElement => "element table",
            ObjectKind::GraphProperty => "property",
            ObjectKind::GraphLabel => "label",
            ObjectKind::Conversion => "conversion",
            ObjectKind::Language => "language",
            ObjectKind::EventTrigger => "event trigger",
            ObjectKind::Schema => "schema",
            ObjectKind::Tablespace => "tablespace",
            ObjectKind::Database => "database",
            ObjectKind::Operator => "operator",
            ObjectKind::OperatorFamily => "operator family",
            ObjectKind::OperatorClass => "operator class",
            ObjectKind::Collation => "collation",
            ObjectKind::Extension => "extension",
            ObjectKind::PreparedStatement => "prepared statement",
            ObjectKind::Cursor => "cursor",
            ObjectKind::EnumLabel => "enum label",
            ObjectKind::Function => "function",
            ObjectKind::TextSearch(kind) => return write!(f, "{kind}"),
            ObjectKind::Table(kind) => return write!(f, "{kind}"),
        })
    }
}

impl ObjectKind {
    fn duplicate_kind(self) -> DiagnosticKind {
        match self {
            ObjectKind::Relation => DiagnosticKind::DuplicateRelation,
            ObjectKind::Type => DiagnosticKind::DuplicateType,
            ObjectKind::Role => DiagnosticKind::DuplicateRole,
            ObjectKind::AccessMethod => DiagnosticKind::DuplicateAccessMethod,
            ObjectKind::ForeignDataWrapper => DiagnosticKind::DuplicateForeignDataWrapper,
            ObjectKind::Server => DiagnosticKind::DuplicateServer,
            ObjectKind::Statistics => DiagnosticKind::DuplicateStatistics,
            ObjectKind::Publication => DiagnosticKind::DuplicatePublication,
            ObjectKind::Subscription => DiagnosticKind::DuplicateSubscription,
            ObjectKind::GraphElement => DiagnosticKind::DuplicateGraphElement,
            ObjectKind::GraphProperty => DiagnosticKind::DuplicateGraphProperty,
            ObjectKind::GraphLabel => DiagnosticKind::DuplicateGraphLabel,
            ObjectKind::Conversion => DiagnosticKind::DuplicateConversion,
            ObjectKind::Language => DiagnosticKind::DuplicateLanguage,
            ObjectKind::EventTrigger => DiagnosticKind::DuplicateEventTrigger,
            ObjectKind::Schema => DiagnosticKind::DuplicateSchema,
            ObjectKind::Tablespace => DiagnosticKind::DuplicateTablespace,
            ObjectKind::Database => DiagnosticKind::DuplicateDatabase,
            ObjectKind::Operator => DiagnosticKind::DuplicateOperator,
            ObjectKind::OperatorFamily => DiagnosticKind::DuplicateOperatorFamily,
            ObjectKind::OperatorClass => DiagnosticKind::DuplicateOperatorClass,
            ObjectKind::Collation => DiagnosticKind::DuplicateCollation,
            ObjectKind::Extension => DiagnosticKind::DuplicateExtension,
            ObjectKind::PreparedStatement => DiagnosticKind::DuplicatePreparedStatement,
            ObjectKind::Cursor => DiagnosticKind::DuplicateCursor,
            ObjectKind::EnumLabel => DiagnosticKind::DuplicateEnumLabel,
            ObjectKind::Function => DiagnosticKind::DuplicateFunction,
            ObjectKind::TextSearch(_) => DiagnosticKind::DuplicateTextSearch,
            ObjectKind::Table(_) => DiagnosticKind::DuplicateRelation,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SharedObjectType {
    Role,
    Database,
}

impl SharedObjectType {
    fn type_name(self) -> &'static str {
        match self {
            SharedObjectType::Role => "regrole",
            SharedObjectType::Database => "regdatabase",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NumericOverflow {
    Format,
    TypeModifier(NumericTypeModifier),
    Infinite(NumericTypeModifier),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OperatorOptionProblem {
    OwnNegator,
    NeedsBoolean,
    NeedsBinary,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CastProblem {
    ArgCount,
    SourceArg,
    SecondArg,
    ThirdArg,
    ReturnType,
    ReturnsSet,
    SameType,
    PseudoType,
    Composite,
    Enum,
    Exists,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PublicationFilterProblem {
    Aggregate(Name),
    Mutable(Name),
    UserDefined(Name),
    SystemColumn(Name),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OnlyParentChange {
    AddColumn,
    ColumnType,
    Constraint,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum InheritProblem {
    Partitioned,
    Partition,
    Temporary,
    NotParent(Name),
    MissingColumn(Name),
    NotNull(Name),
    ChildGenerated(Name),
    MissingCheck(Name),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum GenerationMismatch {
    ChildGenerated,
    ChildDefault,
    ChildNotGenerated,
    Kind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum InheritConflict {
    GeneratedIdentity,
    Storage,
    Compression,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum JsonInputProblem {
    Format,
    UniqueKeys,
    Encoding,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum JsonDefaultProblem {
    Kind,
    ColumnReference,
    Set,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TriggerRelationReason {
    NoTriggers,
    InsteadOf,
    RowBeforeAfter,
    Truncate,
    RowTransitionTables,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SelectRuleShape {
    Condition,
    MultipleActions,
    NotInsteadSelect,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AggregateClause {
    Distinct,
    OrderBy,
    Filter,
    Over,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AttachPartitionReason {
    Typed,
    InheritanceChild,
    InheritanceParent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum IdentityChange {
    Add,
    Change,
    Drop,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RangeBoundClause {
    From,
    To,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SemaError {
    RepackColumnsWithoutAnalyze,
    NoCreationSchema,
    PrepareTemporaryObjects,
    MissingTextSearchTemplate,
    UnknownCheckpointOption {
        name: Name,
    },
    InvalidCheckpointMode {
        value: Name,
    },
    CurrvalBeforeNextval {
        sequence: Name,
    },
    CursorNotPositioned {
        cursor: Name,
    },
    UncommittedEnumValue {
        ty: Name,
        value: Name,
    },
    StatementInTransactionBlock {
        statement: TransactionBlockStatement,
    },
    ReadOnlyTransactionWrite,
    ResetTransactionParameter {
        parameter: TransactionParameter,
    },
    TransactionModeAfterQuery {
        mode: TransactionModeAfterQuery,
    },

    StatementOutsideTransactionBlock {
        statement: TransactionBlockStatement,
    },
    MissingCollationLocale,
    InvalidBuiltinLocale {
        locale: Name,
    },
    CatalogCreation {
        name: Name,
    },
    SystemCatalogModification {
        table: Name,
    },
    RequiredExtensionMissing {
        extension: Name,
        required: Name,
    },
    UserMappingState {
        role: Name,
        server: Name,
        state: UserMappingState,
    },
    ForeignTableWithoutHandler {
        table: Name,
        wrapper: Name,
    },
    DependentPrivileges {
        role: Name,
        grantee: Name,
    },
    CastDependents {
        source: TyName,
        target: TyName,
    },
    DropAttributeWithDependents {
        attribute: Name,
        ty: Name,
        dependent: ColumnDependent,
    },
    ExtensionMemberDrop {
        object: ObjectKind,
        name: Name,
        extension: Name,
    },
    ArrayTypeDrop {
        element: Name,
    },
    ArrayTypeAlter {
        element: Name,
    },
    ArrayTypePrivileges {
        element: Name,
    },
    TypeInUse {
        altered: AlteredType,
        user: TypeUserName,
        domain_container: bool,
    },
    BuiltinObjectDrop {
        object: ObjectKind,
        name: Name,
    },
    PolicyRecursion {
        table: Name,
    },
    RuleRecursion {
        table: Name,
    },
    RuleNewMultipleAssignment {
        column: Name,
        rule: Name,
    },
    RuleWithNameConflict {
        name: Name,
        rule: Name,
    },
    WithRewrittenIntoMultipleQueries {
        table: Name,
    },
    RuleInWithDml {
        rule: Name,
        kind: UnsupportedRuleKind,
    },
    RuleReturningUnsupported {
        event: RuleEvent,
        table: Name,
    },
    RuleReturningCount {
        expected: usize,
        found: usize,
    },
    RuleReturningType {
        position: usize,
        column: Name,
        expected: TyName,
        found: TyName,
    },
    RuleRelationInSetOperation {
        relation: Name,
    },
    RuleRelationInWith {
        relation: Name,
    },
    ConditionalRuleAction,
    RecursiveView {
        view: Name,
    },
    UnpopulatedMaterializedView {
        view: Name,
    },
    MaterializedViewTemporaryObject,
    StoredSharedObjectConstant {
        ty: SharedObjectType,
    },
    CopyQueryRule {
        rule: Name,
    },
    CopyWhereSystemColumn {
        column: Name,
    },
    CopyWhereGeneratedColumn {
        column: Name,
    },
    PartitionedReturningSystemColumn {
        column: Name,
    },
    MergeViewPartialTriggers {
        view: Name,
    },
    MergeWhenSystemColumn {
        column: Name,
    },
    SerialArray {
        name: Name,
    },
    UsingIndexInCreateTable,
    AggregateSerialFuncPair,
    CompoundOrderByExpr,
    OperatorMissingRightArg {
        name: Name,
        postfix: bool,
    },
    SchemaElementInOtherSchema {
        schema: Name,
        other: Name,
    },
    SystemColumnNotAllowed {
        column: Name,
        usage: SystemColumnUsage,
    },
    ViewBaseColumnAssignedTwice {
        column: Name,
        first: Name,
        second: Name,
    },
    LikeWholeRowIndex {
        index: Name,
        table: Name,
    },
    TemporarySchemaMove,
    ReplicaIdentityNotNull {
        column: Name,
        index: Name,
    },
    ResetOptionValue,
    AlterColumnTypeTwice {
        column: Name,
    },
    DropExpressionVirtual {
        column: Name,
    },
    GeneratedColumnTypeUsing {
        column: Name,
    },
    CannotChangeDatabase,
    ValuesLengthMismatch {
        expected: usize,
        found: usize,
    },
    InsertMoreExpressionsThanTargets {
        expressions: usize,
        targets: usize,
    },
    RenameSelectRule,
    NestedAggregate,
    AggregateContainsWindow,
    NestedWindow,
    WindowWithoutOver {
        name: Name,
        over_at: Option<TextSize>,
    },
    OuterAggregateDirectArgs,
    MisplacedGrouping {
        context: ExprContext,
    },
    MisplacedAggregate {
        context: ExprContext,
    },
    MisplacedWindow {
        context: ExprContext,
    },
    MisplacedSetReturningFunction {
        context: ExprContext,
    },
    SetReturningFunctionIn {
        construct: SetReturningConstruct,
    },
    SetReturningFunctionNotTopLevel,
    EmptyArrayType {
        cast: Option<TyName>,
    },
    SubArrayLengthMismatch {
        expected: usize,
        found: usize,
    },
    TooManySubscripts {
        found: usize,
    },
    FixedLengthArraySlice {
        ty: TyName,
    },
    NotSubscriptable {
        ty: TyName,
    },
    UndeterminedAnyarrayElement,
    MisplacedRowExpansion,
    FullJoinCondition,
    OrderedSetOver {
        name: Name,
    },
    NullifSetReturning,
    StarWithoutFrom,
    UnqualifiedColumnName,
    TooManyDottedNames {
        max: usize,
    },
    CrossDatabaseReference {
        name: Name,
    },
    JsonReturningSetof,
    AggregateWindowModify {
        name: Name,
    },
    WindowWithinGroup {
        name: Name,
    },
    NullTreatmentNotAllowed {
        name: Name,
        aggregate: bool,
        ignore: bool,
    },
    GroupByStrategy {
        unsortable: TyName,
        unhashable: TyName,
    },
    RowComparisonNotBool {
        found: TyName,
    },
    RowComparisonInterpretation {
        name: Name,
    },
    RecordResultColumnCount {
        name: Name,
        returned: usize,
        defined: usize,
    },
    RecordResultColumnType {
        name: Name,
        position: usize,
        returned: TyName,
        defined: TyName,
    },
    UndeterminedRowType {
        name: Name,
    },
    RecordColumnTypeMismatch {
        position: usize,
        left: TyName,
        right: TyName,
    },
    RecordColumnCountMismatch {
        left: usize,
        right: usize,
    },
    PopulateRecordNotRow {
        name: Name,
        found: TyName,
    },
    LockingUnsupportedSource {
        strength: LockStrength,
        source: LockedSource,
        location: LockLocation,
    },
    LockingConflict {
        strength: LockStrength,
        conflict: LockingConflict,
        location: LockLocation,
    },
    MisplacedColumnReference {
        context: ExprContext,
    },
    MisplacedSubquery {
        context: ExprContext,
    },
    GeneratedColumnReference {
        column: Name,
    },
    SubqueryColumnCount {
        expected: usize,
        found: usize,
    },
    Duplicate {
        object: ObjectKind,
        name: Name,
    },
    DuplicateInSchema {
        object: ObjectKind,
        name: Name,
        schema: Name,
    },
    DuplicateForAccessMethod {
        object: ObjectKind,
        name: Name,
        access_method: Option<Name>,
    },
    DuplicatePolicy {
        name: Name,
        table: Name,
    },
    DuplicateTrigger {
        name: Name,
        table: Name,
    },
    DuplicateRule {
        name: Name,
        table: Name,
    },
    DuplicateConstraint {
        name: Name,
        owner: Name,
        domain: bool,
    },
    CircularInheritance {
        child: Name,
        parent: Name,
    },
    CompositeMemberOfItself {
        name: Name,
    },
    DuplicateColumn {
        name: Name,
        relation: Name,
    },
    DuplicateFunction {
        name: Name,
        schema: Option<Name>,
    },
    DuplicateTransform {
        ty: TyName,
        language: Name,
    },
    DuplicateColumnInList {
        name: Name,
    },
    DuplicateCte {
        name: Name,
    },
    DuplicateSource {
        name: Name,
    },
    DuplicateAssignment {
        name: Name,
    },
    DuplicateWindow {
        name: Name,
    },
    DuplicateParam {
        name: Name,
    },
    DependentObjects {
        object: ObjectKind,
        name: Name,
        cascade: Option<CascadeEdit>,
    },
    RequiredBySystem {
        schema: Name,
    },
    AccessMethodKindMismatch {
        name: Name,
        expected: AccessMethodKind,
    },
    UnresolvedCast {
        source: TyName,
        target: TyName,
    },
    UnresolvedTransform {
        ty: TyName,
        language: Name,
    },
    UnresolvedQualifiedColumn {
        qualifier: Name,
        column: Name,
        similar: Option<Name>,
    },
    QualifiedSetTarget {
        column: Name,
        relation: Name,
    },
    UnresolvedRecordField {
        column: Name,
    },
    UnresolvedReference {
        kind: ReferenceKind,
        name: Name,
        similar: Option<Similar>,
    },
    AmbiguousReference {
        kind: ReferenceKind,
        name: Name,
        candidates: Option<AmbiguousCandidates>,
    },
    NotLateral {
        table: Name,
        column: Option<Name>,
        lateral_at: TextSize,
    },
    FutureCte {
        name: Name,
        recursive_at: TextSize,
    },
    UnresolvedRoutine {
        kind: RoutineKind,
        schema: Option<Name>,
        name: Name,
        args: ErrorArgs,
        lookup: LookupKind,
        similar: Option<Name>,
        misplaced_order_by: bool,
        candidates: Option<ErrorCandidates>,
        unknown_names: bool,
        outside_search_path: Option<OutsideSearchPath>,
    },
    ArgumentTypeMismatch {
        kind: RoutineKind,
        schema: Option<Name>,
        name: Name,
        arg: ArgLabel,
        found: TyName,
        expected: TyName,
    },
    ArgumentCountMismatch {
        kind: RoutineKind,
        schema: Option<Name>,
        name: Name,
        min: usize,
        max: usize,
        supplied: usize,
        missing: IdxRange<ErrorParam>,
    },
    PositionalAfterNamed,
    DuplicateArgumentName {
        name: Name,
    },
    UnknownArgumentName {
        kind: RoutineKind,
        schema: Option<Name>,
        name: Name,
        arg: Name,
    },
    ArgumentPositionalAndNamed {
        kind: RoutineKind,
        schema: Option<Name>,
        name: Name,
        arg: Name,
    },
    MissingArguments {
        kind: RoutineKind,
        schema: Option<Name>,
        name: Name,
        missing: IdxRange<ErrorParam>,
    },
    UnlabeledVariadic {
        kind: RoutineKind,
        schema: Option<Name>,
        name: Name,
        param: Name,
        insert_at: Option<TextSize>,
    },
    ProcedureCalledAsFunction {
        schema: Option<Name>,
        name: Name,
        args: ErrorArgs,
        select_range: Option<TextRange>,
    },
    FunctionCalledAsProcedure {
        schema: Option<Name>,
        name: Name,
        args: ErrorArgs,
        call_range: Option<TextRange>,
    },
    WrongRoutineKind {
        schema: Option<Name>,
        name: Name,
        expected: RoutineKind,
        found: FunctionKind,
    },
    AggregateDroppedAsFunction {
        schema: Option<Name>,
        name: Name,
        function_range: Option<TextRange>,
    },
    TableRowTypeAlteredAsType {
        name: Name,
        kind: TableKind,
        type_range: Option<TextRange>,
    },
    CompositeTypeAlteredAsTable {
        name: Name,
        table_range: Option<TextRange>,
    },
    ColumnRenameSkipsChildren {
        column: Name,
    },
    ConstraintRenameSkipsChildren {
        name: Name,
    },
    CannotRenameInheritedColumn {
        column: Name,
    },
    CannotRenameInheritedConstraint {
        name: Name,
    },
    UnresolvedOperator {
        schema: Option<Name>,
        name: Name,
        left: Option<OperandName>,
        right: OperandName,
        lookup: LookupKind,
        ambiguous: bool,
        castable: bool,
        candidates: Option<ErrorCandidates>,
        replacement: Option<OpReplacement>,
    },
    InvalidEnumValue {
        ty: Name,
        value: Name,
        similar: Option<Name>,
    },
    InvalidBoolValue {
        value: Name,
        similar: Option<BoolInput>,
    },
    InvalidIntValue {
        ty: IntType,
        value: Name,
    },
    IntValueOutOfRange {
        ty: IntType,
        value: Name,
    },
    InvalidFloatValue {
        ty: FloatType,
        value: Name,
    },
    FloatValueOutOfRange {
        ty: FloatType,
        value: Name,
    },
    InvalidNumericValue {
        value: Name,
    },
    InvalidUuidValue {
        value: Name,
    },
    ValueLen {
        ty: ColumnTypeName,
        error: LenError,
    },
    InvalidBinaryDigit {
        digit: Name,
    },
    InvalidHexBitDigit {
        digit: Name,
    },
    InvalidByteaHexDigit {
        digit: Name,
    },
    OddHexDigits,
    InvalidByteaEscape,
    InvalidJsonValue {
        ty: JsonType,
    },
    InvalidJsonSurrogate {
        escape: Name,
    },
    UnsupportedJsonEscape,
    InvalidLiteralSyntax {
        error: InputErrorKind,
    },
    RangeBoundsOutOfOrder,
    NonContiguousRangeDifference,
    InvalidRangeBoundFlags,
    RangeBoundOverflow {
        ty: IntType,
        value: Name,
    },
    NumericValueOutOfRange {
        value: Name,
        overflow: NumericOverflow,
    },
    NotEnum {
        name: Name,
    },
    NotComposite {
        name: Name,
    },
    SequenceRowReference {
        name: Name,
    },
    StarOnAnonymousRecord,
    StarNotComposite {
        ty: TyName,
    },
    UnresolvedField {
        column: Name,
        ty: TyName,
    },
    WrongTypeKind {
        name: Name,
        expected: TypeKind,
    },
    NotTypedTable {
        table: Name,
    },
    UnchangeableRelation {
        kind: UnchangeableRelation,
        name: Name,
    },
    FieldOfNonComposite {
        field: Name,
        column: Name,
        ty: TyName,
    },
    NullIntoNotNullColumn {
        column: Name,
        source: NullSource,
    },
    NullIntoNotNullColumnDomain {
        column: Name,
        domain: Name,
        source: NullSource,
    },
    NullIntoNotNullDomain {
        domain: Name,
    },
    MutableGenerationExpression {
        callee: MutableCallee,
        volatility: MutableVolatility,
    },
    MutableIndexExpression {
        callee: MutableCallee,
        volatility: MutableVolatility,
    },
    MutableIndexPredicate {
        callee: MutableCallee,
        volatility: MutableVolatility,
    },
    MutablePartitionKey {
        callee: MutableCallee,
        volatility: MutableVolatility,
    },
    DefaultCannotBeCast {
        column: Name,
        ty: TyName,
    },
    TypedTableColumnChange {
        table: Name,
        change: TypedTableChange,
    },
    OfTypeMissingColumn {
        column: Name,
    },
    OfTypeExtraColumn {
        column: Name,
    },
    OfTypeColumnName {
        found: Name,
        expected: Name,
    },
    OfTypeColumnType {
        column: Name,
        found: ColumnTypeName,
        expected: ColumnTypeName,
    },
    TypedTableAlter {
        name: Name,
        cascade: Option<CascadeEdit>,
    },
    InvalidDomainConstraint {
        constraint: DomainConstraint,
    },
    CompoundColumnCount {
        op: CompoundOp,
        expected: usize,
        found: usize,
    },
    CompoundTypeMismatch {
        op: CompoundOp,
        left: TyName,
        right: TyName,
    },
    CommonTypeMismatch {
        source: MismatchSource,
        left: TyName,
        right: TyName,
    },
    RecursiveCteTypeMismatch {
        name: Name,
        column: usize,
        non_recursive: ColumnTypeName,
        overall: ColumnTypeName,
    },
    ColumnListTooLong {
        owner: ColumnListKind,
        name: Name,
        available: usize,
        specified: usize,
    },
    InsertMoreTargetsThanExpressions {
        expressions: usize,
        targets: usize,
        row_parens: Option<RowParens>,
    },
    MissingShellType,
    ShellType {
        ty: TyName,
    },
    ShellArrayType {
        ty: TyName,
    },
    WrongRelationKind {
        name: Name,
        expected: TableLookup,
        kind: TableKind,
        drop: Option<DropRelation>,
    },
    CannotCopy {
        name: Name,
        copy_from: bool,
        kind: TableKind,
    },
    TruncateOnlyPartitioned {
        name: Name,
        only_range: TextRange,
        r_paren_range: Option<TextRange>,
    },
    TruncateReferenced {
        name: Name,
        referencing: Name,
        cascade: TruncateCascade,
    },
    CannotOpenIndex {
        name: Name,
    },
    NotAnIndex {
        name: Name,
        kind: TableKind,
        drop: DropRelation,
    },
    ParameterlessAggregate {
        name: Name,
        star_at: TextSize,
    },
    MissingWithinGroup {
        name: Name,
        within_at: Option<TextRange>,
    },
    OrderedSetDirectArgCount {
        name: Name,
        expected: usize,
        direct_args: DirectArgs,
        supplied: usize,
    },
    HypotheticalArgCount {
        name: Name,
        hypothetical: usize,
        ordering: usize,
    },
    CannotCreateIndex {
        name: Name,
        kind: TableKind,
    },
    NotIdentityColumn {
        column: Name,
        relation: Name,
    },
    NotGeneratedColumn {
        column: Name,
        relation: Name,
    },
    IdentityColumnDefault {
        column: Name,
        relation: Name,
        change: DefaultChange,
    },
    GeneratedColumnDefault {
        column: Name,
        relation: Name,
        change: DefaultChange,
        kind: GeneratedKind,
    },
    ReplaceConstraintTrigger {
        name: Name,
        relation: Name,
    },
    DropReturnRule {
        name: Name,
        kind: TableKind,
        table: Name,
    },
    MultiplePrimaryKeys {
        table: Name,
    },
    NoPrimaryKeyForReferencedTable {
        table: Name,
    },
    NoUniqueConstraintForReferencedTable {
        table: Name,
    },
    DeferrablePrimaryKeyForReferencedTable {
        table: Name,
    },
    DeferrableUniqueConstraintForReferencedTable {
        table: Name,
    },
    NoConflictArbiter {
        foreign_table: bool,
    },
    DeferrableConflictArbiter,
    ConflictConstraintWithoutIndex,
    WholeRowConflictTarget,
    WholeRowGeneratedColumn,
    ConflictOnSystemCatalog,
    ExclusionConflictArbiter {
        action: ConflictAction,
    },
    MissingConflictTarget {
        action: ConflictAction,
        key: Option<ConflictTargetKey>,
    },
    DoSelectWithoutReturning {
        returning_at: TextSize,
    },
    ConflictWithRules {
        table: Name,
        rule: Name,
        event: ConflictRuleEvent,
    },
    RefreshConcurrentlyWithoutUniqueIndex {
        name: Name,
    },
    IndexNotOnTable {
        index: Name,
        table: Name,
    },
    UnclusterableIndex {
        index: Name,
        access_method: Name,
    },
    NoClusteredIndex {
        table: Name,
    },
    UniqueIndexNotSupported {
        access_method: Name,
    },
    InvalidOrdinal {
        clause: OutputClause,
        position: usize,
        available: usize,
    },
    NonIntegerConstant {
        clause: OutputClause,
    },
    MissingOp {
        clause: OpClause,
        ty: TyName,
        missing: MissingOpType,
    },
    CallMissingOp {
        callee: OpCallee,
        ty: TyName,
        need: OpNeed,
        missing: MissingOpType,
    },
    MissingArrayType {
        ty: TyName,
    },
    TypeModifierNotAllowed {
        ty: TyName,
    },
    ShellTypeModifier {
        ty: TyName,
    },
    PolymorphicExpectedNonArray {
        pseudo: TyName,
        ty: TyName,
    },
    PolymorphicExpectedEnum {
        pseudo: TyName,
        ty: TyName,
    },
    UndeterminedPolymorphicType {
        pseudo: TyName,
    },
    XmlserializeResultType {
        ty: TyName,
    },
    PseudoTypeInput {
        ty: TyName,
    },
    ParamTypeMismatch {
        param: Name,
        first: TyName,
        second: TyName,
    },
    UndeterminedParamType {
        param: Name,
    },
    PolymorphicDefaultTypeMismatch {
        pseudo: TyName,
        resolved: TyName,
        default: TyName,
        param: ErrorParam,
    },
    KeywordArgTypeMismatch {
        keyword: ArgKeyword,
        expected: TyName,
        found: TyName,
    },
    QuantifiedArgTypeMismatch {
        quantifier: Quantifier,
        found: TyName,
    },
    VariadicNotArray {
        found: TyName,
    },
    OperatorClassTypeMismatch {
        class: Name,
        ty: TyName,
    },
    IndeterminateColumnCollation {
        name: Name,
    },
    IndeterminateExpressionCollation {
        context: ExprContext,
    },
    NoDefaultOperatorClass {
        ty: TyName,
        access_method: Name,
    },
    ForeignKeyTypeMismatch {
        constraint: Name,
        pairs: IdxRange<ForeignKeyPair>,
    },
    ForeignKeyCollationMismatch {
        constraint: Name,
        column: Name,
        referenced_column: Name,
        collation: Name,
        referenced_collation: Name,
    },
    ComparisonTypeMismatch {
        comparison: Comparison,
        left: TyName,
        right: TyName,
        found: TyName,
    },
    WindowOverride {
        name: Name,
        clause: WindowClause,
        removal: TextRange,
    },
    WindowFrameCopy {
        name: Name,
        over_range: Option<TextRange>,
    },
    WindowAggregateOrderBy,
    WindowDistinct,
    AggregateNamedArg,
    AnonRecordLiteral,
    JsonSerializeReturningType {
        ty: TyName,
    },
    JsonExistsColumnType {
        ty: TyName,
    },
    JsonSerializeInputType {
        found: TyName,
    },
    JsonObjectKeyType {
        ty: TyName,
    },
    JsonTablePathNotLiteral,
    JsonEncodingNonBytea {
        ty: TyName,
    },
    UnsupportedJsonEncoding,
    OrderedSetVariadicNotAny,
    ReplaceFunctionRowType {
        function: Name,
    },
    IndexColumnStatistics {
        column: Name,
        index: Name,
    },
    IncludedColumnStatistics {
        column: Name,
        index: Name,
    },
    VirtualColumnStatistics {
        column: Name,
    },
    IndexColumnNumberOutOfRange {
        number: usize,
        index: Name,
        columns: usize,
    },
    MisplacedMergeAction,
    TriggerReturnType {
        name: Name,
        kind: TriggerFunctionKind,
    },
    TriggerFunctionArgs {
        kind: TriggerFunctionKind,
    },
    MissingReturnType,
    PublicationDropColumnList,
    PublicationDropWhere,
    TextSearchParserAndCopy,
    UnknownTextSearchParameter {
        kind: TextSearchKind,
        name: Name,
    },
    AllTablesPublicationMembers {
        publication: Name,
    },
    UnloggedPublishedTable {
        table: Name,
        publication: Name,
    },
    SetAllTablesOnNonEmptyPublication {
        publication: Name,
    },
    MissingReplicaIdentity {
        table: Name,
        action: PublishedAction,
        publication: Name,
    },
    PublicationFilterOutsideReplicaIdentity {
        table: Name,
        action: PublishedAction,
        publication: Name,
        column: Name,
    },
    PublicationColumnsOutsideReplicaIdentity {
        table: Name,
        action: PublishedAction,
        publication: Name,
        column: Name,
    },
    PartitionedPublicationOption {
        table: Name,
        option: PartitionedPublicationOption,
    },
    PublicationViaRootRequired {
        publication: Name,
        table: Name,
        option: PartitionedPublicationOption,
    },
    MissingLanguage {
        kind: RoutineKind,
    },
    InlineBodyLanguage,
    DoLanguage {
        language: Name,
    },
    OutParamResultType {
        name: Name,
        expected: TyName,
        returns: Option<TextRange>,
    },
    ForeignKeyColumnCount {
        referencing: usize,
        referenced: usize,
    },
    DuplicateKeyColumn {
        name: Name,
        kind: UniqueKind,
    },
    SetActionColumnNotInKey {
        name: Name,
    },
    PolicyClauseNotAllowed {
        clause: PolicyClause,
        command: PolicyCommand,
    },
    GeneratedColumnForeignKeyAction {
        column: Name,
    },
    WithoutOverlapsSingleColumn,
    PeriodForeignKeyAction,
    UnknownCompressionMethod {
        name: Name,
    },
    StatisticsTargetTooLow {
        value: i64,
    },
    MaterializedViewAlterAction {
        action: MaterializedViewAction,
    },
    RepeatedSubcommand {
        subcommand: AlterTableSubcommand,
    },
    SharedTablespace,
    ToastSchemaMove,
    ConflictingColumnClauses {
        column: Name,
        first: ColumnClauseKind,
        second: ColumnClauseKind,
    },
    DuplicateOutputColumn {
        name: Name,
    },
    IdentityColumnType {
        column: Name,
    },
    TypeModifierOutOfRange {
        ty: ModifiedType,
        part: TypeModifierPart,
        min: i64,
        max: i64,
    },
    RepeatedColumnClause {
        column: Name,
        kind: ColumnClauseKind,
    },
    SystemColumnName {
        name: Name,
    },
    ConflictingNotNullNames {
        column: Name,
        first: Name,
        second: Name,
    },
    MultiColumnSetSource,
    UnreachableMergeClause,
    DefaultIntoAccessor {
        field: bool,
    },
    NestedDataModifyingCte,
    NegativeLimit {
        context: ExprContext,
    },
    LimitType {
        context: ExprContext,
        found: TyName,
    },
    CteWithoutReturning {
        name: Name,
    },
    TablesampleSource,
    PolymorphicUnknownInput,
    NotOrderingOperator {
        name: Name,
    },
    UsingColumnMissing {
        name: Name,
        side: JoinSide,
    },
    UsingColumnAmbiguous {
        name: Name,
        side: JoinSide,
    },
    DuplicateUsingColumn {
        name: Name,
    },
    AmbiguousTableReference {
        name: Name,
    },
    QualifiedLockTarget {
        strength: LockStrength,
    },
    NullWithTiesCount,
    TablesampleNullArg {
        repeatable: bool,
    },
    SamplePercentageOutOfRange,
    TablesampleArgCount {
        method: Name,
        found: usize,
    },
    MultipleDefaultNamespaces,
    EqualityNotBool {
        construct: EqualityConstruct,
        found: TyName,
    },
    QuantifiedOperatorNotBool {
        quantifier: Quantifier,
        found: TyName,
    },
    ImplicitCollationConflict {
        first: Name,
        second: Name,
    },
    ExplicitCollationConflict {
        first: CollationName,
        second: CollationName,
    },
    InvalidEscapeString,
    ZeroLengthRowComparison,
    AccessMethodUnsupported {
        access_method: Name,
        feature: IndexFeature,
    },
    TooManyIndexColumns {
        found: usize,
    },
    IncludedColumnOption {
        option: IncludedColumnProperty,
    },
    ParamAfterDefault {
        out: bool,
    },
    OutParamDefault,
    ProcedureAttribute {
        attribute: RoutineAttribute,
    },
    RowsWithoutSet,
    NonPositiveFunctionEstimate {
        option: FunctionEstimate,
    },
    InvalidParallelOption,
    SequenceMinAboveMax {
        min: i64,
        max: i64,
    },
    SequenceValueOutOfTypeRange {
        option: SequenceBound,
        value: i64,
        ty: SequenceIntType,
    },
    OwnedSequenceSchema {
        name: Name,
    },
    SequenceOwnerSchema {
        name: Name,
    },
    IdentitySequenceOwnership {
        name: Name,
    },
    SequenceRestartOutOfRange {
        restart: i64,
        bound: i64,
        above: bool,
    },
    SequenceStartOutOfRange {
        start: i64,
        bound: i64,
        above: bool,
    },
    SequenceZeroIncrement,
    SequenceCacheNotPositive {
        value: i64,
    },
    SequenceType,
    SequenceNameOption,
    NullRangeBound,
    SearchOperatorNotBoolean {
        operator: Name,
    },
    OperatorOption {
        option: Name,
        problem: OperatorOptionProblem,
    },
    InvalidCastDefinition {
        source: TyName,
        target: TyName,
        problem: CastProblem,
    },
    AggregateTransitionType,
    TransitionReturnType {
        function: Name,
        expected: TyName,
        found: TyName,
    },
    StrictTransitionWithoutInitcond {
        function: Name,
    },
    FinalFunctionReturnsSet {
        function: Name,
    },
    ForeignTableRowSecurity {
        table: Name,
    },
    TemporaryTableInPublication {
        table: Name,
    },
    PublicationMembership {
        table: Name,
        publication: Name,
        already: bool,
    },
    PublicationFilter {
        problem: PublicationFilterProblem,
    },
    ChangeInheritance {
        table: Name,
        partition: bool,
    },
    OnlyParentChange {
        change: OnlyParentChange,
    },
    NoInheritNotNullConflict {
        column: Name,
    },
    InheritPrecondition {
        table: Name,
        problem: InheritProblem,
    },
    DropInheritedConstraint {
        constraint: Name,
        table: Name,
    },
    GenerationMismatch {
        column: Name,
        mismatch: GenerationMismatch,
    },
    RepeatedParent {
        table: Name,
    },
    InheritMergeConflict {
        column: Name,
        conflict: InheritConflict,
    },
    InheritedCollationConflict {
        column: Name,
        found: Name,
        expected: Name,
    },
    InheritedColumnChange {
        column: Name,
        drop: bool,
    },
    InheritedColumnTypeConflict {
        column: Name,
        found: ColumnTypeName,
        expected: ColumnTypeName,
    },
    VirtualColumnInPublication {
        column: Name,
    },
    VirtualColumnType {
        column: Name,
        domain: bool,
    },
    VirtualColumnUserFunction {
        function: Name,
    },
    IndexOnVirtualColumn {
        column: Name,
    },
    ColumnCommentRelationKind {
        table: Name,
        kind: TableKind,
    },
    ExtensionMembership {
        member: Name,
        extension: Name,
        already: bool,
    },
    CopyGeneratedColumn {
        column: Name,
    },
    RefreshConcurrentlyWithNoData,
    RefreshConcurrentlyUnpopulated {
        name: Name,
    },
    NoScrollBackward {
        cursor: Name,
    },
    ExecuteArgCount {
        prepared: Name,
        expected: usize,
        found: usize,
    },
    UntrustedLanguagePrivilege {
        language: Name,
    },
    CircularRoleMembership {
        role: Name,
        member: Name,
    },
    RoleOwnsObjects {
        role: Name,
    },
    JsonReturningPseudo {
        ty: TyName,
    },
    JsonTableFormatType {
        ty: TyName,
    },
    JsonInputType {
        problem: JsonInputProblem,
        ty: TyName,
    },
    JsonDefaultExpression(JsonDefaultProblem),
    IsJsonInputType {
        ty: TyName,
    },
    VectorIndexDimensions {
        access_method: Name,
        dimensions: Option<i32>,
    },
    VectorDimensionsDiffer {
        left: usize,
        right: usize,
    },
    InvalidVectorValue {
        value: Name,
    },
    VectorDimensionMismatch {
        expected: usize,
        found: usize,
    },
    OfTypeNotComposite {
        ty: Name,
    },
    OfTypeRowType {
        table: Name,
        kind: TableKind,
    },
    PartitionedPersistence {
        table: Option<Name>,
    },
    ValidateNonCheckDomainConstraint {
        constraint: Name,
        domain: Name,
    },
    PseudoTypeDomain {
        ty: TyName,
    },
    AccessMethodHandlerReturnType {
        function: Name,
        expected: BuiltinTy,
        found: TyName,
    },
    RangeSubtypeDiffReturnType {
        function: Name,
        found: TyName,
    },
    RangeSubtypePseudo {
        ty: TyName,
    },
    RangeCollationNotSupported {
        ty: TyName,
    },
    RowTypeDrop {
        table: Name,
        kind: TableKind,
    },
    BeforeTriggerWhenGenerated {
        column: Name,
    },
    TriggerRelationKind {
        table: Name,
        kind: TableKind,
        partitioned: bool,
        reason: TriggerRelationReason,
    },
    SelectRuleShape {
        shape: SelectRuleShape,
    },
    SelectRuleColumnCount {
        expected: usize,
        found: usize,
    },
    SelectRuleColumnType {
        column: Name,
        expected: TyName,
        found: TyName,
    },
    RelationCannotHaveRules {
        table: Name,
        kind: TableKind,
    },
    SelectRuleOnTable {
        table: Name,
    },
    MergeWithRules {
        table: Name,
    },
    ViewNotWritable {
        view: Name,
        event: RuleEvent,
        reason: ViewNotUpdatable,
    },
    ViewColumnNotWritable {
        view: Name,
        column: Name,
        event: RuleEvent,
    },
    PercentileOutOfRange {
        value: Name,
    },
    FilterOnWindowFunction {
        function: Name,
    },
    AggregateClauseOnPlainFunction {
        function: Name,
        clause: AggregateClause,
    },
    ForeignPartitionUniqueIndex {
        parent: Name,
    },
    AttachPartitionKind {
        partition: Name,
        reason: AttachPartitionReason,
    },
    PartitionIdentityChange {
        table: Name,
        change: IdentityChange,
    },
    OnlyPartitionedIdentity {
        table: Name,
    },
    IdentityNullableColumn {
        column: Name,
    },
    AttachIdentityColumn {
        partition: Name,
        column: Name,
    },
    NotPartitionOf {
        partition: Name,
        parent: Name,
    },
    AlreadyPartition {
        partition: Name,
    },
    PartitionPersistenceMismatch {
        partition: Name,
        parent: Name,
        temp_partition: bool,
        attach: bool,
    },
    OnlyForeignKeyOnPartitioned {
        table: Name,
    },
    DropColumnOnlyPartitioned {
        table: Name,
    },
    AddColumnToPartition {
        table: Name,
    },
    HashDefaultPartition,
    PartitionMissingColumn {
        partition: Name,
        column: Name,
    },
    PartitionExtraColumn {
        partition: Name,
        parent: Name,
        column: Name,
    },
    PartitionColumnType {
        partition: Name,
        column: Name,
        found: ColumnTypeName,
        expected: ColumnTypeName,
    },
    HashRemainderTooLarge {
        modulus: u64,
        remainder: u64,
    },
    HashModulusNotFactor {
        modulus: u64,
        existing: Name,
        existing_modulus: u64,
    },
    NotPartitioned {
        table: Name,
    },
    ListPartitionMultipleColumns,
    ConstantPartitionKey,
    PseudoTypePartitionKey {
        ty: TyName,
    },
    PartitionBoundStrategyMismatch {
        strategy: ast::PartitionStrategyKind,
    },
    RangeBoundValueCount {
        clause: RangeBoundClause,
        expected: usize,
        found: usize,
    },
    GeneratedPartitionKey {
        column: Name,
    },
    IdentityOnPartition,
    NoInheritOnPartitioned,
    PartitionedInheritanceChild,
    RangeOffsetOrderBy,
    NegativeFrameOffset,
    FrameOffsetColumn,
    GroupsWithoutOrderBy,
    TooManyGroupingArgs,
    CubeTooLarge {
        found: usize,
    },
    TooManyGroupingSets,
    DataModifyingCteInView {
        kind: ViewKind,
    },
    RuleRelationNotAvailable {
        relation: TransitionRelation,
        event: RelationEvent,
    },
    ConditionalRuleSetOperation,
    RuleReturning {
        conditional: bool,
    },
    TriggerWhenRelation {
        event: RelationEvent,
        relation: TransitionRelation,
    },
    StatementTriggerWhenColumns,
    TriggerDefinition {
        problem: TriggerDefinitionProblem,
    },
    DomainConstraint {
        problem: DomainConstraintProblem,
    },
    EnumLabelTooLong {
        length: usize,
    },
    RecursiveCte {
        name: Name,
        problem: RecursiveCteProblem,
    },
    MutualRecursion,
    SearchCycleColumnConflict {
        first: CycleColumn,
        second: CycleColumn,
    },
    RecursiveMergeWith,
    TemporaryRelationSchema,
    OnCommitPermanent,
    PartitionedDefaultTablespace,
    TypedTableColumnClause {
        identity: bool,
    },
    DuplicateJsonTableName {
        name: Name,
    },
    InvalidJsonBehavior {
        clause: JsonBehaviorClause,
        function: JsonBehaviorFunction,
    },
    JsonQuotesWithWrapper,
    MultipleOrdinalityColumns,
    NullJsonObjectKey,
    DuplicateJsonKey {
        key: Name,
    },
    JsonValueReturningFormat,
    DuplicateXmlAttribute {
        name: Name,
    },
    UnnamedXmlValue {
        attribute: bool,
    },
    ReservedRoleName {
        name: Name,
    },
    ConflictingRoleOption {
        option: RoleOptionName,
    },
    InSchemaWithSchemas,
    RoleGrantToPublic,
    GrantOptionToPublic,
    RoleGrantColumns,
    InvalidConnectionLimit {
        value: i64,
    },
    SpecialRoleSpecifier {
        context: SpecialRoleContext,
    },
    LockingCursorOption {
        option: CursorOptionName,
    },
    DataModifyingCteInCursor,
    CopyRelativePath,
    CopyQueryWithoutReturning,
    ReservedSchemaName {
        name: Name,
    },
    VirtualGeneratedConstraint {
        constraint: ConstraintKindName,
    },
    RepeatedPublicationTable {
        table: Name,
        clause: PublicationTableClause,
    },
    PublicationColumnListWithSchema,
    ForeignTableConstraint {
        constraint: ConstraintKindName,
    },
    AggregateDefinition {
        problem: AggregateDefinitionProblem,
    },
    OperatorMissingFunction {
        name: Name,
    },
    DivisionByZero,
    IncompatibleArrayConcat,
    TrimArrayCount {
        len: i64,
    },
    BitwiseLengthMismatch {
        left: usize,
        right: usize,
    },
    StringResultTooLarge,
    PowerDomain {
        problem: PowerDomainProblem,
    },
    ConstantFunctionArgument {
        function: Name,
        problem: ConstantArgumentProblem,
    },
    FloatArithmeticOverflow,
    NumericArithmeticOverflow,
    FloatArithmeticUnderflow,
    IntegerArithmeticOutOfRange {
        ty: IntType,
    },
    CannotValidateConstraint {
        name: Name,
    },
    ForeignKeyPersistence {
        referencing: TablePersistence,
        allowed: AllowedPersistence,
    },
    AlterConstraintKind {
        name: Name,
        expected: ExpectedConstraint,
    },
    ConstraintNotDeferrable {
        name: Name,
    },
    IncompatibleNotValidConstraint {
        name: Name,
    },
    ValidateNotEnforced {
        name: Name,
    },
    ExclusionOperatorNotCommutative {
        name: Name,
    },
    PartitionKeyNonEqualityExclusion {
        column: Name,
        operator: Name,
    },
    WithoutOverlapsNotRange {
        column: Name,
    },
    ForeignKeyPeriodMismatch {
        referencing: bool,
    },
    ForeignKeyPeriodNotRange {
        column: Name,
    },
    UsingResultType {
        column: Name,
        found: TyName,
        expected: TyName,
    },
    DropNotNullRequired {
        column: Name,
        reason: DropNotNullReason,
    },
    UnsuitableConstraintIndex {
        index: Name,
        reason: UnsuitableIndexReason,
    },
    UnsuitableReplicaIdentityIndex {
        index: Name,
        reason: UnsuitableIndexReason,
    },
    DropExpressionOnly {
        column: Name,
    },
    DropExpressionInherited {
        column: Name,
    },
    AddIdentityConflict {
        column: Name,
        reason: IdentityConflict,
    },
    UnsupportedColumnStorage {
        column: Name,
        ty: TyName,
        storage: ToastedStorage,
    },
    UnsupportedColumnCompression {
        column: Name,
        ty: TyName,
    },
    UnknownOption {
        name: Name,
    },
    ConflictingNullability {
        column: Name,
        table: Name,
    },
    RowLengthMismatch {
        expected: usize,
        found: usize,
    },
    UnnestColumnDefList,
    MissingColumnDefList,
    UnexpectedColumnDefList {
        reason: ColumnDefListReason,
    },
    RowsFromColumnDefList,
    SetofOperatorArg,
    PseudoTypeColumn {
        name: Name,
        ty: TyName,
    },
    CollationNotSupported {
        ty: TyName,
    },
    UnsupportedReturnType {
        function: Name,
        ty: TyName,
    },
    OrdinalityColumnDefList {
        fix: Option<OrdinalityColumnDefListFix>,
    },
    DuplicateColumnDefList,
    TransitionRowVariable {
        row_range: TextRange,
    },
    ViewDropColumns {
        view: Name,
    },
    ViewColumnRenamed {
        from: Name,
        to: Name,
        rename: Option<ViewColumnRename>,
    },
    ViewColumnTypeChanged {
        column: Name,
        from: ColumnTypeName,
        to: ColumnTypeName,
    },
    IndexRequiredBy {
        index: Name,
        owner: IndexOwner,
    },
    TriggerRequiredBy {
        trigger: Name,
        table: Name,
        parent: Name,
    },
    AttachReferencedPartition {
        table: Name,
        constraint: Name,
    },
    AttachPrimaryKeyMismatch {
        table: Name,
        parent: Name,
    },
    AttachTransitionTrigger {
        trigger: Name,
        table: Name,
    },
    IdentityColumnWithChildren {
        table: Name,
    },
    TemporaryRelationLogged {
        name: Name,
        kind: TableKind,
    },
    LoggedReferencesUnlogged {
        table: Name,
        referenced: Name,
    },
    UnloggedReferencedByLogged {
        table: Name,
        referencing: Name,
    },
    IndexOnSystemColumn,
    PreparedStatementNotSelect {
        name: Name,
    },
    TooManyStatisticsColumns {
        found: usize,
    },
    LikeWholeRowConstraint {
        constraint: Name,
        table: Name,
    },
    CheckOptionNotUpdatable {
        reason: ViewNotUpdatable,
    },
    ViewColumnCollationChanged {
        column: Name,
        from: Name,
        to: Name,
    },
    ReplaceFunctionReturnType {
        function: Name,
        from: ErrorReturnType,
        to: ErrorReturnType,
    },
    ReplaceFunctionParamName {
        function: Name,
        name: Name,
    },
    ReplaceFunctionRemovesDefaults {
        function: Name,
    },
    ReplaceFunctionDefaultType {
        function: Name,
        from: TyName,
        to: TyName,
    },
    ReplaceProcedureOutputParams {
        procedure: Name,
    },
    ReadOnlyFunctionWrite {
        statement: WriteStatement,
        volatility: ReadOnlyVolatility,
    },
    UnquotedPolymorphicBody {
        kind: FunctionKind,
    },
    UnsafeInternalResult,
    SqlFunctionParameterType {
        ty: TyName,
    },
    SqlFunctionReturnType {
        ty: TyName,
    },
    UndeterminedPolymorphicResult {
        ty: TyName,
    },
    EventTriggerContext {
        name: Name,
    },
    DirectTriggerCall,
    MissingRoutineBody,
    MultipleRoutineBodyStrings {
        language: BodyLanguage,
    },
    UnknownInternalFunction {
        name: Name,
    },
    SqlFunctionResult {
        expected: TyName,
    },
    VariadicParameterType {
        ty: TyName,
    },
    ParamDefaultType {
        expected: TyName,
        found: TyName,
    },
    SqlFunctionTransaction {
        statement: TransactionStatement,
    },
    SqlBodyMissingColumn {
        function: Name,
        table: Name,
        column: Name,
    },
    PolymorphicBodyOperator {
        function: Name,
        name: Name,
        left: Option<OperandName>,
        right: OperandName,
    },
    PolymorphicBodyResult {
        function: Name,
        expected: TyName,
        found: TyName,
    },
    CombineFunctionReturnType {
        function: Name,
        expected: TyName,
        found: TyName,
    },
    VariadicAnySupportFunction {
        function: Name,
    },
    DefaultOperatorClassConflict {
        class: Name,
        ty: TyName,
        existing: Name,
    },
    TsvectorTriggerColumnType {
        column: Name,
        expected: TsvectorTriggerColumn,
    },
    UniqueMissingPartitionColumn {
        kind: UniqueKind,
        table: Name,
        column: Name,
    },
    UniqueOnExpressionPartitionKey {
        kind: UniqueKind,
        table: Name,
    },
    GeneratedColumnInsert {
        column: Name,
        identity: bool,
        value: Option<TextRange>,
    },
    CannotCast {
        source: TyName,
        target: TyName,
    },
    EmptyPartitionRange {
        partition: Name,
    },
    OverlappingPartition {
        partition: Name,
        existing: Name,
        default: bool,
    },
    BoundAfterInfinite {
        infinite: InfiniteBound,
    },
    AssignmentTypeMismatch {
        column: Name,
        column_ty: TyName,
        expr_ty: TyName,
        kind: AssignmentKind,
        cast: Option<AssignmentCast>,
    },
    AlterColumnTypeWithoutUsing {
        column: Name,
        ty: TyName,
        insert_at: Option<TextSize>,
    },
    DropColumnWithDependents {
        column: Name,
        table: Name,
        dependent: ColumnDependent,
    },
    DropPartitionKeyColumn {
        column: Name,
        table: Name,
    },
    AlterPartitionKeyColumnType {
        column: Name,
        table: Name,
    },
    AlterColumnTypeWithDependents {
        column: Name,
        dependent: ColumnDependent,
    },
    AlterColumnTypeBreaksDependent {
        column: Name,
        ty: TyName,
        dependent: TypeDependentName,
        failure: TypeDependentFailure,
    },
    GeneratedColumnUpdate {
        column: Name,
        identity: bool,
        value: Option<TextRange>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ColumnClauseKind {
    Default,
    Identity,
    Generated,
}

impl ColumnClauseKind {
    fn plural(self) -> &'static str {
        match self {
            ColumnClauseKind::Default => "defaults",
            ColumnClauseKind::Identity => "identity specifications",
            ColumnClauseKind::Generated => "generation expressions",
        }
    }

    fn with_article(self) -> &'static str {
        match self {
            ColumnClauseKind::Default => "a default",
            ColumnClauseKind::Identity => "an identity specification",
            ColumnClauseKind::Generated => "a generation expression",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UniqueKind {
    PrimaryKey,
    Unique,
    UniqueIndex,
}

impl fmt::Display for UniqueKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            UniqueKind::PrimaryKey => "primary key",
            UniqueKind::Unique => "unique constraint",
            UniqueKind::UniqueIndex => "unique index",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ViewColumnRename {
    pub(crate) schema: Option<Name>,
    pub(crate) view: Name,
    pub(crate) insert_at: TextSize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TruncateCascade {
    Insert(TextSize),
    ReplaceRestrict(TextRange),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DefaultChange {
    Set,
    Drop,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum GeneratedKind {
    Stored,
    Virtual,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CascadeEdit {
    Insert(TextSize),
    ReplaceRestrict(TextRange),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RowParens {
    pub(crate) open: TextRange,
    pub(crate) close: TextRange,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DropRelation {
    pub(crate) keyword_range: Option<TextRange>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Comparison {
    In,
    NotIn,
    Using,
    Nullif,
}

impl Comparison {
    pub(crate) fn operator(self) -> &'static str {
        match self {
            Comparison::In | Comparison::Using | Comparison::Nullif => "=",
            Comparison::NotIn => "<>",
        }
    }

    fn note(self) -> &'static str {
        match self {
            Comparison::In => "`in` compares each element using `=`",
            Comparison::NotIn => "`not in` compares each element using `<>`",
            Comparison::Using => "`using` compares the joined columns using `=`",
            Comparison::Nullif => "`nullif` compares its arguments using `=`",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LenError {
    TooLong { len: usize, unit: LenUnit },
    Mismatch { len: usize },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LenUnit {
    Chars,
    Bits,
}

impl fmt::Display for LenUnit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            LenUnit::Chars => "characters",
            LenUnit::Bits => "bits",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum IndexOwner {
    Constraint { name: Name, table: Name },
    Index(Name),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ViewKind {
    Plain,
    Materialized,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ViewNotUpdatable {
    Distinct,
    GroupBy,
    Having,
    SetOp,
    With,
    LimitOffset,
    Aggregate,
    WindowFn,
    SetReturning,
    NotSingleRelation,
    Tablesample,
    NoUpdatableColumns,
}

impl ViewNotUpdatable {
    fn note(self) -> &'static str {
        match self {
            ViewNotUpdatable::Distinct => {
                "views containing `distinct` are not automatically updatable"
            }
            ViewNotUpdatable::GroupBy => {
                "views containing `group by` are not automatically updatable"
            }
            ViewNotUpdatable::Having => "views containing `having` are not automatically updatable",
            ViewNotUpdatable::SetOp => {
                "views containing `union`, `intersect`, or `except` are not automatically updatable"
            }
            ViewNotUpdatable::With => "views containing `with` are not automatically updatable",
            ViewNotUpdatable::LimitOffset => {
                "views containing `limit` or `offset` are not automatically updatable"
            }
            ViewNotUpdatable::Aggregate => {
                "views that return aggregate functions are not automatically updatable"
            }
            ViewNotUpdatable::WindowFn => {
                "views that return window functions are not automatically updatable"
            }
            ViewNotUpdatable::SetReturning => {
                "views that return set-returning functions are not automatically updatable"
            }
            ViewNotUpdatable::NotSingleRelation => {
                "views that do not select from a single table or view are not automatically updatable"
            }
            ViewNotUpdatable::Tablesample => {
                "views containing `tablesample` are not automatically updatable"
            }
            ViewNotUpdatable::NoUpdatableColumns => {
                "views that have no updatable columns are not automatically updatable"
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Quantifier {
    Any,
    Some,
    All,
}

impl fmt::Display for Quantifier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Quantifier::Any => "any",
            Quantifier::Some => "some",
            Quantifier::All => "all",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DomainConstraint {
    PrimaryKey,
    Unique,
    ForeignKey,
    Exclusion,
    Generated,
}

impl fmt::Display for DomainConstraint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            DomainConstraint::PrimaryKey => "primary key constraints",
            DomainConstraint::Unique => "unique constraints",
            DomainConstraint::ForeignKey => "foreign key constraints",
            DomainConstraint::Exclusion => "exclusion constraints",
            DomainConstraint::Generated => "generated columns",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ColumnListKind {
    Cte,
    Table,
    Join,
    View,
    MaterializedView,
}

impl fmt::Display for ColumnListKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            ColumnListKind::Cte => "`with` query",
            ColumnListKind::Table => "table",
            ColumnListKind::Join => "join expression",
            ColumnListKind::View => "view",
            ColumnListKind::MaterializedView => "materialized view",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DocumentTest {
    Is,
    IsNot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TypeDependentName {
    Constraint(Name),
    ExclusionConstraint(Name),
    Index(Name),
    Statistics(Name),
}

impl TypeDependentName {
    fn display(self, names: &Interner) -> String {
        match self {
            TypeDependentName::Constraint(name) => {
                format!("check constraint `{}`", names.resolve(name))
            }
            TypeDependentName::ExclusionConstraint(name) => {
                format!("exclusion constraint `{}`", names.resolve(name))
            }
            TypeDependentName::Index(name) => format!("index `{}`", names.resolve(name)),
            TypeDependentName::Statistics(name) => {
                format!("statistics object `{}`", names.resolve(name))
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TypeDependentFailure {
    Operator {
        name: Name,
        left: TyName,
        right: TyName,
    },
    NoDefaultOperatorClass {
        access_method: Name,
    },
    OperatorClass {
        class: Name,
    },
    Function {
        name: Name,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ArgKeyword {
    SimilarTo,
    Escape,
    Xmlconcat,
    Xmlroot,
    Xmlserialize,
    Xmltable,
    JsonValue,
    JsonQuery,
    JsonExists,
    JsonTable,
    Tablesample,
    Repeatable,
    Document(DocumentTest),
    Condition(ConditionKind),
}

impl fmt::Display for ArgKeyword {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            ArgKeyword::SimilarTo => "similar to",
            ArgKeyword::Escape => "escape",
            ArgKeyword::Xmlconcat => "xmlconcat",
            ArgKeyword::Xmlroot => "xmlroot",
            ArgKeyword::Xmlserialize => "xmlserialize",
            ArgKeyword::Xmltable => "xmltable",
            ArgKeyword::JsonValue => "json_value",
            ArgKeyword::JsonQuery => "json_query",
            ArgKeyword::JsonExists => "json_exists",
            ArgKeyword::JsonTable => "json_table",
            ArgKeyword::Tablesample => "tablesample",
            ArgKeyword::Repeatable => "repeatable",
            ArgKeyword::Document(DocumentTest::Is) => "is document",
            ArgKeyword::Document(DocumentTest::IsNot) => "is not document",
            ArgKeyword::Condition(condition) => condition.keyword(),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MismatchSource {
    Case,
    Coalesce,
    Greatest,
    Least,
    Values,
    Array,
    Cycle,
    Using,
}

impl fmt::Display for MismatchSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            MismatchSource::Case => "case",
            MismatchSource::Coalesce => "coalesce",
            MismatchSource::Greatest => "greatest",
            MismatchSource::Least => "least",
            MismatchSource::Values => "values",
            MismatchSource::Array => "array",
            MismatchSource::Cycle => "cycle",
            MismatchSource::Using => "using",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CompoundOp {
    Union,
    Intersect,
    Except,
}

impl fmt::Display for CompoundOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            CompoundOp::Union => "union",
            CompoundOp::Intersect => "intersect",
            CompoundOp::Except => "except",
        })
    }
}

impl From<ast::CompoundOp> for CompoundOp {
    fn from(op: ast::CompoundOp) -> CompoundOp {
        match op {
            ast::CompoundOp::Union(_) => CompoundOp::Union,
            ast::CompoundOp::Intersect(_) => CompoundOp::Intersect,
            ast::CompoundOp::Except(_) => CompoundOp::Except,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ConflictAction {
    DoUpdate,
    DoSelect,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LockStrength {
    Update,
    NoKeyUpdate,
    Share,
    KeyShare,
}

impl LockStrength {
    fn as_str(self) -> &'static str {
        match self {
            LockStrength::Update => "for update",
            LockStrength::NoKeyUpdate => "for no key update",
            LockStrength::Share => "for share",
            LockStrength::KeyShare => "for key share",
        }
    }
}

pub(crate) const MAX_STATISTICS_COLUMNS: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UnsupportedRuleKind {
    Also,
    ConditionalInstead,
    InsteadNothing,
    MultiStatementInstead,
}

impl UnsupportedRuleKind {
    fn label(self) -> &'static str {
        match self {
            UnsupportedRuleKind::Also => "`do also` rules",
            UnsupportedRuleKind::ConditionalInstead => "conditional `do instead` rules",
            UnsupportedRuleKind::InsteadNothing => "`do instead nothing` rules",
            UnsupportedRuleKind::MultiStatementInstead => "multi-statement `do instead` rules",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum InfiniteBound {
    MinValue,
    MaxValue,
}

impl fmt::Display for InfiniteBound {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            InfiniteBound::MinValue => "minvalue",
            InfiniteBound::MaxValue => "maxvalue",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SystemColumnUsage {
    Assign,
    Rename,
    Drop,
    Alter,
    ForeignKey,
    PublicationColumnList,
    CheckConstraint,
    PartitionKey,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LockLocation {
    Query,
    Subquery,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LockedSource {
    Join,
    Function,
    TableFunction,
    GraphTable,
    Cte,
    Values,
    NullableSide,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LockingConflict {
    Compound(CompoundOp),
    Distinct,
    GroupBy,
    Having,
    Aggregate,
    Window,
    SetReturning,
}

impl LockingConflict {
    fn as_str(self) -> &'static str {
        match self {
            LockingConflict::Compound(CompoundOp::Union) => "`union`",
            LockingConflict::Compound(CompoundOp::Intersect) => "`intersect`",
            LockingConflict::Compound(CompoundOp::Except) => "`except`",
            LockingConflict::Distinct => "`distinct`",
            LockingConflict::GroupBy => "`group by`",
            LockingConflict::Having => "`having`",
            LockingConflict::Aggregate => "aggregate functions",
            LockingConflict::Window => "window functions",
            LockingConflict::SetReturning => "set-returning functions",
        }
    }
}

impl LockedSource {
    fn as_str(self) -> &'static str {
        match self {
            LockedSource::Join => "a join",
            LockedSource::Function => "a function",
            LockedSource::TableFunction => "a table function",
            LockedSource::GraphTable => "`graph_table`",
            LockedSource::Cte => "a `with` query",
            LockedSource::Values => "`values`",
            LockedSource::NullableSide => "the nullable side of an outer join",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SetReturningConstruct {
    Aggregate,
    BoolTest(ConditionKind),
    Window,
    Case,
    Coalesce,
    Tablesample,
    And,
    Or,
    In,
    RowComparison,
    Xml(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ConflictRuleEvent {
    Insert,
    Update,
}

impl fmt::Display for ConflictRuleEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            ConflictRuleEvent::Insert => "`on insert`",
            ConflictRuleEvent::Update => "`on update`",
        })
    }
}

impl fmt::Display for ConflictAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            ConflictAction::DoUpdate => "`on conflict do update`",
            ConflictAction::DoSelect => "`on conflict do select`",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WindowClause {
    PartitionBy,
    OrderBy,
}

impl fmt::Display for WindowClause {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            WindowClause::PartitionBy => "`partition by`",
            WindowClause::OrderBy => "`order by`",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct OrdinalityColumnDefListFix {
    pub(crate) call_range: TextRange,
    pub(crate) alias: Option<Name>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ColumnDefListReason {
    OutParams,
    RowConstructor,
    NamedComposite,
    NotRecord,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PublishedAction {
    Update,
    Delete,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WriteStatement {
    Insert,
    Update,
    Delete,
    Merge,
}

impl fmt::Display for WriteStatement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            WriteStatement::Insert => "insert",
            WriteStatement::Update => "update",
            WriteStatement::Delete => "delete",
            WriteStatement::Merge => "merge",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TransactionStatement {
    Begin,
    Commit,
    Rollback,
    Savepoint,
    ReleaseSavepoint,
    PrepareTransaction,
}

impl fmt::Display for TransactionStatement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            TransactionStatement::Begin => "begin",
            TransactionStatement::Commit => "commit",
            TransactionStatement::Rollback => "rollback",
            TransactionStatement::Savepoint => "savepoint",
            TransactionStatement::ReleaseSavepoint => "release savepoint",
            TransactionStatement::PrepareTransaction => "prepare transaction",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TransactionParameter {
    Isolation,
    ReadOnly,
    Deferrable,
}

impl fmt::Display for TransactionParameter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            TransactionParameter::Isolation => "transaction_isolation",
            TransactionParameter::ReadOnly => "transaction_read_only",
            TransactionParameter::Deferrable => "transaction_deferrable",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TransactionModeAfterQuery {
    IsolationLevel,
    ReadWrite,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TransactionBlockStatement {
    Vacuum,
    CreateDatabase,
    DropDatabase,
    CreateTablespace,
    DropTablespace,
    AlterSystem,
    CommitPrepared,
    RollbackPrepared,
    CreateIndexConcurrently,
    DropIndexConcurrently,
    DiscardAll,
    LockTable,
    Savepoint,
    ReleaseSavepoint,
    RollbackToSavepoint,
    DeclareCursor,
    ClusterAll,
    ClusterPartitioned,
    ReindexMany,
    ReindexConcurrently,
    ReindexPartitioned,
    DetachPartitionConcurrently,
    CreateSubscription,
}

impl fmt::Display for TransactionBlockStatement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            TransactionBlockStatement::Vacuum => "vacuum",
            TransactionBlockStatement::CreateDatabase => "create database",
            TransactionBlockStatement::DropDatabase => "drop database",
            TransactionBlockStatement::CreateTablespace => "create tablespace",
            TransactionBlockStatement::DropTablespace => "drop tablespace",
            TransactionBlockStatement::AlterSystem => "alter system",
            TransactionBlockStatement::CommitPrepared => "commit prepared",
            TransactionBlockStatement::RollbackPrepared => "rollback prepared",
            TransactionBlockStatement::CreateIndexConcurrently => "create index concurrently",
            TransactionBlockStatement::DropIndexConcurrently => "drop index concurrently",
            TransactionBlockStatement::DiscardAll => "discard all",
            TransactionBlockStatement::LockTable => "lock table",
            TransactionBlockStatement::Savepoint => "savepoint",
            TransactionBlockStatement::ReleaseSavepoint => "release savepoint",
            TransactionBlockStatement::RollbackToSavepoint => "rollback to savepoint",
            TransactionBlockStatement::DeclareCursor => "declare cursor",
            TransactionBlockStatement::ClusterAll => "cluster",
            TransactionBlockStatement::ClusterPartitioned => "cluster on a partitioned table",
            TransactionBlockStatement::ReindexMany => "reindex database, schema, or system",
            TransactionBlockStatement::ReindexConcurrently => "reindex concurrently",
            TransactionBlockStatement::ReindexPartitioned => "reindex on a partitioned table",
            TransactionBlockStatement::DetachPartitionConcurrently => {
                "detach partition concurrently"
            }
            TransactionBlockStatement::CreateSubscription => {
                "create subscription with create_slot = true"
            }
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UserMappingState {
    Exists,
    Missing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PartitionedPublicationOption {
    ColumnList,
    Where,
}

impl PartitionedPublicationOption {
    fn label(self) -> &'static str {
        match self {
            PartitionedPublicationOption::ColumnList => "a column list",
            PartitionedPublicationOption::Where => "a `where` clause",
        }
    }
}

impl PublishedAction {
    fn verb(self) -> &'static str {
        match self {
            PublishedAction::Update => "update",
            PublishedAction::Delete => "delete from",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AlteredType {
    Type(Name),
    Table(Name),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TypeUserName {
    Column { table: Name, column: Name },
    Object(ColumnDependent),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TsvectorTriggerColumn {
    Tsvector,
    Character,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EqualityConstruct {
    SimpleCase,
    IsDistinctFrom,
    In,
}

impl fmt::Display for EqualityConstruct {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            EqualityConstruct::SimpleCase => "a simple `case`",
            EqualityConstruct::IsDistinctFrom => "`is distinct from`",
            EqualityConstruct::In => "`in`",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum JoinSide {
    Left,
    Right,
}

impl fmt::Display for JoinSide {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            JoinSide::Left => "left",
            JoinSide::Right => "right",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UnchangeableRelation {
    Sequence,
    MaterializedView,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NullSource {
    Null,
    Default,
    Omitted,
}

impl NullSource {
    fn subject(self) -> &'static str {
        match self {
            NullSource::Null => "`null` is always inserted into",
            NullSource::Default => "a null default is always inserted into",
            NullSource::Omitted => "null is always left in omitted",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MutableCallee {
    Function(Name),
    Operator(Name),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MutableVolatility {
    Stable,
    Volatile,
}

impl fmt::Display for MutableVolatility {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            MutableVolatility::Stable => "stable",
            MutableVolatility::Volatile => "volatile",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReadOnlyVolatility {
    Immutable,
    Stable,
}

impl fmt::Display for ReadOnlyVolatility {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            ReadOnlyVolatility::Immutable => "immutable",
            ReadOnlyVolatility::Stable => "stable",
        })
    }
}

impl ColumnDefListReason {
    fn message(self) -> &'static str {
        match self {
            ColumnDefListReason::OutParams => {
                "a column definition list is redundant for a function with `out` parameters"
            }
            ColumnDefListReason::RowConstructor => {
                "a column definition list is redundant for a row constructor"
            }
            ColumnDefListReason::NamedComposite => {
                "a column definition list is redundant for a function returning a named composite type"
            }
            ColumnDefListReason::NotRecord => {
                "a column definition list is only allowed for functions returning `record`"
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TriggerFunctionKind {
    Trigger,
    EventTrigger,
}

impl TriggerFunctionKind {
    pub(crate) fn return_type(self) -> BuiltinTy {
        match self {
            TriggerFunctionKind::Trigger => BuiltinTy::Trigger,
            TriggerFunctionKind::EventTrigger => BuiltinTy::EventTrigger,
        }
    }
}

const COPY_SELECT_HINT: &str = "try the `copy (select ...) to` variant";

fn cascade_suggestion(cascade: CascadeEdit, message: &'static str) -> Suggestion {
    let fix = match cascade {
        CascadeEdit::Insert(offset) => Fix {
            title: "Add `cascade`".into(),
            edits: vec![Edit::insert(" cascade", offset)],
        },
        CascadeEdit::ReplaceRestrict(range) => Fix {
            title: "Replace with `cascade`".into(),
            edits: vec![Edit::replace(range, "cascade")],
        },
    };
    Suggestion {
        message: message.into(),
        fix,
    }
}

fn copy_target(copy_from: bool, kind: TableKind) -> (&'static str, Option<&'static str>) {
    match (copy_from, kind) {
        (true, TableKind::View) => ("view", Some(COPY_SELECT_HINT)),
        (true, TableKind::ForeignTable) => ("foreign table", Some(COPY_SELECT_HINT)),
        (true, TableKind::Sequence) => ("sequence", None),
        (true, TableKind::Table | TableKind::MaterializedView | TableKind::PropertyGraph) => {
            ("non-table relation", None)
        }
        (false, TableKind::View) => (
            "view",
            Some("to enable copying to a view, provide an `instead of insert` trigger"),
        ),
        (false, TableKind::MaterializedView) => ("materialized view", None),
        (false, TableKind::Sequence) => ("sequence", None),
        (false, TableKind::Table | TableKind::ForeignTable | TableKind::PropertyGraph) => {
            ("non-table relation", None)
        }
    }
}

fn unresolved_kind(kind: ReferenceKind) -> DiagnosticKind {
    match kind {
        ReferenceKind::Relation => DiagnosticKind::UnresolvedRelation,
        ReferenceKind::Table => DiagnosticKind::UnresolvedTable,
        ReferenceKind::Column => DiagnosticKind::UnresolvedColumn,
        ReferenceKind::Function(_) => DiagnosticKind::UnresolvedFunction,
        ReferenceKind::Type => DiagnosticKind::UnresolvedType,
        ReferenceKind::Window => DiagnosticKind::UnresolvedWindow,
        ReferenceKind::JsonPath => DiagnosticKind::UnresolvedJsonPath,
        ReferenceKind::Index => DiagnosticKind::UnresolvedIndex,
        ReferenceKind::Constraint => DiagnosticKind::UnresolvedConstraint,
        ReferenceKind::Trigger => DiagnosticKind::UnresolvedTrigger,
        ReferenceKind::Rule => DiagnosticKind::UnresolvedRule,
        ReferenceKind::Role => DiagnosticKind::UnresolvedRole,
        ReferenceKind::Policy => DiagnosticKind::UnresolvedPolicy,
        ReferenceKind::AccessMethod => DiagnosticKind::UnresolvedAccessMethod,
        ReferenceKind::EventTrigger => DiagnosticKind::UnresolvedEventTrigger,
        ReferenceKind::Language => DiagnosticKind::UnresolvedLanguage,
        ReferenceKind::ForeignDataWrapper => DiagnosticKind::UnresolvedForeignDataWrapper,
        ReferenceKind::Server => DiagnosticKind::UnresolvedServer,
        ReferenceKind::Conversion => DiagnosticKind::UnresolvedConversion,
        ReferenceKind::OperatorFamily => DiagnosticKind::UnresolvedOperatorFamily,
        ReferenceKind::OperatorClass => DiagnosticKind::UnresolvedOperatorClass,
        ReferenceKind::Statistics => DiagnosticKind::UnresolvedStatistics,
        ReferenceKind::TextSearch(_) => DiagnosticKind::UnresolvedTextSearch,
        ReferenceKind::Publication => DiagnosticKind::UnresolvedPublication,
        ReferenceKind::Subscription => DiagnosticKind::UnresolvedSubscription,
        ReferenceKind::GraphElement => DiagnosticKind::UnresolvedGraphElement,
        ReferenceKind::GraphLabel => DiagnosticKind::UnresolvedGraphLabel,
        ReferenceKind::EnumLabel => DiagnosticKind::UnresolvedEnumLabel,
        ReferenceKind::GraphProperty => DiagnosticKind::UnresolvedGraphProperty,
        ReferenceKind::Collation => DiagnosticKind::UnresolvedCollation,
        ReferenceKind::Schema => DiagnosticKind::UnresolvedSchema,
        ReferenceKind::Tablespace => DiagnosticKind::UnresolvedTablespace,
        ReferenceKind::Database => DiagnosticKind::UnresolvedDatabase,
        ReferenceKind::Extension => DiagnosticKind::UnresolvedExtension,
        ReferenceKind::Operator => DiagnosticKind::UnresolvedOperator,
        ReferenceKind::Savepoint => DiagnosticKind::UnresolvedSavepoint,
        ReferenceKind::Cursor => DiagnosticKind::UnresolvedCursor,
        ReferenceKind::PreparedTransaction => DiagnosticKind::UnresolvedPreparedTransaction,
        ReferenceKind::PreparedStatement => DiagnosticKind::UnresolvedPreparedStatement,
        ReferenceKind::Param => DiagnosticKind::UnresolvedParam,
        ReferenceKind::Channel => unreachable!(),
    }
}

fn ambiguous_kind(kind: ReferenceKind) -> DiagnosticKind {
    match kind {
        ReferenceKind::Function(_) => DiagnosticKind::AmbiguousFunction,
        ReferenceKind::Operator => DiagnosticKind::AmbiguousOperator,
        ReferenceKind::Column
        | ReferenceKind::Relation
        | ReferenceKind::Table
        | ReferenceKind::Param
        | ReferenceKind::Type
        | ReferenceKind::Window
        | ReferenceKind::JsonPath
        | ReferenceKind::Index
        | ReferenceKind::Constraint
        | ReferenceKind::Trigger
        | ReferenceKind::Rule
        | ReferenceKind::Role
        | ReferenceKind::Policy
        | ReferenceKind::AccessMethod
        | ReferenceKind::EventTrigger
        | ReferenceKind::Language
        | ReferenceKind::ForeignDataWrapper
        | ReferenceKind::Server
        | ReferenceKind::Conversion
        | ReferenceKind::OperatorFamily
        | ReferenceKind::OperatorClass
        | ReferenceKind::Statistics
        | ReferenceKind::TextSearch(_)
        | ReferenceKind::Publication
        | ReferenceKind::Subscription
        | ReferenceKind::GraphElement
        | ReferenceKind::GraphLabel
        | ReferenceKind::EnumLabel
        | ReferenceKind::GraphProperty
        | ReferenceKind::Collation
        | ReferenceKind::Schema
        | ReferenceKind::Tablespace
        | ReferenceKind::Database
        | ReferenceKind::Extension
        | ReferenceKind::Savepoint
        | ReferenceKind::Cursor
        | ReferenceKind::PreparedTransaction
        | ReferenceKind::PreparedStatement
        | ReferenceKind::Channel => DiagnosticKind::AmbiguousColumn,
    }
}

impl fmt::Display for RoutineKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

impl RoutineKind {
    fn label(self) -> &'static str {
        match self {
            RoutineKind::Function => "function",
            RoutineKind::Aggregate => "aggregate",
            RoutineKind::Procedure => "procedure",
            RoutineKind::Routine => "routine",
        }
    }

    fn call_label(self) -> &'static str {
        match self {
            RoutineKind::Routine => RoutineKind::Function.label(),
            RoutineKind::Function | RoutineKind::Aggregate | RoutineKind::Procedure => self.label(),
        }
    }
}

impl ExprContext {
    fn label(self) -> &'static str {
        match self {
            ExprContext::Unrestricted => "",
            ExprContext::Where => "`where`",
            ExprContext::JoinCondition => "`join` conditions",
            ExprContext::GroupBy => "`group by`",
            ExprContext::Having => "`having`",
            ExprContext::Filter => "`filter`",
            ExprContext::WindowDefinition => "window definitions",
            ExprContext::WindowRange => "window `range`",
            ExprContext::WindowRows => "window `rows`",
            ExprContext::WindowGroups => "window `groups`",
            ExprContext::Limit => "`limit`",
            ExprContext::Offset => "`offset`",
            ExprContext::Values | ExprContext::ValuesSingle => "`values`",
            ExprContext::Returning => "`returning`",
            ExprContext::Insert => "`insert`",
            ExprContext::Update => "`update`",
            ExprContext::FromFunction => "functions in `from`",
            ExprContext::FromSubquery => "`from`",
            ExprContext::MergeWhen => "`merge when` conditions",
            ExprContext::MergeInsert => "`merge insert` values",
            ExprContext::CheckConstraint => "check constraints",
            ExprContext::Default => "`default` expressions",
            ExprContext::GeneratedColumn => "column generation expressions",
            ExprContext::IndexExpression => "index expressions",
            ExprContext::IndexPredicate => "index predicates",
            ExprContext::StatisticsExpression => "statistics expressions",
            ExprContext::PartitionKey => "partition key expressions",
            ExprContext::PartitionBound => "partition bounds",
            ExprContext::Policy => "policy expressions",
            ExprContext::TriggerWhen => "trigger `when` conditions",
            ExprContext::CallArgument => "`call` arguments",
            ExprContext::Transform => "transform expressions",
            ExprContext::CopyWhere => "`copy from where` conditions",
            ExprContext::ExecuteParameter => "`execute` parameters",
        }
    }

    pub(crate) fn disallows_subqueries(self) -> bool {
        match self {
            ExprContext::CheckConstraint
            | ExprContext::Default
            | ExprContext::GeneratedColumn
            | ExprContext::IndexExpression
            | ExprContext::IndexPredicate
            | ExprContext::StatisticsExpression
            | ExprContext::PartitionKey
            | ExprContext::PartitionBound
            | ExprContext::TriggerWhen
            | ExprContext::CallArgument
            | ExprContext::Transform
            | ExprContext::CopyWhere
            | ExprContext::ExecuteParameter => true,
            ExprContext::Unrestricted
            | ExprContext::Where
            | ExprContext::JoinCondition
            | ExprContext::GroupBy
            | ExprContext::Having
            | ExprContext::Filter
            | ExprContext::WindowDefinition
            | ExprContext::WindowRange
            | ExprContext::WindowRows
            | ExprContext::WindowGroups
            | ExprContext::Limit
            | ExprContext::Offset
            | ExprContext::Values
            | ExprContext::ValuesSingle
            | ExprContext::Returning
            | ExprContext::Insert
            | ExprContext::Update
            | ExprContext::FromSubquery
            | ExprContext::FromFunction
            | ExprContext::MergeWhen
            | ExprContext::MergeInsert
            | ExprContext::Policy => false,
        }
    }
}

impl fmt::Display for TypeKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            TypeKind::Shell => "shell type",
            TypeKind::Type => "type",
            TypeKind::Domain => "domain",
            TypeKind::Enum => "enum",
            TypeKind::Range => "range type",
            TypeKind::Multirange => "multirange type",
        })
    }
}

impl fmt::Display for TableLookup {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            TableLookup::Table => "table",
            TableLookup::ForeignTable => "foreign table",
            TableLookup::TableOrForeignTable => "table or foreign table",
            TableLookup::TableViewOrForeignTable => "table, view, or foreign table",
            TableLookup::RenameColumn => "table, view, materialized view, or foreign table",
            TableLookup::TableOrSequence => "table or sequence",
            TableLookup::Statistics => "table, materialized view, or foreign table",
            TableLookup::TableOrView => "table or view",
            TableLookup::TableOrMaterializedView => "table or materialized view",
            TableLookup::Any | TableLookup::FromItem => "relation",
            TableLookup::Like => "table, view, materialized view, composite type, or foreign table",
            TableLookup::View => "view",
            TableLookup::MaterializedView => "materialized view",
            TableLookup::Sequence => "sequence",
            TableLookup::PropertyGraph => "property graph",
            TableLookup::CopyTo => "table or materialized view",
            TableLookup::CopyFrom => "table or foreign table",
            TableLookup::Truncate => "table",
        })
    }
}

impl fmt::Display for OutputClause {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            OutputClause::OrderBy => "`order by`",
            OutputClause::GroupBy => "`group by`",
            OutputClause::DistinctOn => "`distinct on`",
        })
    }
}

fn drop_hint(kind: TableKind) -> &'static str {
    match kind {
        TableKind::Table => "use `drop table` to drop a table",
        TableKind::ForeignTable => "use `drop foreign table` to drop a foreign table",
        TableKind::View => "use `drop view` to drop a view",
        TableKind::MaterializedView => "use `drop materialized view` to drop a materialized view",
        TableKind::Sequence => "use `drop sequence` to drop a sequence",
        TableKind::PropertyGraph => "use `drop property graph` to drop a property graph",
    }
}

fn alter_relation_hint(kind: TableKind) -> &'static str {
    match kind {
        TableKind::Table => "use `alter table` instead",
        TableKind::ForeignTable => "use `alter foreign table` instead",
        TableKind::View => "use `alter view` instead",
        TableKind::MaterializedView => "use `alter materialized view` instead",
        TableKind::Sequence => "use `alter sequence` instead",
        TableKind::PropertyGraph => "use `alter property graph` instead",
    }
}

fn replace_suggestion(message: &'static str, range: TextRange, replacement: String) -> Suggestion {
    Suggestion {
        message: message.into(),
        fix: Fix {
            title: format!("Replace with `{replacement}`").into(),
            edits: vec![Edit::replace(range, replacement)],
        },
    }
}

fn hidden_candidates(hidden: usize) -> Cow<'static, str> {
    let s = if hidden == 1 { "" } else { "s" };
    Cow::Owned(format!("and {hidden} other candidate{s}"))
}

fn plural_columns(count: usize) -> &'static str {
    if count == 1 { "column" } else { "columns" }
}

fn plural_expressions(count: usize) -> &'static str {
    if count == 1 {
        "expression"
    } else {
        "expressions"
    }
}

fn plural_expected(count: usize) -> &'static str {
    if count == 1 { "was" } else { "were" }
}

fn plural_supplied(count: usize) -> &'static str {
    if count == 1 {
        "argument was"
    } else {
        "arguments were"
    }
}

fn plural_entries(count: usize) -> &'static str {
    if count == 1 { "entry" } else { "entries" }
}

impl SemaError {
    pub(crate) fn may_be_provided_by_extension(&self) -> bool {
        if let SemaError::UnresolvedReference { kind, .. } = self {
            return kind.may_be_provided_by_extension();
        }
        matches!(
            self,
            SemaError::UnresolvedRoutine { .. }
                | SemaError::UnresolvedOperator { .. }
                | SemaError::UnresolvedCast { .. }
                | SemaError::UnresolvedTransform { .. }
        )
    }

    pub(crate) fn reference(
        kind: ReferenceKind,
        resolution: Resolution,
        name: Name,
    ) -> Option<SemaError> {
        match resolution {
            Resolution::Unresolved if kind == ReferenceKind::Channel => None,
            Resolution::Unresolved => Some(SemaError::UnresolvedReference {
                kind,
                name,
                similar: None,
            }),
            Resolution::Ambiguous => Some(SemaError::AmbiguousReference {
                kind,
                name,
                candidates: None,
            }),
            Resolution::Column { .. }
            | Resolution::Source(_)
            | Resolution::Cte(_)
            | Resolution::Table(_)
            | Resolution::Function(_)
            | Resolution::Param(_)
            | Resolution::Type(_)
            | Resolution::Window(_)
            | Resolution::JsonPath(_)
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
            | Resolution::Savepoint(_)
            | Resolution::Cursor(_)
            | Resolution::PreparedTransaction(_)
            | Resolution::PreparedStatement(_)
            | Resolution::Channel(_)
            | Resolution::SystemColumn { .. }
            | Resolution::Unknown => None,
        }
    }

    pub(crate) fn kind(&self) -> DiagnosticKind {
        match *self {
            SemaError::RepackColumnsWithoutAnalyze => DiagnosticKind::FeatureNotSupported,
            SemaError::UnknownCheckpointOption { .. } | SemaError::InvalidCheckpointMode { .. } => {
                DiagnosticKind::InvalidArgument
            }
            SemaError::CurrvalBeforeNextval { .. } => DiagnosticKind::InvalidArgument,
            SemaError::CursorNotPositioned { .. } => DiagnosticKind::InvalidArgument,
            SemaError::NoCreationSchema => DiagnosticKind::UnresolvedSchema,
            SemaError::SchemaElementInOtherSchema { .. } => DiagnosticKind::InvalidSchemaDefinition,
            SemaError::UncommittedEnumValue { .. } => DiagnosticKind::FeatureNotSupported,
            SemaError::PrepareTemporaryObjects => DiagnosticKind::FeatureNotSupported,
            SemaError::ResetTransactionParameter { .. } => DiagnosticKind::FeatureNotSupported,
            SemaError::ReadOnlyTransactionWrite | SemaError::TransactionModeAfterQuery { .. } => {
                DiagnosticKind::FeatureNotSupported
            }
            SemaError::StatementInTransactionBlock { .. }
            | SemaError::StatementOutsideTransactionBlock { .. } => {
                DiagnosticKind::FeatureNotSupported
            }
            SemaError::MissingCollationLocale | SemaError::InvalidBuiltinLocale { .. } => {
                DiagnosticKind::InvalidArgument
            }
            SemaError::CatalogCreation { .. } => DiagnosticKind::RequiredBySystem,
            SemaError::SystemCatalogModification { .. } => DiagnosticKind::RequiredBySystem,
            SemaError::RequiredExtensionMissing { .. } => DiagnosticKind::UnresolvedExtension,
            SemaError::UserMappingState {
                state: UserMappingState::Exists,
                ..
            } => DiagnosticKind::DuplicateServer,
            SemaError::UserMappingState {
                state: UserMappingState::Missing,
                ..
            } => DiagnosticKind::UnresolvedServer,
            SemaError::ForeignTableWithoutHandler { .. } => DiagnosticKind::FeatureNotSupported,
            SemaError::MissingTextSearchTemplate => DiagnosticKind::InvalidArgument,
            SemaError::DependentPrivileges { .. } => DiagnosticKind::DependentObjectsStillExist,
            SemaError::SqlBodyMissingColumn { .. } => DiagnosticKind::UnresolvedColumn,
            SemaError::PolymorphicBodyOperator { .. } => DiagnosticKind::UnresolvedOperator,
            SemaError::PolymorphicBodyResult { .. } => DiagnosticKind::WrongReturnType,
            SemaError::CombineFunctionReturnType { .. }
            | SemaError::VariadicAnySupportFunction { .. } => DiagnosticKind::TypeMismatch,
            SemaError::DefaultOperatorClassConflict { .. } => {
                DiagnosticKind::DuplicateOperatorClass
            }
            SemaError::TsvectorTriggerColumnType { .. } => DiagnosticKind::TypeMismatch,
            SemaError::CastDependents { .. } => DiagnosticKind::DependentObjectsStillExist,
            SemaError::DropAttributeWithDependents { .. } => {
                DiagnosticKind::DependentObjectsStillExist
            }
            SemaError::ExtensionMemberDrop { .. } => DiagnosticKind::DependentObjectsStillExist,
            SemaError::ArrayTypeDrop { .. } => DiagnosticKind::DependentObjectsStillExist,
            SemaError::ArrayTypeAlter { .. }
            | SemaError::ArrayTypePrivileges { .. }
            | SemaError::SerialArray { .. } => DiagnosticKind::WrongTypeKind,
            SemaError::TypeInUse { .. } => DiagnosticKind::FeatureNotSupported,
            SemaError::PublicationDropColumnList
            | SemaError::PublicationDropWhere
            | SemaError::TextSearchParserAndCopy
            | SemaError::UnknownTextSearchParameter { .. } => DiagnosticKind::InvalidArgument,
            SemaError::AllTablesPublicationMembers { .. }
            | SemaError::UnloggedPublishedTable { .. }
            | SemaError::SetAllTablesOnNonEmptyPublication { .. }
            | SemaError::MissingReplicaIdentity { .. } => DiagnosticKind::FeatureNotSupported,
            SemaError::PublicationFilterOutsideReplicaIdentity { .. }
            | SemaError::PublicationColumnsOutsideReplicaIdentity { .. } => {
                DiagnosticKind::InvalidColumnReference
            }
            SemaError::PartitionedPublicationOption { .. }
            | SemaError::PublicationViaRootRequired { .. } => DiagnosticKind::InvalidArgument,
            SemaError::BuiltinObjectDrop { .. } => DiagnosticKind::RequiredBySystem,
            SemaError::PolicyRecursion { .. } => DiagnosticKind::InvalidTableDefinition,
            SemaError::RuleRecursion { .. } => DiagnosticKind::InvalidTableDefinition,
            SemaError::RuleNewMultipleAssignment { .. } => DiagnosticKind::FeatureNotSupported,
            SemaError::RuleWithNameConflict { .. } => DiagnosticKind::FeatureNotSupported,
            SemaError::WithRewrittenIntoMultipleQueries { .. } => {
                DiagnosticKind::FeatureNotSupported
            }
            SemaError::RuleInWithDml { .. } => DiagnosticKind::FeatureNotSupported,
            SemaError::RuleReturningUnsupported { .. } => DiagnosticKind::FeatureNotSupported,
            SemaError::RuleReturningCount { .. } => DiagnosticKind::ColumnCountMismatch,
            SemaError::RuleReturningType { .. } => DiagnosticKind::TypeMismatch,
            SemaError::RuleRelationInSetOperation { .. } => DiagnosticKind::InvalidColumnReference,
            SemaError::RuleRelationInWith { .. } => DiagnosticKind::FeatureNotSupported,
            SemaError::ConditionalRuleAction => DiagnosticKind::InvalidTableDefinition,
            SemaError::RecursiveView { .. } => DiagnosticKind::InvalidTableDefinition,
            SemaError::UnpopulatedMaterializedView { .. } => DiagnosticKind::FeatureNotSupported,
            SemaError::MaterializedViewTemporaryObject => DiagnosticKind::FeatureNotSupported,
            SemaError::StoredSharedObjectConstant { .. } => DiagnosticKind::FeatureNotSupported,
            SemaError::CopyQueryRule { .. } => DiagnosticKind::FeatureNotSupported,
            SemaError::CopyWhereSystemColumn { .. } => DiagnosticKind::InvalidColumnReference,
            SemaError::CopyWhereGeneratedColumn { .. } => DiagnosticKind::InvalidColumnReference,
            SemaError::PartitionedReturningSystemColumn { .. } => {
                DiagnosticKind::FeatureNotSupported
            }
            SemaError::MergeViewPartialTriggers { .. } => DiagnosticKind::FeatureNotSupported,
            SemaError::MergeWhenSystemColumn { .. } | SemaError::SystemColumnNotAllowed { .. } => {
                DiagnosticKind::InvalidColumnReference
            }
            SemaError::ViewBaseColumnAssignedTwice { .. } => DiagnosticKind::DuplicateAssignment,
            SemaError::LikeWholeRowIndex { .. } => DiagnosticKind::FeatureNotSupported,
            SemaError::WholeRowGeneratedColumn => DiagnosticKind::InvalidTableDefinition,
            SemaError::TemporarySchemaMove => DiagnosticKind::FeatureNotSupported,
            SemaError::ReplicaIdentityNotNull { .. } => DiagnosticKind::InvalidTableDefinition,
            SemaError::ResetOptionValue => DiagnosticKind::InvalidArgument,
            SemaError::AlterColumnTypeTwice { .. } => DiagnosticKind::FeatureNotSupported,
            SemaError::DropExpressionVirtual { .. } => DiagnosticKind::FeatureNotSupported,
            SemaError::GeneratedColumnTypeUsing { .. } => DiagnosticKind::InvalidTableDefinition,
            SemaError::CannotChangeDatabase => DiagnosticKind::CannotChangeDatabase,
            SemaError::ValuesLengthMismatch { .. }
            | SemaError::InsertMoreExpressionsThanTargets { .. } => {
                DiagnosticKind::ColumnCountMismatch
            }
            SemaError::RenameSelectRule => DiagnosticKind::RenameSelectRule,
            SemaError::NestedAggregate
            | SemaError::AggregateContainsWindow
            | SemaError::MisplacedAggregate { .. }
            | SemaError::MisplacedGrouping { .. }
            | SemaError::OuterAggregateDirectArgs => DiagnosticKind::GroupingError,
            SemaError::MisplacedSetReturningFunction { .. }
            | SemaError::SetReturningFunctionIn { .. }
            | SemaError::SetReturningFunctionNotTopLevel => DiagnosticKind::FeatureNotSupported,
            SemaError::LockingUnsupportedSource { .. } | SemaError::LockingConflict { .. } => {
                DiagnosticKind::FeatureNotSupported
            }
            SemaError::MisplacedColumnReference { .. } => DiagnosticKind::InvalidColumnReference,
            SemaError::AnonRecordLiteral => DiagnosticKind::FeatureNotSupported,
            SemaError::EmptyArrayType { .. } => DiagnosticKind::IndeterminateType,
            SemaError::SubArrayLengthMismatch { .. } => DiagnosticKind::InvalidLiteral,
            SemaError::TooManySubscripts { .. } | SemaError::TooManyStatisticsColumns { .. } => {
                DiagnosticKind::ValueOutOfRange
            }
            SemaError::FixedLengthArraySlice { .. }
            | SemaError::OrderedSetOver { .. }
            | SemaError::NullifSetReturning
            | SemaError::TooManyDottedNames { .. }
            | SemaError::StarWithoutFrom
            | SemaError::UnqualifiedColumnName
            | SemaError::CrossDatabaseReference { .. }
            | SemaError::JsonReturningSetof
            | SemaError::AggregateWindowModify { .. }
            | SemaError::WindowWithinGroup { .. }
            | SemaError::FullJoinCondition
            | SemaError::GroupByStrategy { .. }
            | SemaError::RowComparisonInterpretation { .. }
            | SemaError::MisplacedRowExpansion
            | SemaError::UndeterminedRowType { .. } => DiagnosticKind::FeatureNotSupported,
            SemaError::NotSubscriptable { .. }
            | SemaError::NullTreatmentNotAllowed { .. }
            | SemaError::UndeterminedAnyarrayElement
            | SemaError::PopulateRecordNotRow { .. }
            | SemaError::RecordColumnTypeMismatch { .. }
            | SemaError::RecordColumnCountMismatch { .. }
            | SemaError::RowComparisonNotBool { .. } => DiagnosticKind::TypeMismatch,
            SemaError::RecordResultColumnCount { .. }
            | SemaError::RecordResultColumnType { .. } => DiagnosticKind::WrongReturnType,
            SemaError::MisplacedSubquery { .. }
            | SemaError::CheckOptionNotUpdatable { .. }
            | SemaError::UnnestColumnDefList
            | SemaError::TransitionRowVariable { .. } => DiagnosticKind::FeatureNotSupported,
            SemaError::GeneratedColumnReference { .. } => DiagnosticKind::InvalidColumnReference,
            SemaError::ColumnRenameSkipsChildren { .. }
            | SemaError::ViewDropColumns { .. }
            | SemaError::ViewColumnRenamed { .. }
            | SemaError::ViewColumnTypeChanged { .. }
            | SemaError::ViewColumnCollationChanged { .. }
            | SemaError::ConstraintRenameSkipsChildren { .. }
            | SemaError::CannotRenameInheritedColumn { .. }
            | SemaError::CannotRenameInheritedConstraint { .. } => {
                DiagnosticKind::InvalidTableDefinition
            }
            SemaError::ReplaceFunctionReturnType { .. }
            | SemaError::ReplaceFunctionRowType { .. }
            | SemaError::ReplaceFunctionParamName { .. }
            | SemaError::ReplaceFunctionRemovesDefaults { .. }
            | SemaError::ReplaceFunctionDefaultType { .. }
            | SemaError::ReplaceProcedureOutputParams { .. } => {
                DiagnosticKind::IncompatibleReplacement
            }
            SemaError::UniqueMissingPartitionColumn { .. }
            | SemaError::UniqueOnExpressionPartitionKey { .. }
            | SemaError::DropPartitionKeyColumn { .. }
            | SemaError::AlterPartitionKeyColumnType { .. } => {
                DiagnosticKind::InvalidTableDefinition
            }
            SemaError::GeneratedColumnInsert { .. } | SemaError::GeneratedColumnUpdate { .. } => {
                DiagnosticKind::GeneratedColumnWrite
            }
            SemaError::NestedWindow
            | SemaError::WindowWithoutOver { .. }
            | SemaError::MisplacedWindow { .. }
            | SemaError::WindowOverride { .. }
            | SemaError::WindowFrameCopy { .. }
            | SemaError::WindowAggregateOrderBy
            | SemaError::WindowDistinct => DiagnosticKind::WindowingError,
            SemaError::JsonSerializeReturningType { .. }
            | SemaError::JsonExistsColumnType { .. }
            | SemaError::JsonSerializeInputType { .. }
            | SemaError::JsonObjectKeyType { .. } => DiagnosticKind::TypeMismatch,
            SemaError::JsonEncodingNonBytea { .. }
            | SemaError::AttachReferencedPartition { .. }
            | SemaError::AttachTransitionTrigger { .. }
            | SemaError::LikeWholeRowConstraint { .. }
            | SemaError::IndexOnSystemColumn
            | SemaError::JsonTablePathNotLiteral
            | SemaError::UnsupportedJsonEncoding
            | SemaError::OrderedSetVariadicNotAny
            | SemaError::CompoundOrderByExpr
            | SemaError::IndexColumnStatistics { .. }
            | SemaError::IncludedColumnStatistics { .. }
            | SemaError::VirtualColumnStatistics { .. } => DiagnosticKind::FeatureNotSupported,
            SemaError::IndexColumnNumberOutOfRange { .. } => DiagnosticKind::UnresolvedColumn,
            SemaError::MisplacedMergeAction => DiagnosticKind::MisplacedMergeAction,
            SemaError::Duplicate { object, .. }
            | SemaError::DuplicateInSchema { object, .. }
            | SemaError::DuplicateForAccessMethod { object, .. } => object.duplicate_kind(),
            SemaError::DuplicateColumnInList { .. } => DiagnosticKind::DuplicateColumn,
            SemaError::DuplicateCte { .. } => DiagnosticKind::DuplicateCte,
            SemaError::DuplicateSource { .. } => DiagnosticKind::DuplicateSource,
            SemaError::DuplicatePolicy { .. } => DiagnosticKind::DuplicatePolicy,
            SemaError::DuplicateTrigger { .. } => DiagnosticKind::DuplicateTrigger,
            SemaError::DuplicateRule { .. } => DiagnosticKind::DuplicateRule,
            SemaError::DuplicateConstraint { .. } => DiagnosticKind::DuplicateConstraint,
            SemaError::CircularInheritance { .. } => DiagnosticKind::CircularInheritance,
            SemaError::CompositeMemberOfItself { .. } => DiagnosticKind::CompositeMemberOfItself,
            SemaError::DuplicateColumn { .. } => DiagnosticKind::DuplicateColumn,
            SemaError::DuplicateFunction { .. } => DiagnosticKind::DuplicateFunction,
            SemaError::DuplicateTransform { .. } => DiagnosticKind::DuplicateTransform,
            SemaError::DuplicateAssignment { .. } => DiagnosticKind::DuplicateAssignment,
            SemaError::DuplicateWindow { .. } => DiagnosticKind::DuplicateWindow,
            SemaError::DuplicateParam { .. } => DiagnosticKind::DuplicateParam,
            SemaError::DependentObjects { .. }
            | SemaError::IndexRequiredBy { .. }
            | SemaError::TriggerRequiredBy { .. }
            | SemaError::DropColumnWithDependents { .. }
            | SemaError::AlterColumnTypeWithDependents { .. } => {
                DiagnosticKind::DependentObjectsStillExist
            }
            SemaError::AlterColumnTypeBreaksDependent { .. } => DiagnosticKind::TypeMismatch,
            SemaError::TruncateReferenced { .. } => DiagnosticKind::FeatureNotSupported,
            SemaError::RequiredBySystem { .. } => DiagnosticKind::RequiredBySystem,
            SemaError::AccessMethodKindMismatch { .. } => DiagnosticKind::AccessMethodKindMismatch,
            SemaError::UnresolvedCast { .. } => DiagnosticKind::UnresolvedCast,
            SemaError::UnresolvedTransform { .. } => DiagnosticKind::UnresolvedTransform,
            SemaError::UnresolvedOperator {
                ambiguous: true, ..
            } => DiagnosticKind::AmbiguousOperator,
            SemaError::UnresolvedOperator {
                ambiguous: false, ..
            } => DiagnosticKind::UnresolvedOperator,
            SemaError::UnresolvedRoutine { .. } => DiagnosticKind::UnresolvedFunction,
            SemaError::ArgumentTypeMismatch { .. } => DiagnosticKind::TypeMismatch,
            SemaError::ArgumentCountMismatch { .. }
            | SemaError::MissingArguments { .. }
            | SemaError::OrderedSetDirectArgCount { .. }
            | SemaError::HypotheticalArgCount { .. } => DiagnosticKind::ArgumentCountMismatch,
            SemaError::UnknownArgumentName { .. } => DiagnosticKind::UnresolvedParam,
            SemaError::PositionalAfterNamed
            | SemaError::DuplicateArgumentName { .. }
            | SemaError::ArgumentPositionalAndNamed { .. }
            | SemaError::UnlabeledVariadic { .. }
            | SemaError::AggregateNamedArg
            | SemaError::SetofOperatorArg => DiagnosticKind::InvalidArgument,
            SemaError::ProcedureCalledAsFunction { .. }
            | SemaError::FunctionCalledAsProcedure { .. }
            | SemaError::AggregateDroppedAsFunction { .. }
            | SemaError::WrongRoutineKind { .. }
            | SemaError::ParameterlessAggregate { .. }
            | SemaError::MissingWithinGroup { .. } => DiagnosticKind::WrongRoutineKind,
            SemaError::UnresolvedQualifiedColumn { .. }
            | SemaError::QualifiedSetTarget { .. }
            | SemaError::UnresolvedRecordField { .. } => DiagnosticKind::UnresolvedColumn,
            SemaError::UnresolvedReference { kind, .. } => unresolved_kind(kind),
            SemaError::AmbiguousReference { kind, .. } => ambiguous_kind(kind),
            SemaError::NotLateral {
                column: Some(_), ..
            } => DiagnosticKind::UnresolvedColumn,
            SemaError::NotLateral { column: None, .. } | SemaError::FutureCte { .. } => {
                DiagnosticKind::UnresolvedRelation
            }
            SemaError::InvalidEnumValue { .. } => DiagnosticKind::UnresolvedEnumLabel,
            SemaError::InvalidBoolValue { .. }
            | SemaError::InvalidIntValue { .. }
            | SemaError::InvalidFloatValue { .. }
            | SemaError::InvalidNumericValue { .. }
            | SemaError::InvalidUuidValue { .. }
            | SemaError::InvalidBinaryDigit { .. }
            | SemaError::InvalidHexBitDigit { .. }
            | SemaError::InvalidByteaHexDigit { .. }
            | SemaError::OddHexDigits
            | SemaError::InvalidByteaEscape
            | SemaError::InvalidJsonValue { .. }
            | SemaError::InvalidJsonSurrogate { .. }
            | SemaError::UnsupportedJsonEscape
            | SemaError::InvalidLiteralSyntax { .. }
            | SemaError::RangeBoundsOutOfOrder
            | SemaError::InvalidRangeBoundFlags => DiagnosticKind::InvalidLiteral,
            SemaError::IntValueOutOfRange { .. }
            | SemaError::RangeBoundOverflow { .. }
            | SemaError::ValueLen { .. }
            | SemaError::FloatValueOutOfRange { .. }
            | SemaError::NumericValueOutOfRange { .. } => DiagnosticKind::ValueOutOfRange,
            SemaError::NotEnum { .. }
            | SemaError::NotComposite { .. }
            | SemaError::SequenceRowReference { .. }
            | SemaError::StarOnAnonymousRecord
            | SemaError::StarNotComposite { .. }
            | SemaError::UnresolvedField { .. }
            | SemaError::WrongTypeKind { .. }
            | SemaError::TableRowTypeAlteredAsType { .. } => DiagnosticKind::WrongTypeKind,
            SemaError::TypedTableAlter { .. } => DiagnosticKind::TypedTableAlter,
            SemaError::NotTypedTable { .. } => DiagnosticKind::WrongRelationKind,
            SemaError::TypedTableColumnChange { .. } => DiagnosticKind::WrongRelationKind,
            SemaError::DefaultCannotBeCast { .. } => DiagnosticKind::TypeMismatch,
            SemaError::MutableGenerationExpression { .. }
            | SemaError::MutableIndexExpression { .. }
            | SemaError::MutableIndexPredicate { .. }
            | SemaError::MutablePartitionKey { .. } => DiagnosticKind::InvalidTableDefinition,
            SemaError::FieldOfNonComposite { .. } => DiagnosticKind::WrongTypeKind,
            SemaError::UnchangeableRelation { .. } => DiagnosticKind::WrongRelationKind,
            SemaError::NullIntoNotNullColumn { .. }
            | SemaError::NullIntoNotNullColumnDomain { .. }
            | SemaError::NullIntoNotNullDomain { .. } => DiagnosticKind::TypeMismatch,
            SemaError::OfTypeMissingColumn { .. }
            | SemaError::OfTypeExtraColumn { .. }
            | SemaError::OfTypeColumnName { .. }
            | SemaError::OfTypeColumnType { .. } => DiagnosticKind::TypeMismatch,
            SemaError::InvalidDomainConstraint { .. } => DiagnosticKind::InvalidDomainConstraint,
            SemaError::CompoundTypeMismatch { .. }
            | SemaError::CommonTypeMismatch { .. }
            | SemaError::RecursiveCteTypeMismatch { .. } => DiagnosticKind::TypeMismatch,
            SemaError::EmptyPartitionRange { .. }
            | SemaError::OverlappingPartition { .. }
            | SemaError::IdentityColumnWithChildren { .. }
            | SemaError::TemporaryRelationLogged { .. }
            | SemaError::LoggedReferencesUnlogged { .. }
            | SemaError::UnloggedReferencedByLogged { .. } => {
                DiagnosticKind::InvalidTableDefinition
            }
            SemaError::BoundAfterInfinite { .. } => DiagnosticKind::TypeMismatch,
            SemaError::AlterColumnTypeWithoutUsing { .. }
            | SemaError::CannotCast { .. }
            | SemaError::AssignmentTypeMismatch { .. } => DiagnosticKind::TypeMismatch,
            SemaError::CompoundColumnCount { .. }
            | SemaError::ColumnListTooLong { .. }
            | SemaError::InsertMoreTargetsThanExpressions { .. }
            | SemaError::RowLengthMismatch { .. }
            | SemaError::SubqueryColumnCount { .. } => DiagnosticKind::ColumnCountMismatch,
            SemaError::MissingShellType => DiagnosticKind::MissingShellType,
            SemaError::ShellType { .. } => DiagnosticKind::WrongTypeKind,
            SemaError::ShellArrayType { .. } => DiagnosticKind::UnresolvedType,
            SemaError::WrongRelationKind { .. }
            | SemaError::PreparedStatementNotSelect { .. }
            | SemaError::CompositeTypeAlteredAsTable { .. }
            | SemaError::CannotCopy { .. }
            | SemaError::TruncateOnlyPartitioned { .. }
            | SemaError::CannotOpenIndex { .. }
            | SemaError::NotAnIndex { .. }
            | SemaError::UsingIndexInCreateTable
            | SemaError::CannotCreateIndex { .. } => DiagnosticKind::WrongRelationKind,
            SemaError::NotIdentityColumn { .. } => DiagnosticKind::NotIdentityColumn,
            SemaError::NotGeneratedColumn { .. } => DiagnosticKind::NotGeneratedColumn,
            SemaError::IdentityColumnDefault { .. } | SemaError::GeneratedColumnDefault { .. } => {
                DiagnosticKind::ColumnDefaultNotAllowed
            }
            SemaError::ReplaceConstraintTrigger { .. } => DiagnosticKind::ReplaceConstraintTrigger,
            SemaError::DropReturnRule { .. } => DiagnosticKind::DropReturnRule,
            SemaError::MultiplePrimaryKeys { .. } | SemaError::AttachPrimaryKeyMismatch { .. } => {
                DiagnosticKind::MultiplePrimaryKeys
            }
            SemaError::NoPrimaryKeyForReferencedTable { .. }
            | SemaError::NoUniqueConstraintForReferencedTable { .. }
            | SemaError::DeferrablePrimaryKeyForReferencedTable { .. }
            | SemaError::DeferrableUniqueConstraintForReferencedTable { .. }
            | SemaError::ForeignKeyTypeMismatch { .. } => DiagnosticKind::InvalidForeignKey,
            SemaError::ForeignKeyCollationMismatch { .. } => DiagnosticKind::InvalidForeignKey,
            SemaError::NoConflictArbiter { .. }
            | SemaError::DeferrableConflictArbiter
            | SemaError::ConflictConstraintWithoutIndex
            | SemaError::ExclusionConflictArbiter { .. }
            | SemaError::MissingConflictTarget { .. } => DiagnosticKind::InvalidConflictArbiter,
            SemaError::DoSelectWithoutReturning { .. } => DiagnosticKind::MissingReturning,
            SemaError::MissingColumnDefList => DiagnosticKind::MissingColumnDefList,
            SemaError::UnexpectedColumnDefList { .. }
            | SemaError::RowsFromColumnDefList
            | SemaError::OrdinalityColumnDefList { .. }
            | SemaError::DuplicateColumnDefList => DiagnosticKind::UnexpectedColumnDefList,
            SemaError::PseudoTypeColumn { .. } => DiagnosticKind::InvalidTableDefinition,
            SemaError::CollationNotSupported { .. } | SemaError::UnsupportedReturnType { .. } => {
                DiagnosticKind::TypeMismatch
            }
            SemaError::ConflictWithRules { .. }
            | SemaError::WholeRowConflictTarget
            | SemaError::ConflictOnSystemCatalog => DiagnosticKind::FeatureNotSupported,
            SemaError::RefreshConcurrentlyWithoutUniqueIndex { .. } => {
                DiagnosticKind::MissingUniqueIndex
            }
            SemaError::UniqueIndexNotSupported { .. } => DiagnosticKind::UniqueIndexNotSupported,
            SemaError::IndexNotOnTable { .. } => DiagnosticKind::WrongRelationKind,
            SemaError::NoClusteredIndex { .. } => DiagnosticKind::UnresolvedIndex,
            SemaError::UnclusterableIndex { .. } => DiagnosticKind::FeatureNotSupported,
            SemaError::InvalidOrdinal { .. } | SemaError::NonIntegerConstant { .. } => {
                DiagnosticKind::InvalidOrdinal
            }
            SemaError::MissingOp { .. } | SemaError::CallMissingOp { .. } => {
                DiagnosticKind::TypeMismatch
            }
            SemaError::MissingArrayType { .. } => DiagnosticKind::MissingArrayType,
            SemaError::TypeModifierNotAllowed { .. } | SemaError::ShellTypeModifier { .. } => {
                DiagnosticKind::InvalidTypeModifier
            }
            SemaError::PolymorphicExpectedNonArray { .. }
            | SemaError::PolymorphicExpectedEnum { .. }
            | SemaError::UndeterminedPolymorphicType { .. }
            | SemaError::ParamTypeMismatch { .. }
            | SemaError::XmlserializeResultType { .. }
            | SemaError::PseudoTypeInput { .. }
            | SemaError::UndeterminedParamType { .. }
            | SemaError::PolymorphicDefaultTypeMismatch { .. } => DiagnosticKind::TypeMismatch,
            SemaError::NoDefaultOperatorClass { .. } => DiagnosticKind::MissingDefaultOperatorClass,
            SemaError::UndeterminedPolymorphicResult { .. }
            | SemaError::VariadicParameterType { .. }
            | SemaError::ParamDefaultType { .. }
            | SemaError::SqlFunctionResult { .. }
            | SemaError::OperatorClassTypeMismatch { .. }
            | SemaError::IndeterminateColumnCollation { .. }
            | SemaError::IndeterminateExpressionCollation { .. } => DiagnosticKind::TypeMismatch,
            SemaError::KeywordArgTypeMismatch { .. } => DiagnosticKind::TypeMismatch,
            SemaError::QuantifiedArgTypeMismatch { .. } | SemaError::VariadicNotArray { .. } => {
                DiagnosticKind::TypeMismatch
            }
            SemaError::ComparisonTypeMismatch { .. } => DiagnosticKind::TypeMismatch,
            SemaError::TriggerFunctionArgs { .. }
            | SemaError::MissingReturnType
            | SemaError::MissingLanguage { .. }
            | SemaError::InlineBodyLanguage
            | SemaError::AggregateSerialFuncPair
            | SemaError::OperatorMissingRightArg { .. } => {
                DiagnosticKind::InvalidFunctionDefinition
            }
            SemaError::DoLanguage { .. }
            | SemaError::ReadOnlyFunctionWrite { .. }
            | SemaError::SqlFunctionTransaction { .. } => DiagnosticKind::FeatureNotSupported,
            SemaError::TriggerReturnType { .. } | SemaError::OutParamResultType { .. } => {
                DiagnosticKind::WrongReturnType
            }
            SemaError::ForeignKeyColumnCount { .. } => DiagnosticKind::InvalidForeignKey,
            SemaError::DuplicateKeyColumn { .. } => DiagnosticKind::DuplicateColumn,
            SemaError::SetActionColumnNotInKey { .. } => DiagnosticKind::InvalidForeignKey,
            SemaError::PolicyClauseNotAllowed { .. } => DiagnosticKind::InvalidArgument,
            SemaError::GeneratedColumnForeignKeyAction { .. } => DiagnosticKind::InvalidForeignKey,
            SemaError::WithoutOverlapsSingleColumn => DiagnosticKind::InvalidTableDefinition,
            SemaError::PeriodForeignKeyAction => DiagnosticKind::FeatureNotSupported,
            SemaError::UnknownCompressionMethod { .. } => DiagnosticKind::InvalidArgument,
            SemaError::StatisticsTargetTooLow { .. } => DiagnosticKind::ValueOutOfRange,
            SemaError::MaterializedViewAlterAction { .. } => DiagnosticKind::WrongRelationKind,
            SemaError::RepeatedSubcommand { .. } => DiagnosticKind::InvalidArgument,
            SemaError::SharedTablespace => DiagnosticKind::InvalidArgument,
            SemaError::ToastSchemaMove => DiagnosticKind::InvalidArgument,
            SemaError::ConflictingColumnClauses { .. } => DiagnosticKind::InvalidTableDefinition,
            SemaError::DuplicateOutputColumn { .. } => DiagnosticKind::DuplicateColumn,
            SemaError::IdentityColumnType { .. } => DiagnosticKind::TypeMismatch,
            SemaError::TypeModifierOutOfRange { .. } => DiagnosticKind::InvalidTypeModifier,
            SemaError::RepeatedColumnClause { .. } => DiagnosticKind::InvalidTableDefinition,
            SemaError::SystemColumnName { .. } => DiagnosticKind::DuplicateColumn,
            SemaError::ConflictingNotNullNames { .. } => DiagnosticKind::DuplicateConstraint,
            SemaError::MultiColumnSetSource => DiagnosticKind::FeatureNotSupported,
            SemaError::UnreachableMergeClause => DiagnosticKind::InvalidArgument,
            SemaError::DefaultIntoAccessor { .. } => DiagnosticKind::InvalidArgument,
            SemaError::NestedDataModifyingCte => DiagnosticKind::FeatureNotSupported,
            SemaError::NegativeLimit { .. } => DiagnosticKind::ValueOutOfRange,
            SemaError::LimitType { .. } => DiagnosticKind::TypeMismatch,
            SemaError::CteWithoutReturning { .. } => DiagnosticKind::MissingReturning,
            SemaError::DuplicateUsingColumn { .. } => DiagnosticKind::DuplicateColumn,
            SemaError::UsingColumnMissing { .. } => DiagnosticKind::UnresolvedColumn,
            SemaError::NotOrderingOperator { .. } => DiagnosticKind::UnresolvedOperator,
            SemaError::TablesampleSource => DiagnosticKind::WrongRelationKind,
            SemaError::PolymorphicUnknownInput => DiagnosticKind::TypeMismatch,
            SemaError::UsingColumnAmbiguous { .. } => DiagnosticKind::AmbiguousColumn,
            SemaError::AmbiguousTableReference { .. } => DiagnosticKind::AmbiguousColumn,
            SemaError::QualifiedLockTarget { .. } => DiagnosticKind::InvalidArgument,
            SemaError::NullWithTiesCount => DiagnosticKind::InvalidArgument,
            SemaError::TablesampleNullArg { .. } => DiagnosticKind::InvalidArgument,
            SemaError::SamplePercentageOutOfRange => DiagnosticKind::ValueOutOfRange,
            SemaError::TablesampleArgCount { .. } => DiagnosticKind::ArgumentCountMismatch,
            SemaError::MultipleDefaultNamespaces => DiagnosticKind::InvalidArgument,
            SemaError::ExplicitCollationConflict { .. }
            | SemaError::ImplicitCollationConflict { .. }
            | SemaError::QuantifiedOperatorNotBool { .. }
            | SemaError::EqualityNotBool { .. } => DiagnosticKind::TypeMismatch,
            SemaError::InvalidEscapeString => DiagnosticKind::InvalidArgument,
            SemaError::ZeroLengthRowComparison => DiagnosticKind::FeatureNotSupported,
            SemaError::AccessMethodUnsupported { .. } => DiagnosticKind::FeatureNotSupported,
            SemaError::TooManyIndexColumns { .. } => DiagnosticKind::ValueOutOfRange,
            SemaError::IncludedColumnOption { .. } => DiagnosticKind::FeatureNotSupported,
            SemaError::ParamAfterDefault { .. } => DiagnosticKind::InvalidFunctionDefinition,
            SemaError::OutParamDefault => DiagnosticKind::InvalidFunctionDefinition,
            SemaError::OwnedSequenceSchema { .. }
            | SemaError::SequenceOwnerSchema { .. }
            | SemaError::IdentitySequenceOwnership { .. }
            | SemaError::EventTriggerContext { .. }
            | SemaError::UnquotedPolymorphicBody { .. }
            | SemaError::UnsafeInternalResult
            | SemaError::SqlFunctionParameterType { .. }
            | SemaError::SqlFunctionReturnType { .. }
            | SemaError::DirectTriggerCall => DiagnosticKind::FeatureNotSupported,
            SemaError::MissingRoutineBody
            | SemaError::MultipleRoutineBodyStrings { .. }
            | SemaError::UnknownInternalFunction { .. }
            | SemaError::ProcedureAttribute { .. } => DiagnosticKind::InvalidFunctionDefinition,
            SemaError::RowsWithoutSet => DiagnosticKind::InvalidFunctionDefinition,
            SemaError::NonPositiveFunctionEstimate { .. } => {
                DiagnosticKind::InvalidFunctionDefinition
            }
            SemaError::InvalidParallelOption => DiagnosticKind::InvalidFunctionDefinition,
            SemaError::SequenceMinAboveMax { .. } => DiagnosticKind::InvalidArgument,
            SemaError::SequenceValueOutOfTypeRange { .. } => DiagnosticKind::ValueOutOfRange,
            SemaError::SequenceRestartOutOfRange { .. }
            | SemaError::SequenceStartOutOfRange { .. } => DiagnosticKind::ValueOutOfRange,
            SemaError::SequenceZeroIncrement => DiagnosticKind::InvalidArgument,
            SemaError::SequenceCacheNotPositive { .. } => DiagnosticKind::InvalidArgument,
            SemaError::SequenceType => DiagnosticKind::TypeMismatch,
            SemaError::SequenceNameOption => DiagnosticKind::InvalidArgument,
            SemaError::NullRangeBound => DiagnosticKind::InvalidArgument,
            SemaError::SearchOperatorNotBoolean { .. } => DiagnosticKind::TypeMismatch,
            SemaError::OperatorOption { .. } => DiagnosticKind::InvalidArgument,
            SemaError::InvalidCastDefinition {
                problem: CastProblem::Exists,
                ..
            } => DiagnosticKind::InvalidArgument,
            SemaError::InvalidCastDefinition { .. } => DiagnosticKind::TypeMismatch,
            SemaError::AggregateTransitionType
            | SemaError::TransitionReturnType { .. }
            | SemaError::StrictTransitionWithoutInitcond { .. }
            | SemaError::FinalFunctionReturnsSet { .. } => DiagnosticKind::InvalidArgument,
            SemaError::ForeignTableRowSecurity { .. } => DiagnosticKind::WrongRelationKind,
            SemaError::TemporaryTableInPublication { .. } => DiagnosticKind::WrongRelationKind,
            SemaError::PublicationMembership { .. } => DiagnosticKind::InvalidArgument,
            SemaError::PublicationFilter { .. } => DiagnosticKind::InvalidArgument,
            SemaError::ChangeInheritance { .. } => DiagnosticKind::WrongRelationKind,
            SemaError::OnlyParentChange { .. } => DiagnosticKind::InvalidTableDefinition,
            SemaError::NoInheritNotNullConflict { .. } => DiagnosticKind::InvalidTableDefinition,
            SemaError::InheritPrecondition { .. } => DiagnosticKind::InvalidTableDefinition,
            SemaError::DropInheritedConstraint { .. } => DiagnosticKind::InvalidTableDefinition,
            SemaError::GenerationMismatch { .. } => DiagnosticKind::InvalidTableDefinition,
            SemaError::RepeatedParent { .. } | SemaError::InheritMergeConflict { .. } => {
                DiagnosticKind::InvalidTableDefinition
            }
            SemaError::InheritedCollationConflict { .. } => DiagnosticKind::TypeMismatch,
            SemaError::InheritedColumnChange { .. } => DiagnosticKind::InvalidTableDefinition,
            SemaError::InheritedColumnTypeConflict { .. } => DiagnosticKind::TypeMismatch,
            SemaError::VirtualColumnInPublication { .. } => DiagnosticKind::FeatureNotSupported,
            SemaError::VirtualColumnType { .. } => DiagnosticKind::FeatureNotSupported,
            SemaError::VirtualColumnUserFunction { .. } => DiagnosticKind::FeatureNotSupported,
            SemaError::IndexOnVirtualColumn { .. } => DiagnosticKind::FeatureNotSupported,
            SemaError::ColumnCommentRelationKind { .. } => DiagnosticKind::WrongRelationKind,
            SemaError::ExtensionMembership { .. } => DiagnosticKind::InvalidArgument,
            SemaError::CopyGeneratedColumn { .. } => DiagnosticKind::GeneratedColumnWrite,
            SemaError::RefreshConcurrentlyWithNoData
            | SemaError::RefreshConcurrentlyUnpopulated { .. } => DiagnosticKind::InvalidArgument,
            SemaError::NoScrollBackward { .. } => DiagnosticKind::InvalidArgument,
            SemaError::ExecuteArgCount { .. } => DiagnosticKind::ArgumentCountMismatch,
            SemaError::UntrustedLanguagePrivilege { .. } => DiagnosticKind::InvalidArgument,
            SemaError::CircularRoleMembership { .. } => DiagnosticKind::InvalidArgument,
            SemaError::RoleOwnsObjects { .. } => DiagnosticKind::DependentObjectsStillExist,
            SemaError::JsonReturningPseudo { .. } => DiagnosticKind::TypeMismatch,
            SemaError::JsonTableFormatType { .. } => DiagnosticKind::TypeMismatch,
            SemaError::JsonInputType { .. } => DiagnosticKind::TypeMismatch,
            SemaError::JsonDefaultExpression(_) => DiagnosticKind::InvalidArgument,
            SemaError::IsJsonInputType { .. } => DiagnosticKind::TypeMismatch,
            SemaError::VectorIndexDimensions { .. } => DiagnosticKind::InvalidArgument,
            SemaError::VectorDimensionsDiffer { .. } => DiagnosticKind::InvalidArgument,
            SemaError::InvalidVectorValue { .. } | SemaError::VectorDimensionMismatch { .. } => {
                DiagnosticKind::InvalidLiteral
            }
            SemaError::OfTypeNotComposite { .. } | SemaError::OfTypeRowType { .. } => {
                DiagnosticKind::WrongTypeKind
            }
            SemaError::PartitionedPersistence { .. } => DiagnosticKind::InvalidTableDefinition,
            SemaError::ValidateNonCheckDomainConstraint { .. } => {
                DiagnosticKind::InvalidDomainConstraint
            }
            SemaError::PseudoTypeDomain { .. } => DiagnosticKind::TypeMismatch,
            SemaError::AccessMethodHandlerReturnType { .. }
            | SemaError::RangeSubtypeDiffReturnType { .. } => DiagnosticKind::TypeMismatch,
            SemaError::RangeSubtypePseudo { .. } => DiagnosticKind::TypeMismatch,
            SemaError::RangeCollationNotSupported { .. } => DiagnosticKind::TypeMismatch,
            SemaError::RowTypeDrop { .. } => DiagnosticKind::DependentObjectsStillExist,
            SemaError::BeforeTriggerWhenGenerated { .. } => DiagnosticKind::InvalidColumnReference,
            SemaError::TriggerRelationKind { .. } => DiagnosticKind::WrongRelationKind,
            SemaError::SelectRuleShape { .. } => DiagnosticKind::FeatureNotSupported,
            SemaError::SelectRuleColumnCount { .. } => DiagnosticKind::ColumnCountMismatch,
            SemaError::SelectRuleColumnType { .. } => DiagnosticKind::TypeMismatch,
            SemaError::RelationCannotHaveRules { .. } => DiagnosticKind::WrongRelationKind,
            SemaError::SelectRuleOnTable { .. } => DiagnosticKind::WrongRelationKind,
            SemaError::MergeWithRules { .. } => DiagnosticKind::FeatureNotSupported,
            SemaError::ViewNotWritable { .. } | SemaError::ViewColumnNotWritable { .. } => {
                DiagnosticKind::WrongRelationKind
            }
            SemaError::PercentileOutOfRange { .. } => DiagnosticKind::ValueOutOfRange,
            SemaError::FilterOnWindowFunction { .. } => DiagnosticKind::WindowingError,
            SemaError::AggregateClauseOnPlainFunction { .. } => DiagnosticKind::WrongRoutineKind,
            SemaError::ForeignPartitionUniqueIndex { .. } => DiagnosticKind::WrongRelationKind,
            SemaError::AttachPartitionKind { .. } => DiagnosticKind::WrongRelationKind,
            SemaError::PartitionIdentityChange { .. }
            | SemaError::OnlyPartitionedIdentity { .. }
            | SemaError::AttachIdentityColumn { .. } => DiagnosticKind::InvalidTableDefinition,
            SemaError::IdentityNullableColumn { .. } => DiagnosticKind::InvalidTableDefinition,
            SemaError::NotPartitionOf { .. } => DiagnosticKind::WrongRelationKind,
            SemaError::AlreadyPartition { .. } => DiagnosticKind::InvalidTableDefinition,
            SemaError::PartitionPersistenceMismatch { .. } => {
                DiagnosticKind::InvalidTableDefinition
            }
            SemaError::NotPartitioned { .. } => DiagnosticKind::WrongRelationKind,
            SemaError::HashDefaultPartition => DiagnosticKind::InvalidTableDefinition,
            SemaError::AddColumnToPartition { .. }
            | SemaError::DropColumnOnlyPartitioned { .. }
            | SemaError::OnlyForeignKeyOnPartitioned { .. } => {
                DiagnosticKind::InvalidTableDefinition
            }
            SemaError::PartitionMissingColumn { .. } | SemaError::PartitionExtraColumn { .. } => {
                DiagnosticKind::InvalidTableDefinition
            }
            SemaError::PartitionColumnType { .. } => DiagnosticKind::TypeMismatch,
            SemaError::HashRemainderTooLarge { .. } | SemaError::HashModulusNotFactor { .. } => {
                DiagnosticKind::InvalidTableDefinition
            }
            SemaError::ListPartitionMultipleColumns
            | SemaError::ConstantPartitionKey
            | SemaError::PseudoTypePartitionKey { .. } => DiagnosticKind::InvalidTableDefinition,
            SemaError::PartitionBoundStrategyMismatch { .. } => {
                DiagnosticKind::InvalidTableDefinition
            }
            SemaError::RangeBoundValueCount { .. } => DiagnosticKind::InvalidTableDefinition,
            SemaError::GeneratedPartitionKey { .. } => DiagnosticKind::InvalidTableDefinition,
            SemaError::IdentityOnPartition => DiagnosticKind::FeatureNotSupported,
            SemaError::NoInheritOnPartitioned => DiagnosticKind::InvalidTableDefinition,
            SemaError::PartitionedInheritanceChild => DiagnosticKind::InvalidTableDefinition,
            SemaError::RangeOffsetOrderBy => DiagnosticKind::WindowingError,
            SemaError::NegativeFrameOffset => DiagnosticKind::WindowingError,
            SemaError::FrameOffsetColumn => DiagnosticKind::WindowingError,
            SemaError::GroupsWithoutOrderBy => DiagnosticKind::WindowingError,
            SemaError::TooManyGroupingArgs => DiagnosticKind::GroupingError,
            SemaError::CubeTooLarge { .. } => DiagnosticKind::GroupingError,
            SemaError::TooManyGroupingSets => DiagnosticKind::GroupingError,
            SemaError::DataModifyingCteInView { .. } => DiagnosticKind::FeatureNotSupported,
            SemaError::RuleRelationNotAvailable { .. } => DiagnosticKind::InvalidColumnReference,
            SemaError::ConditionalRuleSetOperation => DiagnosticKind::FeatureNotSupported,
            SemaError::RuleReturning { .. } => DiagnosticKind::FeatureNotSupported,
            SemaError::TriggerWhenRelation { .. } => DiagnosticKind::InvalidColumnReference,
            SemaError::StatementTriggerWhenColumns => DiagnosticKind::InvalidColumnReference,
            SemaError::TriggerDefinition { .. } => DiagnosticKind::InvalidFunctionDefinition,
            SemaError::DomainConstraint { .. } => DiagnosticKind::InvalidDomainConstraint,
            SemaError::EnumLabelTooLong { .. } => DiagnosticKind::InvalidArgument,
            SemaError::RecursiveCte { .. } => DiagnosticKind::FeatureNotSupported,
            SemaError::MutualRecursion => DiagnosticKind::FeatureNotSupported,
            SemaError::SearchCycleColumnConflict { .. } => DiagnosticKind::DuplicateColumn,
            SemaError::RecursiveMergeWith => DiagnosticKind::FeatureNotSupported,
            SemaError::TemporaryRelationSchema => DiagnosticKind::InvalidSchemaDefinition,
            SemaError::OnCommitPermanent => DiagnosticKind::InvalidTableDefinition,
            SemaError::PartitionedDefaultTablespace => DiagnosticKind::FeatureNotSupported,
            SemaError::TypedTableColumnClause { .. } => DiagnosticKind::FeatureNotSupported,
            SemaError::DuplicateJsonTableName { .. } => DiagnosticKind::DuplicateColumn,
            SemaError::InvalidJsonBehavior { .. } => DiagnosticKind::InvalidArgument,
            SemaError::JsonQuotesWithWrapper => DiagnosticKind::InvalidArgument,
            SemaError::MultipleOrdinalityColumns => DiagnosticKind::InvalidArgument,
            SemaError::NullJsonObjectKey => DiagnosticKind::InvalidArgument,
            SemaError::DuplicateJsonKey { .. } => DiagnosticKind::InvalidArgument,
            SemaError::JsonValueReturningFormat => DiagnosticKind::InvalidArgument,
            SemaError::DuplicateXmlAttribute { .. } => DiagnosticKind::DuplicateColumn,
            SemaError::UnnamedXmlValue { .. } => DiagnosticKind::InvalidArgument,
            SemaError::ReservedRoleName { .. } => DiagnosticKind::InvalidArgument,
            SemaError::ConflictingRoleOption { .. } => DiagnosticKind::InvalidArgument,
            SemaError::InSchemaWithSchemas => DiagnosticKind::InvalidArgument,
            SemaError::RoleGrantToPublic => DiagnosticKind::UnresolvedRole,
            SemaError::GrantOptionToPublic => DiagnosticKind::InvalidArgument,
            SemaError::RoleGrantColumns => DiagnosticKind::InvalidArgument,
            SemaError::InvalidConnectionLimit { .. } => DiagnosticKind::ValueOutOfRange,
            SemaError::SpecialRoleSpecifier { .. } => DiagnosticKind::InvalidArgument,
            SemaError::LockingCursorOption { .. } => DiagnosticKind::FeatureNotSupported,
            SemaError::DataModifyingCteInCursor => DiagnosticKind::FeatureNotSupported,
            SemaError::CopyRelativePath => DiagnosticKind::InvalidArgument,
            SemaError::CopyQueryWithoutReturning => DiagnosticKind::MissingReturning,
            SemaError::ReservedSchemaName { .. } => DiagnosticKind::InvalidSchemaDefinition,
            SemaError::VirtualGeneratedConstraint { .. } => DiagnosticKind::FeatureNotSupported,
            SemaError::RepeatedPublicationTable { .. } => DiagnosticKind::InvalidArgument,
            SemaError::PublicationColumnListWithSchema => DiagnosticKind::InvalidArgument,
            SemaError::ForeignTableConstraint { .. } => DiagnosticKind::FeatureNotSupported,
            SemaError::AggregateDefinition { .. } => DiagnosticKind::InvalidFunctionDefinition,
            SemaError::OperatorMissingFunction { .. } => DiagnosticKind::InvalidFunctionDefinition,
            SemaError::BitwiseLengthMismatch { .. } => DiagnosticKind::TypeMismatch,
            SemaError::DivisionByZero
            | SemaError::NonContiguousRangeDifference
            | SemaError::IncompatibleArrayConcat
            | SemaError::TrimArrayCount { .. }
            | SemaError::PowerDomain { .. }
            | SemaError::ConstantFunctionArgument { .. } => DiagnosticKind::InvalidArgument,
            SemaError::StringResultTooLarge
            | SemaError::FloatArithmeticOverflow
            | SemaError::NumericArithmeticOverflow
            | SemaError::FloatArithmeticUnderflow
            | SemaError::IntegerArithmeticOutOfRange { .. } => DiagnosticKind::ValueOutOfRange,
            SemaError::CannotValidateConstraint { .. } => DiagnosticKind::WrongRelationKind,
            SemaError::ForeignKeyPersistence { .. } => DiagnosticKind::InvalidForeignKey,
            SemaError::AlterConstraintKind { .. } => DiagnosticKind::WrongRelationKind,
            SemaError::ConstraintNotDeferrable { .. } => DiagnosticKind::WrongRelationKind,
            SemaError::IncompatibleNotValidConstraint { .. } => DiagnosticKind::DuplicateConstraint,
            SemaError::ValidateNotEnforced { .. } => DiagnosticKind::WrongRelationKind,
            SemaError::ExclusionOperatorNotCommutative { .. } => {
                DiagnosticKind::InvalidTableDefinition
            }
            SemaError::PartitionKeyNonEqualityExclusion { .. } => {
                DiagnosticKind::InvalidTableDefinition
            }
            SemaError::WithoutOverlapsNotRange { .. } => DiagnosticKind::TypeMismatch,
            SemaError::ForeignKeyPeriodMismatch { .. } => DiagnosticKind::InvalidForeignKey,
            SemaError::ForeignKeyPeriodNotRange { .. } => DiagnosticKind::InvalidForeignKey,
            SemaError::UsingResultType { .. } => DiagnosticKind::TypeMismatch,
            SemaError::DropNotNullRequired { .. } => DiagnosticKind::InvalidTableDefinition,
            SemaError::UnsuitableConstraintIndex { .. } => DiagnosticKind::WrongRelationKind,
            SemaError::UnsuitableReplicaIdentityIndex { .. } => DiagnosticKind::WrongRelationKind,
            SemaError::AddIdentityConflict { .. } => DiagnosticKind::InvalidTableDefinition,
            SemaError::DropExpressionOnly { .. } | SemaError::DropExpressionInherited { .. } => {
                DiagnosticKind::InvalidTableDefinition
            }
            SemaError::UnsupportedColumnStorage { .. }
            | SemaError::UnsupportedColumnCompression { .. } => DiagnosticKind::FeatureNotSupported,
            SemaError::UnknownOption { .. } => DiagnosticKind::InvalidArgument,
            SemaError::ConflictingNullability { .. } => DiagnosticKind::ConflictingNullability,
        }
    }

    pub(crate) fn suggestion(
        &self,
        range: TextRange,
        names: &Interner,
        errors: &Errors,
    ) -> Option<Suggestion> {
        let suggestion = match *self {
            SemaError::UnresolvedReference {
                similar: Some(Similar::Column(similar)),
                ..
            } => {
                let column = quote_ident(names.resolve(similar.column)).into_owned();
                let replacement = match similar.qualifier {
                    Some(qualifier) => {
                        format!("{}.{column}", quote_ident(names.resolve(qualifier)))
                    }
                    None => column,
                };
                replace_suggestion("a column with a similar name exists", range, replacement)
            }
            SemaError::UnresolvedReference {
                similar: Some(Similar::Table(table)),
                ..
            } => replace_suggestion(
                "a relation with a similar name exists",
                range,
                quote_ident(names.resolve(table)).into_owned(),
            ),
            SemaError::UnresolvedReference {
                similar: Some(Similar::Alias { alias, path_range }),
                ..
            } => replace_suggestion(
                "reference the table alias instead",
                path_range,
                quote_ident(names.resolve(alias)).into_owned(),
            ),
            SemaError::UnresolvedReference {
                similar: Some(Similar::Type(similar)),
                ..
            } => {
                let replacement = match similar {
                    SimilarType::Named(name) => quote_ident(names.resolve(name)).into_owned(),
                    SimilarType::Keyword(keyword) => keyword.as_str().to_owned(),
                };
                replace_suggestion("a type with a similar name exists", range, replacement)
            }
            SemaError::UnresolvedReference {
                similar: Some(Similar::Window(window)),
                ..
            } => replace_suggestion(
                "a window with a similar name exists",
                range,
                quote_ident(names.resolve(window)).into_owned(),
            ),
            SemaError::UnresolvedReference {
                similar: Some(Similar::EnumLabel(label)),
                ..
            }
            | SemaError::InvalidEnumValue {
                similar: Some(label),
                ..
            } => replace_suggestion(
                "an enum label with a similar name exists",
                range,
                quote_string_literal(names.resolve(label)),
            ),
            SemaError::InvalidBoolValue {
                similar: Some(similar),
                ..
            } => replace_suggestion(
                "a similar boolean value exists",
                range,
                quote_string_literal(similar.as_str()),
            ),
            SemaError::UnresolvedQualifiedColumn {
                similar: Some(similar),
                ..
            } => replace_suggestion(
                "a column with a similar name exists",
                range,
                quote_ident(names.resolve(similar)).into_owned(),
            ),
            SemaError::ProcedureCalledAsFunction {
                select_range: Some(select_range),
                ..
            } => Suggestion {
                message: "use `call` to call a procedure".into(),
                fix: Fix {
                    title: "Replace with `call`".into(),
                    edits: vec![Edit::replace(select_range, "call")],
                },
            },
            SemaError::FunctionCalledAsProcedure {
                call_range: Some(call_range),
                ..
            } => Suggestion {
                message: "use `select` to call a function".into(),
                fix: Fix {
                    title: "Replace with `select`".into(),
                    edits: vec![Edit::replace(call_range, "select")],
                },
            },
            SemaError::AggregateDroppedAsFunction {
                function_range: Some(function_range),
                ..
            } => Suggestion {
                message: "use `drop aggregate` to drop an aggregate".into(),
                fix: Fix {
                    title: "Replace with `aggregate`".into(),
                    edits: vec![Edit::replace(function_range, "aggregate")],
                },
            },
            SemaError::TableRowTypeAlteredAsType {
                kind,
                type_range: Some(type_range),
                ..
            } => Suggestion {
                message: alter_relation_hint(kind).into(),
                fix: Fix {
                    title: format!("Replace with `{kind}`").into(),
                    edits: vec![Edit::replace(type_range, kind.label())],
                },
            },
            SemaError::CompositeTypeAlteredAsTable {
                table_range: Some(table_range),
                ..
            } => Suggestion {
                message: "use `alter type` instead".into(),
                fix: Fix {
                    title: "Replace with `type`".into(),
                    edits: vec![Edit::replace(table_range, "type")],
                },
            },
            SemaError::ViewColumnRenamed {
                from,
                to,
                rename:
                    Some(ViewColumnRename {
                        schema,
                        view,
                        insert_at,
                    }),
            } => {
                let view = match schema {
                    Some(schema) => format!(
                        "{}.{}",
                        quote_ident(names.resolve(schema)),
                        quote_ident(names.resolve(view))
                    ),
                    None => quote_ident(names.resolve(view)).into_owned(),
                };
                let rename = format!(
                    "alter view {view} rename column {} to {}",
                    quote_ident(names.resolve(from)),
                    quote_ident(names.resolve(to))
                );
                Suggestion {
                    message: "rename the view column with `alter view ... rename column` first"
                        .into(),
                    fix: Fix {
                        title: format!("Insert `{rename}`").into(),
                        edits: vec![Edit::insert(format!("{rename};\n"), insert_at)],
                    },
                }
            }
            SemaError::GeneratedColumnInsert {
                value: Some(value), ..
            }
            | SemaError::GeneratedColumnUpdate {
                value: Some(value), ..
            } => Suggestion {
                message: "use `default` to assign the generated value".into(),
                fix: Fix {
                    title: "Replace with `default`".into(),
                    edits: vec![Edit::replace(value, "default")],
                },
            },
            SemaError::DependentObjects {
                cascade: Some(cascade),
                ..
            } => cascade_suggestion(cascade, "use `cascade` to drop the dependent objects too"),
            SemaError::TypedTableAlter {
                cascade: Some(cascade),
                ..
            } => cascade_suggestion(cascade, "use `cascade` to alter the typed tables too"),
            SemaError::WindowOverride {
                clause, removal, ..
            } => Suggestion {
                message: format!("remove this {clause} clause").into(),
                fix: Fix {
                    title: format!("Remove the {clause} clause").into(),
                    edits: vec![Edit::delete(removal)],
                },
            },
            SemaError::WindowFrameCopy {
                name,
                over_range: Some(over_range),
            } => Suggestion {
                message: "omit the parentheses in this `over` clause".into(),
                fix: Fix {
                    title: "Remove the parentheses".into(),
                    edits: vec![Edit::replace(
                        over_range,
                        quote_ident(names.resolve(name)).into_owned(),
                    )],
                },
            },
            SemaError::InsertMoreTargetsThanExpressions {
                row_parens: Some(RowParens { open, close }),
                ..
            } => Suggestion {
                message: "remove the extra parentheses".into(),
                fix: Fix {
                    title: "Remove the extra parentheses".into(),
                    edits: vec![Edit::delete(open), Edit::delete(close)],
                },
            },
            SemaError::TransitionRowVariable { row_range } => Suggestion {
                message: "use `old table` or `new table` to name transition tables".into(),
                fix: Fix {
                    title: "Replace with `table`".into(),
                    edits: vec![Edit::replace(row_range, "table")],
                },
            },
            SemaError::WrongRelationKind {
                kind,
                drop:
                    Some(DropRelation {
                        keyword_range: Some(keyword_range),
                    }),
                ..
            }
            | SemaError::NotAnIndex {
                kind,
                drop:
                    DropRelation {
                        keyword_range: Some(keyword_range),
                    },
                ..
            } => Suggestion {
                message: drop_hint(kind).into(),
                fix: Fix {
                    title: format!("Replace with `{kind}`").into(),
                    edits: vec![Edit::replace(keyword_range, kind.label())],
                },
            },
            SemaError::MissingConflictTarget {
                key: Some(ConflictTargetKey { columns, insert_at }),
                ..
            } => {
                let mut target = String::from("(");
                for (i, column) in columns.iter().enumerate() {
                    if i > 0 {
                        target.push_str(", ");
                    }
                    target.push_str(&quote_ident(names.resolve(errors.names[column])));
                }
                target.push(')');
                Suggestion {
                    message: "specify the columns of a unique key".into(),
                    fix: Fix {
                        title: format!("Insert `{target}`").into(),
                        edits: vec![Edit::insert(format!(" {target}"), insert_at)],
                    },
                }
            }
            SemaError::EmptyArrayType { cast: Some(ty) } => {
                let suffix = if ty.array { "[]" } else { "" };
                let ty = format!("{}{suffix}", names.resolve(ty.name));
                Suggestion {
                    message: "cast the empty array to the column's type".into(),
                    fix: Fix {
                        title: format!("Cast to `{ty}`").into(),
                        edits: vec![Edit::insert(format!("::{ty}"), range.end())],
                    },
                }
            }
            SemaError::AssignmentTypeMismatch {
                column_ty,
                cast: Some(AssignmentCast { parens }),
                ..
            } => {
                let suffix = if column_ty.array { "[]" } else { "" };
                let ty = format!("{}{suffix}", names.resolve(column_ty.name));
                let mut edits = Vec::with_capacity(2);
                if parens {
                    edits.push(Edit::insert("(", range.start()));
                    edits.push(Edit::insert(format!(")::{ty}"), range.end()));
                } else {
                    edits.push(Edit::insert(format!("::{ty}"), range.end()));
                }
                Suggestion {
                    message: "cast the expression to the column's type".into(),
                    fix: Fix {
                        title: format!("Cast to `{ty}`").into(),
                        edits,
                    },
                }
            }
            SemaError::AlterColumnTypeWithoutUsing {
                column,
                ty,
                insert_at: Some(insert_at),
            } => {
                let suffix = if ty.array { "[]" } else { "" };
                let using = format!(
                    "using {}::{}{suffix}",
                    quote_ident(names.resolve(column)),
                    names.resolve(ty.name)
                );
                Suggestion {
                    message: "convert the existing values with an explicit cast".into(),
                    fix: Fix {
                        title: format!("Insert `{using}`").into(),
                        edits: vec![Edit::insert(format!(" {using}"), insert_at)],
                    },
                }
            }
            SemaError::OrdinalityColumnDefList {
                fix: Some(OrdinalityColumnDefListFix { call_range, alias }),
            } => {
                let suffix = match alias {
                    Some(alias) => {
                        format!(") with ordinality as {}", quote_ident(names.resolve(alias)))
                    }
                    None => ") with ordinality".to_owned(),
                };
                Suggestion {
                    message: "put the column definition list inside `rows from`".into(),
                    fix: Fix {
                        title: "Move the column definition list inside `rows from`".into(),
                        edits: vec![
                            Edit::insert("rows from (", call_range.start()),
                            Edit::replace(TextRange::new(call_range.end(), range.start()), " as "),
                            Edit::insert(suffix, range.end()),
                        ],
                    },
                }
            }
            SemaError::DoSelectWithoutReturning { returning_at } => Suggestion {
                message: "add a `returning` clause to return the conflicting rows".into(),
                fix: Fix {
                    title: "Insert `returning *`".into(),
                    edits: vec![Edit::insert(" returning *", returning_at)],
                },
            },
            SemaError::OutParamResultType {
                returns: Some(returns),
                ..
            } => Suggestion {
                message: "the `out` parameters already determine the result type".into(),
                fix: Fix {
                    title: "Remove the `returns` clause".into(),
                    edits: vec![Edit::delete(returns)],
                },
            },
            SemaError::WindowWithoutOver {
                over_at: Some(over_at),
                ..
            } => Suggestion {
                message: "add an empty `over` clause to compute it over all rows".into(),
                fix: Fix {
                    title: "Insert `over ()`".into(),
                    edits: vec![Edit::insert(" over ()", over_at)],
                },
            },
            SemaError::MissingWithinGroup {
                within_at: Some(within_at),
                ..
            } => Suggestion {
                message: "move the aggregated arguments into `within group (order by ...)`".into(),
                fix: Fix {
                    title: "Move into `within group (order by ...)`".into(),
                    edits: vec![Edit::replace(within_at, ") within group (order by ")],
                },
            },
            SemaError::ParameterlessAggregate { star_at, .. } => Suggestion {
                message: "use `*` to call an aggregate with no arguments".into(),
                fix: Fix {
                    title: "Insert `*`".into(),
                    edits: vec![Edit::insert("*", star_at)],
                },
            },
            SemaError::QualifiedSetTarget { column, .. } => Suggestion {
                message: "`set` target columns cannot be qualified with the relation name".into(),
                fix: Fix {
                    title: format!("Remove `{}.`", quote_ident(names.resolve(column))).into(),
                    edits: vec![Edit::delete(range)],
                },
            },
            SemaError::UnlabeledVariadic {
                insert_at: Some(insert_at),
                ..
            } => Suggestion {
                message: "pass an array labeled `variadic` as the last argument".into(),
                fix: Fix {
                    title: "Insert `variadic`".into(),
                    edits: vec![Edit::insert("variadic ", insert_at)],
                },
            },
            SemaError::UnresolvedRoutine {
                name,
                outside_search_path:
                    Some(OutsideSearchPath {
                        schema,
                        qualify_at: Some(qualify_at),
                        ..
                    }),
                ..
            } => {
                let schema = names.resolve(schema);
                let quoted = quote_ident(schema);
                Suggestion {
                    message: format!("qualify the call with schema `{schema}`").into(),
                    fix: Fix {
                        title: format!(
                            "Qualify as `{quoted}.{}`",
                            quote_ident(names.resolve(name))
                        )
                        .into(),
                        edits: vec![Edit::insert(format!("{quoted}."), qualify_at)],
                    },
                }
            }
            SemaError::UnresolvedRoutine {
                kind,
                similar: Some(similar),
                misplaced_order_by: false,
                ..
            } => {
                let message = match kind {
                    RoutineKind::Function | RoutineKind::Routine => {
                        "a function with a similar name exists"
                    }
                    RoutineKind::Aggregate => "an aggregate with a similar name exists",
                    RoutineKind::Procedure => "a procedure with a similar name exists",
                };
                replace_suggestion(
                    message,
                    range,
                    quote_ident(names.resolve(similar)).into_owned(),
                )
            }
            SemaError::NotLateral {
                table,
                column,
                lateral_at,
            } => {
                let table = names.resolve(table);
                let message = match column {
                    Some(column) => format!(
                        "to reference column `{}` of table `{table}`, mark the subquery as `lateral`",
                        names.resolve(column)
                    ),
                    None => {
                        format!("to reference table `{table}`, mark the subquery as `lateral`")
                    }
                };
                Suggestion {
                    message: message.into(),
                    fix: Fix {
                        title: "Add `lateral`".into(),
                        edits: vec![Edit::insert("lateral ", lateral_at)],
                    },
                }
            }
            SemaError::UnresolvedOperator {
                replacement: Some(replacement),
                ..
            } => replace_suggestion(replacement.message(), range, replacement.text().into()),
            SemaError::TruncateOnlyPartitioned {
                only_range,
                r_paren_range,
                ..
            } => {
                let mut edits = Vec::with_capacity(2);
                edits.push(Edit::delete(only_range));
                if let Some(r_paren_range) = r_paren_range {
                    edits.push(Edit::delete(r_paren_range));
                }
                Suggestion {
                    message: "remove `only` to also truncate the partitions".into(),
                    fix: Fix {
                        title: "Remove `only`".into(),
                        edits,
                    },
                }
            }
            SemaError::TruncateReferenced {
                referencing,
                cascade,
                ..
            } => {
                let (title, edit) = match cascade {
                    TruncateCascade::Insert(at) => ("Add `cascade`", Edit::insert(" cascade", at)),
                    TruncateCascade::ReplaceRestrict(range) => {
                        ("Replace with `cascade`", Edit::replace(range, "cascade"))
                    }
                };
                Suggestion {
                    message: format!(
                        "truncate `{}` at the same time, or use `cascade`",
                        names.resolve(referencing)
                    )
                    .into(),
                    fix: Fix {
                        title: title.into(),
                        edits: vec![edit],
                    },
                }
            }
            SemaError::FutureCte { name, recursive_at } => Suggestion {
                message: format!(
                    "to reference `{}`, mark the `with` clause as `recursive`",
                    names.resolve(name)
                )
                .into(),
                fix: Fix {
                    title: "Add `recursive`".into(),
                    edits: vec![Edit::insert(" recursive", recursive_at)],
                },
            },
            _ => return None,
        };
        Some(suggestion)
    }

    pub(crate) fn help(&self, errors: &Errors) -> Option<&'static str> {
        match *self {
            SemaError::ExclusionOperatorNotCommutative { .. } => {
                Some("exclusion constraints require commutative operators")
            }
            SemaError::IncompatibleNotValidConstraint { .. } => Some(
                "validate the existing constraint with `alter table ... validate constraint` first",
            ),
            SemaError::CannotValidateConstraint { .. } => {
                Some("only foreign key, check, and not-null constraints can be validated")
            }
            SemaError::ReservedSchemaName { .. } => {
                Some("schema names starting with `pg_` are reserved for system schemas")
            }
            SemaError::CopyRelativePath => {
                Some("use an absolute path, or `stdout` to write through the client")
            }
            SemaError::InvalidRangeBoundFlags => Some("use one of `[]`, `[)`, `(]`, or `()`"),
            SemaError::InvalidConnectionLimit { .. } => Some("use -1 for no limit"),
            SemaError::ReservedRoleName { .. } => {
                Some("role names starting with `pg_` are reserved for system roles")
            }
            SemaError::UnnamedXmlValue { .. } => Some("name the value with `as`"),
            SemaError::PartitionedDefaultTablespace => Some("remove the `tablespace` clause"),
            SemaError::TemporaryRelationSchema => Some("remove the schema qualifier"),
            SemaError::NoClusteredIndex { .. } => Some("specify an index with `using`"),
            SemaError::PolymorphicUnknownInput => Some("cast the literal to a concrete type"),
            SemaError::ImplicitCollationConflict { .. }
            | SemaError::IndeterminateColumnCollation { .. }
            | SemaError::IndeterminateExpressionCollation { .. } => {
                Some("use `collate` to choose a collation explicitly")
            }
            SemaError::NotOrderingOperator { .. } => {
                Some("ordering operators must be the `<` or `>` member of a btree operator family")
            }
            SemaError::UnchangeableRelation {
                kind: UnchangeableRelation::Sequence,
                ..
            } => Some("use `nextval`, `setval`, or `alter sequence` instead"),
            SemaError::UnchangeableRelation {
                kind: UnchangeableRelation::MaterializedView,
                ..
            } => Some("use `refresh materialized view` to update its contents"),
            SemaError::ShellType { .. } => {
                Some("finish defining the type with `create type ... (input = ..., output = ...)`")
            }
            SemaError::ShellArrayType { .. } => {
                Some("the array type is only created once the shell type is fully defined")
            }
            SemaError::MutableGenerationExpression { .. } => {
                Some("generation expressions can only call immutable functions")
            }
            SemaError::MutableIndexExpression { .. } => {
                Some("index expressions can only call immutable functions")
            }
            SemaError::MutableIndexPredicate { .. } => {
                Some("index predicates can only call immutable functions")
            }
            SemaError::MutablePartitionKey { .. } => {
                Some("partition key expressions can only call immutable functions")
            }
            SemaError::DefaultCannotBeCast { .. } => {
                Some("drop the default first with `alter column ... drop default`")
            }
            SemaError::TypedTableColumnChange { .. } => {
                Some("typed tables take their columns from their type; alter the type instead")
            }
            SemaError::DropExpressionOnly { .. } => {
                Some("remove `only` to drop the expression from the child tables too")
            }
            SemaError::DropExpressionInherited { .. } => {
                Some("drop the expression from the parent table instead")
            }
            SemaError::UnsupportedColumnStorage { .. } => {
                Some("only `plain` storage is supported for this type")
            }
            SemaError::StatementTriggerWhenColumns => {
                Some("use `for each row` to reference `old` or `new`")
            }
            SemaError::NullRangeBound => {
                Some("use `minvalue` or `maxvalue` for an unbounded range")
            }
            SemaError::SearchOperatorNotBoolean { .. } => {
                Some("use `for order by` for ordering operators")
            }
            SemaError::OnlyParentChange { .. } => Some("remove `only`"),
            SemaError::DropInheritedConstraint { .. } => {
                Some("drop the constraint from the parent table instead")
            }
            SemaError::InheritedColumnChange { .. } => {
                Some("change the column on the parent table instead")
            }
            SemaError::VirtualColumnType { .. } => Some("make the column `stored`"),
            SemaError::VirtualColumnUserFunction { .. } => Some("make the column `stored`"),
            SemaError::IndexOnVirtualColumn { .. } => {
                Some("make the column `stored`, or index its generation expression")
            }
            SemaError::CopyGeneratedColumn { .. } => Some("remove the column from the column list"),
            SemaError::RefreshConcurrentlyUnpopulated { .. } => {
                Some("refresh it without `concurrently` first")
            }
            SemaError::NoScrollBackward { .. } => Some("declare the cursor with `scroll`"),
            SemaError::UntrustedLanguagePrivilege { .. } => {
                Some("only superusers can use untrusted languages")
            }
            SemaError::RoleOwnsObjects { .. } => Some("use `reassign owned` or `drop owned` first"),
            SemaError::JsonTableFormatType { .. } => {
                Some("`format json` columns must be a string, `json`, `jsonb`, or `bytea` type")
            }
            SemaError::JsonInputType {
                problem: JsonInputProblem::Encoding,
                ..
            } => Some("`encoding` is only allowed for `bytea` input"),
            SemaError::VectorIndexDimensions {
                dimensions: None, ..
            } => Some("declare the column as `vector(n)`"),
            SemaError::OfTypeRowType { .. } => {
                Some("use `create type ... as (...)` to create a standalone composite type")
            }
            SemaError::PartitionedPersistence { table: Some(_) } => {
                Some("change the partitions instead")
            }
            SemaError::RowTypeDrop { .. } => Some("drop the relation instead"),
            SemaError::BeforeTriggerWhenGenerated { .. } => {
                Some("generated columns are computed after `before` triggers run")
            }
            SemaError::TriggerRelationKind {
                reason: TriggerRelationReason::RowBeforeAfter,
                ..
            } => Some("use an `instead of` trigger or a statement-level trigger"),
            SemaError::TriggerRelationKind {
                reason: TriggerRelationReason::RowTransitionTables,
                ..
            } => Some("use `for each statement`"),
            SemaError::SelectRuleOnTable { .. } => Some("use a view instead"),
            SemaError::ViewNotWritable { .. } => {
                Some("add an `instead of` trigger or an unconditional `do instead` rule")
            }
            SemaError::OnlyPartitionedIdentity { .. } => Some("remove `only`"),
            SemaError::PartitionIdentityChange { .. } => {
                Some("change the identity column on the partitioned table instead")
            }
            SemaError::IdentityNullableColumn { .. } => {
                Some("add `set not null` to the column first")
            }
            SemaError::AlreadyPartition { .. } => Some("detach it from its current parent first"),
            SemaError::ListPartitionMultipleColumns => {
                Some("use `range` or `hash` partitioning for multiple columns")
            }
            SemaError::DropColumnOnlyPartitioned { .. }
            | SemaError::OnlyForeignKeyOnPartitioned { .. } => Some("remove `only`"),
            SemaError::AddColumnToPartition { .. } => {
                Some("add the column to the partitioned table instead")
            }
            SemaError::HashModulusNotFactor { .. } => {
                Some("each modulus must be a factor of the next larger modulus")
            }
            SemaError::PartitionBoundStrategyMismatch { strategy } => Some(match strategy {
                ast::PartitionStrategyKind::List => "use `for values in (...)`",
                ast::PartitionStrategyKind::Range => "use `for values from (...) to (...)`",
                ast::PartitionStrategyKind::Hash => {
                    "use `for values with (modulus ..., remainder ...)`"
                }
            }),
            SemaError::InvalidEscapeString => {
                Some("the escape string must be empty or a single character")
            }
            SemaError::QualifiedLockTarget { .. } => {
                Some("use the table name or alias without a qualifier")
            }
            SemaError::AmbiguousTableReference { .. } => Some("give the tables distinct aliases"),
            SemaError::CteWithoutReturning { .. } => {
                Some("add a `returning` clause to the `with` query")
            }
            SemaError::NestedDataModifyingCte => {
                Some("move this `with` query to the outermost statement")
            }
            SemaError::UnreachableMergeClause => Some(
                "move this clause before the unconditional clause or add a condition to that clause",
            ),
            SemaError::MultiColumnSetSource => Some("write the value as `row(...)`"),
            SemaError::IdentityColumnType { .. } => Some("use `smallint`, `integer`, or `bigint`"),
            SemaError::DuplicateOutputColumn { .. } => {
                Some("give each output column a distinct name")
            }
            SemaError::StatisticsTargetTooLow { .. } => {
                Some("use a value of at least -1, where -1 means the default target")
            }
            SemaError::UnknownCompressionMethod { .. } => {
                Some("valid compression methods are `pglz`, `lz4`, and `default`")
            }
            SemaError::SetActionColumnNotInKey { .. } => {
                Some("only columns of the foreign key can be set by a referential action")
            }
            SemaError::RepackColumnsWithoutAnalyze => {
                Some("add `analyze` to the options, like `repack (analyze) t (a)`")
            }
            SemaError::UnknownCheckpointOption { .. } => {
                Some("valid options are `flush_unlogged` and `mode`")
            }
            SemaError::InvalidCheckpointMode { .. } => Some("use `fast` or `spread`"),
            SemaError::CurrvalBeforeNextval { .. } => Some("call `nextval` on the sequence first"),
            SemaError::CursorNotPositioned { .. } => Some("`fetch` a row from the cursor first"),
            SemaError::NoCreationSchema => {
                Some("set `search_path` or qualify the name with a schema")
            }
            SemaError::UncommittedEnumValue { .. } => {
                Some("commit the transaction that adds the value first")
            }
            SemaError::ResetTransactionParameter { .. } => {
                Some("set it with `set transaction` instead")
            }
            SemaError::InvalidBuiltinLocale { .. } => {
                Some("use `C`, `C.UTF-8`, or `PG_UNICODE_FAST`")
            }
            SemaError::RequiredExtensionMissing { .. } => {
                Some("install it first, or add `cascade` to install it too")
            }
            SemaError::ForeignTableWithoutHandler { .. } => {
                Some("add one with `alter foreign data wrapper ... handler`")
            }
            SemaError::DependentPrivileges { .. } => {
                Some("use `cascade` to revoke the dependent privileges too")
            }
            SemaError::CastDependents { .. } => {
                Some("use `cascade` to drop the dependent objects too")
            }
            SemaError::DropAttributeWithDependents { .. } => {
                Some("use `drop attribute ... cascade` to drop the dependent objects too")
            }
            SemaError::ExtensionMemberDrop { .. } => Some("drop the extension instead"),
            SemaError::PolicyRecursion { .. } => {
                Some("read the data through a `security definer` function instead")
            }
            SemaError::RuleNewMultipleAssignment { .. } => Some("assign the column separately"),
            SemaError::RuleWithNameConflict { .. } => Some("rename the `with` query"),
            SemaError::RuleReturningUnsupported { .. } => {
                Some("add a `returning` clause to the `do instead` rule")
            }
            SemaError::RecursiveView { .. } => {
                Some("use `with recursive` or `create recursive view` for a recursive query")
            }
            SemaError::UnpopulatedMaterializedView { .. } => {
                Some("run `refresh materialized view` first")
            }
            SemaError::StoredSharedObjectConstant { ty } => match ty {
                SharedObjectType::Role => Some("cast a `text` value to `regrole` instead"),
                SharedObjectType::Database => Some("cast a `text` value to `regdatabase` instead"),
            },
            SemaError::MergeViewPartialTriggers { .. } => {
                Some("add `instead of` triggers for every action, or for none")
            }
            SemaError::ResetOptionValue => Some("remove the value"),
            SemaError::DropExpressionVirtual { .. } => {
                Some("use `set expression` to change it, or drop the column")
            }
            SemaError::WindowWithoutOver { over_at: None, .. } => {
                Some("use function-call notation with an `over` clause")
            }
            SemaError::NonIntegerConstant { .. } => {
                Some("refer to an output column by its name or integer position")
            }
            SemaError::AnonRecordLiteral => Some("cast the literal to the composite type"),
            SemaError::UndeterminedPolymorphicType { .. } => {
                Some("add an explicit type cast to the argument")
            }
            SemaError::UndeterminedParamType { .. } => {
                Some("declare the parameter's type in the `prepare` statement")
            }
            SemaError::PolymorphicDefaultTypeMismatch { .. } => {
                Some("pass the parameter explicitly, or cast the arguments to the default's type")
            }
            SemaError::NoDefaultOperatorClass { .. } => Some("specify an operator class"),
            SemaError::InvalidLiteralSyntax {
                error: InputErrorKind::TooManyCommas,
            } => Some(r#"quote a bound that contains a comma, like `["a,b",c)`"#),
            SemaError::InvalidLiteralSyntax {
                error:
                    InputErrorKind::ArrayDimensionMissing
                    | InputErrorKind::ArrayDimensionMissingValue
                    | InputErrorKind::ArrayDimensionMissingRBracket,
            } => Some("write array dimensions like `[1:3]`, without spaces"),
            SemaError::InvalidLiteralSyntax {
                error: InputErrorKind::ArrayUnexpectedDelimiter,
            } => Some(r#"write `NULL` for a null element, or `""` for an empty string"#),
            SemaError::InvalidLiteralSyntax {
                error: InputErrorKind::ArrayIncorrectlyQuoted,
            } => Some("quote the whole element, or none of it"),
            SemaError::InvalidByteaEscape => Some(
                r"write `\\` for a backslash, or `\` followed by three octal digits for a byte",
            ),
            SemaError::IndexRequiredBy {
                owner: IndexOwner::Constraint { .. },
                ..
            } => Some("drop the constraint instead"),
            SemaError::IndexRequiredBy {
                owner: IndexOwner::Index(_),
                ..
            } => Some("drop the partitioned index instead"),
            SemaError::TriggerRequiredBy { .. } => {
                Some("drop the trigger on the partitioned table instead")
            }
            SemaError::AttachTransitionTrigger { .. } => {
                Some("drop the trigger or remove its `referencing` clause")
            }
            SemaError::EmptyArrayType { cast: None } => Some("add a cast, like `array[]::int[]`"),
            SemaError::UndeterminedRowType { .. } => {
                Some("call it in `from` with a column definition list, like `as t(a int)`")
            }
            SemaError::UnqualifiedColumnName => {
                Some("include the table name, like `comment on column t.a is '...'`")
            }
            SemaError::FullJoinCondition => Some(
                "join on an `=` between the two sides that can be hashed or merged, like `on t.a = u.a`",
            ),
            SemaError::RowComparisonInterpretation { .. } => Some(
                "rows with more than one column can only be compared with btree operators like `=` or `<`",
            ),
            SemaError::SetReturningFunctionIn {
                construct:
                    SetReturningConstruct::Aggregate
                    | SetReturningConstruct::Window
                    | SetReturningConstruct::Case
                    | SetReturningConstruct::Coalesce
                    | SetReturningConstruct::And
                    | SetReturningConstruct::Or
                    | SetReturningConstruct::In
                    | SetReturningConstruct::RowComparison
                    | SetReturningConstruct::Xml(_),
            } => Some("move the set-returning function into a `lateral` `from` item"),
            SemaError::TriggerFunctionArgs {
                kind: TriggerFunctionKind::Trigger,
            } => Some("use `tg_nargs` and `tg_argv` to access the trigger's arguments"),
            SemaError::MissingReturnType => Some("add a `returns` clause, like `returns int`"),
            SemaError::MissingReplicaIdentity { .. } => {
                Some("add a primary key, or set one with `alter table ... replica identity`")
            }
            SemaError::PartitionedPublicationOption { .. } => {
                Some("set `publish_via_partition_root = true` on the publication")
            }
            SemaError::SetAllTablesOnNonEmptyPublication { .. } => {
                Some("drop its tables and schemas first")
            }
            SemaError::MissingLanguage { .. } => {
                Some("add a `language` clause, like `language sql`")
            }
            SemaError::InlineBodyLanguage => {
                Some("use `language sql`, or write the body as a string with `as`")
            }
            SemaError::DoLanguage { .. } => {
                Some("use a language with an inline handler, like `plpgsql`")
            }
            SemaError::WholeRowConflictTarget => Some("list the columns of a unique index instead"),
            SemaError::WholeRowGeneratedColumn => Some("reference the individual columns instead"),
            SemaError::UsingIndexInCreateTable => {
                Some("add the constraint with `alter table` after creating the table")
            }
            SemaError::CompoundOrderByExpr => {
                Some("order by an output column name or position instead")
            }
            SemaError::OperatorMissingRightArg { postfix: true, .. } => {
                Some("postfix operators are not supported")
            }
            SemaError::MissingConflictTarget { key: None, .. } => {
                Some("specify a conflict target, like `on conflict (column_name)`")
            }
            SemaError::MissingShellType => Some(
                "create the type as a shell type, then create its canonicalization function, then do a full `create type`",
            ),
            SemaError::WrongRelationKind {
                kind,
                drop:
                    Some(DropRelation {
                        keyword_range: None,
                    }),
                ..
            }
            | SemaError::NotAnIndex {
                kind,
                drop: DropRelation {
                    keyword_range: None,
                },
                ..
            } => Some(drop_hint(kind)),
            SemaError::CannotCopy {
                copy_from, kind, ..
            } => copy_target(copy_from, kind).1,
            SemaError::DropColumnWithDependents { .. } => {
                Some("use `drop column ... cascade` to drop the dependent objects too")
            }
            SemaError::AlterColumnTypeWithoutUsing {
                insert_at: None, ..
            } => Some("add a `using` clause that converts the existing values"),
            SemaError::RecursiveCteTypeMismatch { .. } => {
                Some("cast the output of the non-recursive term to the overall type")
            }
            SemaError::GeneratedColumnInsert { identity: true, .. } => {
                Some("use `overriding system value` to insert an explicit value")
            }
            SemaError::IdentityColumnDefault {
                change: DefaultChange::Drop,
                ..
            } => Some("use `drop identity` instead"),
            SemaError::GeneratedColumnDefault {
                change: DefaultChange::Set,
                ..
            } => Some("use `set expression` instead"),
            SemaError::GeneratedColumnDefault {
                change: DefaultChange::Drop,
                kind: GeneratedKind::Stored,
                ..
            } => Some("use `drop expression` instead"),
            SemaError::JsonSerializeReturningType { .. } => Some("return a string type or `bytea`"),
            SemaError::JsonSerializeInputType { .. } => Some("convert it with `to_json` first"),
            SemaError::JsonObjectKeyType { .. } => Some("cast the key to `text`"),
            SemaError::JsonExistsColumnType { .. } => {
                Some("use `bool`, `int4`, or a string type, or add `unknown on error`")
            }
            SemaError::JsonEncodingNonBytea { .. } => Some("return `bytea` or remove the encoding"),
            SemaError::UnsupportedJsonEncoding => Some("only `utf8` is supported"),
            SemaError::IndexColumnStatistics { .. } => {
                Some("alter statistics on the table column instead")
            }
            SemaError::TypedTableAlter { cascade: None, .. } => {
                Some("use `alter ... cascade` to alter the typed tables too")
            }
            SemaError::MissingWithinGroup {
                within_at: None, ..
            } => Some("move the aggregated arguments into `within group (order by ...)`"),
            SemaError::RefreshConcurrentlyWithoutUniqueIndex { .. } => {
                Some("add a unique index without a `where` clause")
            }
            SemaError::UnresolvedRoutine {
                misplaced_order_by: true,
                ..
            } => Some("move `order by` after all regular arguments of the aggregate"),
            SemaError::UnresolvedRoutine {
                similar: Some(_), ..
            }
            | SemaError::UnresolvedRoutine {
                outside_search_path: Some(_),
                ..
            } => None,
            SemaError::UnresolvedRoutine {
                unknown_names: true,
                ..
            } => None,
            SemaError::UnresolvedRoutine {
                lookup: LookupKind::Call,
                similar: None,
                misplaced_order_by: false,
                candidates: Some(ErrorCandidates { shown, .. }),
                ..
            } if shown.iter().any(|candidate| {
                !matches!(
                    errors.candidates[candidate].reason,
                    Some(CandidateReason::ArgCount { .. })
                )
            }) =>
            {
                Some("consider adding explicit type casts")
            }
            SemaError::UnlabeledVariadic {
                insert_at: None, ..
            } => Some("pass an array labeled `variadic` as the last argument"),
            SemaError::ProcedureCalledAsFunction {
                select_range: None, ..
            } => Some("use `call` to call a procedure"),
            SemaError::FunctionCalledAsProcedure {
                call_range: None, ..
            } => Some("use `select` to call a function"),
            SemaError::AggregateDroppedAsFunction {
                function_range: None,
                ..
            } => Some("use `drop aggregate` to drop an aggregate"),
            SemaError::TableRowTypeAlteredAsType {
                kind,
                type_range: None,
                ..
            } => Some(alter_relation_hint(kind)),
            SemaError::CompositeTypeAlteredAsTable {
                table_range: None, ..
            } => Some("use `alter type` instead"),
            SemaError::ReplaceFunctionReturnType { .. }
            | SemaError::ReplaceFunctionRowType { .. }
            | SemaError::ReplaceFunctionParamName { .. }
            | SemaError::ReplaceFunctionRemovesDefaults { .. }
            | SemaError::ReplaceFunctionDefaultType { .. } => {
                Some("drop the existing function first, then create it again")
            }
            SemaError::ReadOnlyFunctionWrite { .. } => Some("mark the function `volatile`"),
            SemaError::ReplaceProcedureOutputParams { .. } => {
                Some("drop the existing procedure first, then create it again")
            }
            SemaError::ViewColumnRenamed { rename: None, .. } => {
                Some("rename the view column with `alter view ... rename column` first")
            }
            SemaError::UnnestColumnDefList => Some("use one `unnest` per array inside `rows from`"),
            SemaError::RowsFromColumnDefList => {
                Some("put a separate column definition list for each function inside `rows from`")
            }
            SemaError::OrdinalityColumnDefList { fix: None } => {
                Some("put the column definition list inside `rows from`")
            }
            SemaError::DuplicateJsonKey { .. } => {
                Some("remove the duplicate key or drop `with unique keys`")
            }
            SemaError::StrictTransitionWithoutInitcond { .. } => Some("add an `initcond`"),
            SemaError::UnresolvedOperator {
                lookup: LookupKind::Call,
                castable: true,
                replacement: None,
                ..
            } => Some("consider adding explicit type casts"),
            _ => None,
        }
    }

    fn unknown_names_note(&self) -> Option<&'static str> {
        let SemaError::UnresolvedRoutine {
            kind,
            unknown_names: true,
            similar: None,
            outside_search_path: None,
            ..
        } = *self
        else {
            return None;
        };
        Some(match kind {
            RoutineKind::Procedure => {
                "no procedure with that name accepts the given argument names"
            }
            RoutineKind::Function | RoutineKind::Aggregate | RoutineKind::Routine => {
                "no function with that name accepts the given argument names"
            }
        })
    }

    fn static_message(&self) -> Option<&'static str> {
        match *self {
            SemaError::RepackColumnsWithoutAnalyze => {
                Some("a column list requires the `analyze` option")
            }
            SemaError::NoCreationSchema => Some("no schema has been selected to create in"),
            SemaError::PrepareTemporaryObjects => {
                Some("cannot prepare a transaction that has used temporary objects")
            }
            SemaError::MissingCollationLocale => {
                Some("collations using the `builtin` provider require a `locale`")
            }
            SemaError::MissingTextSearchTemplate => {
                Some("text search dictionary is missing a `template`")
            }
            SemaError::CannotChangeDatabase => Some("cannot change the current database"),
            SemaError::MissingReturnType => Some("function is missing a return type"),
            SemaError::PublicationDropColumnList => {
                Some("cannot specify a column list when dropping a table from a publication")
            }
            SemaError::PublicationDropWhere => {
                Some("cannot specify a `where` clause when dropping a table from a publication")
            }
            SemaError::TextSearchParserAndCopy => Some("cannot specify both `parser` and `copy`"),
            SemaError::InlineBodyLanguage => {
                Some("inline SQL bodies are only valid for `language sql`")
            }
            SemaError::TriggerFunctionArgs {
                kind: TriggerFunctionKind::Trigger,
            } => Some("trigger functions cannot have declared arguments"),
            SemaError::TriggerFunctionArgs {
                kind: TriggerFunctionKind::EventTrigger,
            } => Some("event trigger functions cannot have declared arguments"),
            SemaError::PositionalAfterNamed => {
                Some("positional argument cannot follow named argument")
            }
            SemaError::NoConflictArbiter { .. } => {
                Some("no unique or exclusion constraint matches the `on conflict` target")
            }
            SemaError::DeferrableConflictArbiter => {
                Some("deferrable constraints cannot be used as conflict targets")
            }
            SemaError::DoSelectWithoutReturning { .. } => {
                Some("`on conflict do select` requires a `returning` clause")
            }
            SemaError::ConflictConstraintWithoutIndex => {
                Some("constraint in `on conflict` clause has no associated index")
            }
            SemaError::ConflictWithRules { .. } => Some(
                "`insert` with `on conflict` cannot be used on a table with `insert` or `update` rules",
            ),
            SemaError::WholeRowConflictTarget => {
                Some("whole-row conflict targets are not supported")
            }
            SemaError::ConflictOnSystemCatalog => {
                Some("`on conflict` is not supported for system catalog tables")
            }
            SemaError::RenameSelectRule => Some("cannot rename an `on select` rule"),
            SemaError::NestedAggregate => Some("aggregates cannot be nested"),
            SemaError::AggregateContainsWindow => {
                Some("aggregates cannot contain window functions")
            }
            SemaError::NestedWindow => Some("window functions cannot be nested"),
            SemaError::MissingShellType => Some("a `canonical` function requires a shell type"),
            SemaError::WindowAggregateOrderBy => {
                Some("aggregate `order by` is not supported for window functions")
            }
            SemaError::WindowDistinct => Some("`distinct` is not supported for window functions"),
            SemaError::AggregateNamedArg => Some("aggregates cannot use named arguments"),
            SemaError::AnonRecordLiteral => {
                Some("cannot use an untyped literal as an anonymous `record`")
            }
            SemaError::MisplacedMergeAction => {
                Some("`merge_action` is only allowed in the `returning` list of a `merge`")
            }
            SemaError::UnnestColumnDefList => {
                Some("`unnest` with multiple arguments cannot have a column definition list")
            }
            SemaError::MissingColumnDefList => {
                Some("a column definition list is required for functions returning `record`")
            }
            SemaError::UnexpectedColumnDefList { reason } => Some(reason.message()),
            SemaError::RowsFromColumnDefList => {
                Some("`rows from` with multiple functions cannot have a column definition list")
            }
            SemaError::OrdinalityColumnDefList { .. } => {
                Some("`with ordinality` cannot be used with a column definition list")
            }
            SemaError::DuplicateColumnDefList => {
                Some("multiple column definition lists are not allowed for the same function")
            }
            SemaError::TransitionRowVariable { .. } => {
                Some("row variable naming in the `referencing` clause is not supported")
            }
            SemaError::SetofOperatorArg => Some("`setof` is not allowed for operator arguments"),
            _ => None,
        }
    }

    pub(crate) fn notes(&self, names: &Interner, errors: &Errors) -> Vec<Cow<'static, str>> {
        let message = ErrorMessage {
            error: self,
            names,
            errors,
        };
        let note = match *self {
            SemaError::PolymorphicBodyResult {
                expected, found, ..
            }
            | SemaError::CombineFunctionReturnType {
                expected, found, ..
            } => Cow::Owned(format!(
                "expected `{}`, found `{}`",
                message.ty(expected),
                message.ty(found)
            )),
            SemaError::DefaultOperatorClassConflict { existing, .. } => Cow::Owned(format!(
                "`{}` is already the default",
                names.resolve(existing)
            )),
            SemaError::SqlFunctionResult { expected } => {
                Cow::Owned(format!("expected `{}`", message.ty(expected)))
            }
            SemaError::SqlBodyMissingColumn { function, .. }
            | SemaError::PolymorphicBodyOperator { function, .. } => Cow::Owned(format!(
                "the body of function `{}` refers to it",
                names.resolve(function)
            )),
            SemaError::DependentPrivileges { role, grantee } => Cow::Owned(format!(
                "`{}` granted the privilege to `{}`",
                names.resolve(role),
                names.resolve(grantee)
            )),
            SemaError::DropAttributeWithDependents {
                attribute,
                dependent,
                ..
            } => Cow::Owned(format!(
                "{} `{}` depends on attribute `{}`",
                dependent.kind,
                names.resolve(dependent.name),
                names.resolve(attribute)
            )),
            SemaError::ArrayTypeDrop { element } => Cow::Owned(format!(
                "it is dropped together with type `{}`",
                names.resolve(element)
            )),
            SemaError::PublicationViaRootRequired { table, option, .. } => Cow::Owned(format!(
                "it has {} for partitioned table `{}`",
                option.label(),
                names.resolve(table)
            )),
            SemaError::TypeInUse {
                domain_container: true,
                ..
            } => Cow::Borrowed("values of the domain stored inside another type cannot be checked"),
            SemaError::ArrayTypePrivileges { element } => Cow::Owned(format!(
                "set the privileges of type `{}` instead",
                names.resolve(element)
            )),
            SemaError::ArrayTypeAlter { element } => Cow::Owned(format!(
                "altering type `{}` alters its array type too",
                names.resolve(element)
            )),
            SemaError::PolicyRecursion { .. } => {
                Cow::Borrowed("reading the table applies its policies again")
            }
            SemaError::RuleNewMultipleAssignment { .. } => Cow::Borrowed(
                "`new` in `on update` rules cannot reference columns assigned from a multi-column subquery",
            ),
            SemaError::RuleInWithDml { kind, .. } => Cow::Owned(format!(
                "{} are not supported for data-modifying statements in `with`",
                kind.label()
            )),
            SemaError::RuleReturningCount { expected, found } => Cow::Owned(format!(
                "the relation has {expected} column{}, but `returning` lists {found}",
                if expected == 1 { "" } else { "s" }
            )),
            SemaError::RuleReturningType {
                expected, found, ..
            } => Cow::Owned(format!(
                "expected `{}`, found `{}`",
                message.ty(expected),
                message.ty(found)
            )),
            SemaError::StoredSharedObjectConstant { ty } => Cow::Borrowed(match ty {
                SharedObjectType::Role => {
                    "roles are shared between databases, so stored expressions cannot depend on them"
                }
                SharedObjectType::Database => {
                    "databases are shared across the cluster, so stored expressions cannot depend on them"
                }
            }),
            SemaError::CopyQueryRule { .. } => {
                Cow::Borrowed("`do also` rules are not supported for `copy`")
            }
            SemaError::CopyWhereGeneratedColumn { .. } => Cow::Borrowed(
                "generated columns are not computed yet when `copy from` filters rows",
            ),
            SemaError::PartitionedReturningSystemColumn { .. } => Cow::Borrowed(
                "inserts into a partitioned table can only return the system columns `ctid` and `tableoid`",
            ),
            SemaError::MergeViewPartialTriggers { .. } => Cow::Borrowed(
                "the view has `instead of` triggers for some of the `merge` actions but not all",
            ),
            SemaError::ViewBaseColumnAssignedTwice { first, second, .. } => Cow::Owned(format!(
                "view columns `{}` and `{}` both refer to it",
                names.resolve(first),
                names.resolve(second)
            )),
            SemaError::AmbiguousReference {
                name,
                candidates: Some(AmbiguousCandidates::Columns(sources)),
                ..
            } => {
                let column = names.resolve(name);
                return sources
                    .iter()
                    .enumerate()
                    .map(|(i, source)| {
                        let also = if i == 0 { "" } else { "also " };
                        Cow::Owned(format!(
                            "`{column}` could {also}refer to `{}.{column}`",
                            names.resolve(errors.names[source])
                        ))
                    })
                    .collect();
            }
            SemaError::AmbiguousReference {
                name,
                candidates: Some(AmbiguousCandidates::Routines(candidates)),
                ..
            } => return message.candidate_notes(None, name, candidates),
            SemaError::UnresolvedOperator {
                schema,
                name,
                candidates: Some(ErrorCandidates { shown, total }),
                ..
            } => {
                let hidden = total - shown.len();
                let mut notes = Vec::with_capacity(shown.len() + usize::from(hidden > 0));
                notes.extend(shown.iter().map(|candidate| {
                    let candidate = errors.candidates[candidate];
                    Cow::Owned(
                        message
                            .operator_candidate(schema, name, candidate)
                            .to_string(),
                    )
                }));
                if hidden > 0 {
                    notes.push(hidden_candidates(hidden));
                }
                return notes;
            }
            SemaError::UnresolvedRoutine {
                schema,
                name,
                candidates: Some(candidates),
                ..
            } => {
                let mut notes = message.candidate_notes(schema, name, candidates);
                notes.extend(self.unknown_names_note().map(Cow::Borrowed));
                return notes;
            }
            SemaError::UnresolvedRoutine {
                kind,
                name,
                outside_search_path: Some(OutsideSearchPath { schema, others, .. }),
                ..
            } => {
                let label = kind.call_label();
                let name = names.resolve(name);
                let schema = names.resolve(schema);
                Cow::Owned(match others {
                    0 => format!(
                        "a {label} named `{name}` exists in schema `{schema}`, which is not in the `search_path`"
                    ),
                    others => {
                        let s = if others == 1 { "" } else { "s" };
                        format!(
                            "a {label} named `{name}` exists in schema `{schema}` and {others} other{s}, none of which are in the `search_path`"
                        )
                    }
                })
            }
            SemaError::UnresolvedRoutine { .. } => match self.unknown_names_note() {
                Some(note) => Cow::Borrowed(note),
                None => return vec![],
            },
            SemaError::RangeBoundOverflow { .. } => Cow::Borrowed(
                "integer ranges are stored as `[lower, upper)`, which adds 1 to an exclusive lower bound or an inclusive upper bound",
            ),
            SemaError::IntValueOutOfRange { ty, .. } => Cow::Borrowed(match ty {
                IntType::Int2 => "`int2` values range from -32768 to 32767",
                IntType::Int4 => "`int4` values range from -2147483648 to 2147483647",
                IntType::Int8 => {
                    "`int8` values range from -9223372036854775808 to 9223372036854775807"
                }
            }),
            SemaError::InvalidLiteralSyntax {
                error: InputErrorKind::ExpectedRangeStart,
            } => Cow::Borrowed("a range starts with `[` or `(`, or is `empty`"),
            SemaError::InvalidLiteralSyntax {
                error: InputErrorKind::ArraySubArraysMismatch,
            } => Cow::Borrowed(
                "every sub-array at the same depth must have the same number of elements",
            ),
            SemaError::InvalidBoolValue { similar: None, .. } => Cow::Borrowed(
                "expected one of `true`, `false`, `yes`, `no`, `on`, `off`, `1`, or `0`",
            ),
            SemaError::LockingUnsupportedSource {
                location: LockLocation::Subquery,
                ..
            }
            | SemaError::LockingConflict {
                location: LockLocation::Subquery,
                ..
            } => Cow::Borrowed("the lock also applies to subqueries and views in `from`"),
            SemaError::ConflictConstraintWithoutIndex => Cow::Borrowed(
                "only primary key, unique, and exclusion constraints can be used with `on conflict on constraint`",
            ),
            SemaError::CannotOpenIndex { .. } => {
                Cow::Borrowed("this operation is not supported for indexes")
            }
            SemaError::HypotheticalArgCount { .. } => {
                Cow::Borrowed("each hypothetical argument must have a matching ordering column")
            }
            SemaError::ComparisonTypeMismatch {
                comparison, found, ..
            } => {
                return vec![
                    Cow::Owned(format!("expected `bool`, found `{}`", message.ty(found))),
                    Cow::Borrowed(comparison.note()),
                ];
            }
            SemaError::ArgumentTypeMismatch {
                found, expected, ..
            }
            | SemaError::KeywordArgTypeMismatch {
                found, expected, ..
            } => Cow::Owned(format!(
                "expected `{}`, found `{}`",
                message.ty(expected),
                message.ty(found)
            )),
            SemaError::RecordResultColumnCount {
                name,
                returned,
                defined,
            } => Cow::Owned(format!(
                "`{}` returns {returned} column{}, but {defined} column{} defined",
                names.resolve(name),
                if returned == 1 { "" } else { "s" },
                if defined == 1 { " is" } else { "s are" }
            )),
            SemaError::RecordResultColumnType {
                name,
                position,
                returned,
                defined,
            } => Cow::Owned(format!(
                "column {position} of `{}` is `{}`, but is defined as `{}`",
                names.resolve(name),
                message.ty(returned),
                message.ty(defined)
            )),
            SemaError::GroupByStrategy {
                unsortable,
                unhashable,
            } => {
                let types = if unsortable == unhashable {
                    format!(
                        "`{}` can neither be sorted nor hashed",
                        message.ty(unsortable)
                    )
                } else {
                    format!(
                        "`{}` cannot be sorted and `{}` cannot be hashed",
                        message.ty(unsortable),
                        message.ty(unhashable)
                    )
                };
                return vec![
                    Cow::Borrowed(
                        "grouping needs every key to be sortable or every key to be hashable",
                    ),
                    Cow::Owned(types),
                ];
            }
            SemaError::AggregateWindowModify { .. } => Cow::Borrowed(
                "its final function modifies the aggregate state (`finalfunc_modify = read_write`)",
            ),
            SemaError::NullTreatmentNotAllowed {
                aggregate: false, ..
            } => Cow::Borrowed("only window functions accept `respect nulls` and `ignore nulls`"),
            SemaError::CrossDatabaseReference { name } => Cow::Owned(format!(
                "`{}` is not the current database",
                names.resolve(name)
            )),
            SemaError::TooManyDottedNames { max } => Cow::Owned(format!(
                "names can have at most {max} dot-separated parts here"
            )),
            SemaError::RowComparisonNotBool { found } => {
                Cow::Owned(format!("expected `bool`, found `{}`", message.ty(found)))
            }
            SemaError::RecordColumnTypeMismatch { left, right, .. } => Cow::Owned(format!(
                "left column is `{}`, right column is `{}`",
                message.ty(left),
                message.ty(right)
            )),
            SemaError::RecordColumnCountMismatch { left, right } => Cow::Owned(format!(
                "left record has {left} {}, right record has {right} {}",
                plural_columns(left),
                plural_columns(right)
            )),
            SemaError::PopulateRecordNotRow { found, .. } => Cow::Owned(format!(
                "expected a row type, found `{}`",
                message.ty(found)
            )),
            SemaError::TooManyStatisticsColumns { found } => Cow::Owned(format!(
                "statistics can have at most {MAX_STATISTICS_COLUMNS} columns and expressions, found {found}"
            )),
            SemaError::TooManySubscripts { found } => Cow::Owned(format!(
                "arrays have at most {} dimensions, found {found} subscripts",
                squawk_literal::array::MAX_DIMENSIONS
            )),
            SemaError::SubArrayLengthMismatch { expected, found } => Cow::Owned(format!(
                "expected {expected} element{}, found {found}",
                if expected == 1 { "" } else { "s" }
            )),
            SemaError::QuantifiedArgTypeMismatch { found, .. }
            | SemaError::VariadicNotArray { found } => {
                Cow::Owned(format!("expected an array, found `{}`", message.ty(found)))
            }
            SemaError::NumericValueOutOfRange {
                overflow: NumericOverflow::TypeModifier(type_modifier),
                ..
            } => {
                let bound = match type_modifier.max_digits() {
                    0 => "1".to_owned(),
                    digits => format!("10^{digits}"),
                };
                Cow::Owned(format!(
                    "a field with precision {} and scale {} must round to an absolute value less than `{bound}`",
                    type_modifier.precision, type_modifier.scale
                ))
            }
            SemaError::NumericValueOutOfRange {
                overflow: NumericOverflow::Infinite(type_modifier),
                ..
            } => Cow::Owned(format!(
                "a field with precision {} and scale {} cannot hold an infinite value",
                type_modifier.precision, type_modifier.scale
            )),
            SemaError::DropColumnWithDependents {
                column, dependent, ..
            } => Cow::Owned(format!(
                "{} `{}` depends on column `{}`",
                dependent.kind,
                names.resolve(dependent.name),
                names.resolve(column)
            )),
            SemaError::AlterColumnTypeBreaksDependent {
                ty,
                dependent,
                failure,
                ..
            } => {
                let dependent = dependent.display(names);
                Cow::Owned(match failure {
                    TypeDependentFailure::Operator { name, left, right } => format!(
                        "{dependent} would need operator `{} {} {}`, which does not exist",
                        message.ty(left),
                        names.resolve(name),
                        message.ty(right)
                    ),
                    TypeDependentFailure::Function { name } => format!(
                        "{dependent} would need a function `{}` that accepts type `{}`, which does not exist",
                        names.resolve(name),
                        message.ty(ty)
                    ),
                    TypeDependentFailure::NoDefaultOperatorClass { access_method } => format!(
                        "{dependent} needs a default `{}` operator class, but type `{}` has none",
                        names.resolve(access_method),
                        message.ty(ty)
                    ),
                    TypeDependentFailure::OperatorClass { class } => format!(
                        "operator class `{}` of {dependent} does not accept type `{}`",
                        names.resolve(class),
                        message.ty(ty)
                    ),
                })
            }
            SemaError::AlterColumnTypeWithDependents { column, dependent } => Cow::Owned(format!(
                "{} `{}` depends on column `{}`",
                dependent.kind,
                names.resolve(dependent.name),
                names.resolve(column)
            )),
            SemaError::GeneratedColumnInsert {
                column, identity, ..
            }
            | SemaError::GeneratedColumnUpdate {
                column, identity, ..
            } => {
                let column = names.resolve(column);
                Cow::Owned(if identity {
                    format!("`{column}` is an identity column defined as `generated always`")
                } else {
                    format!("`{column}` is a generated column")
                })
            }
            SemaError::CheckOptionNotUpdatable { reason }
            | SemaError::ViewNotWritable { reason, .. } => Cow::Borrowed(reason.note()),
            SemaError::ViewColumnNotWritable { .. } => {
                Cow::Borrowed("view columns that are not columns of the base table are read-only")
            }
            SemaError::ValueLen {
                error: LenError::TooLong { len, unit },
                ..
            } => Cow::Owned(format!("the value has {len} {unit}")),
            SemaError::PseudoTypeColumn { .. } => Cow::Borrowed(
                "pseudo-types can only be used for function arguments and return types",
            ),
            SemaError::NoConflictArbiter {
                foreign_table: true,
            } => Cow::Borrowed("foreign tables cannot have unique or exclusion constraints"),
            SemaError::TruncateReferenced {
                name, referencing, ..
            } => Cow::Owned(format!(
                "table `{}` references `{}`",
                names.resolve(referencing),
                names.resolve(name)
            )),
            SemaError::CircularInheritance { child, parent } => Cow::Owned(format!(
                "`{}` is already a child of `{}`",
                names.resolve(child),
                names.resolve(parent)
            )),
            SemaError::ConflictWithRules { table, rule, event } => Cow::Owned(format!(
                "`{}` has an {} rule `{}`",
                names.resolve(table),
                event,
                names.resolve(rule)
            )),
            SemaError::ParamTypeMismatch {
                param,
                first,
                second,
            } => Cow::Owned(format!(
                "`{}` is used as both `{}` and `{}`",
                names.resolve(param),
                message.ty(first),
                message.ty(second)
            )),
            SemaError::ForeignKeyCollationMismatch {
                column,
                referenced_column,
                collation,
                referenced_collation,
                ..
            } => Cow::Owned(format!(
                "column `{}` uses collation `{}` but referenced column `{}` uses collation `{}`, and nondeterministic collations must match",
                names.resolve(column),
                names.resolve(collation),
                names.resolve(referenced_column),
                names.resolve(referenced_collation)
            )),
            SemaError::ForeignKeyTypeMismatch { pairs, .. } => {
                return pairs
                    .iter()
                    .map(|pair| {
                        let pair = errors.foreign_key_pairs[pair];
                        Cow::Owned(message.foreign_key_pair(pair).to_string())
                    })
                    .collect();
            }
            SemaError::PolymorphicExpectedNonArray { ty, .. } => {
                Cow::Owned(format!("`{}` is an array type", message.ty(ty)))
            }
            SemaError::PolymorphicExpectedEnum { ty, .. } => {
                Cow::Owned(format!("`{}` is not an enum type", message.ty(ty)))
            }
            SemaError::PolymorphicDefaultTypeMismatch {
                resolved,
                default,
                param,
                ..
            } => {
                let param = match param {
                    ErrorParam {
                        name: Some(name), ..
                    } => format!("`{}`", names.resolve(name)),
                    ErrorParam {
                        name: None,
                        position,
                    } => format!("`${}`", position + 1),
                };
                Cow::Owned(format!(
                    "expected `{}`, found `{}` from the default for {param}",
                    message.ty(resolved),
                    message.ty(default)
                ))
            }
            SemaError::ArgumentCountMismatch { missing, .. } if !missing.is_empty() => {
                Cow::Owned(format!("missing {}", message.params(missing)))
            }
            SemaError::AssignmentTypeMismatch {
                column_ty, expr_ty, ..
            } => Cow::Owned(format!(
                "expected `{}`, found `{}`",
                message.ty(column_ty),
                message.ty(expr_ty)
            )),
            SemaError::CompoundTypeMismatch { left, right, .. }
            | SemaError::CommonTypeMismatch { left, right, .. } => Cow::Owned(format!(
                "expected `{}`, found `{}`",
                message.ty(left),
                message.ty(right)
            )),
            SemaError::RecursiveCteTypeMismatch {
                non_recursive,
                overall,
                ..
            } => Cow::Owned(format!(
                "expected `{}`, found `{}` in the non-recursive term",
                message.column_ty(overall),
                message.column_ty(non_recursive)
            )),
            SemaError::InvalidOrdinal { available, .. } => Cow::Owned(format!(
                "the select list has {available} {}",
                plural_columns(available)
            )),
            SemaError::CallMissingOp {
                need,
                missing: MissingOpType { ty, field },
                ..
            } => Cow::Owned(match field {
                Some(MissingOpField { name, owner }) => format!(
                    "field `{}` of type `{}` has type `{}`, which has no {need} operator",
                    names.resolve(name),
                    message.ty(owner),
                    message.ty(ty),
                ),
                None => format!("type `{}` has no {need} operator", message.ty(ty)),
            }),
            SemaError::MissingOp {
                clause,
                missing: MissingOpType { ty, field },
                ..
            } => Cow::Owned(match field {
                Some(MissingOpField { name, owner }) => format!(
                    "field `{}` of type `{}` has type `{}`, which has no {} operator",
                    names.resolve(name),
                    message.ty(owner),
                    message.ty(ty),
                    clause.need()
                ),
                None => format!(
                    "type `{}` has no {} operator",
                    message.ty(ty),
                    clause.need()
                ),
            }),
            SemaError::JsonObjectKeyType { .. } => {
                Cow::Borrowed("keys must be scalar, not arrays, composites, or JSON")
            }
            SemaError::JsonSerializeInputType { found } => Cow::Owned(format!(
                "expected a string type, `bytea`, `json`, or `jsonb`, found `{}`",
                message.ty(found)
            )),
            SemaError::TooManyGroupingSets => {
                Cow::Borrowed("at most 4096 grouping sets are allowed")
            }
            SemaError::IndexColumnNumberOutOfRange { index, columns, .. } => Cow::Owned(format!(
                "index `{}` has {columns} {}",
                names.resolve(index),
                if columns == 1 { "column" } else { "columns" }
            )),
            SemaError::JsonExistsColumnType { ty } => Cow::Owned(format!(
                "`true` and `false` cannot be converted to `{}`",
                message.ty(ty)
            )),
            _ => return vec![],
        };
        vec![note]
    }

    pub(crate) fn message(&self, names: &Interner, errors: &Errors) -> Cow<'static, str> {
        match self.static_message() {
            Some(message) => Cow::Borrowed(message),
            None => Cow::Owned(
                ErrorMessage {
                    error: self,
                    names,
                    errors,
                }
                .to_string(),
            ),
        }
    }
}

struct ErrorMessage<'a> {
    error: &'a SemaError,
    names: &'a Interner,
    errors: &'a Errors,
}

impl ErrorMessage<'_> {
    fn ty(&self, ty: TyName) -> impl fmt::Display + '_ {
        fmt::from_fn(move |f| {
            let suffix = if ty.array { "[]" } else { "" };
            write!(f, "{}{suffix}", self.names.resolve(ty.name))
        })
    }

    fn column_ty(&self, ColumnTypeName { ty, modifier }: ColumnTypeName) -> impl fmt::Display + '_ {
        fmt::from_fn(move |f| {
            f.write_str(self.names.resolve(ty.name))?;
            match modifier {
                TypeModifier::Unknown | TypeModifier::Unspecified => {}
                TypeModifier::Numeric(NumericTypeModifier { precision, scale }) => {
                    write!(f, "({precision}, {scale})")?;
                }
                TypeModifier::Length(value) | TypeModifier::Precision(value) => {
                    write!(f, "({value})")?;
                }
                TypeModifier::Interval(IntervalTypeModifier { fields, precision }) => {
                    if let Some(fields) = fields {
                        write!(f, " {}", fields.label())?;
                    }
                    if let Some(precision) = precision {
                        write!(f, "({precision})")?;
                    }
                }
            }
            f.write_str(if ty.array { "[]" } else { "" })
        })
    }

    fn return_ty(&self, ret: ErrorReturnType) -> impl fmt::Display + '_ {
        fmt::from_fn(move |f| {
            let prefix = match ret.kind {
                ReturnKind::Single => "",
                ReturnKind::Set => "setof ",
            };
            write!(f, "{prefix}{}", self.ty(ret.ty))
        })
    }

    fn arg_label(&self, arg: ArgLabel) -> impl fmt::Display + '_ {
        fmt::from_fn(move |f| match arg {
            ArgLabel::Position(position) => write!(f, "`${}`", position + 1),
            ArgLabel::Name(name) => write!(f, "`{}`", self.names.resolve(name)),
        })
    }

    fn qualified(&self, schema: Option<Name>, name: Name) -> impl fmt::Display + '_ {
        fmt::from_fn(move |f| {
            if let Some(schema) = schema {
                write!(f, "{}.", self.names.resolve(schema))?;
            }
            f.write_str(self.names.resolve(name))
        })
    }

    fn signature(
        &self,
        schema: Option<Name>,
        name: Name,
        args: ErrorArgs,
    ) -> impl fmt::Display + '_ {
        fmt::from_fn(move |f| {
            let n = |name| self.names.resolve(name);
            write!(f, "{}(", self.qualified(schema, name))?;
            let args = match args {
                ErrorArgs::List(args) => args,
                ErrorArgs::Star => return f.write_str("*)"),
            };
            for (i, arg) in args.iter().enumerate() {
                let arg = self.errors.args[arg];
                if i > 0 {
                    f.write_str(", ")?;
                }
                f.write_str(match arg.mode {
                    ParamMode::In => "",
                    ParamMode::Out => "out ",
                    ParamMode::InOut => "inout ",
                    ParamMode::Variadic => "variadic ",
                })?;
                if let Some(name) = arg.name {
                    write!(f, "{} => ", n(name))?;
                }
                write!(f, "{}", self.operand(arg.ty))?;
            }
            f.write_str(")")
        })
    }

    fn foreign_key_pair(&self, pair: ForeignKeyPair) -> impl fmt::Display + '_ {
        fmt::from_fn(move |f| {
            let ForeignKeyPair {
                column,
                referenced_column,
                ty,
                referenced_ty,
            } = pair;
            write!(
                f,
                "column `{}` has type `{}` but referenced column `{}` has type `{}`",
                self.names.resolve(column),
                self.ty(ty),
                self.names.resolve(referenced_column),
                self.ty(referenced_ty)
            )
        })
    }

    fn candidate(
        &self,
        schema: Option<Name>,
        name: Name,
        candidate: ErrorCandidate,
    ) -> impl fmt::Display + '_ {
        fmt::from_fn(move |f| {
            let ErrorCandidate { args, reason } = candidate;
            let signature = self.signature(schema, name, args);
            match reason {
                Some(CandidateReason::ArgType {
                    position,
                    expected,
                    found,
                }) => write!(
                    f,
                    "`{signature}` expects `{}` for argument `${}`, found `{}`",
                    self.ty(expected),
                    position + 1,
                    self.ty(found)
                ),
                Some(CandidateReason::ArgCount { min, max, supplied }) => {
                    let (bound, count) = if min == max {
                        ("", min)
                    } else if supplied < min {
                        ("at least ", min)
                    } else {
                        ("at most ", max)
                    };
                    write!(
                        f,
                        "`{signature}` takes {bound}{count} argument{} but {supplied} {} supplied",
                        if count == 1 { "" } else { "s" },
                        plural_supplied(supplied),
                    )
                }
                None => write!(f, "candidate `{signature}`"),
            }
        })
    }

    fn candidate_notes(
        &self,
        schema: Option<Name>,
        name: Name,
        ErrorCandidates { shown, total }: ErrorCandidates,
    ) -> Vec<Cow<'static, str>> {
        let hidden = total - shown.len();
        let mut notes = Vec::with_capacity(shown.len() + usize::from(hidden > 0));
        notes.extend(shown.iter().map(|candidate| {
            let candidate = self.errors.candidates[candidate];
            Cow::Owned(self.candidate(schema, name, candidate).to_string())
        }));
        if hidden > 0 {
            notes.push(hidden_candidates(hidden));
        }
        notes
    }

    fn operator_candidate(
        &self,
        schema: Option<Name>,
        name: Name,
        ErrorCandidate { args, .. }: ErrorCandidate,
    ) -> impl fmt::Display + '_ {
        fmt::from_fn(move |f| {
            let ErrorArgs::List(args) = args else {
                return Ok(());
            };
            let mut operands = args.iter().map(|arg| self.errors.args[arg].ty);
            let (left, right) = match (operands.next(), operands.next()) {
                (Some(left), Some(right)) => (Some(left), right),
                (Some(right), None) => (None, right),
                (None, _) => return Ok(()),
            };
            f.write_str("candidate `")?;
            if let Some(left) = left {
                write!(f, "{} ", self.operand(left))?;
            }
            if let Some(schema) = schema {
                write!(f, "{}.", self.names.resolve(schema))?;
            }
            write!(f, "{} {}`", self.names.resolve(name), self.operand(right))
        })
    }

    fn params(&self, params: IdxRange<ErrorParam>) -> impl fmt::Display + '_ {
        fmt::from_fn(move |f| {
            for (i, param) in params.iter().enumerate() {
                if i > 0 {
                    f.write_str(", ")?;
                }
                match self.errors.params[param] {
                    ErrorParam {
                        name: Some(name), ..
                    } => write!(f, "`{}`", self.names.resolve(name))?,
                    ErrorParam {
                        name: None,
                        position,
                    } => write!(f, "`${}`", position + 1)?,
                }
            }
            Ok(())
        })
    }

    fn operand(&self, operand: OperandName) -> impl fmt::Display + '_ {
        fmt::from_fn(move |f| match operand {
            OperandName::Ty(ty) => write!(f, "{}", self.ty(ty)),
            OperandName::Unknown => f.write_str("unknown"),
        })
    }
}

impl fmt::Display for ErrorMessage<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let n = |name| self.names.resolve(name);
        match *self.error {
            SemaError::MissingLanguage { kind } => write!(f, "{kind} is missing a language"),
            SemaError::DoLanguage { language } => {
                write!(f, "language `{}` does not support `do` blocks", n(language))
            }
            SemaError::DependentPrivileges { role, .. } => write!(
                f,
                "cannot revoke the privilege from `{}` because it was passed on",
                n(role)
            ),
            SemaError::CastDependents { source, target } => write!(
                f,
                "cannot drop cast from `{}` to `{}` because other objects depend on it",
                self.ty(source),
                self.ty(target)
            ),
            SemaError::DropAttributeWithDependents { attribute, ty, .. } => write!(
                f,
                "cannot drop attribute `{}.{}` because other objects depend on it",
                n(ty),
                n(attribute)
            ),
            SemaError::ExtensionMemberDrop {
                object,
                name,
                extension,
            } => write!(
                f,
                "cannot drop {object} `{}` because extension `{}` requires it",
                n(name),
                n(extension)
            ),
            SemaError::ArrayTypeDrop { element } => {
                write!(f, "cannot drop array type `{}[]`", n(element))
            }
            SemaError::ArrayTypeAlter { element } => {
                write!(f, "cannot alter array type `{}[]`", n(element))
            }
            SemaError::ArrayTypePrivileges { element } => {
                write!(f, "cannot set privileges of array type `{}[]`", n(element))
            }
            SemaError::PartitionedPublicationOption { table, option } => {
                write!(
                    f,
                    "cannot use {} for partitioned table `{}`",
                    option.label(),
                    n(table)
                )
            }
            SemaError::PublicationViaRootRequired { publication, .. } => write!(
                f,
                "cannot set `publish_via_partition_root` to false for publication `{}`",
                n(publication)
            ),
            SemaError::PublicationColumnsOutsideReplicaIdentity {
                table,
                action,
                publication,
                column,
            } => write!(
                f,
                "cannot {} table `{}` because the column list of publication `{}` does not include replica identity column `{}`",
                action.verb(),
                n(table),
                n(publication),
                n(column)
            ),
            SemaError::PublicationFilterOutsideReplicaIdentity {
                table,
                action,
                publication,
                column,
            } => write!(
                f,
                "cannot {} table `{}` because the `where` clause of publication `{}` uses column `{}`, which is not part of the replica identity",
                action.verb(),
                n(table),
                n(publication),
                n(column)
            ),
            SemaError::MissingReplicaIdentity {
                table,
                action,
                publication,
            } => {
                let published = match action {
                    PublishedAction::Update => "updates",
                    PublishedAction::Delete => "deletes",
                };
                write!(
                    f,
                    "cannot {} table `{}` because it has no replica identity and publication `{}` publishes {published}",
                    action.verb(),
                    n(table),
                    n(publication)
                )
            }
            SemaError::SetAllTablesOnNonEmptyPublication { publication } => write!(
                f,
                "cannot set publication `{}` to all tables because it already includes tables or schemas",
                n(publication)
            ),
            SemaError::UnloggedPublishedTable { table, publication } => write!(
                f,
                "cannot make table `{}` unlogged because publication `{}` includes it",
                n(table),
                n(publication)
            ),
            SemaError::ForeignTableWithoutHandler { table, wrapper } => write!(
                f,
                "cannot use foreign table `{}` because foreign-data wrapper `{}` has no handler",
                n(table),
                n(wrapper)
            ),
            SemaError::UserMappingState {
                role,
                server,
                state,
            } => {
                let state = match state {
                    UserMappingState::Exists => "already exists",
                    UserMappingState::Missing => "does not exist",
                };
                write!(
                    f,
                    "user mapping for `{}` {state} for server `{}`",
                    n(role),
                    n(server)
                )
            }
            SemaError::RequiredExtensionMissing {
                extension,
                required,
            } => write!(
                f,
                "extension `{}` requires extension `{}`, which is not installed",
                n(extension),
                n(required)
            ),
            SemaError::SystemCatalogModification { table } => {
                write!(f, "cannot modify system catalog `{}`", n(table))
            }
            SemaError::CatalogCreation { name } => {
                write!(f, "cannot create `pg_catalog.{}`", n(name))
            }
            SemaError::InvalidBuiltinLocale { locale } => {
                write!(
                    f,
                    "invalid locale `{}` for the `builtin` provider",
                    n(locale)
                )
            }
            SemaError::ReadOnlyTransactionWrite => {
                f.write_str("cannot run this statement in a read-only transaction")
            }
            SemaError::ResetTransactionParameter { parameter } => {
                write!(f, "parameter `{parameter}` cannot be reset")
            }
            SemaError::TransactionModeAfterQuery { mode } => match mode {
                TransactionModeAfterQuery::IsolationLevel => f.write_str(
                    "cannot set the isolation level after the transaction has run a query",
                ),
                TransactionModeAfterQuery::ReadWrite => {
                    f.write_str("cannot make the transaction read-write after it has run a query")
                }
            },
            SemaError::StatementInTransactionBlock { statement } => {
                write!(f, "cannot run `{statement}` inside a transaction block")
            }
            SemaError::StatementOutsideTransactionBlock { statement } => {
                write!(f, "`{statement}` can only be used in a transaction block")
            }
            SemaError::UncommittedEnumValue { ty, value } => write!(
                f,
                "cannot use new value `{}` of enum `{}` before it is committed",
                n(value),
                n(ty)
            ),
            SemaError::CursorNotPositioned { cursor } => {
                write!(f, "cursor `{}` is not positioned on a row", n(cursor))
            }
            SemaError::CurrvalBeforeNextval { sequence } => write!(
                f,
                "`currval` of sequence `{}` is not yet defined in this session",
                n(sequence)
            ),
            SemaError::UnknownCheckpointOption { name } => {
                write!(f, "unknown `checkpoint` option `{}`", n(name))
            }
            SemaError::InvalidCheckpointMode { value } => {
                write!(f, "invalid `checkpoint` mode `{}`", n(value))
            }
            SemaError::UnknownTextSearchParameter { kind, name } => {
                write!(f, "unknown {kind} parameter `{}`", n(name))
            }
            SemaError::AllTablesPublicationMembers { publication } => write!(
                f,
                "cannot change the tables of publication `{}` because it is defined `for all tables`",
                n(publication)
            ),
            SemaError::TypeInUse { altered, user, .. } => {
                match altered {
                    AlteredType::Type(ty) => write!(f, "cannot alter type `{}` because ", n(ty))?,
                    AlteredType::Table(table) => {
                        write!(f, "cannot alter table `{}` because ", n(table))?;
                    }
                }
                match user {
                    TypeUserName::Column { table, column } => {
                        write!(f, "column `{}.{}`", n(table), n(column))?;
                    }
                    TypeUserName::Object(dependent) => {
                        write!(f, "{} `{}`", dependent.kind, n(dependent.name))?;
                    }
                }
                match altered {
                    AlteredType::Type(_) => f.write_str(" uses it"),
                    AlteredType::Table(_) => f.write_str(" uses its row type"),
                }
            }
            SemaError::BuiltinObjectDrop { object, name } => {
                write!(f, "cannot drop built-in {object} `{}`", n(name))
            }
            SemaError::PolicyRecursion { table } => {
                write!(f, "infinite recursion in policies on `{}`", n(table))
            }
            SemaError::RuleRecursion { table } => {
                write!(f, "infinite recursion in rules on `{}`", n(table))
            }
            SemaError::RuleNewMultipleAssignment { column, rule } => write!(
                f,
                "rule `{}` reads `new.{}`, which this multiple assignment sets",
                n(rule),
                n(column)
            ),
            SemaError::RuleWithNameConflict { name, rule } => write!(
                f,
                "`with` query `{}` is also defined in an action of rule `{}`",
                n(name),
                n(rule)
            ),
            SemaError::WithRewrittenIntoMultipleQueries { table } => write!(
                f,
                "cannot use `with` here because rules on `{}` rewrite this statement into multiple statements",
                n(table)
            ),
            SemaError::RuleInWithDml { rule, .. } => write!(
                f,
                "cannot use this statement in `with` because rule `{}` rewrites it",
                n(rule)
            ),
            SemaError::RuleReturningUnsupported { event, table } => write!(
                f,
                "cannot use `{event} returning` on `{}` because a `do instead` rule rewrites it without `returning`",
                n(table)
            ),
            SemaError::RuleReturningCount { expected, found } => f.write_str(if found < expected {
                "rule `returning` list has too few entries"
            } else {
                "rule `returning` list has too many entries"
            }),
            SemaError::RuleReturningType {
                position, column, ..
            } => write!(
                f,
                "`returning` entry {position} does not match the type of column `{}`",
                n(column)
            ),
            SemaError::RuleRelationInSetOperation { relation } => write!(
                f,
                "set operation members in rule actions cannot refer to `{}`",
                n(relation)
            ),
            SemaError::RuleRelationInWith { relation } => {
                write!(f, "cannot refer to `{}` within a `with` query", n(relation))
            }
            SemaError::ConditionalRuleAction => write!(
                f,
                "rules with `where` conditions can only have `select`, `insert`, `update`, or `delete` actions",
            ),
            SemaError::RecursiveView { view } => {
                write!(f, "view `{}` cannot read from itself", n(view))
            }
            SemaError::UnpopulatedMaterializedView { view } => {
                write!(f, "materialized view `{}` has not been populated", n(view))
            }
            SemaError::MaterializedViewTemporaryObject => {
                f.write_str("materialized views cannot use temporary tables")
            }
            SemaError::StoredSharedObjectConstant { ty } => {
                write!(f, "`{}` constants cannot be stored", ty.type_name())
            }
            SemaError::CopyQueryRule { rule } => write!(
                f,
                "cannot `copy` a statement that rule `{}` rewrites",
                n(rule)
            ),
            SemaError::CopyWhereSystemColumn { column } => write!(
                f,
                "cannot use system column `{}` in a `copy from` `where` condition",
                n(column)
            ),
            SemaError::CopyWhereGeneratedColumn { column } => write!(
                f,
                "cannot use generated column `{}` in a `copy from` `where` condition",
                n(column)
            ),
            SemaError::PartitionedReturningSystemColumn { column } => write!(
                f,
                "cannot return system column `{}` from an insert into a partitioned table",
                n(column)
            ),
            SemaError::MergeViewPartialTriggers { view } => {
                write!(f, "cannot merge into view `{}`", n(view))
            }
            SemaError::MergeWhenSystemColumn { column } => write!(
                f,
                "cannot use system column `{}` in a `merge` `when` condition",
                n(column)
            ),
            SemaError::UsingIndexInCreateTable => {
                f.write_str("cannot use an existing index in `create table`")
            }
            SemaError::AggregateSerialFuncPair => {
                f.write_str("`serialfunc` and `deserialfunc` must be specified together")
            }
            SemaError::CompoundOrderByExpr => {
                f.write_str("cannot order the result of a set operation by an expression")
            }
            SemaError::OperatorMissingRightArg { name, .. } => {
                write!(f, "operator `{}` is missing `rightarg`", n(name))
            }
            SemaError::SchemaElementInOtherSchema { schema, other } => write!(
                f,
                "cannot create an object in schema `{}` inside `create schema {}`",
                n(other),
                n(schema)
            ),
            SemaError::SerialArray { name } => {
                write!(f, "arrays of `{}` are not supported", n(name))
            }
            SemaError::SystemColumnNotAllowed { column, usage } => {
                let column = n(column);
                match usage {
                    SystemColumnUsage::Assign => {
                        write!(f, "cannot assign to system column `{column}`")
                    }
                    SystemColumnUsage::Rename => {
                        write!(f, "cannot rename system column `{column}`")
                    }
                    SystemColumnUsage::Drop => write!(f, "cannot drop system column `{column}`"),
                    SystemColumnUsage::Alter => {
                        write!(f, "cannot alter system column `{column}`")
                    }
                    SystemColumnUsage::ForeignKey => {
                        write!(f, "cannot use system column `{column}` in a foreign key")
                    }
                    SystemColumnUsage::PublicationColumnList => write!(
                        f,
                        "cannot use system column `{column}` in a publication column list"
                    ),
                    SystemColumnUsage::CheckConstraint => write!(
                        f,
                        "cannot use system column `{column}` in a check constraint"
                    ),
                    SystemColumnUsage::PartitionKey => {
                        write!(f, "cannot use system column `{column}` in a partition key")
                    }
                }
            }
            SemaError::ViewBaseColumnAssignedTwice { column, .. } => {
                write!(f, "base column `{}` assigned more than once", n(column))
            }
            SemaError::WholeRowGeneratedColumn => {
                f.write_str("generation expressions cannot reference the whole row")
            }
            SemaError::LikeWholeRowIndex { index, table } => write!(
                f,
                "cannot copy index `{}` because it references the whole row of `{}`",
                n(index),
                n(table)
            ),
            SemaError::TemporarySchemaMove => {
                f.write_str("cannot move objects into or out of temporary schemas")
            }
            SemaError::ReplicaIdentityNotNull { column, index } => write!(
                f,
                "cannot drop `not null` from column `{}` because replica identity index `{}` uses it",
                n(column),
                n(index)
            ),
            SemaError::ResetOptionValue => f.write_str("`reset` options cannot have values"),
            SemaError::AlterColumnTypeTwice { column } => {
                write!(f, "cannot change the type of column `{}` twice", n(column))
            }
            SemaError::DropExpressionVirtual { column } => write!(
                f,
                "cannot drop the expression of virtual generated column `{}`",
                n(column)
            ),
            SemaError::GeneratedColumnTypeUsing { column } => write!(
                f,
                "cannot use `using` when changing the type of generated column `{}`",
                n(column)
            ),
            SemaError::CannotChangeDatabase
            | SemaError::RepackColumnsWithoutAnalyze
            | SemaError::NoCreationSchema
            | SemaError::PrepareTemporaryObjects
            | SemaError::MissingCollationLocale
            | SemaError::MissingTextSearchTemplate
            | SemaError::MissingReturnType
            | SemaError::PublicationDropColumnList
            | SemaError::PublicationDropWhere
            | SemaError::TextSearchParserAndCopy
            | SemaError::InlineBodyLanguage
            | SemaError::TriggerFunctionArgs { .. }
            | SemaError::PositionalAfterNamed
            | SemaError::RenameSelectRule
            | SemaError::NestedAggregate
            | SemaError::AggregateContainsWindow
            | SemaError::NestedWindow
            | SemaError::MissingShellType
            | SemaError::WindowAggregateOrderBy
            | SemaError::WindowDistinct
            | SemaError::AggregateNamedArg
            | SemaError::AnonRecordLiteral
            | SemaError::MisplacedMergeAction
            | SemaError::UnnestColumnDefList
            | SemaError::MissingColumnDefList
            | SemaError::UnexpectedColumnDefList { .. }
            | SemaError::RowsFromColumnDefList
            | SemaError::OrdinalityColumnDefList { .. }
            | SemaError::DuplicateColumnDefList
            | SemaError::TransitionRowVariable { .. }
            | SemaError::SetofOperatorArg
            | SemaError::NoConflictArbiter { .. }
            | SemaError::DeferrableConflictArbiter
            | SemaError::ConflictConstraintWithoutIndex
            | SemaError::ConflictWithRules { .. }
            | SemaError::WholeRowConflictTarget
            | SemaError::ConflictOnSystemCatalog
            | SemaError::DoSelectWithoutReturning { .. } => {
                f.write_str(self.error.static_message().unwrap_or_default())
            }
            SemaError::MissingConflictTarget { action, .. } => {
                write!(f, "{action} requires a conflict target")
            }
            SemaError::ExclusionConflictArbiter { action } => {
                write!(f, "{action} is not supported for exclusion constraints")
            }
            SemaError::MisplacedAggregate { context } => {
                write!(f, "aggregates are not allowed in {}", context.label())
            }
            SemaError::OuterAggregateDirectArgs => f.write_str(
                "direct arguments of an outer-level aggregate cannot reference the inner query",
            ),
            SemaError::MisplacedGrouping { context } => {
                write!(f, "`grouping` is not allowed in {}", context.label())
            }
            SemaError::MisplacedWindow { context } => {
                let label = match context {
                    ExprContext::WindowRange
                    | ExprContext::WindowRows
                    | ExprContext::WindowGroups => ExprContext::WindowDefinition.label(),
                    context => context.label(),
                };
                write!(f, "window functions are not allowed in {label}")
            }
            SemaError::MisplacedSetReturningFunction { context } => {
                let label = match context {
                    ExprContext::WindowRange
                    | ExprContext::WindowRows
                    | ExprContext::WindowGroups => ExprContext::WindowDefinition.label(),
                    context => context.label(),
                };
                write!(f, "set-returning functions are not allowed in {label}")
            }
            SemaError::SetReturningFunctionIn { construct } => match construct {
                SetReturningConstruct::Aggregate => {
                    f.write_str("aggregates cannot contain set-returning functions")
                }
                SetReturningConstruct::Window => {
                    f.write_str("window functions cannot contain set-returning functions")
                }
                SetReturningConstruct::Case => {
                    f.write_str("set-returning functions are not allowed in `case`")
                }
                SetReturningConstruct::Coalesce => {
                    f.write_str("set-returning functions are not allowed in `coalesce`")
                }
                SetReturningConstruct::Tablesample => {
                    f.write_str("set-returning functions are not allowed in `tablesample`")
                }
                SetReturningConstruct::And => {
                    f.write_str("set-returning functions are not allowed in `and` operands")
                }
                SetReturningConstruct::BoolTest(condition) => write!(
                    f,
                    "set-returning functions are not allowed in the operand of `{}`",
                    condition.keyword()
                ),
                SetReturningConstruct::Or => {
                    f.write_str("set-returning functions are not allowed in `or` operands")
                }
                SetReturningConstruct::In => {
                    f.write_str("set-returning functions are not allowed in this `in` comparison")
                }
                SetReturningConstruct::RowComparison => {
                    f.write_str("set-returning functions are not allowed in row comparisons")
                }
                SetReturningConstruct::Xml(keyword) => {
                    write!(f, "set-returning functions are not allowed in `{keyword}`")
                }
            },
            SemaError::SetReturningFunctionNotTopLevel => {
                f.write_str("set-returning functions must appear at the top level of `from`")
            }
            SemaError::LockingUnsupportedSource {
                strength, source, ..
            } => write!(
                f,
                "`{}` cannot be applied to {}",
                strength.as_str(),
                source.as_str()
            ),
            SemaError::LockingConflict {
                strength, conflict, ..
            } => write!(
                f,
                "`{}` cannot be used with {}",
                strength.as_str(),
                conflict.as_str()
            ),
            SemaError::MisplacedColumnReference { context } => {
                write!(
                    f,
                    "column references are not allowed in {}",
                    context.label()
                )
            }
            SemaError::EmptyArrayType { .. } => f.write_str("cannot infer type of empty array"),
            SemaError::SubArrayLengthMismatch { .. } => {
                f.write_str("sub-arrays of a multidimensional array must have matching dimensions")
            }
            SemaError::TooManySubscripts { .. } => f.write_str("too many array subscripts"),
            SemaError::UndeterminedAnyarrayElement => {
                f.write_str("cannot infer element type of `anyarray` argument")
            }
            SemaError::MisplacedRowExpansion => {
                f.write_str("row expansion with `.*` is not allowed here")
            }
            SemaError::FullJoinCondition => {
                f.write_str("`full join` condition cannot be implemented")
            }
            SemaError::WindowWithinGroup { name } => write!(
                f,
                "window function `{}` does not accept `within group`",
                n(name)
            ),
            SemaError::AggregateWindowModify { name } => {
                write!(
                    f,
                    "aggregate `{}` cannot be used as a window function",
                    n(name)
                )
            }
            SemaError::JsonReturningSetof => {
                f.write_str("SQL/JSON functions cannot return `setof` types")
            }
            SemaError::TooManyDottedNames { .. } => {
                f.write_str("qualified name has too many parts")
            }
            SemaError::CrossDatabaseReference { .. } => {
                f.write_str("cross-database references are not supported")
            }
            SemaError::StarWithoutFrom => f.write_str("`select *` requires a `from` clause"),
            SemaError::UnqualifiedColumnName => f.write_str("column name must be qualified"),
            SemaError::NullifSetReturning => {
                f.write_str("`nullif` cannot use a set-returning `=` operator")
            }
            SemaError::OrderedSetOver { name } => write!(
                f,
                "ordered-set aggregate `{}` cannot be used as a window function",
                n(name)
            ),
            SemaError::NullTreatmentNotAllowed {
                name,
                aggregate,
                ignore,
            } => {
                let clause = if ignore { "ignore" } else { "respect" };
                let kind = if aggregate { "aggregate " } else { "" };
                write!(f, "{kind}`{}` does not accept `{clause} nulls`", n(name))
            }
            SemaError::GroupByStrategy { .. } => {
                f.write_str("`group by` cannot be implemented for these types")
            }
            SemaError::RowComparisonNotBool { .. } => {
                f.write_str("mismatched result type for row comparison operator")
            }
            SemaError::RowComparisonInterpretation { name } => write!(
                f,
                "cannot determine interpretation of row comparison operator `{}`",
                n(name)
            ),
            SemaError::RecordResultColumnCount { name, .. }
            | SemaError::RecordResultColumnType { name, .. } => write!(
                f,
                "column definition list does not match the result of `{}`",
                n(name)
            ),
            SemaError::UndeterminedRowType { name } => {
                write!(f, "cannot infer row type for result of `{}`", n(name))
            }
            SemaError::RecordColumnTypeMismatch { position, .. } => {
                write!(
                    f,
                    "cannot compare records with mismatched types at column {position}"
                )
            }
            SemaError::RecordColumnCountMismatch { .. } => {
                write!(
                    f,
                    "cannot compare records with different numbers of columns"
                )
            }
            SemaError::PopulateRecordNotRow { name, .. } => {
                write!(f, "first argument of `{}` must be a row type", n(name))
            }
            SemaError::NotSubscriptable { ty } => {
                write!(f, "cannot subscript type `{}`", self.ty(ty))
            }
            SemaError::FixedLengthArraySlice { ty } => {
                write!(f, "cannot slice fixed-length array type `{}`", self.ty(ty))
            }
            SemaError::MisplacedSubquery { context } => {
                write!(f, "subqueries are not allowed in {}", context.label())
            }
            SemaError::GeneratedColumnReference { column } => write!(
                f,
                "cannot use generated column `{}` in a generation expression",
                n(column)
            ),
            SemaError::WindowWithoutOver { name, .. } => {
                write!(f, "window function `{}` requires an `over` clause", n(name))
            }
            SemaError::MissingWithinGroup { name, .. } => write!(
                f,
                "ordered-set aggregate `{}` requires a `within group` clause",
                n(name)
            ),
            SemaError::OrderedSetDirectArgCount {
                name,
                expected,
                direct_args,
                supplied,
            } => write!(
                f,
                "ordered-set aggregate `{}` takes {}{expected} direct argument{} but {supplied} direct {} supplied",
                n(name),
                match direct_args {
                    DirectArgs::Fixed => "",
                    DirectArgs::Variadic => "at least ",
                },
                if expected == 1 { "" } else { "s" },
                plural_supplied(supplied),
            ),
            SemaError::HypotheticalArgCount {
                name,
                hypothetical,
                ordering,
            } => write!(
                f,
                "hypothetical-set aggregate `{}` has {hypothetical} hypothetical argument{} but {ordering} ordering column{}",
                n(name),
                if hypothetical == 1 { "" } else { "s" },
                if ordering == 1 { "" } else { "s" },
            ),
            SemaError::Duplicate { object, name } => {
                write!(f, "{object} `{}` already exists", n(name))
            }
            SemaError::DuplicateInSchema {
                object,
                name,
                schema,
            } => write!(
                f,
                "{} `{}` already exists in schema `{}`",
                object,
                n(name),
                n(schema)
            ),
            SemaError::DuplicateForAccessMethod {
                object,
                name,
                access_method,
            } => {
                write!(f, "{object} `{}`", n(name))?;
                if let Some(access_method) = access_method {
                    write!(f, " for access method `{}`", n(access_method))?;
                }
                f.write_str(" already exists")
            }
            SemaError::DuplicatePolicy { name, table } => {
                write!(f, "policy `{}` on `{}` already exists", n(name), n(table))
            }
            SemaError::DuplicateTrigger { name, table } => {
                write!(f, "trigger `{}` on `{}` already exists", n(name), n(table))
            }
            SemaError::DuplicateRule { name, table } => {
                write!(f, "rule `{}` on `{}` already exists", n(name), n(table))
            }
            SemaError::DuplicateConstraint {
                name,
                owner,
                domain,
            } => {
                let what = if domain { "domain " } else { "" };
                write!(
                    f,
                    "constraint `{}` on {what}`{}` already exists",
                    n(name),
                    n(owner)
                )
            }
            SemaError::CircularInheritance { child, parent } => {
                write!(f, "`{}` cannot inherit from `{}`", n(parent), n(child))
            }
            SemaError::CompositeMemberOfItself { name } => {
                write!(
                    f,
                    "composite type `{}` cannot be made a member of itself",
                    n(name)
                )
            }
            SemaError::DuplicateColumn { name, relation } => {
                write!(f, "column `{}.{}` already exists", n(relation), n(name))
            }
            SemaError::DuplicateFunction { name, schema } => {
                write!(
                    f,
                    "function `{}` with the same argument types already exists",
                    n(name)
                )?;
                if let Some(schema) = schema {
                    write!(f, " in schema `{}`", n(schema))?;
                }
                Ok(())
            }
            SemaError::DuplicateTransform { ty, language } => write!(
                f,
                "transform for type `{}` and language `{}` already exists",
                self.ty(ty),
                n(language)
            ),
            SemaError::DuplicateColumnInList { name } => {
                write!(f, "column `{}` specified more than once", n(name))
            }
            SemaError::DuplicateCte { name } => {
                write!(f, "`with` query `{}` specified more than once", n(name))
            }
            SemaError::DuplicateSource { name } => {
                write!(f, "table `{}` specified more than once", n(name))
            }
            SemaError::DuplicateAssignment { name } => {
                write!(f, "column `{}` assigned more than once", n(name))
            }
            SemaError::DuplicateWindow { name } => {
                write!(f, "window `{}` defined more than once", n(name))
            }
            SemaError::DuplicateParam { name } => {
                write!(f, "parameter `{}` defined more than once", n(name))
            }
            SemaError::DependentObjects { object, name, .. } => write!(
                f,
                "cannot drop {} `{}` because other objects depend on it",
                object,
                n(name)
            ),
            SemaError::RequiredBySystem { schema } => {
                write!(f, "cannot drop system schema `{}`", n(schema))
            }
            SemaError::AccessMethodKindMismatch { name, expected } => {
                let expected = match expected {
                    AccessMethodKind::Table => "a table access method",
                    AccessMethodKind::Index => "an index access method",
                };
                write!(f, "`{}` is not {expected}", n(name))
            }
            SemaError::UnresolvedCast { source, target } => write!(
                f,
                "cannot find cast from type `{}` to type `{}`",
                self.ty(source),
                self.ty(target)
            ),
            SemaError::UnresolvedReference { kind, name, .. } => {
                let name = n(name);
                match kind {
                    ReferenceKind::Relation => {
                        write!(f, "table `{name}` is not in the `from` clause")
                    }
                    ReferenceKind::Table => write!(f, "cannot find relation `{name}`"),
                    ReferenceKind::Column => write!(f, "cannot find column `{name}`"),
                    ReferenceKind::Function(kind) => {
                        write!(f, "cannot find {kind} `{name}`")
                    }
                    ReferenceKind::Type => write!(f, "cannot find type `{name}`"),
                    ReferenceKind::Window => write!(f, "cannot find window `{name}`"),
                    ReferenceKind::JsonPath => write!(f, "cannot find JSON path `{name}`"),
                    ReferenceKind::Index => write!(f, "cannot find index `{name}`"),
                    ReferenceKind::Constraint => write!(f, "cannot find constraint `{name}`"),
                    ReferenceKind::Trigger => write!(f, "cannot find trigger `{name}`"),
                    ReferenceKind::Rule => write!(f, "cannot find rule `{name}`"),
                    ReferenceKind::Role => write!(f, "cannot find role `{name}`"),
                    ReferenceKind::Policy => write!(f, "cannot find policy `{name}`"),
                    ReferenceKind::AccessMethod => {
                        write!(f, "cannot find access method `{name}`")
                    }
                    ReferenceKind::EventTrigger => {
                        write!(f, "cannot find event trigger `{name}`")
                    }
                    ReferenceKind::Language => write!(f, "cannot find language `{name}`"),
                    ReferenceKind::ForeignDataWrapper => {
                        write!(f, "cannot find foreign-data wrapper `{name}`")
                    }
                    ReferenceKind::Server => write!(f, "cannot find server `{name}`"),
                    ReferenceKind::Conversion => write!(f, "cannot find conversion `{name}`"),
                    ReferenceKind::OperatorFamily => {
                        write!(f, "cannot find operator family `{name}`")
                    }
                    ReferenceKind::OperatorClass => {
                        write!(f, "cannot find operator class `{name}`")
                    }
                    ReferenceKind::Statistics => {
                        write!(f, "cannot find statistics object `{name}`")
                    }
                    ReferenceKind::TextSearch(kind) => {
                        write!(f, "cannot find {kind} `{name}`")
                    }
                    ReferenceKind::Publication => write!(f, "cannot find publication `{name}`"),
                    ReferenceKind::Subscription => {
                        write!(f, "cannot find subscription `{name}`")
                    }
                    ReferenceKind::GraphElement => {
                        write!(f, "cannot find element table `{name}`")
                    }
                    ReferenceKind::GraphLabel => write!(f, "cannot find label `{name}`"),
                    ReferenceKind::EnumLabel => write!(f, "cannot find enum label `{name}`"),
                    ReferenceKind::GraphProperty => write!(f, "cannot find property `{name}`"),
                    ReferenceKind::Collation => write!(f, "cannot find collation `{name}`"),
                    ReferenceKind::Schema => write!(f, "cannot find schema `{name}`"),
                    ReferenceKind::Tablespace => write!(f, "cannot find tablespace `{name}`"),
                    ReferenceKind::Database => write!(f, "cannot find database `{name}`"),
                    ReferenceKind::Extension => write!(f, "cannot find extension `{name}`"),
                    ReferenceKind::Operator => write!(f, "cannot find operator `{name}`"),
                    ReferenceKind::Savepoint => write!(f, "cannot find savepoint `{name}`"),
                    ReferenceKind::Cursor => write!(f, "cannot find cursor `{name}`"),
                    ReferenceKind::PreparedTransaction => {
                        write!(f, "cannot find prepared transaction `{name}`")
                    }
                    ReferenceKind::PreparedStatement => {
                        write!(f, "cannot find prepared statement `{name}`")
                    }
                    ReferenceKind::Param => write!(f, "cannot find parameter `{name}`"),
                    ReferenceKind::Channel => unreachable!(),
                }
            }
            SemaError::AmbiguousReference { kind, name, .. } => {
                let name = n(name);
                match kind {
                    ReferenceKind::Function(kind) => {
                        write!(f, "{kind} `{name}` is ambiguous")
                    }
                    ReferenceKind::Operator => write!(f, "operator `{name}` is ambiguous"),
                    ReferenceKind::Column => write!(f, "column `{name}` is ambiguous"),
                    ReferenceKind::Relation
                    | ReferenceKind::Table
                    | ReferenceKind::Param
                    | ReferenceKind::Type
                    | ReferenceKind::Window
                    | ReferenceKind::JsonPath
                    | ReferenceKind::Index
                    | ReferenceKind::Constraint
                    | ReferenceKind::Trigger
                    | ReferenceKind::Rule
                    | ReferenceKind::Role
                    | ReferenceKind::Policy
                    | ReferenceKind::AccessMethod
                    | ReferenceKind::EventTrigger
                    | ReferenceKind::Language
                    | ReferenceKind::ForeignDataWrapper
                    | ReferenceKind::Server
                    | ReferenceKind::Conversion
                    | ReferenceKind::OperatorFamily
                    | ReferenceKind::OperatorClass
                    | ReferenceKind::Statistics
                    | ReferenceKind::TextSearch(_)
                    | ReferenceKind::Publication
                    | ReferenceKind::Subscription
                    | ReferenceKind::GraphElement
                    | ReferenceKind::GraphLabel
                    | ReferenceKind::EnumLabel
                    | ReferenceKind::GraphProperty
                    | ReferenceKind::Collation
                    | ReferenceKind::Schema
                    | ReferenceKind::Tablespace
                    | ReferenceKind::Database
                    | ReferenceKind::Extension
                    | ReferenceKind::Savepoint
                    | ReferenceKind::Cursor
                    | ReferenceKind::PreparedTransaction
                    | ReferenceKind::PreparedStatement
                    | ReferenceKind::Channel => write!(f, "`{name}` is ambiguous"),
                }
            }
            SemaError::UnresolvedQualifiedColumn {
                qualifier,
                column,
                similar: _,
            } => {
                write!(f, "cannot find column `{}.{}`", n(qualifier), n(column))
            }
            SemaError::UnresolvedRecordField { column } => {
                write!(f, "no field `{}` on type `record`", n(column))
            }
            SemaError::QualifiedSetTarget { column, relation } => {
                write!(f, "cannot find column `{}.{}`", n(relation), n(column))
            }
            SemaError::NotLateral {
                column: Some(column),
                ..
            } => write!(f, "cannot find column `{}`", n(column)),
            SemaError::FutureCte { name, .. } => {
                write!(f, "cannot find relation `{}`", n(name))
            }
            SemaError::NotLateral {
                table,
                column: None,
                ..
            } => write!(f, "table `{}` is not in the `from` clause", n(table)),
            SemaError::UnresolvedRoutine {
                kind,
                schema,
                name,
                args,
                lookup: _,
                similar: _,
                misplaced_order_by: _,
                candidates: _,
                unknown_names: _,
                outside_search_path: _,
            } => write!(
                f,
                "cannot find {} `{}`",
                kind.call_label(),
                self.signature(schema, name, args)
            ),
            SemaError::ArgumentTypeMismatch {
                kind: _,
                schema,
                name,
                arg,
                found: _,
                expected: _,
            } => write!(
                f,
                "mismatched types for argument {} of `{}`",
                self.arg_label(arg),
                self.qualified(schema, name)
            ),
            SemaError::ArgumentCountMismatch {
                kind,
                schema,
                name,
                min,
                max,
                supplied,
                missing: _,
            } => {
                let (bound, count) = if min == max {
                    ("", min)
                } else if supplied < min {
                    ("at least ", min)
                } else {
                    ("at most ", max)
                };
                write!(
                    f,
                    "{} `{}` takes {bound}{count} argument{} but {supplied} {} supplied",
                    kind.call_label(),
                    self.qualified(schema, name),
                    if count == 1 { "" } else { "s" },
                    plural_supplied(supplied),
                )
            }
            SemaError::DuplicateArgumentName { name } => {
                write!(f, "argument `{}` specified more than once", n(name))
            }
            SemaError::UnknownArgumentName {
                kind,
                schema,
                name,
                arg,
            } => write!(
                f,
                "{} `{}` has no parameter named `{}`",
                kind.call_label(),
                self.qualified(schema, name),
                n(arg)
            ),
            SemaError::ArgumentPositionalAndNamed {
                kind: _,
                schema,
                name,
                arg,
            } => write!(
                f,
                "argument `{}` of `{}` was specified both positionally and by name",
                n(arg),
                self.qualified(schema, name)
            ),
            SemaError::MissingArguments {
                kind,
                schema,
                name,
                missing,
            } => {
                write!(
                    f,
                    "{} `{}` is missing required argument{} ",
                    kind.call_label(),
                    self.qualified(schema, name),
                    if missing.len() == 1 { "" } else { "s" }
                )?;
                write!(f, "{}", self.params(missing))
            }
            SemaError::UnlabeledVariadic {
                kind: _,
                schema,
                name,
                param,
                insert_at: _,
            } => write!(
                f,
                "variadic parameter `{}` of `{}` must be labeled `variadic` when passed by name",
                n(param),
                self.qualified(schema, name)
            ),
            SemaError::ProcedureCalledAsFunction {
                schema, name, args, ..
            } => write!(
                f,
                "expected function, found procedure `{}`",
                self.signature(schema, name, args)
            ),
            SemaError::FunctionCalledAsProcedure {
                schema, name, args, ..
            } => write!(
                f,
                "expected procedure, found function `{}`",
                self.signature(schema, name, args)
            ),
            SemaError::TableRowTypeAlteredAsType { name, kind, .. } => {
                write!(f, "`{}` is a {kind}'s row type", n(name))
            }
            SemaError::CompositeTypeAlteredAsTable { name, .. } => {
                write!(f, "`{}` is a composite type", n(name))
            }
            SemaError::ColumnRenameSkipsChildren { column } => write!(
                f,
                "inherited column `{}` must be renamed in child tables too",
                n(column)
            ),
            SemaError::ViewColumnRenamed { from, to, .. } => {
                write!(f, "cannot rename view column `{}` to `{}`", n(from), n(to))
            }
            SemaError::PseudoTypeColumn { name, ty } => {
                write!(
                    f,
                    "column `{}` cannot have pseudo-type `{}`",
                    n(name),
                    self.ty(ty)
                )
            }
            SemaError::CollationNotSupported { ty } => {
                write!(f, "type `{}` does not support collations", self.ty(ty))
            }
            SemaError::UnsupportedReturnType { function, ty } => write!(
                f,
                "function `{}` in `from` has unsupported return type `{}`",
                n(function),
                self.ty(ty)
            ),
            SemaError::ReplaceFunctionRowType { function } => write!(
                f,
                "cannot change the row type defined by the `out` parameters of function `{}`",
                n(function)
            ),
            SemaError::ReplaceFunctionReturnType { function, from, to } => write!(
                f,
                "cannot change the return type of function `{}` from `{}` to `{}`",
                n(function),
                self.return_ty(from),
                self.return_ty(to)
            ),
            SemaError::ReplaceFunctionParamName { function, name } => write!(
                f,
                "cannot rename input parameter `{}` of function `{}`",
                n(name),
                n(function)
            ),
            SemaError::ReplaceFunctionDefaultType { function, from, to } => write!(
                f,
                "cannot change the type of a parameter default of function `{}` from `{}` to `{}`",
                n(function),
                self.ty(from),
                self.ty(to)
            ),
            SemaError::TsvectorTriggerColumnType { column, expected } => match expected {
                TsvectorTriggerColumn::Tsvector => {
                    write!(f, "column `{}` is not of type `tsvector`", n(column))
                }
                TsvectorTriggerColumn::Character => {
                    write!(f, "column `{}` is not of a character type", n(column))
                }
            },
            SemaError::DefaultOperatorClassConflict { class, ty, .. } => write!(
                f,
                "operator class `{}` cannot be the default for type `{}`",
                n(class),
                self.ty(ty)
            ),
            SemaError::VariadicAnySupportFunction { function } => write!(
                f,
                r#"function `{}` must accept `variadic "any"` to be used in this aggregate"#,
                n(function)
            ),
            SemaError::CombineFunctionReturnType { function, .. } => write!(
                f,
                "mismatched return type for combine function `{}`",
                n(function)
            ),
            SemaError::PolymorphicBodyResult { function, .. } => {
                write!(
                    f,
                    "mismatched return type for this call to `{}`",
                    n(function)
                )
            }
            SemaError::PolymorphicBodyOperator {
                name, left, right, ..
            } => {
                f.write_str("cannot find operator `")?;
                if let Some(left) = left {
                    write!(f, "{} ", self.operand(left))?;
                }
                write!(f, "{} {}`", n(name), self.operand(right))
            }
            SemaError::SqlBodyMissingColumn { table, column, .. } => write!(
                f,
                "cannot find column `{}` in table `{}`",
                n(column),
                n(table)
            ),
            SemaError::VariadicParameterType { ty } => write!(
                f,
                "variadic parameter must have an array type, found `{}`",
                self.ty(ty)
            ),
            SemaError::ParamDefaultType { expected, found } => write!(
                f,
                "parameter default has type `{}`, expected `{}`",
                self.ty(found),
                self.ty(expected)
            ),
            SemaError::EventTriggerContext { name } => {
                write!(f, "`{}` can only be called from an event trigger", n(name))
            }
            SemaError::UnquotedPolymorphicBody { kind } => write!(
                f,
                "unquoted {} bodies cannot have polymorphic parameters",
                match kind {
                    FunctionKind::Procedure => "procedure",
                    FunctionKind::Function | FunctionKind::Aggregate => "function",
                }
            ),
            SemaError::UnsafeInternalResult => f.write_str(
                "a result of type `internal` requires an input parameter of type `internal`",
            ),
            SemaError::SqlFunctionParameterType { ty } => write!(
                f,
                "functions cannot have parameters of type `{}`",
                self.ty(ty)
            ),
            SemaError::SqlFunctionReturnType { ty } => {
                write!(f, "functions cannot return type `{}`", self.ty(ty))
            }
            SemaError::UndeterminedPolymorphicResult { ty } => write!(
                f,
                "result type `{}` cannot be determined from the input parameters",
                self.ty(ty)
            ),
            SemaError::DirectTriggerCall => {
                f.write_str("trigger functions cannot be called directly")
            }
            SemaError::MissingRoutineBody => f.write_str("routine definition is missing a body"),
            SemaError::MultipleRoutineBodyStrings { language } => {
                write!(f, "language `{language}` requires a single body string")
            }
            SemaError::UnknownInternalFunction { name } => {
                write!(f, "unknown internal function `{}`", n(name))
            }
            SemaError::SqlFunctionResult { .. } => {
                f.write_str("mismatched types in function result")
            }
            SemaError::SqlFunctionTransaction { statement } => {
                write!(f, "cannot use `{statement}` in an SQL function")
            }
            SemaError::ReadOnlyFunctionWrite {
                statement,
                volatility,
            } => write!(
                f,
                "cannot use `{statement}` in a function marked `{volatility}`"
            ),
            SemaError::ReplaceProcedureOutputParams { procedure } => write!(
                f,
                "cannot change whether procedure `{}` has output parameters",
                n(procedure)
            ),
            SemaError::ReplaceFunctionRemovesDefaults { function } => write!(
                f,
                "cannot remove parameter defaults from function `{}`",
                n(function)
            ),
            SemaError::ViewDropColumns { view } => {
                write!(f, "cannot drop columns from view `{}`", n(view))
            }
            SemaError::UniqueMissingPartitionColumn {
                kind,
                table,
                column,
            } => write!(
                f,
                "{kind} on partitioned table `{}` must include partition key column `{}`",
                n(table),
                n(column)
            ),
            SemaError::AssignmentTypeMismatch { column, kind, .. } => write!(
                f,
                "mismatched types for {} `{}`",
                match kind {
                    AssignmentKind::Value => "column",
                    AssignmentKind::Default => "default of column",
                    AssignmentKind::Generated => "generation expression of column",
                    AssignmentKind::PartitionBound => "partition bound of column",
                    AssignmentKind::DomainDefault => "default of domain",
                },
                n(column)
            ),
            SemaError::BoundAfterInfinite { infinite } => {
                write!(
                    f,
                    "every bound after `{infinite}` must also be `{infinite}`"
                )
            }
            SemaError::EmptyPartitionRange { partition } => {
                write!(f, "partition `{}` has an empty range bound", n(partition))
            }
            SemaError::OverlappingPartition {
                partition,
                existing,
                default: false,
            } => write!(
                f,
                "partition `{}` would overlap partition `{}`",
                n(partition),
                n(existing)
            ),
            SemaError::OverlappingPartition {
                partition,
                existing,
                default: true,
            } => write!(
                f,
                "partition `{}` conflicts with existing default partition `{}`",
                n(partition),
                n(existing)
            ),
            SemaError::JsonSerializeReturningType { ty } => write!(
                f,
                "cannot return type `{}` from `json_serialize`",
                self.ty(ty)
            ),
            SemaError::JsonSerializeInputType { .. } => {
                write!(f, "mismatched types for argument of `json_serialize`")
            }
            SemaError::JsonTablePathNotLiteral => {
                write!(f, "`json_table` path must be a string literal")
            }
            SemaError::JsonObjectKeyType { ty } => {
                write!(f, "cannot use type `{}` as a JSON object key", self.ty(ty))
            }
            SemaError::JsonExistsColumnType { ty } => write!(
                f,
                "cannot use type `{}` for an `exists` column",
                self.ty(ty)
            ),
            SemaError::JsonEncodingNonBytea { ty } => write!(
                f,
                "cannot set a JSON encoding when returning type `{}`",
                self.ty(ty)
            ),
            SemaError::UnsupportedJsonEncoding => write!(f, "unsupported JSON encoding"),
            SemaError::OrderedSetVariadicNotAny => write!(
                f,
                r#"a variadic ordered-set aggregate must use `variadic "any"`"#
            ),
            SemaError::IndexColumnStatistics { column, index } => write!(
                f,
                "cannot alter statistics on non-expression column `{}` of index `{}`",
                n(column),
                n(index)
            ),
            SemaError::IncludedColumnStatistics { column, index } => write!(
                f,
                "cannot alter statistics on included column `{}` of index `{}`",
                n(column),
                n(index)
            ),
            SemaError::IndexColumnNumberOutOfRange { number, index, .. } => {
                write!(f, "index `{}` has no column number {number}", n(index))
            }
            SemaError::VirtualColumnStatistics { column } => write!(
                f,
                "cannot alter statistics on virtual generated column `{}`",
                n(column)
            ),
            SemaError::CannotCast { source, target } => write!(
                f,
                "cannot cast type `{}` to type `{}`",
                self.ty(source),
                self.ty(target)
            ),
            SemaError::AlterColumnTypeWithoutUsing { column, ty, .. } => write!(
                f,
                "cannot automatically convert column `{}` to type `{}`",
                n(column),
                self.ty(ty)
            ),
            SemaError::DropColumnWithDependents { column, table, .. } => write!(
                f,
                "cannot drop column `{}.{}` because other objects depend on it",
                n(table),
                n(column)
            ),
            SemaError::DropPartitionKeyColumn { column, table } => write!(
                f,
                "cannot drop column `{}.{}` because it is part of the partition key",
                n(table),
                n(column)
            ),
            SemaError::AlterPartitionKeyColumnType { column, table } => write!(
                f,
                "cannot change type of column `{}.{}` because it is part of the partition key",
                n(table),
                n(column)
            ),
            SemaError::AlterColumnTypeBreaksDependent { column, ty, .. } => write!(
                f,
                "cannot change type of column `{}` to `{}`",
                n(column),
                self.ty(ty)
            ),
            SemaError::AlterColumnTypeWithDependents { column, .. } => write!(
                f,
                "cannot alter type of column `{}` because other objects depend on it",
                n(column)
            ),
            SemaError::GeneratedColumnInsert { column, .. }
            | SemaError::GeneratedColumnUpdate { column, .. } => {
                write!(f, "column `{}` can only be set to `default`", n(column))
            }
            SemaError::UniqueOnExpressionPartitionKey { kind, table } => write!(
                f,
                "{kind} is not supported on `{}` because its partition key has expressions",
                n(table)
            ),
            SemaError::ViewColumnTypeChanged { column, from, to } => write!(
                f,
                "cannot change type of view column `{}` from `{}` to `{}`",
                n(column),
                self.column_ty(from),
                self.column_ty(to)
            ),
            SemaError::IndexRequiredBy {
                index,
                owner: IndexOwner::Constraint { name, table },
            } => write!(
                f,
                "cannot drop index `{}` because constraint `{}` on table `{}` requires it",
                n(index),
                n(name),
                n(table)
            ),
            SemaError::IndexRequiredBy {
                index,
                owner: IndexOwner::Index(parent),
            } => write!(
                f,
                "cannot drop index `{}` because partitioned index `{}` requires it",
                n(index),
                n(parent)
            ),
            SemaError::AttachPrimaryKeyMismatch { table, parent } => write!(
                f,
                "cannot attach table `{}` because its primary key differs from the primary key of `{}`",
                n(table),
                n(parent)
            ),
            SemaError::IndexOnSystemColumn => f.write_str("cannot index system columns"),
            SemaError::PreparedStatementNotSelect { name } => {
                write!(f, "prepared statement `{}` is not a `select`", n(name))
            }
            SemaError::TooManyStatisticsColumns { .. } => {
                f.write_str("too many columns in statistics")
            }
            SemaError::LikeWholeRowConstraint { constraint, table } => write!(
                f,
                "cannot copy constraint `{}` because it references the whole row of `{}`",
                n(constraint),
                n(table)
            ),
            SemaError::TemporaryRelationLogged { name, kind } => write!(
                f,
                "cannot change the logged status of temporary {} `{}`",
                kind.label(),
                n(name)
            ),
            SemaError::LoggedReferencesUnlogged { table, referenced } => write!(
                f,
                "cannot change table `{}` to logged because it references unlogged table `{}`",
                n(table),
                n(referenced)
            ),
            SemaError::UnloggedReferencedByLogged { table, referencing } => write!(
                f,
                "cannot change table `{}` to unlogged because logged table `{}` references it",
                n(table),
                n(referencing)
            ),
            SemaError::IdentityColumnWithChildren { table } => write!(
                f,
                "cannot add an identity column to table `{}` because it has inheritance children",
                n(table)
            ),
            SemaError::AttachTransitionTrigger { trigger, table } => write!(
                f,
                "cannot attach table `{}` as a partition because trigger `{}` uses transition tables",
                n(table),
                n(trigger)
            ),
            SemaError::AttachReferencedPartition { table, constraint } => write!(
                f,
                "cannot attach table `{}` as a partition because foreign key `{}` references it",
                n(table),
                n(constraint)
            ),
            SemaError::TriggerRequiredBy {
                trigger,
                table,
                parent,
            } => write!(
                f,
                "cannot drop trigger `{}` on table `{}` because trigger `{}` on table `{}` requires it",
                n(trigger),
                n(table),
                n(trigger),
                n(parent)
            ),
            SemaError::CheckOptionNotUpdatable { .. } => f.write_str(
                "`with check option` is only supported on automatically updatable views",
            ),
            SemaError::ViewColumnCollationChanged { column, from, to } => write!(
                f,
                "cannot change collation of view column `{}` from `{}` to `{}`",
                n(column),
                n(from),
                n(to)
            ),
            SemaError::ConstraintRenameSkipsChildren { name } => write!(
                f,
                "inherited constraint `{}` must be renamed in child tables too",
                n(name)
            ),
            SemaError::CannotRenameInheritedColumn { column } => {
                write!(f, "cannot rename inherited column `{}`", n(column))
            }
            SemaError::CannotRenameInheritedConstraint { name } => {
                write!(f, "cannot rename inherited constraint `{}`", n(name))
            }
            SemaError::WrongRoutineKind {
                schema,
                name,
                expected,
                found,
            } => {
                let found = match found {
                    FunctionKind::Function => "a function",
                    FunctionKind::Aggregate => "an aggregate",
                    FunctionKind::Procedure => "a procedure",
                };
                let expected = match expected {
                    RoutineKind::Function => "a function",
                    RoutineKind::Aggregate => "an aggregate",
                    RoutineKind::Procedure => "a procedure",
                    RoutineKind::Routine => "a routine",
                };
                match schema {
                    Some(schema) => {
                        write!(f, "`{}.{}` is {found}, not {expected}", n(schema), n(name))
                    }
                    None => write!(f, "`{}` is {found}, not {expected}", n(name)),
                }
            }
            SemaError::AggregateDroppedAsFunction { schema, name, .. } => match schema {
                Some(schema) => write!(f, "`{}.{}` is an aggregate", n(schema), n(name)),
                None => write!(f, "`{}` is an aggregate", n(name)),
            },
            SemaError::UnresolvedOperator {
                schema,
                name,
                left,
                right,
                lookup: _,
                ambiguous,
                castable: _,
                candidates: _,
                replacement: _,
            } => {
                if !ambiguous {
                    f.write_str("cannot find ")?;
                }
                f.write_str("operator `")?;
                if let Some(left) = left {
                    write!(f, "{} ", self.operand(left))?;
                }
                if let Some(schema) = schema {
                    write!(f, "{}.", n(schema))?;
                }
                write!(f, "{} {}`", n(name), self.operand(right))?;
                if ambiguous {
                    f.write_str(" is ambiguous")?;
                }
                Ok(())
            }
            SemaError::UnresolvedTransform { ty, language } => write!(
                f,
                "cannot find transform for type `{}` and language `{}`",
                self.ty(ty),
                n(language)
            ),
            SemaError::InvalidEnumValue {
                ty,
                value,
                similar: _,
            } => write!(f, "invalid input value `{}` for enum `{}`", n(value), n(ty)),
            SemaError::InvalidBoolValue { value, similar: _ } => {
                write!(f, "invalid input value `{}` for type `bool`", n(value))
            }
            SemaError::InvalidIntValue { ty, value } => {
                write!(f, "invalid input value `{}` for type `{ty}`", n(value))
            }
            SemaError::IntValueOutOfRange { ty, value } => {
                write!(f, "value `{}` is out of range for type `{ty}`", n(value))
            }
            SemaError::InvalidFloatValue { ty, value } => {
                write!(f, "invalid input value `{}` for type `{ty}`", n(value))
            }
            SemaError::FloatValueOutOfRange { ty, value } => {
                write!(f, "value `{}` is out of range for type `{ty}`", n(value))
            }
            SemaError::InvalidNumericValue { value } => {
                write!(f, "invalid input value `{}` for type `numeric`", n(value))
            }
            SemaError::InvalidUuidValue { value } => {
                write!(f, "invalid input value `{}` for type `uuid`", n(value))
            }
            SemaError::ValueLen {
                ty,
                error: LenError::TooLong { .. },
            } => write!(f, "value is too long for type `{}`", self.column_ty(ty)),
            SemaError::ValueLen {
                ty,
                error: LenError::Mismatch { len },
            } => write!(
                f,
                "bit string length {len} does not match type `{}`",
                self.column_ty(ty)
            ),
            SemaError::InvalidBinaryDigit { digit } => {
                write!(f, "invalid digit `{}` in bit string", n(digit))
            }
            SemaError::InvalidHexBitDigit { digit } => {
                write!(f, "invalid digit `{}` in hexadecimal bit string", n(digit))
            }
            SemaError::InvalidByteaHexDigit { digit } => {
                write!(
                    f,
                    "invalid digit `{}` in hexadecimal `bytea` value",
                    n(digit)
                )
            }
            SemaError::OddHexDigits => {
                f.write_str("hexadecimal `bytea` value has an odd number of digits")
            }
            SemaError::InvalidByteaEscape => f.write_str("invalid escape in `bytea` value"),
            SemaError::InvalidJsonValue { ty } => {
                write!(f, "invalid JSON syntax for type `{ty}`")
            }
            SemaError::InvalidJsonSurrogate { escape } => write!(
                f,
                "invalid Unicode surrogate `{}` for type `jsonb`",
                n(escape)
            ),
            SemaError::UnsupportedJsonEscape => {
                write!(f, r"unsupported Unicode escape `\u0000` for type `jsonb`")
            }
            SemaError::InvalidLiteralSyntax { error } => f.write_str(match error {
                InputErrorKind::MissingOpen => "expected `[` or `(` at start of range value",
                InputErrorKind::MissingComma => "expected `,` after range lower bound",
                InputErrorKind::TooManyCommas => "too many commas in range value",
                InputErrorKind::JunkAfterEmpty => "unexpected text after `empty` in range value",
                InputErrorKind::JunkAfterClose => "unexpected text after end of range value",
                InputErrorKind::MissingLeftBrace => "expected `{` at start of multirange value",
                InputErrorKind::ExpectedRangeStart => "expected a range in multirange value",
                InputErrorKind::ExpectedCommaOrEnd => {
                    "expected `,` or `}` after range in multirange value"
                }
                InputErrorKind::JunkAfterRightBrace => {
                    "unexpected text after end of multirange value"
                }
                InputErrorKind::UnexpectedEnd => "unexpected end of range value",
                InputErrorKind::UnexpectedMultirangeEnd => "unexpected end of multirange value",
                InputErrorKind::ArrayMissingStart => {
                    "expected `{` or dimensions at start of array value"
                }
                InputErrorKind::ArrayMissingEquals => "expected `=` after array dimensions",
                InputErrorKind::ArrayContentsMissingStart => {
                    "expected `{` after `=` in array value"
                }
                InputErrorKind::ArrayDimensionMissing => {
                    "expected an integer after `[` in array dimensions"
                }
                InputErrorKind::ArrayDimensionMissingValue => {
                    "expected an integer after `:` in array dimensions"
                }
                InputErrorKind::ArrayDimensionMissingRBracket => {
                    "expected `]` after array dimension"
                }
                InputErrorKind::ArrayBoundOutOfRange => "array bound is out of integer range",
                InputErrorKind::ArrayUpperBelowLower => {
                    "array upper bound is less than its lower bound"
                }
                InputErrorKind::ArrayUpperTooLarge => "array upper bound is too large",
                InputErrorKind::ArraySizeTooLarge => "array size exceeds the maximum allowed",
                InputErrorKind::ArrayTooManyDimensions => "array has more than 6 dimensions",
                InputErrorKind::ArrayUnexpectedLCurly => "unexpected `{` in array value",
                InputErrorKind::ArrayUnexpectedRCurly => {
                    "expected an element after the delimiter in array value"
                }
                InputErrorKind::ArrayUnexpectedDelimiter => "empty element in array value",
                InputErrorKind::ArrayUnexpectedElement => {
                    "expected a delimiter or `}` after sub-array in array value"
                }
                InputErrorKind::ArrayIncorrectlyQuoted => "incorrectly quoted array element",
                InputErrorKind::ArrayDimensionsMismatch => {
                    "array dimensions do not match the contents"
                }
                InputErrorKind::ArraySubArraysMismatch => {
                    "sub-arrays of a multidimensional array have mismatched lengths"
                }
                InputErrorKind::ArrayJunkAfterEnd => "unexpected text after end of array value",
                InputErrorKind::ArrayUnexpectedEnd => "unexpected end of array value",
            }),
            SemaError::RangeBoundsOutOfOrder => {
                f.write_str("range lower bound is greater than its upper bound")
            }
            SemaError::InvalidRangeBoundFlags => f.write_str("invalid range bound flags"),
            SemaError::NonContiguousRangeDifference => {
                f.write_str("range difference would not be contiguous")
            }
            SemaError::RangeBoundOverflow { ty, value } => {
                write!(f, "range bound `{}` overflows `{ty}`", n(value))
            }
            SemaError::NumericValueOutOfRange {
                value,
                overflow:
                    NumericOverflow::TypeModifier(NumericTypeModifier { precision, scale })
                    | NumericOverflow::Infinite(NumericTypeModifier { precision, scale }),
            } => write!(
                f,
                "value `{}` is out of range for type `numeric({precision}, {scale})`",
                n(value)
            ),
            SemaError::NumericValueOutOfRange {
                value,
                overflow: NumericOverflow::Format,
            } => write!(f, "value `{}` is out of range for type `numeric`", n(value)),
            SemaError::NotEnum { name } => write!(f, "`{}` is not an enum", n(name)),
            SemaError::NotComposite { name } => write!(f, "`{}` is not a composite type", n(name)),
            SemaError::SequenceRowReference { name } => {
                write!(f, "sequence `{}` does not have a row type", n(name))
            }
            SemaError::StarOnAnonymousRecord => {
                f.write_str("cannot expand `.*` on a `record` with unknown columns")
            }
            SemaError::StarNotComposite { ty } => {
                write!(f, "type `{}` is not a composite type", self.ty(ty))
            }
            SemaError::UnresolvedField { column, ty } => {
                write!(f, "no field `{}` on type `{}`", n(column), self.ty(ty))
            }
            SemaError::WrongTypeKind { name, expected } => {
                let article = match expected {
                    TypeKind::Enum => "an",
                    TypeKind::Shell
                    | TypeKind::Type
                    | TypeKind::Domain
                    | TypeKind::Range
                    | TypeKind::Multirange => "a",
                };
                write!(f, "`{}` is not {article} {expected}", n(name))
            }
            SemaError::UnchangeableRelation {
                kind: UnchangeableRelation::Sequence,
                name,
            } => write!(f, "cannot change sequence `{}`", n(name)),
            SemaError::UnchangeableRelation {
                kind: UnchangeableRelation::MaterializedView,
                name,
            } => write!(f, "cannot change materialized view `{}`", n(name)),
            SemaError::FieldOfNonComposite { field, column, ty } => write!(
                f,
                "cannot assign to field `{}` of column `{}` because its type `{}` is not a composite type",
                n(field),
                n(column),
                self.ty(ty)
            ),
            SemaError::NullIntoNotNullColumn { column, source } => {
                write!(f, "{} not-null column `{}`", source.subject(), n(column))
            }
            SemaError::NullIntoNotNullColumnDomain {
                column,
                domain,
                source,
            } => write!(
                f,
                "{} column `{}`, but domain `{}` does not allow null",
                source.subject(),
                n(column),
                n(domain)
            ),
            SemaError::NullIntoNotNullDomain { domain } => {
                write!(f, "domain `{}` does not allow null", n(domain))
            }
            SemaError::MutableIndexPredicate {
                callee: MutableCallee::Function(function),
                volatility,
            } => write!(
                f,
                "index predicate calls {volatility} function `{}`",
                n(function)
            ),
            SemaError::MutableIndexPredicate {
                callee: MutableCallee::Operator(operator),
                volatility,
            } => write!(
                f,
                "index predicate uses {volatility} operator `{}`",
                n(operator)
            ),
            SemaError::MutablePartitionKey {
                callee: MutableCallee::Function(function),
                volatility,
            } => write!(
                f,
                "partition key expression calls {volatility} function `{}`",
                n(function)
            ),
            SemaError::MutablePartitionKey {
                callee: MutableCallee::Operator(operator),
                volatility,
            } => write!(
                f,
                "partition key expression uses {volatility} operator `{}`",
                n(operator)
            ),
            SemaError::MutableIndexExpression {
                callee: MutableCallee::Function(function),
                volatility,
            } => write!(
                f,
                "index expression calls {volatility} function `{}`",
                n(function)
            ),
            SemaError::MutableIndexExpression {
                callee: MutableCallee::Operator(operator),
                volatility,
            } => write!(
                f,
                "index expression uses {volatility} operator `{}`",
                n(operator)
            ),
            SemaError::MutableGenerationExpression {
                callee: MutableCallee::Function(function),
                volatility,
            } => write!(
                f,
                "generation expression calls {volatility} function `{}`",
                n(function)
            ),
            SemaError::MutableGenerationExpression {
                callee: MutableCallee::Operator(operator),
                volatility,
            } => write!(
                f,
                "generation expression uses {volatility} operator `{}`",
                n(operator)
            ),
            SemaError::DefaultCannotBeCast { column, ty } => write!(
                f,
                "default of column `{}` cannot be cast automatically to `{}`",
                n(column),
                self.ty(ty)
            ),
            SemaError::TypedTableColumnChange { table, change } => {
                write!(f, "cannot {} typed table `{}`", change.text(), n(table))
            }
            SemaError::NotTypedTable { table } => {
                write!(f, "table `{}` is not a typed table", n(table))
            }
            SemaError::OfTypeMissingColumn { column } => write!(
                f,
                "table does not match the type because it is missing column `{}`",
                n(column)
            ),
            SemaError::OfTypeExtraColumn { column } => write!(
                f,
                "table does not match the type because it has extra column `{}`",
                n(column)
            ),
            SemaError::OfTypeColumnName { found, expected } => write!(
                f,
                "table column `{}` does not match type column `{}`",
                n(found),
                n(expected)
            ),
            SemaError::OfTypeColumnType {
                column,
                found,
                expected,
            } => write!(
                f,
                "column `{}` has type `{}` but the type requires `{}`",
                n(column),
                self.column_ty(found),
                self.column_ty(expected)
            ),
            SemaError::TypedTableAlter { name, .. } => write!(
                f,
                "cannot alter type `{}` because it is the type of a typed table",
                n(name)
            ),
            SemaError::InvalidDomainConstraint { constraint } => {
                write!(f, "domains cannot have {constraint}")
            }
            SemaError::CompoundColumnCount {
                op,
                expected,
                found,
            } => write!(
                f,
                "`{op}` branch has {found} {} but {expected} {} expected",
                plural_columns(found),
                plural_expected(expected)
            ),
            SemaError::RecursiveCteTypeMismatch { name, column, .. } => write!(
                f,
                "mismatched types for column {column} of recursive query `{}`",
                n(name)
            ),
            SemaError::CompoundTypeMismatch { op, .. } => {
                write!(f, "mismatched types in `{op}`")
            }
            SemaError::CommonTypeMismatch { source, .. } => {
                write!(f, "mismatched types in `{source}`")
            }
            SemaError::SubqueryColumnCount { expected, found } => write!(
                f,
                "subquery has {found} {} but {expected} {} expected",
                plural_columns(found),
                plural_expected(expected)
            ),
            SemaError::RowLengthMismatch { expected, found } => write!(
                f,
                "row has {found} {} but {expected} {} expected",
                plural_entries(found),
                plural_expected(expected)
            ),
            SemaError::ValuesLengthMismatch { expected, found } => write!(
                f,
                "`values` list has {found} {} but {expected} {} expected",
                plural_entries(found),
                plural_expected(expected)
            ),
            SemaError::InsertMoreExpressionsThanTargets {
                expressions,
                targets,
            } => write!(
                f,
                "`insert` has {expressions} {} but {targets} target {}",
                plural_expressions(expressions),
                plural_columns(targets)
            ),
            SemaError::InsertMoreTargetsThanExpressions {
                expressions,
                targets,
                ..
            } => write!(
                f,
                "`insert` has {targets} target {} but {expressions} {}",
                plural_columns(targets),
                plural_expressions(expressions)
            ),
            SemaError::ColumnListTooLong {
                owner,
                name,
                available,
                specified,
            } => write!(
                f,
                "{owner} `{}` has {available} {} but {specified} column {} specified",
                n(name),
                plural_columns(available),
                if specified == 1 {
                    "name was"
                } else {
                    "names were"
                },
            ),
            SemaError::WrongRelationKind { name, expected, .. } => {
                write!(f, "`{}` is not a {expected}", n(name))
            }
            SemaError::CannotOpenIndex { name } => {
                write!(f, "`{}` is an index", n(name))
            }
            SemaError::NotAnIndex { name, .. } => {
                write!(f, "`{}` is not an index", n(name))
            }
            SemaError::ParameterlessAggregate { name, .. } => write!(
                f,
                "parameterless aggregate `{0}` must be called as `{0}(*)`",
                n(name)
            ),
            SemaError::CannotCopy {
                name,
                copy_from,
                kind,
            } => {
                let direction = if copy_from { "from" } else { "to" };
                let what = copy_target(copy_from, kind).0;
                write!(f, "cannot copy {direction} {what} `{}`", n(name))
            }
            SemaError::CannotCreateIndex { name, kind } => {
                write!(f, "cannot create index on {kind} `{}`", n(name))
            }
            SemaError::TruncateOnlyPartitioned { name, .. } => {
                write!(
                    f,
                    "cannot use `only` to truncate partitioned table `{}`",
                    n(name)
                )
            }
            SemaError::TruncateReferenced { name, .. } => write!(
                f,
                "cannot truncate `{}` because a foreign key references it",
                n(name)
            ),
            SemaError::NotIdentityColumn { column, relation } => write!(
                f,
                "column `{}.{}` is not an identity column",
                n(relation),
                n(column)
            ),
            SemaError::NotGeneratedColumn { column, relation } => write!(
                f,
                "column `{}.{}` is not a generated column",
                n(relation),
                n(column)
            ),
            SemaError::IdentityColumnDefault {
                column, relation, ..
            } => write!(
                f,
                "column `{}.{}` is an identity column",
                n(relation),
                n(column)
            ),
            SemaError::GeneratedColumnDefault {
                column, relation, ..
            } => write!(
                f,
                "column `{}.{}` is a generated column",
                n(relation),
                n(column)
            ),
            SemaError::ReplaceConstraintTrigger { name, relation } => write!(
                f,
                "trigger `{}` on `{}` is a constraint trigger",
                n(name),
                n(relation)
            ),
            SemaError::DropReturnRule { name, kind, table } => {
                let table = n(table);
                write!(
                    f,
                    "cannot drop rule `{}` on {kind} `{table}` because {kind} `{table}` requires it",
                    n(name)
                )
            }
            SemaError::MultiplePrimaryKeys { table } => {
                write!(f, "table `{}` has multiple primary keys", n(table))
            }
            SemaError::NoPrimaryKeyForReferencedTable { table } => {
                write!(f, "referenced table `{}` has no primary key", n(table))
            }
            SemaError::NoUniqueConstraintForReferencedTable { table } => write!(
                f,
                "referenced table `{}` has no unique constraint matching the given keys",
                n(table)
            ),
            SemaError::DeferrablePrimaryKeyForReferencedTable { table } => write!(
                f,
                "cannot use a deferrable primary key for referenced table `{}`",
                n(table)
            ),
            SemaError::DeferrableUniqueConstraintForReferencedTable { table } => write!(
                f,
                "cannot use a deferrable unique constraint for referenced table `{}`",
                n(table)
            ),
            SemaError::RefreshConcurrentlyWithoutUniqueIndex { name } => write!(
                f,
                "cannot refresh materialized view `{}` concurrently",
                n(name)
            ),
            SemaError::IndexNotOnTable { index, table } => write!(
                f,
                "index `{}` is not an index on table `{}`",
                n(index),
                n(table)
            ),
            SemaError::UnclusterableIndex {
                index,
                access_method,
            } => write!(
                f,
                "cannot cluster on index `{}` because access method `{}` does not support clustering",
                n(index),
                n(access_method)
            ),
            SemaError::NoClusteredIndex { table } => {
                write!(f, "table `{}` has no previously clustered index", n(table))
            }
            SemaError::UniqueIndexNotSupported { access_method } => write!(
                f,
                "access method `{}` does not support unique indexes",
                n(access_method)
            ),
            SemaError::CallMissingOp {
                callee, ty, need, ..
            } => {
                let verb = match need {
                    OpNeed::Equality | OpNeed::Ordering => "compare",
                    OpNeed::Hashing => "hash",
                };
                match callee {
                    OpCallee::Function(name) => write!(
                        f,
                        "`{}` cannot {verb} values of type `{}`",
                        n(name),
                        self.ty(ty)
                    ),
                    OpCallee::Operator(name) => write!(
                        f,
                        "operator `{}` cannot {verb} values of type `{}`",
                        n(name),
                        self.ty(ty)
                    ),
                }
            }
            SemaError::MissingOp { clause, ty, .. } => match clause {
                OpClause::GroupBy => write!(f, "cannot group by type `{}`", self.ty(ty)),
                OpClause::Distinct => {
                    write!(f, "cannot use `distinct` with type `{}`", self.ty(ty))
                }
                OpClause::PartitionBy => {
                    write!(f, "cannot partition by type `{}`", self.ty(ty))
                }
                OpClause::SetOp(op) => {
                    write!(f, "cannot use `{op}` with type `{}`", self.ty(ty))
                }
                OpClause::OrderBy => write!(f, "cannot order by type `{}`", self.ty(ty)),
                OpClause::GinIndex => {
                    write!(f, "cannot use type `{}` in a `gin` index", self.ty(ty))
                }
                OpClause::DistinctAggregate => write!(
                    f,
                    "cannot use `distinct` in an aggregate with type `{}`",
                    self.ty(ty)
                ),
                OpClause::RecursiveUnion => {
                    write!(
                        f,
                        "cannot use type `{}` in a recursive `union`",
                        self.ty(ty)
                    )
                }
            },
            SemaError::InvalidOrdinal {
                clause, position, ..
            } => {
                write!(f, "{clause} position {position} is out of range")
            }
            SemaError::NonIntegerConstant { clause } => {
                write!(
                    f,
                    "expected a column position in {clause}, found a constant"
                )
            }
            SemaError::KeywordArgTypeMismatch { keyword, .. } => {
                write!(f, "mismatched types for argument of `{keyword}`")
            }
            SemaError::QuantifiedArgTypeMismatch { quantifier, .. } => {
                write!(f, "mismatched types for argument of `{quantifier}`")
            }
            SemaError::VariadicNotArray { .. } => {
                f.write_str("argument labeled `variadic` must be an array")
            }
            SemaError::IndeterminateColumnCollation { name } => {
                write!(f, "cannot determine a collation for column `{}`", n(name))
            }
            SemaError::IndeterminateExpressionCollation { context } => {
                write!(f, "cannot determine a collation for {}", context.label())
            }
            SemaError::OperatorClassTypeMismatch { class, ty } => write!(
                f,
                "operator class `{}` does not accept type `{}`",
                n(class),
                self.ty(ty)
            ),
            SemaError::NoDefaultOperatorClass { ty, access_method } => write!(
                f,
                "type `{}` has no default operator class for access method `{}`",
                self.ty(ty),
                n(access_method)
            ),
            SemaError::ForeignKeyCollationMismatch { constraint, .. } => write!(
                f,
                "mismatched collations in foreign key constraint `{}`",
                n(constraint)
            ),
            SemaError::ForeignKeyTypeMismatch { constraint, .. } => write!(
                f,
                "mismatched types in foreign key constraint `{}`",
                n(constraint)
            ),
            SemaError::ComparisonTypeMismatch {
                comparison,
                left,
                right,
                found: _,
            } => write!(
                f,
                "mismatched types for result of operator `{} {} {}`",
                self.ty(left),
                comparison.operator(),
                self.ty(right)
            ),
            SemaError::PolymorphicExpectedNonArray { pseudo, .. }
            | SemaError::PolymorphicExpectedEnum { pseudo, .. }
            | SemaError::PolymorphicDefaultTypeMismatch { pseudo, .. } => {
                write!(f, "mismatched types for `{}`", self.ty(pseudo))
            }
            SemaError::UndeterminedPolymorphicType { pseudo } => {
                write!(f, "cannot infer type for `{}`", self.ty(pseudo))
            }
            SemaError::PseudoTypeInput { ty } => {
                write!(f, "cannot accept a value of type `{}`", self.ty(ty))
            }
            SemaError::XmlserializeResultType { ty } => {
                write!(
                    f,
                    "cannot cast `xmlserialize` result to type `{}`",
                    self.ty(ty)
                )
            }
            SemaError::ParamTypeMismatch { param, .. } => {
                write!(f, "mismatched types for parameter `{}`", n(param))
            }
            SemaError::UndeterminedParamType { param } => {
                write!(f, "cannot infer type for parameter `{}`", n(param))
            }
            SemaError::MissingArrayType { ty } => {
                write!(f, "type `{}` has no array type", self.ty(ty))
            }
            SemaError::TypeModifierNotAllowed { ty } => {
                write!(f, "type `{}` does not accept a type modifier", self.ty(ty))
            }
            SemaError::ShellType { ty } => {
                write!(f, "type `{}` is only a shell", self.ty(ty))
            }
            SemaError::ShellArrayType { ty } => {
                write!(f, "type `{}[]` does not exist", self.ty(ty))
            }
            SemaError::ShellTypeModifier { ty } => {
                write!(
                    f,
                    "cannot specify a type modifier for shell type `{}`",
                    self.ty(ty)
                )
            }
            SemaError::WindowOverride { name, clause, .. } => {
                write!(f, "cannot override {clause} clause of window `{}`", n(name))
            }
            SemaError::WindowFrameCopy { name, .. } => write!(
                f,
                "cannot copy window `{}` because it has a frame clause",
                n(name)
            ),
            SemaError::OutParamResultType { name, expected, .. } => write!(
                f,
                "function `{}` must return `{}` because it has `out` parameters",
                n(name),
                self.ty(expected)
            ),
            SemaError::TriggerReturnType { name, kind } => write!(
                f,
                "function `{}` must return `{}`",
                n(name),
                kind.return_type()
            ),
            SemaError::ForeignKeyColumnCount {
                referencing,
                referenced,
            } => write!(
                f,
                "foreign key has {referencing} referencing {} but {referenced} referenced {}",
                plural_columns(referencing),
                plural_columns(referenced)
            ),
            SemaError::DuplicateKeyColumn { name, kind } => {
                write!(f, "column `{}` appears more than once in {kind}", n(name))
            }
            SemaError::SetActionColumnNotInKey { name } => {
                write!(f, "column `{}` is not part of the foreign key", n(name))
            }
            SemaError::PolicyClauseNotAllowed { clause, command } => {
                write!(f, "`{clause}` is not allowed in policies for `{command}`")
            }
            SemaError::GeneratedColumnForeignKeyAction { column } => write!(
                f,
                "referential action cannot change generated column `{}`",
                n(column)
            ),
            SemaError::WithoutOverlapsSingleColumn => {
                f.write_str("`without overlaps` requires at least one other key column")
            }
            SemaError::PeriodForeignKeyAction => {
                f.write_str("foreign keys using `period` only support `no action`")
            }
            SemaError::UnknownCompressionMethod { name } => {
                write!(f, "unknown compression method `{}`", n(name))
            }
            SemaError::StatisticsTargetTooLow { value } => {
                write!(f, "statistics target `{value}` is too low")
            }
            SemaError::MaterializedViewAlterAction { action } => {
                write!(f, "materialized views do not support `{action}`")
            }
            SemaError::RepeatedSubcommand { subcommand } => {
                write!(f, "`{subcommand}` can only be specified once")
            }
            SemaError::SharedTablespace => {
                f.write_str("only shared system catalogs can be placed in `pg_global`")
            }
            SemaError::ToastSchemaMove => f.write_str("cannot move objects into `pg_toast`"),
            SemaError::ConflictingColumnClauses {
                column,
                first,
                second,
            } => write!(
                f,
                "column `{}` has both {} and {}",
                n(column),
                first.with_article(),
                second.with_article()
            ),
            SemaError::DuplicateOutputColumn { name } => {
                write!(f, "column `{}` is specified more than once", n(name))
            }
            SemaError::IdentityColumnType { column } => write!(
                f,
                "identity column `{}` must have an integer type",
                n(column)
            ),
            SemaError::TypeModifierOutOfRange { ty, part, min, max } => {
                write!(f, "{part} for type `{ty}` must be between {min} and {max}")
            }
            SemaError::RepeatedColumnClause { column, kind } => {
                write!(f, "column `{}` has multiple {}", n(column), kind.plural())
            }
            SemaError::SystemColumnName { name } => write!(
                f,
                "column name `{}` conflicts with a system column",
                n(name)
            ),
            SemaError::ConflictingNotNullNames {
                column,
                first,
                second,
            } => write!(
                f,
                "column `{}` has not-null constraints named both `{}` and `{}`",
                n(column),
                n(first),
                n(second)
            ),
            SemaError::MultiColumnSetSource => f.write_str(
                "source for a multiple-column assignment must be a subquery or `row(...)`",
            ),
            SemaError::UnreachableMergeClause => {
                f.write_str("unreachable `when` clause after an unconditional `when` clause")
            }
            SemaError::DefaultIntoAccessor { field } => {
                if field {
                    f.write_str("cannot set a subfield to `default`")
                } else {
                    f.write_str("cannot set an array element to `default`")
                }
            }
            SemaError::NestedDataModifyingCte => {
                f.write_str("`with` queries that modify data must be at the top level")
            }
            SemaError::NegativeLimit { context } => {
                write!(f, "{} must not be negative", context.label())
            }
            SemaError::LimitType { context, found } => write!(
                f,
                "{} must be of type `int8`, found `{}`",
                context.label(),
                self.ty(found)
            ),
            SemaError::CteWithoutReturning { name } => write!(
                f,
                "`with` query `{}` does not have a `returning` clause",
                n(name)
            ),
            SemaError::UsingColumnAmbiguous { name, side } => write!(
                f,
                "column `{}` in `using` appears more than once in the {side} side of the join",
                n(name)
            ),
            SemaError::PolymorphicUnknownInput => f.write_str(
                "cannot determine the polymorphic type because the input is an untyped literal",
            ),
            SemaError::TablesampleSource => {
                f.write_str("`tablesample` can only be applied to tables and materialized views")
            }
            SemaError::NotOrderingOperator { name } => {
                write!(f, "operator `{}` is not a valid ordering operator", n(name))
            }
            SemaError::UsingColumnMissing { name, side } => write!(
                f,
                "column `{}` in `using` does not exist in the {side} side of the join",
                n(name)
            ),
            SemaError::DuplicateUsingColumn { name } => {
                write!(f, "column `{}` appears more than once in `using`", n(name))
            }
            SemaError::AmbiguousTableReference { name } => {
                write!(f, "table reference `{}` is ambiguous", n(name))
            }
            SemaError::QualifiedLockTarget { strength } => {
                write!(f, "`{}` must name unqualified tables", strength.as_str())
            }
            SemaError::NullWithTiesCount => {
                f.write_str("row count cannot be `null` with `with ties`")
            }
            SemaError::TablesampleNullArg { repeatable } => {
                if repeatable {
                    f.write_str("`repeatable` argument cannot be `null`")
                } else {
                    f.write_str("`tablesample` argument cannot be `null`")
                }
            }
            SemaError::SamplePercentageOutOfRange => {
                f.write_str("sample percentage must be between 0 and 100")
            }
            SemaError::TablesampleArgCount { method, found } => write!(
                f,
                "tablesample method `{}` takes 1 argument but {found} {} supplied",
                n(method),
                plural_supplied(found)
            ),
            SemaError::MultipleDefaultNamespaces => {
                f.write_str("only one default namespace is allowed")
            }
            SemaError::EqualityNotBool { construct, found } => write!(
                f,
                "the `=` operator used by {construct} must return `bool`, found `{}`",
                self.ty(found)
            ),
            SemaError::QuantifiedOperatorNotBool { quantifier, found } => write!(
                f,
                "operator used with `{quantifier}` must return `bool`, found `{}`",
                self.ty(found)
            ),
            SemaError::ImplicitCollationConflict { first, second } => write!(
                f,
                "collation mismatch between implicit collations `{}` and `{}`",
                n(first),
                n(second)
            ),
            SemaError::ExplicitCollationConflict { first, second } => write!(
                f,
                "collation mismatch between explicit collations `{}` and `{}`",
                self.qualified(first.schema, first.name),
                self.qualified(second.schema, second.name)
            ),
            SemaError::InvalidEscapeString => f.write_str("invalid escape string"),
            SemaError::ZeroLengthRowComparison => f.write_str("cannot compare rows of zero length"),
            SemaError::AccessMethodUnsupported {
                access_method,
                feature,
            } => write!(
                f,
                "access method `{}` does not support {feature}",
                n(access_method)
            ),
            SemaError::TooManyIndexColumns { found } => {
                write!(f, "an index can have at most 32 columns, found {found}")
            }
            SemaError::IncludedColumnOption { option } => {
                write!(f, "included columns do not support {option}")
            }
            SemaError::ParamAfterDefault { out } => {
                if out {
                    f.write_str(
                        "procedure `out` parameters cannot appear after one with a default value",
                    )
                } else {
                    f.write_str(
                        "input parameters after one with a default value must also have defaults",
                    )
                }
            }
            SemaError::OutParamDefault => {
                f.write_str("only input parameters can have default values")
            }
            SemaError::ProcedureAttribute { attribute } => {
                write!(f, "procedures do not support `{attribute}`")
            }
            SemaError::RowsWithoutSet => {
                f.write_str("`rows` is not applicable when the function does not return a set")
            }
            SemaError::NonPositiveFunctionEstimate { option } => {
                write!(f, "`{option}` must be positive")
            }
            SemaError::InvalidParallelOption => {
                f.write_str("`parallel` must be `safe`, `restricted`, or `unsafe`")
            }
            SemaError::SequenceMinAboveMax { min, max } => {
                write!(f, "`minvalue` ({min}) must be less than `maxvalue` ({max})")
            }
            SemaError::SequenceValueOutOfTypeRange { option, value, ty } => write!(
                f,
                "`{option}` ({value}) is out of range for sequence type `{ty}`"
            ),
            SemaError::SequenceStartOutOfRange {
                start,
                bound,
                above,
            } => {
                if above {
                    write!(
                        f,
                        "`start` value ({start}) cannot be greater than `maxvalue` ({bound})"
                    )
                } else {
                    write!(
                        f,
                        "`start` value ({start}) cannot be less than `minvalue` ({bound})"
                    )
                }
            }
            SemaError::SequenceRestartOutOfRange {
                restart,
                bound,
                above,
            } => {
                if above {
                    write!(
                        f,
                        "`restart` value ({restart}) cannot be greater than `maxvalue` ({bound})"
                    )
                } else {
                    write!(
                        f,
                        "`restart` value ({restart}) cannot be less than `minvalue` ({bound})"
                    )
                }
            }
            SemaError::OwnedSequenceSchema { name } => write!(
                f,
                "cannot move owned sequence `{}` to another schema",
                n(name)
            ),
            SemaError::SequenceOwnerSchema { name } => write!(
                f,
                "sequence `{}` must be in the same schema as its owning table",
                n(name)
            ),
            SemaError::IdentitySequenceOwnership { name } => write!(
                f,
                "cannot change ownership of identity sequence `{}`",
                n(name)
            ),
            SemaError::SequenceZeroIncrement => f.write_str("`increment` must not be zero"),
            SemaError::SequenceCacheNotPositive { value } => {
                write!(f, "`cache` ({value}) must be greater than zero")
            }
            SemaError::SequenceType => {
                f.write_str("sequence type must be `smallint`, `integer`, or `bigint`")
            }
            SemaError::SequenceNameOption => {
                f.write_str("`sequence name` is only allowed in identity column options")
            }
            SemaError::NullRangeBound => f.write_str("cannot specify `null` in a range bound"),
            SemaError::SearchOperatorNotBoolean { operator } => write!(
                f,
                "index search operator `{}` must return `bool`",
                n(operator)
            ),
            SemaError::OperatorOption { option, problem } => match problem {
                OperatorOptionProblem::OwnNegator => {
                    f.write_str("operator cannot be its own negator")
                }
                OperatorOptionProblem::NeedsBoolean => {
                    write!(f, "only boolean operators can use `{}`", n(option))
                }
                OperatorOptionProblem::NeedsBinary => {
                    write!(f, "only binary operators can use `{}`", n(option))
                }
            },
            SemaError::InvalidCastDefinition {
                source,
                target,
                problem,
            } => {
                let (source, target) = (self.ty(source), self.ty(target));
                match problem {
                    CastProblem::Exists => {
                        write!(f, "cast from type `{source}` to type `{target}` already exists")
                    }
                    CastProblem::ArgCount => {
                        f.write_str("cast function must take one to three arguments")
                    }
                    CastProblem::SourceArg => write!(
                        f,
                        "cast function's first argument must match source type `{source}`"
                    ),
                    CastProblem::SecondArg => {
                        f.write_str("cast function's second argument must be type `int4`")
                    }
                    CastProblem::ThirdArg => {
                        f.write_str("cast function's third argument must be type `bool`")
                    }
                    CastProblem::ReturnType => write!(
                        f,
                        "cast function must return target type `{target}`"
                    ),
                    CastProblem::ReturnsSet => f.write_str("cast function cannot return a set"),
                    CastProblem::SameType => {
                        f.write_str("cast source and target types are the same")
                    }
                    CastProblem::PseudoType => write!(
                        f,
                        "cannot create a binary cast between `{source}` and pseudo-type `{target}`"
                    ),
                    CastProblem::Composite => {
                        f.write_str("composite types are not binary-compatible")
                    }
                    CastProblem::Enum => f.write_str("enum types are not binary-compatible"),
                }
            }
            SemaError::AggregateTransitionType => {
                f.write_str("cannot determine the transition type from the aggregate inputs")
            }
            SemaError::TransitionReturnType {
                function,
                expected,
                found,
            } => write!(
                f,
                "transition function `{}` returns `{}`, but the state type is `{}`",
                n(function),
                self.ty(found),
                self.ty(expected)
            ),
            SemaError::StrictTransitionWithoutInitcond { function } => write!(
                f,
                "strict transition function `{}` has no `initcond`, but the state type differs from the input type",
                n(function)
            ),
            SemaError::FinalFunctionReturnsSet { function } => {
                write!(f, "final function `{}` cannot return a set", n(function))
            }
            SemaError::ForeignTableRowSecurity { table } => write!(
                f,
                "cannot change row-level security of foreign table `{}`",
                n(table)
            ),
            SemaError::TemporaryTableInPublication { table } => write!(
                f,
                "cannot add temporary table `{}` to a publication",
                n(table)
            ),
            SemaError::PublicationMembership {
                table,
                publication,
                already,
            } => write!(
                f,
                "table `{}` is {} a member of publication `{}`",
                n(table),
                if already { "already" } else { "not" },
                n(publication)
            ),
            SemaError::PublicationFilter { problem } => match problem {
                PublicationFilterProblem::Aggregate(function) => write!(
                    f,
                    "publication row filters cannot use aggregate function `{}`",
                    n(function)
                ),
                PublicationFilterProblem::Mutable(function) => write!(
                    f,
                    "publication row filters can only call immutable functions, not `{}`",
                    n(function)
                ),
                PublicationFilterProblem::UserDefined(function) => write!(
                    f,
                    "publication row filters cannot call user-defined function `{}`",
                    n(function)
                ),
                PublicationFilterProblem::SystemColumn(column) => write!(
                    f,
                    "publication row filters cannot reference system column `{}`",
                    n(column)
                ),
            },
            SemaError::ChangeInheritance { table, partition } => write!(
                f,
                "cannot change inheritance of {} `{}`",
                if partition { "partition" } else { "typed table" },
                n(table)
            ),
            SemaError::OnlyParentChange { change } => f.write_str(match change {
                OnlyParentChange::AddColumn => {
                    "cannot add a column to only the parent table while it has children"
                }
                OnlyParentChange::ColumnType => {
                    "cannot change an inherited column type on only the parent table while it has children"
                }
                OnlyParentChange::Constraint => {
                    "cannot add an inherited constraint to only the parent table while it has children"
                }
            }),
            SemaError::NoInheritNotNullConflict { column } => write!(
                f,
                "cannot declare `not null no inherit` on column `{}` because the parent makes it not null",
                n(column)
            ),
            SemaError::InheritPrecondition { table, problem } => match problem {
                InheritProblem::Partitioned => {
                    write!(f, "cannot inherit from partitioned table `{}`", n(table))
                }
                InheritProblem::NotParent(child) => {
                    write!(f, "table `{}` is not a parent of `{}`", n(table), n(child))
                }
                InheritProblem::MissingColumn(column) => write!(
                    f,
                    "cannot inherit from `{}` because the child is missing column `{}`",
                    n(table),
                    n(column)
                ),
                InheritProblem::Partition => {
                    write!(f, "cannot inherit from partition `{}`", n(table))
                }
                InheritProblem::Temporary => {
                    write!(f, "cannot inherit from temporary table `{}`", n(table))
                }
                InheritProblem::NotNull(column) => write!(
                    f,
                    "cannot inherit from `{}` because column `{}` must be not null",
                    n(table),
                    n(column)
                ),
                InheritProblem::ChildGenerated(column) => write!(
                    f,
                    "cannot inherit from `{}` because column `{}` is generated in the child",
                    n(table),
                    n(column)
                ),
                InheritProblem::MissingCheck(constraint) => write!(
                    f,
                    "cannot inherit from `{}` because the child is missing check constraint `{}`",
                    n(table),
                    n(constraint)
                ),
            },
            SemaError::DropInheritedConstraint { constraint, table } => write!(
                f,
                "cannot drop inherited constraint `{}` of `{}`",
                n(constraint),
                n(table)
            ),
            SemaError::GenerationMismatch { column, mismatch } => match mismatch {
                GenerationMismatch::ChildGenerated => write!(
                    f,
                    "column `{}` is generated in the child but not in the parent",
                    n(column)
                ),
                GenerationMismatch::ChildDefault => write!(
                    f,
                    "column `{}` inherits from a generated column but specifies a default",
                    n(column)
                ),
                GenerationMismatch::ChildNotGenerated => write!(
                    f,
                    "column `{}` must be a generated column in the child",
                    n(column)
                ),
                GenerationMismatch::Kind => write!(
                    f,
                    "column `{}` inherits from a generated column of a different kind",
                    n(column)
                ),
            },
            SemaError::RepeatedParent { table } => {
                write!(f, "table `{}` is inherited from more than once", n(table))
            }
            SemaError::InheritMergeConflict { column, conflict } => match conflict {
                InheritConflict::GeneratedIdentity => write!(
                    f,
                    "column `{}` inherits from a generated column but is declared as an identity column",
                    n(column)
                ),
                InheritConflict::Storage => write!(
                    f,
                    "column `{}` inherits conflicting storage settings",
                    n(column)
                ),
                InheritConflict::Compression => write!(
                    f,
                    "column `{}` has conflicting compression methods",
                    n(column)
                ),
            },
            SemaError::InheritedCollationConflict {
                column,
                found,
                expected,
            } => write!(
                f,
                "column `{}` has collation `{}`, but the inherited column has collation `{}`",
                n(column),
                n(found),
                n(expected)
            ),
            SemaError::InheritedColumnChange { column, drop } => write!(
                f,
                "cannot {} inherited column `{}`",
                if drop { "drop" } else { "alter" },
                n(column)
            ),
            SemaError::InheritedColumnTypeConflict {
                column,
                found,
                expected,
            } => write!(
                f,
                "column `{}` has type `{}`, but the inherited column has type `{}`",
                n(column),
                self.column_ty(found),
                self.column_ty(expected)
            ),
            SemaError::VirtualColumnInPublication { column } => write!(
                f,
                "cannot use virtual generated column `{}` in a publication column list",
                n(column)
            ),
            SemaError::VirtualColumnType { column, domain } => write!(
                f,
                "virtual generated column `{}` cannot have a {} type",
                n(column),
                if domain { "domain" } else { "user-defined" }
            ),
            SemaError::VirtualColumnUserFunction { function } => write!(
                f,
                "virtual generation expression cannot call user-defined function `{}`",
                n(function)
            ),
            SemaError::IndexOnVirtualColumn { column } => write!(
                f,
                "cannot index virtual generated column `{}`",
                n(column)
            ),
            SemaError::ColumnCommentRelationKind { table, kind } => write!(
                f,
                "cannot comment on a column of {} `{}`",
                kind.label(),
                n(table)
            ),
            SemaError::ExtensionMembership {
                member,
                extension,
                already,
            } => write!(
                f,
                "`{}` is {} a member of extension `{}`",
                n(member),
                if already { "already" } else { "not" },
                n(extension)
            ),
            SemaError::CopyGeneratedColumn { column } => {
                write!(f, "cannot use generated column `{}` in `copy`", n(column))
            }
            SemaError::RefreshConcurrentlyWithNoData => {
                f.write_str("cannot use `concurrently` with `with no data`")
            }
            SemaError::RefreshConcurrentlyUnpopulated { name } => write!(
                f,
                "cannot refresh materialized view `{}` concurrently because it is not populated",
                n(name)
            ),
            SemaError::NoScrollBackward { cursor } => {
                write!(f, "`no scroll` cursor `{}` can only scan forward", n(cursor))
            }
            SemaError::ExecuteArgCount {
                prepared,
                expected,
                found,
            } => write!(
                f,
                "prepared statement `{}` takes {expected} parameter{}, but {found} {} supplied",
                n(prepared),
                if expected == 1 { "" } else { "s" },
                if found == 1 { "was" } else { "were" }
            ),
            SemaError::UntrustedLanguagePrivilege { language } => write!(
                f,
                "cannot grant or revoke privileges on untrusted language `{}`",
                n(language)
            ),
            SemaError::CircularRoleMembership { role, member } if role == member => {
                write!(f, "cannot grant role `{}` to itself", n(role))
            }
            SemaError::CircularRoleMembership { role, member } => write!(
                f,
                "cannot grant role `{}` to `{}` because `{}` is already a member of `{}`",
                n(role),
                n(member),
                n(role),
                n(member)
            ),
            SemaError::RoleOwnsObjects { role } => {
                write!(f, "cannot drop role `{}` because it owns objects", n(role))
            }
            SemaError::JsonReturningPseudo { ty } => write!(
                f,
                "SQL/JSON functions cannot return pseudo-type `{}`",
                self.ty(ty)
            ),
            SemaError::JsonTableFormatType { ty } => write!(
                f,
                "cannot use `format json` with column type `{}`",
                self.ty(ty)
            ),
            SemaError::JsonInputType { problem, ty } => write!(
                f,
                "cannot use type `{}` with {}",
                self.ty(ty),
                match problem {
                    JsonInputProblem::Format => "`format json`",
                    JsonInputProblem::UniqueKeys => "`with unique keys`",
                    JsonInputProblem::Encoding => "a json `encoding` clause",
                }
            ),
            SemaError::JsonDefaultExpression(problem) => f.write_str(match problem {
                JsonDefaultProblem::Kind => {
                    "`default` must be a constant, a non-aggregate function call, or an operator expression"
                }
                JsonDefaultProblem::ColumnReference => {
                    "`default` expression cannot reference columns"
                }
                JsonDefaultProblem::Set => "`default` expression cannot return a set",
            }),
            SemaError::IsJsonInputType { ty } => {
                write!(
                    f,
                    "cannot use type `{}` in an `is json` predicate",
                    self.ty(ty)
                )
            }
            SemaError::VectorIndexDimensions {
                access_method,
                dimensions: None,
            } => write!(
                f,
                "`{}` index column must have a fixed number of dimensions",
                n(access_method)
            ),
            SemaError::VectorIndexDimensions {
                access_method,
                dimensions: Some(dimensions),
            } => write!(
                f,
                "`{}` index column has {dimensions} dimensions, but at most 2000 are supported",
                n(access_method)
            ),
            SemaError::VectorDimensionsDiffer { left, right } => {
                write!(f, "vectors have different dimensions: {left} and {right}")
            }
            SemaError::InvalidVectorValue { value } => {
                write!(f, "invalid input value `{}` for type `vector`", n(value))
            }
            SemaError::VectorDimensionMismatch { expected, found } => {
                write!(f, "expected {expected} dimensions, found {found}")
            }
            SemaError::OfTypeNotComposite { ty } => {
                write!(f, "type `{}` is not a composite type", n(ty))
            }
            SemaError::OfTypeRowType { table, kind } => write!(
                f,
                "cannot use the row type of {1} `{0}` as a table type",
                n(table),
                kind.label()
            ),
            SemaError::PartitionedPersistence { table: None } => {
                f.write_str("partitioned tables cannot be unlogged")
            }
            SemaError::PartitionedPersistence { table: Some(table) } => write!(
                f,
                "cannot change whether partitioned table `{}` is logged",
                n(table)
            ),
            SemaError::ValidateNonCheckDomainConstraint { constraint, domain } => write!(
                f,
                "cannot validate constraint `{}` of domain `{}` because it is not a check constraint",
                n(constraint),
                n(domain)
            ),
            SemaError::PseudoTypeDomain { ty } => {
                write!(f, "domain cannot be based on pseudo-type `{}`", self.ty(ty))
            }
            SemaError::AccessMethodHandlerReturnType { function, expected, found } => write!(
                f,
                "access method handler `{}` must return `{expected}`, found `{}`",
                n(function),
                self.ty(found)
            ),
            SemaError::RangeSubtypeDiffReturnType { function, found } => write!(
                f,
                "range subtype diff function `{}` must return `float8`, found `{}`",
                n(function),
                self.ty(found)
            ),
            SemaError::RangeSubtypePseudo { ty } => {
                write!(f, "range subtype cannot be pseudo-type `{}`", self.ty(ty))
            }
            SemaError::RangeCollationNotSupported { ty } => write!(
                f,
                "range collation specified, but subtype `{}` does not support collations",
                self.ty(ty)
            ),
            SemaError::RowTypeDrop { table, kind } => write!(
                f,
                "cannot drop type `{0}` because {1} `{0}` requires it",
                n(table),
                kind.label()
            ),
            SemaError::BeforeTriggerWhenGenerated { column } => write!(
                f,
                "`before` trigger `when` condition cannot reference generated column `new.{}`",
                n(column)
            ),
            SemaError::TriggerRelationKind {
                table,
                kind,
                partitioned,
                reason,
            } => write!(
                f,
                "{} `{}` cannot have {}",
                if partitioned {
                    "partitioned table"
                } else {
                    kind.label()
                },
                n(table),
                match reason {
                    TriggerRelationReason::NoTriggers => "triggers",
                    TriggerRelationReason::InsteadOf => "`instead of` triggers",
                    TriggerRelationReason::RowBeforeAfter => {
                        "row-level `before` or `after` triggers"
                    }
                    TriggerRelationReason::Truncate => "`truncate` triggers",
                    TriggerRelationReason::RowTransitionTables => {
                        "row-level triggers with transition tables"
                    }
                }
            ),
            SemaError::SelectRuleShape { shape } => f.write_str(match shape {
                SelectRuleShape::Condition => "`on select` rules cannot have a `where` condition",
                SelectRuleShape::MultipleActions => {
                    "`on select` rules cannot have multiple actions"
                }
                SelectRuleShape::NotInsteadSelect => {
                    "`on select` rules must be `do instead select ...`"
                }
            }),
            SemaError::SelectRuleColumnCount { expected, found } => write!(
                f,
                "`on select` rule returns {found} columns, but the view has {expected}"
            ),
            SemaError::SelectRuleColumnType {
                column,
                expected,
                found,
            } => write!(
                f,
                "`on select` rule returns `{}` for column `{}`, but the view has `{}`",
                self.ty(found),
                n(column),
                self.ty(expected)
            ),
            SemaError::RelationCannotHaveRules { table, kind } => {
                write!(f, "{} `{}` cannot have rules", kind.label(), n(table))
            }
            SemaError::SelectRuleOnTable { table } => {
                write!(f, "table `{}` cannot have `on select` rules", n(table))
            }
            SemaError::MergeWithRules { table } => {
                write!(f, "cannot `merge` into `{}` because it has rules", n(table))
            }
            SemaError::ViewNotWritable { view, event, .. } => {
                write!(f, "cannot {} view `{}`", dml_verb(event), n(view))
            }
            SemaError::ViewColumnNotWritable {
                view,
                column,
                event,
            } => write!(
                f,
                "cannot {} column `{}` of view `{}`",
                dml_verb(event),
                n(column),
                n(view)
            ),
            SemaError::PercentileOutOfRange { value } => {
                write!(f, "percentile `{}` is not between 0 and 1", n(value))
            }
            SemaError::FilterOnWindowFunction { function } => write!(
                f,
                "cannot use `filter` with `{}` because it is not an aggregate function",
                n(function)
            ),
            SemaError::AggregateClauseOnPlainFunction { function, clause } => {
                let clause = match clause {
                    AggregateClause::Distinct => "distinct",
                    AggregateClause::OrderBy => "order by",
                    AggregateClause::Filter => "filter",
                    AggregateClause::Over => "over",
                };
                write!(
                    f,
                    "cannot use `{clause}` with `{}` because it is not an aggregate{} function",
                    n(function),
                    if clause == "over" { " or window" } else { "" }
                )
            }
            SemaError::ForeignPartitionUniqueIndex { parent } => write!(
                f,
                "cannot create a foreign partition of `{}` because it has a unique index",
                n(parent)
            ),
            SemaError::AttachPartitionKind { partition, reason } => write!(
                f,
                "cannot attach {} `{}` as a partition",
                match reason {
                    AttachPartitionReason::Typed => "typed table",
                    AttachPartitionReason::InheritanceChild => "inheritance child",
                    AttachPartitionReason::InheritanceParent => "inheritance parent",
                },
                n(partition)
            ),
            SemaError::PartitionIdentityChange { table, change } => match change {
                IdentityChange::Add => write!(
                    f,
                    "cannot add identity to a column of partition `{}`",
                    n(table)
                ),
                IdentityChange::Change => {
                    write!(
                        f,
                        "cannot change identity column of partition `{}`",
                        n(table)
                    )
                }
                IdentityChange::Drop => write!(
                    f,
                    "cannot drop identity from a column of partition `{}`",
                    n(table)
                ),
            },
            SemaError::OnlyPartitionedIdentity { table } => write!(
                f,
                "cannot add identity to a column of only partitioned table `{}`",
                n(table)
            ),
            SemaError::IdentityNullableColumn { column } => {
                write!(f, "cannot add identity to nullable column `{}`", n(column))
            }
            SemaError::AttachIdentityColumn { partition, column } => write!(
                f,
                "cannot attach table `{}` because it has identity column `{}`",
                n(partition),
                n(column)
            ),
            SemaError::NotPartitionOf { partition, parent } => write!(
                f,
                "table `{}` is not a partition of `{}`",
                n(partition),
                n(parent)
            ),
            SemaError::AlreadyPartition { partition } => {
                write!(f, "table `{}` is already a partition", n(partition))
            }
            SemaError::HashRemainderTooLarge { modulus, remainder } => write!(
                f,
                "hash partition remainder {remainder} must be less than its modulus {modulus}"
            ),
            SemaError::HashModulusNotFactor {
                modulus,
                existing,
                existing_modulus,
            } => write!(
                f,
                "hash partition modulus {modulus} and modulus {existing_modulus} of partition `{}` do not divide each other",
                n(existing)
            ),
            SemaError::PartitionMissingColumn { partition, column } => write!(
                f,
                "partition `{}` is missing column `{}`",
                n(partition),
                n(column)
            ),
            SemaError::PartitionExtraColumn {
                partition,
                parent,
                column,
            } => write!(
                f,
                "partition `{}` has column `{}`, which is not in `{}`",
                n(partition),
                n(column),
                n(parent)
            ),
            SemaError::PartitionColumnType {
                partition,
                column,
                found,
                expected,
            } => write!(
                f,
                "column `{}` of partition `{}` has type `{}` but the parent requires `{}`",
                n(column),
                n(partition),
                self.column_ty(found),
                self.column_ty(expected)
            ),
            SemaError::PartitionPersistenceMismatch {
                partition,
                parent,
                temp_partition,
                attach,
            } => {
                let (partition_kind, parent_kind) = if temp_partition {
                    ("temporary", "permanent")
                } else {
                    ("permanent", "temporary")
                };
                write!(
                    f,
                    "cannot {} {partition_kind} table `{}` as a partition of {parent_kind} table `{}`",
                    if attach { "attach" } else { "create" },
                    n(partition),
                    n(parent)
                )
            }
            SemaError::OnlyForeignKeyOnPartitioned { table } => write!(
                f,
                "cannot add a foreign key to only partitioned table `{}`",
                n(table)
            ),
            SemaError::DropColumnOnlyPartitioned { table } => write!(
                f,
                "cannot drop a column from only partitioned table `{}` while it has partitions",
                n(table)
            ),
            SemaError::AddColumnToPartition { table } => {
                write!(f, "cannot add a column to partition `{}`", n(table))
            }
            SemaError::HashDefaultPartition => {
                f.write_str("a hash-partitioned table cannot have a default partition")
            }
            SemaError::NotPartitioned { table } => {
                write!(f, "table `{}` is not partitioned", n(table))
            }
            SemaError::ListPartitionMultipleColumns => {
                f.write_str("`list` partitioning cannot use more than one column")
            }
            SemaError::ConstantPartitionKey => {
                f.write_str("cannot use a constant expression as a partition key")
            }
            SemaError::PseudoTypePartitionKey { ty } => {
                write!(f, "partition key cannot have pseudo-type `{}`", self.ty(ty))
            }
            SemaError::PartitionBoundStrategyMismatch { strategy } => {
                let strategy = match strategy {
                    ast::PartitionStrategyKind::List => "list",
                    ast::PartitionStrategyKind::Range => "range",
                    ast::PartitionStrategyKind::Hash => "hash",
                };
                write!(f, "invalid bound for a `{strategy}` partition")
            }
            SemaError::RangeBoundValueCount {
                clause,
                expected,
                found,
            } => {
                let clause = match clause {
                    RangeBoundClause::From => "from",
                    RangeBoundClause::To => "to",
                };
                let s = if expected == 1 { "" } else { "s" };
                write!(
                    f,
                    "`{clause}` has {found} value{}, but the partition key has {expected} column{s}",
                    if found == 1 { "" } else { "s" }
                )
            }
            SemaError::GeneratedPartitionKey { column } => write!(
                f,
                "cannot use generated column `{}` in a partition key",
                n(column)
            ),
            SemaError::IdentityOnPartition => {
                f.write_str("identity columns are not supported on partitions")
            }
            SemaError::NoInheritOnPartitioned => {
                f.write_str("constraints on partitioned tables cannot be `no inherit`")
            }
            SemaError::PartitionedInheritanceChild => {
                f.write_str("cannot create a partitioned table as an inheritance child")
            }
            SemaError::RangeOffsetOrderBy => {
                f.write_str("`range` with an offset requires exactly one `order by` column")
            }
            SemaError::NegativeFrameOffset => f.write_str("frame offset must not be negative"),
            SemaError::FrameOffsetColumn => f.write_str("frame offset must not reference columns"),
            SemaError::GroupsWithoutOrderBy => {
                f.write_str("`groups` mode requires an `order by` clause")
            }
            SemaError::TooManyGroupingArgs => {
                f.write_str("`grouping` must have fewer than 32 arguments")
            }
            SemaError::CubeTooLarge { found } => {
                write!(f, "`cube` can have at most 12 elements, found {found}")
            }
            SemaError::TooManyGroupingSets => f.write_str("too many grouping sets"),
            SemaError::DataModifyingCteInView { kind } => match kind {
                ViewKind::Plain => {
                    f.write_str("views cannot contain data-modifying `with` queries")
                }
                ViewKind::Materialized => {
                    f.write_str("materialized views cannot contain data-modifying `with` queries")
                }
            },
            SemaError::RuleRelationNotAvailable { relation, event } => {
                write!(f, "`on {event}` rules cannot use `{relation}`")
            }
            SemaError::ConditionalRuleSetOperation => {
                f.write_str("conditional rules cannot use `union`, `intersect`, or `except`")
            }
            SemaError::RuleReturning { conditional } => {
                if conditional {
                    f.write_str("`returning` is not supported in conditional rules")
                } else {
                    f.write_str("`returning` is only supported in `do instead` rules")
                }
            }
            SemaError::TriggerWhenRelation { event, relation } => write!(
                f,
                "`{event}` trigger's `when` condition cannot reference `{relation}` values"
            ),
            SemaError::StatementTriggerWhenColumns => {
                f.write_str("statement trigger's `when` condition cannot reference column values")
            }
            SemaError::TriggerDefinition { problem } => write!(f, "{problem}"),
            SemaError::DomainConstraint { problem } => write!(f, "{problem}"),
            SemaError::EnumLabelTooLong { length } => write!(
                f,
                "enum label is {length} bytes long, but the limit is 63 bytes"
            ),
            SemaError::RecursiveCte { name, problem } => {
                write!(f, "recursive query `{}` {problem}", n(name))
            }
            SemaError::MutualRecursion => {
                f.write_str("mutual recursion between `with` queries is not supported")
            }
            SemaError::SearchCycleColumnConflict { first, second } => {
                write!(f, "{first} column and {second} column have the same name")
            }
            SemaError::RecursiveMergeWith => {
                f.write_str("`with recursive` is not supported for `merge`")
            }
            SemaError::TemporaryRelationSchema => {
                f.write_str("cannot create a temporary relation in a non-temporary schema")
            }
            SemaError::OnCommitPermanent => {
                f.write_str("`on commit` can only be used on temporary tables")
            }
            SemaError::PartitionedDefaultTablespace => {
                f.write_str("cannot specify the default tablespace for a partitioned table")
            }
            SemaError::TypedTableColumnClause { identity } => {
                if identity {
                    f.write_str("identity columns are not supported on typed tables")
                } else {
                    f.write_str("generated columns are not supported on typed tables")
                }
            }
            SemaError::DuplicateJsonTableName { name } => write!(
                f,
                "duplicate `json_table` column or path name `{}`",
                n(name)
            ),
            SemaError::InvalidJsonBehavior { clause, function } => {
                write!(f, "invalid `{clause}` behavior for `{function}`")
            }
            SemaError::JsonQuotesWithWrapper => {
                f.write_str("`quotes` behavior cannot be specified with `with wrapper`")
            }
            SemaError::MultipleOrdinalityColumns => {
                f.write_str("only one `for ordinality` column is allowed")
            }
            SemaError::NullJsonObjectKey => f.write_str("`null` is not allowed as an object key"),
            SemaError::DuplicateJsonKey { key } => {
                write!(f, "duplicate json object key `{}`", n(key))
            }
            SemaError::JsonValueReturningFormat => f.write_str(
                "cannot specify `format json` in the `returning` clause of `json_value`",
            ),
            SemaError::DuplicateXmlAttribute { name } => {
                write!(f, "xml attribute name `{}` appears more than once", n(name))
            }
            SemaError::UnnamedXmlValue { attribute } => {
                if attribute {
                    f.write_str("unnamed xml attribute value must be a column reference")
                } else {
                    f.write_str("unnamed xml element value must be a column reference")
                }
            }
            SemaError::ReservedRoleName { name } => {
                write!(f, "role name `{}` is reserved", n(name))
            }
            SemaError::ConflictingRoleOption { option } => {
                write!(f, "role option `{option}` is specified more than once")
            }
            SemaError::InSchemaWithSchemas => {
                f.write_str("cannot use `in schema` with privileges on `schemas`")
            }
            SemaError::RoleGrantToPublic => f.write_str("cannot grant role membership to `public`"),
            SemaError::GrantOptionToPublic => {
                f.write_str("grant options can only be granted to roles, not `public`")
            }
            SemaError::RoleGrantColumns => {
                f.write_str("column names cannot be used when granting or revoking roles")
            }
            SemaError::InvalidConnectionLimit { value } => {
                write!(f, "invalid connection limit `{value}`")
            }
            SemaError::SpecialRoleSpecifier { context } => {
                write!(f, "cannot use a special role specifier in {context}")
            }
            SemaError::LockingCursorOption { option } => {
                write!(f, "`{option}` cursors cannot use locking clauses")
            }
            SemaError::DataModifyingCteInCursor => {
                f.write_str("cursors cannot contain data-modifying `with` queries")
            }
            SemaError::CopyRelativePath => {
                f.write_str("relative paths are not allowed for `copy to` a file")
            }
            SemaError::CopyQueryWithoutReturning => {
                f.write_str("`copy` query must have a `returning` clause")
            }
            SemaError::ReservedSchemaName { name } => {
                write!(f, "schema name `{}` is reserved", n(name))
            }
            SemaError::VirtualGeneratedConstraint { constraint } => write!(
                f,
                "{constraint} on virtual generated columns are not supported"
            ),
            SemaError::RepeatedPublicationTable { table, clause } => write!(
                f,
                "conflicting or redundant {clause} for table `{}`",
                n(table)
            ),
            SemaError::PublicationColumnListWithSchema => {
                f.write_str("column lists cannot be used in publications with `tables in schema`")
            }
            SemaError::ForeignTableConstraint { constraint } => {
                write!(f, "{constraint} are not supported on foreign tables")
            }
            SemaError::AggregateDefinition { problem } => write!(f, "{problem}"),
            SemaError::OperatorMissingFunction { name } => {
                write!(f, "operator `{}` is missing `function`", n(name))
            }
            SemaError::DivisionByZero => f.write_str("division by zero"),
            SemaError::TrimArrayCount { len } => {
                write!(f, "number of elements to trim must be between 0 and {len}")
            }
            SemaError::IncompatibleArrayConcat => {
                f.write_str("cannot concatenate arrays with incompatible dimensions")
            }
            SemaError::BitwiseLengthMismatch { left, right } => write!(f, "bitwise operands have different lengths: {left} and {right} bits"),
            SemaError::StringResultTooLarge => f.write_str("requested text size exceeds the allocation limit"),
            SemaError::PowerDomain { problem } => write!(f, "invalid power expression: {problem}"),
            SemaError::ConstantFunctionArgument { function, problem } => write!(f, "invalid arguments to `{}`: {problem}", n(function)),
            SemaError::FloatArithmeticOverflow => f.write_str("floating-point overflow"),
            SemaError::NumericArithmeticOverflow => f.write_str("numeric arithmetic result is out of range"),
            SemaError::FloatArithmeticUnderflow => f.write_str("floating-point underflow"),
            SemaError::IntegerArithmeticOutOfRange { ty } => write!(f, "`{ty}` arithmetic result is out of range"),
            SemaError::CannotValidateConstraint { name } => {
                write!(f, "cannot validate constraint `{}`", n(name))
            }
            SemaError::ForeignKeyPersistence {
                referencing,
                allowed,
            } => write!(
                f,
                "constraints on {referencing} tables may reference only {allowed} tables"
            ),
            SemaError::AlterConstraintKind { name, expected } => {
                write!(f, "constraint `{}` is not {expected}", n(name))
            }
            SemaError::ConstraintNotDeferrable { name } => {
                write!(f, "constraint `{}` is not deferrable", n(name))
            }
            SemaError::IncompatibleNotValidConstraint { name } => {
                write!(
                    f,
                    "constraint `{}` conflicts with the `not valid` constraint of the same name",
                    n(name)
                )
            }
            SemaError::ValidateNotEnforced { name } => {
                write!(f, "cannot validate `not enforced` constraint `{}`", n(name))
            }
            SemaError::ExclusionOperatorNotCommutative { name } => {
                write!(f, "exclusion operator `{}` is not commutative", n(name))
            }
            SemaError::PartitionKeyNonEqualityExclusion { column, operator } => write!(
                f,
                "cannot match partition key column `{}` using non-equality operator `{}`",
                n(column),
                n(operator)
            ),
            SemaError::WithoutOverlapsNotRange { column } => write!(
                f,
                "column `{}` in `without overlaps` is not a range or multirange type",
                n(column)
            ),
            SemaError::ForeignKeyPeriodMismatch { referencing } => {
                if referencing {
                    f.write_str("foreign key uses `period` on the referencing table but not the referenced table")
                } else {
                    f.write_str("foreign key uses `period` on the referenced table but not the referencing table")
                }
            }
            SemaError::ForeignKeyPeriodNotRange { column } => write!(
                f,
                "foreign key `period` column `{}` is not a range or multirange type",
                n(column)
            ),
            SemaError::UsingResultType {
                column,
                found,
                expected,
            } => write!(
                f,
                "result of `using` for column `{}` cannot be cast automatically from `{}` to `{}`",
                n(column),
                self.ty(found),
                self.ty(expected)
            ),
            SemaError::DropNotNullRequired { column, reason } => write!(
                f,
                "cannot drop not null from column `{}` because it is {reason}",
                n(column)
            ),
            SemaError::UnsuitableConstraintIndex { index, reason } => write!(
                f,
                "index `{}` cannot be used for this constraint because it {reason}",
                n(index)
            ),
            SemaError::UnsuitableReplicaIdentityIndex { index, reason } => write!(
                f,
                "index `{}` cannot be used as replica identity because it {reason}",
                n(index)
            ),
            SemaError::DropExpressionOnly { column } => write!(
                f,
                "cannot drop the expression of column `{}` from only the parent table",
                n(column)
            ),
            SemaError::DropExpressionInherited { column } => write!(
                f,
                "cannot drop the expression of inherited column `{}`",
                n(column)
            ),
            SemaError::AddIdentityConflict { column, reason } => write!(
                f,
                "cannot add an identity to column `{}` because it {reason}",
                n(column)
            ),
            SemaError::UnsupportedColumnStorage {
                column,
                ty,
                storage,
            } => write!(
                f,
                "column `{}` of type `{}` cannot use `{storage}` storage",
                n(column),
                self.ty(ty)
            ),
            SemaError::UnsupportedColumnCompression { column, ty } => write!(
                f,
                "column `{}` of type `{}` does not support compression",
                n(column),
                self.ty(ty)
            ),
            SemaError::UnknownOption { name } => write!(f, "unknown option `{}`", n(name)),
            SemaError::ConflictingNullability { column, table } => write!(
                f,
                "conflicting `null`/`not null` declarations for column `{}.{}`",
                n(table),
                n(column)
            ),
        }
    }
}

fn dml_verb(event: RuleEvent) -> &'static str {
    match event {
        RuleEvent::Insert => "insert into",
        RuleEvent::Update => "update",
        RuleEvent::Delete => "delete from",
        RuleEvent::Select => "select from",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TriggerDefinitionProblem {
    TruncateForEachRow,
    TransitionTablesNotAfter,
    TransitionTablesMultipleEvents,
    NewTableEvent,
    OldTableEvent,
    TruncateTransitionTables,
    TransitionTablesColumnList,
    InsteadOfForEachStatement,
    InsteadOfWhen,
    InsteadOfColumnList,
    RepeatedOldTable,
    RepeatedNewTable,
    SameTransitionTableName,
}

impl fmt::Display for TriggerDefinitionProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            TriggerDefinitionProblem::TruncateForEachRow => {
                "`truncate` triggers cannot be `for each row`"
            }
            TriggerDefinitionProblem::TransitionTablesNotAfter => {
                "transition tables can only be used with `after` triggers"
            }
            TriggerDefinitionProblem::TransitionTablesMultipleEvents => {
                "transition tables cannot be used with triggers on more than one event"
            }
            TriggerDefinitionProblem::NewTableEvent => {
                "`new table` can only be used with `insert` or `update` triggers"
            }
            TriggerDefinitionProblem::OldTableEvent => {
                "`old table` can only be used with `delete` or `update` triggers"
            }
            TriggerDefinitionProblem::TruncateTransitionTables => {
                "`truncate` triggers cannot use transition tables"
            }
            TriggerDefinitionProblem::TransitionTablesColumnList => {
                "transition tables cannot be used with column-specific triggers"
            }
            TriggerDefinitionProblem::InsteadOfForEachStatement => {
                "`instead of` triggers must be `for each row`"
            }
            TriggerDefinitionProblem::InsteadOfWhen => {
                "`instead of` triggers cannot have `when` conditions"
            }
            TriggerDefinitionProblem::InsteadOfColumnList => {
                "`instead of` triggers cannot have column lists"
            }
            TriggerDefinitionProblem::RepeatedOldTable => {
                "`old table` cannot be specified more than once"
            }
            TriggerDefinitionProblem::RepeatedNewTable => {
                "`new table` cannot be specified more than once"
            }
            TriggerDefinitionProblem::SameTransitionTableName => {
                "`old table` and `new table` cannot have the same name"
            }
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DomainConstraintProblem {
    CheckNoInherit,
    NotNullNoInherit,
    MultipleDefaults,
    ConflictingNullability,
    RedundantNotNull,
}

impl fmt::Display for DomainConstraintProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            DomainConstraintProblem::CheckNoInherit => {
                "check constraints for domains cannot be `no inherit`"
            }
            DomainConstraintProblem::NotNullNoInherit => {
                "not-null constraints for domains cannot be `no inherit`"
            }
            DomainConstraintProblem::MultipleDefaults => "domains cannot have multiple defaults",
            DomainConstraintProblem::ConflictingNullability => {
                "conflicting `null` and `not null` constraints"
            }
            DomainConstraintProblem::RedundantNotNull => "redundant `not null` constraint",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RecursiveCteProblem {
    Form,
    NonRecursiveReference,
    OrderBy,
    Limit,
    Offset,
    Locking,
    Aggregate,
    MultipleReferences,
    Subquery,
    OuterJoin,
}

impl fmt::Display for RecursiveCteProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            RecursiveCteProblem::Form => {
                "must be a `union` of a non-recursive term and a recursive term"
            }
            RecursiveCteProblem::NonRecursiveReference => {
                "must not be referenced within its non-recursive term"
            }
            RecursiveCteProblem::OrderBy => "must not use `order by`",
            RecursiveCteProblem::Limit => "must not use `limit`",
            RecursiveCteProblem::Offset => "must not use `offset`",
            RecursiveCteProblem::Locking => "must not use a locking clause",
            RecursiveCteProblem::Aggregate => {
                "must not use aggregate functions in its recursive term"
            }
            RecursiveCteProblem::MultipleReferences => "must not be referenced more than once",
            RecursiveCteProblem::Subquery => "must not be referenced within a subquery",
            RecursiveCteProblem::OuterJoin => "must not be referenced within an outer join",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AggregateDefinitionProblem {
    MissingStype,
    MissingSfunc,
    SortopArgCount,
    HypotheticalNotOrderedSet,
    RedundantBasetype,
    InvalidFinalfuncModify,
    MsfuncWithoutMstype,
    MstypeWithoutMsfunc,
}

impl fmt::Display for AggregateDefinitionProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            AggregateDefinitionProblem::MissingStype => "aggregate is missing `stype`",
            AggregateDefinitionProblem::MissingSfunc => "aggregate is missing `sfunc`",
            AggregateDefinitionProblem::SortopArgCount => {
                "`sortop` can only be specified for single-argument aggregates"
            }
            AggregateDefinitionProblem::HypotheticalNotOrderedSet => {
                "only ordered-set aggregates can be hypothetical"
            }
            AggregateDefinitionProblem::RedundantBasetype => {
                "`basetype` is redundant with the aggregate argument list"
            }
            AggregateDefinitionProblem::InvalidFinalfuncModify => {
                "`finalfunc_modify` must be `read_only`, `shareable`, or `read_write`"
            }
            AggregateDefinitionProblem::MsfuncWithoutMstype => {
                "`msfunc` is specified without `mstype`"
            }
            AggregateDefinitionProblem::MstypeWithoutMsfunc => {
                "`mstype` is specified without `msfunc`"
            }
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PowerDomainProblem {
    FractionalExponent,
    NegativeExponent,
}

impl fmt::Display for PowerDomainProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            PowerDomainProblem::FractionalExponent => {
                "a fractional exponent requires a nonnegative base"
            }
            PowerDomainProblem::NegativeExponent => "a negative exponent requires a nonzero base",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ConstantArgumentProblem {
    NegativeSquareRoot,
    NonPositiveBucketCount,
    NanBounds,
    EqualBounds,
    NegativeFactorial,
    BelowOne,
    NulCharacter,
    NegativeCharacterCode,
    InvalidCharacterCode,
    NanTimestamp,
    OutsideUnitRange,
    LogarithmOfZero,
    LogarithmOfNegative,
    LogarithmOfNonPositive,
    ZeroFieldPosition,
    NegativeSubstringLength,
    BitIndexOutOfRange,
    ByteIndexOutOfRange,
    InvalidBitValue,
    MultidimensionalArray,
    SearchMultidimensional,
    RemoveFromMultidimensional,
    LowerBoundsLength,
    NegativeArrayDimension,
    ArrayTooLarge,
    InvalidHex,
    InvalidBase64,
    InvalidBase64Url,
    UnsupportedEncoding,
    InvalidWeight,
    InvalidUnicodeEscape,
    InvalidCodePoint,
    InvalidSurrogatePair,
}

impl fmt::Display for ConstantArgumentProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            ConstantArgumentProblem::NegativeSquareRoot => {
                "square root requires a nonnegative value"
            }
            ConstantArgumentProblem::NonPositiveBucketCount => {
                "bucket count must be greater than zero"
            }
            ConstantArgumentProblem::NanBounds => "lower and upper bounds must not be NaN",
            ConstantArgumentProblem::EqualBounds => "lower and upper bounds must be different",
            ConstantArgumentProblem::NegativeFactorial => {
                "factorial requires a nonnegative integer"
            }
            ConstantArgumentProblem::BelowOne => "value must be at least 1",
            ConstantArgumentProblem::NulCharacter => "NUL is not allowed in text",
            ConstantArgumentProblem::NegativeCharacterCode => "character code must be positive",
            ConstantArgumentProblem::InvalidCharacterCode => {
                "character code must be a Unicode scalar value"
            }
            ConstantArgumentProblem::NanTimestamp => "timestamp input must not be NaN",
            ConstantArgumentProblem::OutsideUnitRange => "value must be between -1 and 1",
            ConstantArgumentProblem::LogarithmOfZero => "logarithm is undefined at zero",
            ConstantArgumentProblem::LogarithmOfNegative => "logarithm requires a positive value",
            ConstantArgumentProblem::LogarithmOfNonPositive => {
                "logarithm requires positive arguments"
            }
            ConstantArgumentProblem::ZeroFieldPosition => "field position must not be zero",
            ConstantArgumentProblem::NegativeSubstringLength => {
                "substring length must not be negative"
            }
            ConstantArgumentProblem::BitIndexOutOfRange => "bit index is outside the value",
            ConstantArgumentProblem::ByteIndexOutOfRange => "byte index is outside the value",
            ConstantArgumentProblem::InvalidBitValue => "bit value must be 0 or 1",
            ConstantArgumentProblem::MultidimensionalArray => {
                "array must be empty or one-dimensional"
            }
            ConstantArgumentProblem::SearchMultidimensional => {
                "cannot search multidimensional arrays"
            }
            ConstantArgumentProblem::RemoveFromMultidimensional => {
                "cannot remove elements from multidimensional arrays"
            }
            ConstantArgumentProblem::LowerBoundsLength => {
                "dimension and lower bound arrays have different lengths"
            }
            ConstantArgumentProblem::NegativeArrayDimension => {
                "array dimensions must not be negative"
            }
            ConstantArgumentProblem::ArrayTooLarge => "array size exceeds the maximum allowed",
            ConstantArgumentProblem::InvalidHex => "input is not valid hexadecimal text",
            ConstantArgumentProblem::InvalidBase64 => "input is not valid base64 text",
            ConstantArgumentProblem::InvalidBase64Url => "input is not valid base64url text",
            ConstantArgumentProblem::UnsupportedEncoding => "unsupported binary encoding",
            ConstantArgumentProblem::InvalidWeight => "weight must be one of `A`, `B`, `C`, or `D`",
            ConstantArgumentProblem::InvalidUnicodeEscape => "invalid Unicode escape",
            ConstantArgumentProblem::InvalidCodePoint => "invalid Unicode code point",
            ConstantArgumentProblem::InvalidSurrogatePair => "invalid Unicode surrogate pair",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DropNotNullReason {
    PrimaryKey,
    Identity,
    ParentNotNull,
}

impl fmt::Display for DropNotNullReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            DropNotNullReason::PrimaryKey => "in a primary key",
            DropNotNullReason::Identity => "an identity column",
            DropNotNullReason::ParentNotNull => "not null in a parent table",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UnsuitableIndexReason {
    NotUnique,
    Partial,
    Expressions,
    Deferrable,
    NullableColumn,
    Partitioned,
    OtherTable,
    NullsNotDistinct,
}

impl fmt::Display for UnsuitableIndexReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            UnsuitableIndexReason::NotUnique => "is not unique",
            UnsuitableIndexReason::Partial => "is partial",
            UnsuitableIndexReason::Expressions => "contains expressions",
            UnsuitableIndexReason::Deferrable => "is not immediate",
            UnsuitableIndexReason::NullableColumn => "has a nullable column",
            UnsuitableIndexReason::Partitioned => {
                "is on a partitioned table, which does not support `using index`"
            }
            UnsuitableIndexReason::OtherTable => "belongs to a different table",
            UnsuitableIndexReason::NullsNotDistinct => "uses `nulls not distinct`",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum IdentityConflict {
    AlreadyIdentity,
    HasDefault,
}

impl fmt::Display for IdentityConflict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            IdentityConflict::AlreadyIdentity => "is already an identity column",
            IdentityConflict::HasDefault => "already has a default value",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PolicyClause {
    Using,
    WithCheck,
}

impl fmt::Display for PolicyClause {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            PolicyClause::Using => "using",
            PolicyClause::WithCheck => "with check",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PolicyCommand {
    Insert,
    Select,
    Delete,
}

impl fmt::Display for PolicyCommand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            PolicyCommand::Insert => "insert",
            PolicyCommand::Select => "select",
            PolicyCommand::Delete => "delete",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MaterializedViewAction {
    AlterColumnAddGenerated,
    AlterColumnDropDefault,
    AlterColumnDropExpression,
    AlterColumnDropIdentity,
    AlterColumnDropNotNull,
    AlterColumnInherit,
    AlterColumnNoInherit,
    AlterColumnRestart,
    AlterColumnSetDefault,
    AlterColumnSetExpression,
    AlterColumnSetGenerated,
    AlterColumnSetNotNull,
    AlterColumnSetOptions,
    AlterColumnSet,
    AlterColumnType,
    AddColumn,
    AddConstraint,
    AlterConstraint,
    Options,
    AttachPartition,
    DetachPartition,
    DisableRls,
    DisableRule,
    DisableTrigger,
    DropColumn,
    DropConstraint,
    EnableAlwaysRule,
    EnableAlwaysTrigger,
    EnableReplicaRule,
    EnableReplicaTrigger,
    EnableRls,
    EnableRule,
    EnableTrigger,
    ForceRls,
    Inherit,
    MergePartitions,
    NoForceRls,
    NoInherit,
    NotOf,
    Of,
    RenameConstraint,
    SetLogged,
    SetUnlogged,
    SetWithoutOids,
    SplitPartition,
    ValidateConstraint,
}

impl fmt::Display for MaterializedViewAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            MaterializedViewAction::AlterColumnAddGenerated => "alter column ... add generated",
            MaterializedViewAction::AlterColumnDropDefault => "alter column ... drop default",
            MaterializedViewAction::AlterColumnDropExpression => "alter column ... drop expression",
            MaterializedViewAction::AlterColumnDropIdentity => "alter column ... drop identity",
            MaterializedViewAction::AlterColumnDropNotNull => "alter column ... drop not null",
            MaterializedViewAction::AlterColumnInherit => "alter column ... inherit",
            MaterializedViewAction::AlterColumnNoInherit => "alter column ... no inherit",
            MaterializedViewAction::AlterColumnRestart => "alter column ... restart",
            MaterializedViewAction::AlterColumnSetDefault => "alter column ... set default",
            MaterializedViewAction::AlterColumnSetExpression => "alter column ... set expression",
            MaterializedViewAction::AlterColumnSetGenerated => "alter column ... set generated",
            MaterializedViewAction::AlterColumnSetNotNull => "alter column ... set not null",
            MaterializedViewAction::AlterColumnSetOptions => "alter column ... set options",
            MaterializedViewAction::AlterColumnSet => "alter column ... set",
            MaterializedViewAction::AlterColumnType => "alter column ... type",
            MaterializedViewAction::AddColumn => "add column",
            MaterializedViewAction::AddConstraint => "add constraint",
            MaterializedViewAction::AlterConstraint => "alter constraint",
            MaterializedViewAction::Options => "options",
            MaterializedViewAction::AttachPartition => "attach partition",
            MaterializedViewAction::DetachPartition => "detach partition",
            MaterializedViewAction::DisableRls => "disable row level security",
            MaterializedViewAction::DisableRule => "disable rule",
            MaterializedViewAction::DisableTrigger => "disable trigger",
            MaterializedViewAction::DropColumn => "drop column",
            MaterializedViewAction::DropConstraint => "drop constraint",
            MaterializedViewAction::EnableAlwaysRule => "enable always rule",
            MaterializedViewAction::EnableAlwaysTrigger => "enable always trigger",
            MaterializedViewAction::EnableReplicaRule => "enable replica rule",
            MaterializedViewAction::EnableReplicaTrigger => "enable replica trigger",
            MaterializedViewAction::EnableRls => "enable row level security",
            MaterializedViewAction::EnableRule => "enable rule",
            MaterializedViewAction::EnableTrigger => "enable trigger",
            MaterializedViewAction::ForceRls => "force row level security",
            MaterializedViewAction::Inherit => "inherit",
            MaterializedViewAction::MergePartitions => "merge partitions",
            MaterializedViewAction::NoForceRls => "no force row level security",
            MaterializedViewAction::NoInherit => "no inherit",
            MaterializedViewAction::NotOf => "not of",
            MaterializedViewAction::Of => "of",
            MaterializedViewAction::RenameConstraint => "rename constraint",
            MaterializedViewAction::SetLogged => "set logged",
            MaterializedViewAction::SetUnlogged => "set unlogged",
            MaterializedViewAction::SetWithoutOids => "set without oids",
            MaterializedViewAction::SplitPartition => "split partition",
            MaterializedViewAction::ValidateConstraint => "validate constraint",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AlterTableSubcommand {
    SetTablespace,
    SetAccessMethod,
}

impl fmt::Display for AlterTableSubcommand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            AlterTableSubcommand::SetTablespace => "set tablespace",
            AlterTableSubcommand::SetAccessMethod => "set access method",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ModifiedType {
    Varchar,
    Bpchar,
    Bit,
    Varbit,
    Numeric,
    Vector,
}

impl fmt::Display for ModifiedType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            ModifiedType::Varchar => "varchar",
            ModifiedType::Bpchar => "bpchar",
            ModifiedType::Bit => "bit",
            ModifiedType::Varbit => "varbit",
            ModifiedType::Numeric => "numeric",
            ModifiedType::Vector => "vector",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TypeModifierPart {
    Length,
    Precision,
    Scale,
    Dimensions,
}

impl fmt::Display for TypeModifierPart {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            TypeModifierPart::Length => "length",
            TypeModifierPart::Precision => "precision",
            TypeModifierPart::Scale => "scale",
            TypeModifierPart::Dimensions => "dimensions",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum IndexFeature {
    IncludedColumns,
    Multicolumn,
    Ordering,
    NullsOrdering,
}

impl fmt::Display for IndexFeature {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            IndexFeature::IncludedColumns => "included columns",
            IndexFeature::Multicolumn => "multicolumn indexes",
            IndexFeature::Ordering => "`asc`/`desc` options",
            IndexFeature::NullsOrdering => "`nulls first`/`nulls last` options",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum IncludedColumnProperty {
    Expressions,
    Collations,
    OperatorClasses,
    OrderingOptions,
}

impl fmt::Display for IncludedColumnProperty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            IncludedColumnProperty::Expressions => "expressions",
            IncludedColumnProperty::Collations => "collations",
            IncludedColumnProperty::OperatorClasses => "operator classes",
            IncludedColumnProperty::OrderingOptions => "ordering options",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RoutineAttribute {
    CalledOnNullInput,
    Cost,
    Leakproof,
    NotLeakproof,
    Parallel,
    ReturnsNullOnNullInput,
    Rows,
    Strict,
    Support,
    Immutable,
    Stable,
    Volatile,
    Window,
}

impl fmt::Display for RoutineAttribute {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            RoutineAttribute::CalledOnNullInput => "called on null input",
            RoutineAttribute::Cost => "cost",
            RoutineAttribute::Leakproof => "leakproof",
            RoutineAttribute::NotLeakproof => "not leakproof",
            RoutineAttribute::Parallel => "parallel",
            RoutineAttribute::ReturnsNullOnNullInput => "returns null on null input",
            RoutineAttribute::Rows => "rows",
            RoutineAttribute::Strict => "strict",
            RoutineAttribute::Support => "support",
            RoutineAttribute::Immutable => "immutable",
            RoutineAttribute::Stable => "stable",
            RoutineAttribute::Volatile => "volatile",
            RoutineAttribute::Window => "window",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FunctionEstimate {
    Rows,
    Cost,
}

impl fmt::Display for FunctionEstimate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            FunctionEstimate::Rows => "rows",
            FunctionEstimate::Cost => "cost",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SequenceBound {
    MaxValue,
    MinValue,
}

impl fmt::Display for SequenceBound {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            SequenceBound::MaxValue => "maxvalue",
            SequenceBound::MinValue => "minvalue",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SequenceIntType {
    Int2,
    Int4,
    Int8,
}

impl fmt::Display for SequenceIntType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            SequenceIntType::Int2 => "int2",
            SequenceIntType::Int4 => "int4",
            SequenceIntType::Int8 => "int8",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TransitionRelation {
    Old,
    New,
}

impl fmt::Display for TransitionRelation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            TransitionRelation::Old => "old",
            TransitionRelation::New => "new",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RelationEvent {
    Insert,
    Delete,
    Select,
}

impl fmt::Display for RelationEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            RelationEvent::Insert => "insert",
            RelationEvent::Delete => "delete",
            RelationEvent::Select => "select",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CycleColumn {
    SearchSequence,
    CycleMark,
    CyclePath,
}

impl fmt::Display for CycleColumn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            CycleColumn::SearchSequence => "search sequence",
            CycleColumn::CycleMark => "cycle mark",
            CycleColumn::CyclePath => "cycle path",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum JsonBehaviorClause {
    OnError,
    OnEmpty,
}

impl fmt::Display for JsonBehaviorClause {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            JsonBehaviorClause::OnError => "on error",
            JsonBehaviorClause::OnEmpty => "on empty",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum JsonBehaviorFunction {
    Exists,
    Query,
    Value,
}

impl fmt::Display for JsonBehaviorFunction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            JsonBehaviorFunction::Exists => "json_exists",
            JsonBehaviorFunction::Query => "json_query",
            JsonBehaviorFunction::Value => "json_value",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RoleOptionName {
    Admin,
    ConnectionLimit,
    Password,
    InRole,
    Inherit,
    Role,
    Sysid,
    ValidUntil,
    Superuser,
    Createdb,
    Createrole,
    Login,
    Replication,
    Bypassrls,
}

impl fmt::Display for RoleOptionName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            RoleOptionName::Admin => "admin",
            RoleOptionName::ConnectionLimit => "connection limit",
            RoleOptionName::Password => "password",
            RoleOptionName::InRole => "in role",
            RoleOptionName::Inherit => "inherit",
            RoleOptionName::Role => "role",
            RoleOptionName::Sysid => "sysid",
            RoleOptionName::ValidUntil => "valid until",
            RoleOptionName::Superuser => "superuser",
            RoleOptionName::Createdb => "createdb",
            RoleOptionName::Createrole => "createrole",
            RoleOptionName::Login => "login",
            RoleOptionName::Replication => "replication",
            RoleOptionName::Bypassrls => "bypassrls",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SpecialRoleContext {
    Rename,
    DropRole,
}

impl fmt::Display for SpecialRoleContext {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            SpecialRoleContext::Rename => "`rename`",
            SpecialRoleContext::DropRole => "`drop role`",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CursorOptionName {
    WithHold,
    Scroll,
    Insensitive,
}

impl fmt::Display for CursorOptionName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            CursorOptionName::WithHold => "with hold",
            CursorOptionName::Scroll => "scroll",
            CursorOptionName::Insensitive => "insensitive",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ConstraintKindName {
    Unique,
    PrimaryKey,
    Exclusion,
    ForeignKey,
}

impl fmt::Display for ConstraintKindName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            ConstraintKindName::Unique => "unique constraints",
            ConstraintKindName::PrimaryKey => "primary keys",
            ConstraintKindName::Exclusion => "exclusion constraints",
            ConstraintKindName::ForeignKey => "foreign key constraints",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PublicationTableClause {
    ColumnLists,
    Where,
}

impl fmt::Display for PublicationTableClause {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            PublicationTableClause::ColumnLists => "column lists",
            PublicationTableClause::Where => "`where` clauses",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TablePersistence {
    Permanent,
    Unlogged,
    Temporary,
}

impl fmt::Display for TablePersistence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            TablePersistence::Permanent => "permanent",
            TablePersistence::Unlogged => "unlogged",
            TablePersistence::Temporary => "temporary",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AllowedPersistence {
    Permanent,
    PermanentOrUnlogged,
    Temporary,
}

impl AllowedPersistence {
    pub(crate) fn for_referencing(referencing: TablePersistence) -> AllowedPersistence {
        match referencing {
            TablePersistence::Permanent => AllowedPersistence::Permanent,
            TablePersistence::Unlogged => AllowedPersistence::PermanentOrUnlogged,
            TablePersistence::Temporary => AllowedPersistence::Temporary,
        }
    }

    pub(crate) fn permits(self, referenced: TablePersistence) -> bool {
        match self {
            AllowedPersistence::Permanent => referenced == TablePersistence::Permanent,
            AllowedPersistence::PermanentOrUnlogged => referenced != TablePersistence::Temporary,
            AllowedPersistence::Temporary => referenced == TablePersistence::Temporary,
        }
    }
}

impl fmt::Display for AllowedPersistence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            AllowedPersistence::Permanent => "permanent",
            AllowedPersistence::PermanentOrUnlogged => "permanent or unlogged",
            AllowedPersistence::Temporary => "temporary",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ExpectedConstraint {
    ForeignKey,
    NotNull,
    ForeignKeyOrCheck,
}

impl fmt::Display for ExpectedConstraint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            ExpectedConstraint::ForeignKey => "a foreign key constraint",
            ExpectedConstraint::NotNull => "a not-null constraint",
            ExpectedConstraint::ForeignKeyOrCheck => "a foreign key or check constraint",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ToastedStorage {
    External,
    Extended,
    Main,
}

impl fmt::Display for ToastedStorage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            ToastedStorage::External => "external",
            ToastedStorage::Extended => "extended",
            ToastedStorage::Main => "main",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BodyLanguage {
    Sql,
    Internal,
}

impl fmt::Display for BodyLanguage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            BodyLanguage::Sql => "sql",
            BodyLanguage::Internal => "internal",
        })
    }
}
