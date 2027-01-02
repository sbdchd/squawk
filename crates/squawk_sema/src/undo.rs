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
    IndexKey, LanguageId, MemberOwner, OperatorClassId, OperatorFamilyId, OperatorFamilyMemberId,
    OperatorId, PolicyId, PublicationId, ReplicaIdentity, RoleId, RuleEnabled, RuleId, SavepointId,
    SchemaId, SequenceOwner, ServerId, StatisticsId, Subscript, SubscriptResults, SubscriptionId,
    TableId, TablespaceId, TextSearchId, TransactionId, TransformId, TransformKey, TriggerId, Type,
    TypeId, UserMapping,
};
use crate::partition_bound::PartitionKey;
use crate::publications::PublicationUndo;

pub(crate) struct OpenTransaction {
    pub(crate) id: Option<TransactionId>,
    pub(crate) snapshot: Snapshot,
    pub(crate) read_only: bool,
    pub(crate) queried: bool,
    pub(crate) temp_access: bool,
}

pub(crate) struct OpenSavepoint {
    pub(crate) id: SavepointId,
    pub(crate) snapshot: Snapshot,
}

#[derive(Clone, Copy)]
pub(crate) enum SetScope {
    Session,
    Transaction,
}

#[derive(Clone, Copy)]
pub(crate) struct Setting<T> {
    pub(crate) current: T,
    pub(crate) session: T,
}

impl<T: Clone> Setting<T> {
    pub(crate) fn new(value: T) -> Setting<T> {
        Setting {
            current: value.clone(),
            session: value,
        }
    }

    pub(crate) fn set(&mut self, value: T, scope: SetScope, in_transaction: bool) {
        match scope {
            SetScope::Transaction => {
                if in_transaction {
                    self.current = value;
                }
            }
            SetScope::Session => {
                self.session.clone_from(&value);
                self.current = value;
            }
        }
    }

    pub(crate) fn end_transaction(&mut self) {
        self.current.clone_from(&self.session);
    }
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Identity {
    pub(crate) role: Option<Name>,
    pub(crate) session_user: Option<Name>,
}

#[derive(Clone)]
pub(crate) struct Snapshot {
    pub(crate) search_path: Setting<SmallVec<[Name; 4]>>,
    pub(crate) check_function_bodies: Setting<bool>,
    pub(crate) identity: Setting<Identity>,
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
    RuleEnabled {
        rule: RuleId,
        enabled: RuleEnabled,
    },
    ConstraintCreatedTriggers {
        constraint: ConstraintId,
        created_triggers: bool,
    },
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
    RenameSchema {
        from: Name,
        to: Name,
    },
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
    DropTransform {
        key: TransformKey,
        transform: TransformId,
    },
    TableColumns {
        table: TableId,
        columns: Columns,
    },
    ColumnExpr {
        key: ColumnKey,
        expression: Option<ColumnExpr>,
    },
    DropOperatorFamilyMember(OperatorFamilyMemberId),
    MemberOwner {
        member: OperatorFamilyMemberId,
        owner: MemberOwner,
    },
    MoveTable {
        table: TableId,
        schema: Name,
        name: Name,
        name_ptr: InIrFile<SyntaxNodePtr>,
    },
    MoveIndex {
        index: IndexId,
        schema: Name,
        name: Name,
        name_ptr: InIrFile<SyntaxNodePtr>,
    },
    MoveEnumLabel {
        label: EnumLabelId,
        name: Name,
        name_ptr: InIrFile<SyntaxNodePtr>,
    },
    MoveExtension {
        extension: ExtensionId,
        schema: Name,
    },
    MoveObjectSchema {
        object: Object,
        schema: Name,
    },
    RemoveDependency {
        dependent: Object,
        referenced: Object,
    },
    AddInheritance(Inheritance),
    RemoveInheritance(Inheritance),
    SequenceState {
        sequence: TableId,
        state: Option<crate::sequence::SequenceState>,
    },
    SequenceOwner {
        sequence: TableId,
        owner: Option<SequenceOwner>,
    },
    ConstraintKind {
        constraint: ConstraintId,
        kind: ConstraintKind,
    },
    IndexKey {
        index: IndexId,
        key: Option<IndexKey>,
    },
    PartitionKey {
        table: TableId,
        key: PartitionKey,
    },
    ReplicaIdentity {
        table: TableId,
        identity: Option<ReplicaIdentity>,
    },
    Publication(PublicationUndo),
    AddUserMapping(UserMapping),
    RemoveUserMapping(UserMapping),
    WrapperHandler {
        wrapper: ForeignDataWrapperId,
        previous: Option<bool>,
    },
    MaterializedViewPopulated {
        view: TableId,
        populated: bool,
    },
    ColumnDep {
        dep: usize,
        column: Name,
    },
    GeneratedColumnDep {
        dep: usize,
        column: Name,
    },
    IndexColumns {
        index: IndexId,
        columns: IdxRange<Name>,
    },
    IndexParent {
        index: IndexId,
        parent: Option<IndexId>,
    },
    TypeColumns {
        ty: TypeId,
        columns: Columns,
    },
    TableOfType {
        table: TableId,
        of_type: Option<TypeId>,
    },
    TypeSubscript {
        ty: TypeId,
        subscript: Option<Subscript>,
        results: SubscriptResults,
    },
    TypeAcceptsModifier {
        ty: TypeId,
        accepts_modifier: bool,
    },
    FinishShellType {
        ty: TypeId,
        shell: Box<Type>,
    },
    MoveType {
        ty: TypeId,
        schema: Name,
        name: Name,
        name_ptr: InIrFile<SyntaxNodePtr>,
    },
    ArrayName {
        owner: ArrayOwner,
        name: Option<Name>,
    },
}
