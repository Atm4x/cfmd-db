//! Compile-time public API contract for the Carrier Native object-first SDK.

use std::path::Path;

use cfmd::dynamic::{Query, RelationId, WatchEvent};
use cfmd::{
    CfmdEntity, CfmdSchema, Context, ContextAdmission, Database, DatabaseBuilder, Diagnostic,
    EntitySet, Error, ErrorDiagnosticExt, ExternalFreshness, Id, Many, NativeQueryWatch529,
    Object, ObjectQuery, Plan, PrincipalId, QueryNodeId, QuerySource, RecoveryAuthority,
    RecoveryDiagnostic, RecoveryOperation, RecoveryReason, Ref, Result, Schema, SourcePlan479,
    Storage, TransactionId,
};

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "contract.item", authoritative)]
struct ContractItem {
    #[cfmd(id)]
    id: Id<ContractItem>,
    name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "contract.parent", authoritative)]
struct ContractParent {
    #[cfmd(id)]
    id: Id<ContractParent>,
    name: String,
    children: Many<ContractChild>,
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "contract.child", authoritative)]
struct ContractChild {
    #[cfmd(id)]
    id: Id<ContractChild>,
}

#[derive(CfmdSchema)]
struct ContractSchema {
    items: EntitySet<ContractItem>,
    parents: EntitySet<ContractParent>,
    children: EntitySet<ContractChild>,
}

fn database_builder(path: &Path) -> DatabaseBuilder {
    Database::builder(path)
}

fn context_admission(database: &Database) -> Result<ContextAdmission> {
    database.begin_context()
}

fn scoped_context_api(database: &Database) -> Result<()> {
    let context: Context<ContractSchema> = database.context::<ContractSchema>()?
        .with_idempotency_key(TransactionId::new(540_001))?;
    context.add_in(
        |schema| &schema.items,
        ContractItem {
            id: Id::new(1),
            name: "contract".to_owned(),
        },
    )?;
    let _ = context.commit()?;
    Ok(())
}

fn public_types_exist(
    _storage: Storage,
    _schema: Schema,
    _plan: Option<Plan>,
    _source_plan: Option<SourcePlan479>,
    _watch: Option<NativeQueryWatch529>,
    _watch_event: Option<WatchEvent>,
    _principal: PrincipalId,
    _reference: Ref<ContractItem>,
) {
}

fn recovery_types_exist(
    _recovery: Option<RecoveryDiagnostic>,
    _operation: RecoveryOperation,
    _authority: RecoveryAuthority,
    _reason: RecoveryReason,
) {
}

fn external_freshness_type_exists(_freshness: Option<ExternalFreshness>) {}

#[test]
fn carrier_native_public_contract_compiles() {
    let _ = database_builder as fn(&Path) -> DatabaseBuilder;
    let _ = context_admission as fn(&Database) -> Result<ContextAdmission>;
    let _ = scoped_context_api as fn(&Database) -> Result<()>;
    let _ = public_types_exist;
    let _ = recovery_types_exist;
    let _ = external_freshness_type_exists;
    let _ = |error: &Error| -> Diagnostic { error.diagnostic() };
    let query = Query::scan(RelationId::new(1));
    let _: (QueryNodeId, QuerySource) = (query.node_id(), query.source());
    let _ = |query: &ObjectQuery<ContractItem>| -> (QueryNodeId, QuerySource) {
        (query.node_id(), query.source())
    };
    let _ = |reference: &Ref<ContractItem>| -> Result<ObjectQuery<ContractItem>> {
        reference.query()
    };
    let _ = |many: &Many<ContractChild>| -> Result<ObjectQuery<ContractChild>> {
        many.query()
    };
    assert_eq!(ContractParent::fields().len(), 2);
    assert_eq!(ContractParent::many_fields().len(), 1);
    let _ = ContractParent::cfmd_new
        as fn(Id<ContractParent>, String, Many<ContractChild>) -> ContractParent;
}
