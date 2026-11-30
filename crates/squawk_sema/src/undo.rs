use smallvec::SmallVec;
use squawk_syntax::SyntaxNodePtr;

use crate::arena::IdxRange;
use crate::column_exprs::{ColumnExpr, ColumnKey};
use crate::dependency_graph::Object;
use crate::file::InIrFile;
use crate::inheritance_graph::Inheritance;
use crate::interner::Name;
use crate::ir::{
    AccessMethodId, ArrayOwner, CastId, CollationId, Columns, ConstraintId, ConstraintKind,
    ConversionId, CursorId, DatabaseId, EnumLabelId, EventTriggerId, ExtensionId,
    ForeignDataWrapperId, FunctionId, GraphElementId, GraphLabelId, GraphPropertyId, IndexId,
    LanguageId, MemberOwner, OperatorClassId, OperatorFamilyId, OperatorFamilyMemberId, OperatorId,
    PolicyId, PublicationId, RoleId, RuleEnabled, RuleId, SavepointId, SchemaId, SequenceOwner,
    ServerId, StatisticsId, Subscript, SubscriptResults, SubscriptionId, TableId, TablespaceId,
    TextSearchId, TransactionId, TransformId, TransformKey, TriggerId, Type, TypeId,
};
use crate::partition_bound::PartitionKey;

pub(crate) struct OpenTransaction {
    pub(crate) id: Option<TransactionId>,
    pub(crate) snapshot: Snapshot,
}

pub(crate) struct OpenSavepoint {
    pub(crate) id: SavepointId,
    pub(crate) snapshot: Snapshot,
}

#[derive(Clone)]
pub(crate) struct SearchPaths {
    pub(crate) current: SmallVec<[Name; 4]>,
    pub(crate) session: SmallVec<[Name; 4]>,
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Identity {
    pub(crate) role: Option<Name>,
    pub(crate) session_user: Option<Name>,
}

#[derive(Clone)]
pub(crate) struct Snapshot {
    pub(crate) search_path: SearchPaths,
    pub(crate) identity: Identity,
    pub(crate) session_identity: Identity,
    pub(crate) undo_len: usize,
    pub(crate) tables: TableId,
    pub(crate) types: TypeId,
    pub(crate) indexes: IndexId,
    pub(crate) constraints: ConstraintId,
    pub(crate) triggers: TriggerId,
    pub(crate) rules: RuleId,
    pub(crate) roles: RoleId,
    pub(crate) policies: PolicyId,
    pub(crate) access_methods: AccessMethodId,
    pub(crate) event_triggers: EventTriggerId,
    pub(crate) languages: LanguageId,
    pub(crate) foreign_data_wrappers: ForeignDataWrapperId,
    pub(crate) servers: ServerId,
    pub(crate) conversions: ConversionId,
    pub(crate) operator_families: OperatorFamilyId,
    pub(crate) operator_classes: OperatorClassId,
    pub(crate) statistics: StatisticsId,
    pub(crate) text_search: TextSearchId,
    pub(crate) publications: PublicationId,
    pub(crate) subscriptions: SubscriptionId,
    pub(crate) graph_elements: GraphElementId,
    pub(crate) graph_labels: GraphLabelId,
    pub(crate) enum_labels: EnumLabelId,
    pub(crate) graph_properties: GraphPropertyId,
    pub(crate) collations: CollationId,
    pub(crate) tablespaces: TablespaceId,
    pub(crate) databases: DatabaseId,
    pub(crate) schemas: SchemaId,
    pub(crate) extensions: ExtensionId,
    pub(crate) operators: OperatorId,
    pub(crate) functions: FunctionId,
    pub(crate) casts: CastId,
    pub(crate) transforms: TransformId,
    pub(crate) cursors: CursorId,
    pub(crate) operator_family_members: OperatorFamilyMemberId,
}

pub(crate) enum Undo {
    DropTable(TableId),
    DropType(TypeId),
    DropIndex(IndexId),
    DropConstraint(ConstraintId),
    DropTrigger(TriggerId),
    DropRule(RuleId),
    RuleEnabled(RuleId, RuleEnabled),
    DropRole(RoleId),
    DropPolicy(PolicyId),
    DropAccessMethod(AccessMethodId),
    DropEventTrigger(EventTriggerId),
    DropLanguage(LanguageId),
    DropForeignDataWrapper(ForeignDataWrapperId),
    DropServer(ServerId),
    DropConversion(ConversionId),
    DropFunction(FunctionId),
    DropSchema(SchemaId),
    RenameSchema(Name, Name),
    DropOperatorFamily(OperatorFamilyId),
    DropOperatorClass(OperatorClassId),
    DropStatistics(StatisticsId),
    DropTextSearch(TextSearchId),
    DropPublication(PublicationId),
    DropSubscription(SubscriptionId),
    DropGraphElement(GraphElementId),
    DropGraphLabel(GraphLabelId),
    DropGraphProperty(GraphPropertyId),
    DropCollation(CollationId),
    DropTablespace(TablespaceId),
    DropDatabase(DatabaseId),
    DropExtension(ExtensionId),
    DropOperator(OperatorId),
    DropCast(CastId),
    DropTransform(TransformKey, TransformId),
    TableColumns(TableId, Columns),
    ColumnExpr(ColumnKey, Option<ColumnExpr>),
    DropOperatorFamilyMember(OperatorFamilyMemberId),
    MemberOwner(OperatorFamilyMemberId, MemberOwner),
    MoveTable(TableId, Name, Name, InIrFile<SyntaxNodePtr>),
    MoveIndex(IndexId, Name, Name, InIrFile<SyntaxNodePtr>),
    MoveEnumLabel(EnumLabelId, Name, InIrFile<SyntaxNodePtr>),
    MoveExtension(ExtensionId, Name),
    MoveObjectSchema(Object, Name),
    RemoveDependency(Object, Object),
    AddInheritance(Inheritance),
    RemoveInheritance(Inheritance),
    SequenceOwner(TableId, Option<SequenceOwner>),
    ConstraintKind(ConstraintId, ConstraintKind),
    IndexKey(IndexId, Option<IdxRange<Name>>),
    PartitionKey(TableId, PartitionKey),
    ColumnDep(usize, Name),
    GeneratedColumnDep(usize, Name),
    IndexColumns(IndexId, IdxRange<Name>),
    IndexParent(IndexId, Option<IndexId>),
    TypeColumns(TypeId, Columns),
    TableOfType(TableId, Option<TypeId>),
    TypeSubscript(TypeId, Option<Subscript>, SubscriptResults),
    FinishShellType(TypeId, Box<Type>),
    MoveType(TypeId, Name, Name, InIrFile<SyntaxNodePtr>),
    ArrayName(ArrayOwner, Option<Name>),
}
