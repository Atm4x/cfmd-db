use cfmd::dynamic::{
    EquivalenceId, MigrationColumnRule, MigrationHistoryPolicy, MigrationModel,
    MigrationRelationRule, MigrationValueExpr, PrimitiveEquivalence, Query, RelationId,
    RelationSchema, Type, Value,
};
use cfmd::{
    CfmdEntity, CfmdSchema, CommitOutcome, Context, Database, Encryption, EncryptionKey, EntitySet,
    ErrorKind, Id, NativeQueryWatch529, Object, OwnedMany, Permission, PermissionSet, PrincipalId,
    Ref, Schema, Session, Storage, TransactionId,
};
use std::{
    future::Future,
    pin::pin,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    task::{Context as TaskContext, Poll, Waker},
};
struct Fixture(std::path::PathBuf);
impl Fixture {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let root = std::env::temp_dir().join(format!(
            "cfmd-cont1050-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&root).unwrap();
        Self(root)
    }
    fn path(&self) -> std::path::PathBuf {
        self.0.join("db")
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn profiles() -> [(Storage, Encryption); 3] {
    [
        (Storage::Directory, Encryption::None),
        (Storage::SingleFile, Encryption::None),
        (
            Storage::SingleFile,
            Encryption::aes256_gcm_siv(EncryptionKey::from_bytes([50; 32]).unwrap()),
        ),
    ]
}
fn committed(outcome: CommitOutcome) -> cfmd::RevisionId {
    match outcome {
        CommitOutcome::Committed { revision } => revision,
        other => panic!("expected publication: {other:?}"),
    }
}
fn effect(db: &Database, tx: u128) -> u128 {
    db.causal_history639()
        .unwrap()
        .entries()
        .iter()
        .find(|e| e.transaction() == TransactionId::new(tx))
        .unwrap()
        .effect_id()
}
#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont1050.child", authoritative)]
struct Child {
    #[cfmd(id)]
    id: Id<Child>,
    score: i64,
}
#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont1050.parent", authoritative)]
struct Parent {
    #[cfmd(id)]
    id: Id<Parent>,
    #[cfmd(orphan = "delete")]
    children: OwnedMany<Child>,
}
#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont1050.link", authoritative)]
struct Link {
    #[cfmd(id)]
    id: Id<Link>,
    target: Ref<Child>,
}
#[derive(CfmdSchema)]
struct Model {
    children: EntitySet<Child>,
    parents: EntitySet<Parent>,
    links: EntitySet<Link>,
}
fn assert_graph(ctx: &Context<Model>, score: i64, count: usize) {
    assert_eq!(ctx.children.require(Id::new(2)).unwrap().score, score);
    let parent = ctx.parents.require(Id::new(1)).unwrap();
    assert_eq!(parent.children.count().unwrap(), count);
    assert_eq!(
        parent
            .children
            .query()
            .unwrap()
            .where_(|c| c.score().eq(score))
            .count()
            .unwrap(),
        1
    );
    assert_eq!(
        ctx.links
            .require(Id::new(4))
            .unwrap()
            .target
            .query()
            .unwrap()
            .one()
            .unwrap()
            .score,
        score
    );
}
fn watch(db: &Database) -> NativeQueryWatch529 {
    let session = Session::new(
        PrincipalId::new(1050),
        PermissionSet::from([
            Permission::Read,
            Permission::ModelRead,
            Permission::ReadRelation(Child::relation_id()),
            Permission::Watch,
        ]),
    );
    NativeQueryWatch529::new(db.session(session), Query::scan(Child::relation_id())).unwrap()
}
#[test]
fn default_object_workflow_candidate_watch_inverse_and_cold_history() {
    for (storage, encryption) in profiles() {
        let fixture = Fixture::new();
        let path = fixture.path();
        let db: Database = Database::builder(&path)
            .storage(storage)
            .encryption(encryption.clone())
            .create_authoritative::<Model>()
            .unwrap();
        let mut subscription = watch(&db);
        assert!(subscription.initial().rows().is_empty());
        let seed = db
            .context::<Model>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(1))
            .unwrap();
        seed.parents
            .add(Parent {
                id: Id::new(1),
                children: OwnedMany::new([
                    Child {
                        id: Id::new(2),
                        score: 20,
                    },
                    Child {
                        id: Id::new(3),
                        score: 30,
                    },
                ]),
            })
            .unwrap();
        seed.links
            .add(Link {
                id: Id::new(4),
                target: Ref::new(Id::new(2)),
            })
            .unwrap();
        assert_graph(&seed, 20, 2);
        assert_eq!(db.context::<Model>().unwrap().children.count().unwrap(), 0);
        let first = committed(seed.commit().unwrap());
        assert!(
            matches!(seed.commit().unwrap(), CommitOutcome::AlreadyCommitted { revision } if revision == first)
        );
        drop(seed);
        let birth = subscription
            .try_recv_exact_transition532()
            .unwrap()
            .unwrap();
        assert_eq!(birth.target_revision(), first);
        assert_eq!(birth.inserted().len(), 2);
        let pinned = db.snapshot().unwrap();
        let mut plan: cfmd::Plan = db.plan().unwrap();
        plan.set_scalar::<Child, _, _, _>(Id::new(2), |c| c.score(), 25_i64)
            .unwrap();
        let query = Query::scan(Child::relation_id());
        let candidate = plan.candidate().unwrap();
        let expected = candidate.execute(&query).unwrap();
        assert_ne!(expected.rows(), pinned.execute(&query).unwrap().rows());
        {
            let mut wait = pin!(subscription.next_exact_transition933());
            assert!(matches!(
                wait.as_mut()
                    .poll(&mut TaskContext::from_waker(Waker::noop())),
                Poll::Pending
            ));
        }
        let second = committed(db.commit_plan(&plan, TransactionId::new(2)).unwrap());
        assert_eq!(
            db.snapshot().unwrap().execute(&query).unwrap().rows(),
            expected.rows()
        );
        assert!(
            matches!(db.commit_plan(&plan, TransactionId::new(2)).unwrap(), CommitOutcome::AlreadyCommitted { revision } if revision == second)
        );
        {
            let mut wait = pin!(subscription.next_exact_transition933());
            let Poll::Ready(Ok(event)) = wait
                .as_mut()
                .poll(&mut TaskContext::from_waker(Waker::noop()))
            else {
                panic!("exact watch missed committed revision")
            };
            assert_eq!(event.source_revision(), first);
            assert_eq!(event.target_revision(), second);
            assert_eq!(event.inserted().len(), 1);
            assert_eq!(event.removed().len(), 1);
        }
        assert_graph(&db.context::<Model>().unwrap(), 25, 2);
        assert_eq!(
            pinned
                .objects::<Child>()
                .unwrap()
                .get(Id::new(2))
                .unwrap()
                .unwrap()
                .value()
                .score,
            20
        );
        let original = effect(&db, 2);
        committed(db.commit_inverse(TransactionId::new(3), original).unwrap());
        assert_graph(&db.context::<Model>().unwrap(), 20, 2);
        let undo = effect(&db, 3);
        committed(db.commit_inverse(TransactionId::new(4), undo).unwrap());
        assert_graph(&db.context::<Model>().unwrap(), 25, 2);
        for _ in 0..2 {
            let event = subscription
                .try_recv_exact_transition532()
                .unwrap()
                .unwrap();
            assert_eq!((event.inserted().len(), event.removed().len()), (1, 1));
        }
        let orphan = db
            .context::<Model>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(5))
            .unwrap();
        orphan
            .parents
            .delete_owned_orphan::<Child>(Id::new(1), "children", Id::new(3))
            .unwrap();
        assert!(orphan.children.get(Id::new(3)).unwrap().is_none());
        let last = committed(orphan.commit().unwrap());
        drop(orphan);
        let event = subscription
            .try_recv_exact_transition532()
            .unwrap()
            .unwrap();
        assert_eq!(event.target_revision(), last);
        assert_eq!(event.removed().len(), 1);
        assert!(event.inserted().is_empty());
        assert!(
            subscription
                .try_recv_exact_transition532()
                .unwrap()
                .is_none()
        );
        assert_graph(&db.context::<Model>().unwrap(), 25, 1);
        subscription.close();
        drop(subscription);
        drop(pinned);
        drop(candidate);
        drop(plan);
        db.checkpoint_source_native466().unwrap();
        db.compact_obsolete_source_native938().unwrap();
        let history = db.causal_history639().unwrap();
        drop(db);
        for _ in 0..2 {
            let db = Database::builder(&path)
                .storage(storage)
                .encryption(encryption.clone())
                .open()
                .unwrap();
            assert_graph(&db.context::<Model>().unwrap(), 25, 1);
            assert_eq!(db.causal_history639().unwrap(), history);
            assert_eq!(
                db.at(first)
                    .unwrap()
                    .objects::<Child>()
                    .unwrap()
                    .get(Id::new(2))
                    .unwrap()
                    .unwrap()
                    .value()
                    .score,
                20
            );
            assert_eq!(
                db.at(second).unwrap().execute(&query).unwrap().rows(),
                expected.rows()
            );
            assert!(matches!(
                db.commit_inverse(TransactionId::new(3), original).unwrap(),
                CommitOutcome::AlreadyCommitted { .. }
            ));
            assert!(matches!(
                db.commit_inverse(TransactionId::new(4), undo).unwrap(),
                CommitOutcome::AlreadyCommitted { .. }
            ));
            let restarted = watch(&db);
            assert_eq!(restarted.initial().rows().len(), 1);
        }
    }
}
struct GammaContract;
impl CfmdSchema for GammaContract {
    type DefinitionAuthority = cfmd::__private::SchemaAuthorityEmpty;
    fn definition() -> cfmd::Result<Schema> {
        gamma_schema(PrimitiveEquivalence::TextExact)
    }
    fn __bind(_: Arc<cfmd::__private::ContextSource>) -> cfmd::Result<Self> {
        Ok(Self)
    }
}
fn gamma_schema(equivalence: PrimitiveEquivalence) -> cfmd::Result<Schema> {
    let eq = EquivalenceId::new(1050_100);
    Schema::builder()
        .equivalence(eq, equivalence)
        .relation(RelationSchema::set(
            RelationId::new(1050_101),
            [Type::text()],
            [eq],
        ))
        .build()
}
#[test]
fn typed_contract_rejects_same_shape_and_id_with_different_gamma() {
    let db = Database::create_volatile(
        gamma_schema(PrimitiveEquivalence::TextAsciiCaseInsensitive).unwrap(),
    )
    .unwrap();
    assert_eq!(
        db.context::<GammaContract>().unwrap_err().kind(),
        ErrorKind::ContractNotRepresentable
    );
    let exact = Database::create_volatile(GammaContract::definition().unwrap()).unwrap();
    assert!(exact.context::<GammaContract>().is_ok());
}
#[derive(CfmdSchema)]
struct ChildContract {
    children: EntitySet<Child>,
}
fn child_schema(rev: u64) -> Schema {
    child_schema_with_env(rev, 1)
}
fn child_schema_with_env(rev: u64, env: u64) -> Schema {
    let relation = RelationId::new(if rev == 1 { 1050_200 } else { 1050_201 });
    let eq = EquivalenceId::new(1050_202);
    Schema::builder()
        .revisions(rev, env)
        .object::<Child>()
        .equivalence(eq, PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag(relation, [Type::i64()], [eq]))
        .build()
        .unwrap()
}
#[test]
fn exact_identity_typed_bridge_after_migration_and_reopen() {
    for (storage, encryption) in profiles() {
        let fixture = Fixture::new();
        let path = fixture.path();
        let db = Database::builder(&path)
            .storage(storage)
            .encryption(encryption.clone())
            .schema(child_schema(1))
            .create()
            .unwrap();
        let seed = db
            .context::<ChildContract>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(10))
            .unwrap();
        seed.children
            .add(Child {
                id: Id::new(2),
                score: 20,
            })
            .unwrap();
        seed.children
            .add(Child {
                id: Id::new(3),
                score: 30,
            })
            .unwrap();
        committed(seed.commit().unwrap());
        drop(seed);
        let unrelated = RelationId::new(1050_201);
        let migration =
            MigrationModel::new(1050_203, child_schema(2)).relation(MigrationRelationRule::Rows {
                source: RelationId::new(1050_200),
                target: unrelated,
                columns: vec![MigrationColumnRule {
                    source_columns: vec![0],
                    target_column: 0,
                    value: MigrationValueExpr::Column(0),
                }],
            });
        let prepared = db.prepare_migration(&migration).unwrap();
        let migrated = committed(
            db.execute_migration(
                &prepared,
                TransactionId::new(11),
                MigrationHistoryPolicy::Forget,
            )
            .unwrap(),
        );
        assert!(
            matches!(db.execute_migration(&prepared, TransactionId::new(11), MigrationHistoryPolicy::Forget).unwrap(), CommitOutcome::AlreadyCommitted { revision } if revision == migrated)
        );
        drop(prepared);
        assert_eq!(
            db.context::<ChildContract>()
                .unwrap()
                .children
                .require(Id::new(2))
                .unwrap()
                .score,
            20
        );
        let bridged = db
            .snapshot()
            .unwrap()
            .bridge_to_schema_revision530(1)
            .unwrap();
        assert_eq!(
            bridged
                .clone()
                .detach_source_native468()
                .err()
                .unwrap()
                .kind(),
            ErrorKind::ContractNotRepresentable
        );
        assert_eq!(
            bridged.objects::<Child>().err().unwrap().kind(),
            ErrorKind::ContractNotRepresentable
        );
        let reset = bridged.bridge_to_schema_revision530(2).unwrap();
        assert!(reset.clone().detach_source_native468().is_ok());
        assert!(reset.execute(&Query::scan(unrelated)).is_ok());
        assert!(
            reset
                .execute(&Query::scan(RelationId::new(1050_200)))
                .is_err()
        );
        drop(reset);
        assert_eq!(
            db.begin_context()
                .unwrap()
                .context_with_source_schema::<ChildContract>(child_schema_with_env(1, 999))
                .unwrap_err()
                .kind(),
            ErrorKind::ContractNotRepresentable
        );
        assert_eq!(
            db.begin_context()
                .unwrap()
                .context_with_source_schema::<ChildContract>(ChildContract::definition().unwrap())
                .unwrap_err()
                .kind(),
            ErrorKind::ContractNotRepresentable
        );
        let relation = Child::relation_id();
        let field = child_schema(2)
            .relations()
            .find(|r| r.id() == relation)
            .unwrap()
            .column_ids()[1];
        let permissions = PermissionSet::from([
            Permission::Read,
            Permission::ModelRead,
            Permission::ReadRelation(relation),
            Permission::WriteField { relation, field },
        ]);
        let session = db.session(Session::new(
            PrincipalId::new(1050_204),
            permissions.clone(),
        ));
        let old = session
            .begin_context()
            .unwrap()
            .context_with_source_schema::<ChildContract>(child_schema(1))
            .unwrap()
            .with_idempotency_key(TransactionId::new(12))
            .unwrap();
        old.children.set(Id::new(2), |c| c.score(), 25).unwrap();
        let live = db
            .context::<ChildContract>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(13))
            .unwrap();
        live.children.set(Id::new(3), |c| c.score(), 35).unwrap();
        committed(live.commit().unwrap());
        drop(live);
        session
            .session()
            .refresh_permissions(PermissionSet::from([
                Permission::Read,
                Permission::ModelRead,
                Permission::ReadRelation(relation),
            ]))
            .unwrap();
        assert_eq!(
            old.commit().unwrap_err().kind(),
            ErrorKind::PermissionDenied
        );
        assert_eq!(
            db.context::<ChildContract>()
                .unwrap()
                .children
                .require(Id::new(2))
                .unwrap()
                .score,
            20
        );
        session.session().refresh_permissions(permissions).unwrap();
        let committed_revision = committed(old.commit().unwrap());
        assert!(
            matches!(old.commit().unwrap(), CommitOutcome::AlreadyCommitted { revision } if revision == committed_revision)
        );
        drop(old);
        drop(session);
        db.checkpoint_source_native466().unwrap();
        db.compact_obsolete_source_native938().unwrap();
        drop(db);
        for _ in 0..2 {
            let db = Database::builder(&path)
                .storage(storage)
                .encryption(encryption.clone())
                .open()
                .unwrap();
            let old = db
                .begin_context()
                .unwrap()
                .context_with_source_schema::<ChildContract>(child_schema(1))
                .unwrap();
            assert_eq!(old.children.require(Id::new(2)).unwrap().score, 25);
            assert_eq!(old.children.require(Id::new(3)).unwrap().score, 35);
            assert_eq!(
                db.snapshot()
                    .unwrap()
                    .execute(&Query::scan(unrelated))
                    .unwrap()
                    .rows(),
                &[] as &[Vec<Value>]
            );
        }
    }
}

struct NumericContract;
impl CfmdSchema for NumericContract {
    type DefinitionAuthority = cfmd::__private::SchemaAuthorityEmpty;
    fn definition() -> cfmd::Result<Schema> {
        numeric_schema(1)
    }
    fn __bind(_: Arc<cfmd::__private::ContextSource>) -> cfmd::Result<Self> {
        Ok(Self)
    }
}
fn numeric_schema(revision: u64) -> cfmd::Result<Schema> {
    let eq = EquivalenceId::new(1050_301);
    let id = if revision == 2 { 1050_304 } else { 1050_302 };
    Schema::builder()
        .revisions(revision, 1)
        .equivalence(eq, PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag(
            RelationId::new(id),
            [Type::i64()],
            [eq],
        ))
        .build()
}
#[test]
fn typed_old_contract_refuses_matching_endpoint_after_nonidentity_transport() {
    let fixture = Fixture::new();
    let relation = RelationId::new(1050_302);
    let intermediate = RelationId::new(1050_304);
    let db = Database::builder(fixture.path())
        .storage(Storage::Directory)
        .schema(numeric_schema(1).unwrap())
        .create()
        .unwrap();
    let source = db.source_epoch466().unwrap();
    db.commit_exact_source_native466(
        TransactionId::new(20),
        &source,
        &[cfmd::ExactRelationMutation {
            relation,
            inserted: vec![vec![Value::I64(10)]],
            removed: vec![],
        }],
    )
    .unwrap();
    let migration = MigrationModel::new(1050_303, numeric_schema(2).unwrap()).relation(
        MigrationRelationRule::Rows {
            source: relation,
            target: intermediate,
            columns: vec![MigrationColumnRule {
                source_columns: vec![0],
                target_column: 0,
                value: MigrationValueExpr::AddI64(
                    Box::new(MigrationValueExpr::Column(0)),
                    Box::new(MigrationValueExpr::Constant {
                        value: Value::I64(1),
                        ty: Type::i64(),
                    }),
                ),
            }],
        },
    );
    let prepared = db.prepare_migration(&migration).unwrap();
    committed(
        db.execute_migration(
            &prepared,
            TransactionId::new(21),
            MigrationHistoryPolicy::Forget,
        )
        .unwrap(),
    );
    let migration = MigrationModel::new(1050_305, numeric_schema(3).unwrap()).relation(
        MigrationRelationRule::Rows {
            source: intermediate,
            target: relation,
            columns: vec![MigrationColumnRule {
                source_columns: vec![0],
                target_column: 0,
                value: MigrationValueExpr::Column(0),
            }],
        },
    );
    let prepared = db.prepare_migration(&migration).unwrap();
    committed(
        db.execute_migration(
            &prepared,
            TransactionId::new(22),
            MigrationHistoryPolicy::Forget,
        )
        .unwrap(),
    );
    assert_eq!(
        db.snapshot()
            .unwrap()
            .execute(&Query::scan(relation))
            .unwrap()
            .rows(),
        &[vec![Value::I64(11)]]
    );
    assert!(db.context::<NumericContract>().is_ok());
    assert_eq!(
        db.begin_context()
            .unwrap()
            .context_with_source_schema::<NumericContract>(numeric_schema(1).unwrap())
            .unwrap_err()
            .kind(),
        ErrorKind::ContractNotRepresentable
    );
}
