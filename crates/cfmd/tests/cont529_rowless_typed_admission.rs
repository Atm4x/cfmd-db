use cfmd::__private::{ContextSource, SchemaAuthorityEmpty, TransactionId};
use cfmd::{
    CfmdEntity, CfmdSchema, CommitOutcome, ErrorKind, Id, Schema, SemanticRuleExpr,
    SourceNativeDatabase466, Storage,
};
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

#[derive(Clone, Debug, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont529.native.typed.owner", authoritative)]
struct Owner529 {
    #[cfmd(id)]
    id: Id<Owner529>,
    label: String,
}

#[derive(Clone, Debug, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont529.native.unregistered.owner", authoritative)]
struct Stranger529 {
    #[cfmd(id)]
    id: Id<Stranger529>,
    label: String,
}

struct Typed529;
impl CfmdSchema for Typed529 {
    type DefinitionAuthority = SchemaAuthorityEmpty;
    fn definition() -> cfmd::Result<Schema> {
        Schema::builder().object::<Owner529>().build()
    }
    fn __bind(_: Arc<ContextSource>) -> cfmd::Result<Self> {
        Ok(Self)
    }
}

struct Wrong529;
impl CfmdSchema for Wrong529 {
    type DefinitionAuthority = SchemaAuthorityEmpty;
    fn definition() -> cfmd::Result<Schema> {
        Schema::builder().object::<Stranger529>().build()
    }
    fn __bind(_: Arc<ContextSource>) -> cfmd::Result<Self> {
        Ok(Self)
    }
}

struct PinnedNumeric529;
impl CfmdSchema for PinnedNumeric529 {
    type DefinitionAuthority = SchemaAuthorityEmpty;
    fn definition() -> cfmd::Result<Schema> {
        Typed529::definition()
    }
    fn contract_schema_revision() -> Option<u64> {
        Some(1)
    }
    fn __bind(_: Arc<ContextSource>) -> cfmd::Result<Self> {
        Ok(Self)
    }
}

struct PinnedOld529;
impl CfmdSchema for PinnedOld529 {
    type DefinitionAuthority = SchemaAuthorityEmpty;
    fn definition() -> cfmd::Result<Schema> {
        Typed529::definition()
    }
    fn contract_schema_revision() -> Option<u64> {
        Some(999)
    }
    fn __bind(_: Arc<ContextSource>) -> cfmd::Result<Self> {
        Ok(Self)
    }
}

fn path() -> std::path::PathBuf {
    static N: AtomicU64 = AtomicU64::new(1);
    let path = std::env::temp_dir().join(format!(
        "cfmd-cont529-typed-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&path);
    path
}

#[test]
fn typed_context_stages_onto_existing_rowless_scope_and_survives_wal_only_reopen() {
    let path = path();
    let db = cfmd::native::builder(&path)
        .storage(cfmd::Storage::Directory)
        .schema(Typed529::definition().unwrap())
        .create()
        .unwrap();
    let admitted: cfmd::ContextAdmission = db.begin_context().unwrap();
    assert_eq!(
        admitted.formation_revision(),
        db.snapshot().unwrap().revision()
    );
    let ctx: cfmd::Context<Typed529> = admitted
        .context::<Typed529>()
        .unwrap()
        .with_idempotency_key(TransactionId::new(529_1))
        .unwrap();
    assert_eq!(ctx.formation_revision(), db.snapshot().unwrap().revision());
    assert!(ctx.get::<Owner529>(Id::new(1)).unwrap().is_none());
    ctx.add(Owner529 {
        id: Id::new(1),
        label: "native".into(),
    })
    .unwrap();
    assert_eq!(
        ctx.get::<Owner529>(Id::new(1)).unwrap().unwrap().label,
        "native"
    );
    assert_eq!(
        ctx.add(Stranger529 {
            id: Id::new(55),
            label: "blocked".into()
        })
        .unwrap_err()
        .kind(),
        ErrorKind::ContractNotRepresentable
    );
    assert!(matches!(
        ctx.commit().unwrap(),
        CommitOutcome::Committed { .. }
    ));
    assert!(matches!(
        ctx.commit().unwrap(),
        CommitOutcome::AlreadyCommitted { .. }
    ));
    assert_eq!(
        ctx.add(Owner529 {
            id: Id::new(2),
            label: "late".into()
        })
        .unwrap_err()
        .kind(),
        ErrorKind::InvalidPlan
    );
    drop(ctx);
    drop(db);
    let reopened = cfmd::native::builder(&path)
        .storage(cfmd::Storage::Directory)
        .open()
        .unwrap();
    assert_eq!(
        reopened
            .context::<Typed529>()
            .unwrap()
            .get::<Owner529>(Id::new(1))
            .unwrap()
            .unwrap()
            .label,
        "native"
    );
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn native_context_rejects_unrepresented_client_and_pinned_revision_collision() {
    let path = path();
    let db = cfmd::native::builder(&path)
        .storage(cfmd::Storage::Directory)
        .schema(Typed529::definition().unwrap())
        .create()
        .unwrap();
    assert_eq!(
        db.context::<Wrong529>().unwrap_err().kind(),
        ErrorKind::ContractNotRepresentable
    );
    assert_eq!(
        db.context::<PinnedOld529>().unwrap_err().kind(),
        ErrorKind::ContractNotRepresentable
    );
    assert_eq!(
        db.context::<PinnedNumeric529>().unwrap_err().kind(),
        ErrorKind::ContractNotRepresentable
    );
    assert!(
        db.begin_context()
            .unwrap()
            .context_with_source_schema::<PinnedNumeric529>(Typed529::definition().unwrap())
            .is_ok()
    );
    let admission = db.begin_context().unwrap();
    let exact = Typed529::definition().unwrap();
    assert!(
        admission
            .context_with_source_schema::<Typed529>(exact)
            .is_ok()
    );
    let wrong = db.begin_context().unwrap();
    assert_eq!(
        wrong
            .context_with_source_schema::<Typed529>(Wrong529::definition().unwrap())
            .unwrap_err()
            .kind(),
        ErrorKind::ContractNotRepresentable
    );
    drop(db);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn native_admission_owns_precommit_epoch_and_rejects_stale_publication() {
    let path = path();
    let db = cfmd::native::builder(&path)
        .storage(cfmd::Storage::Directory)
        .schema(Typed529::definition().unwrap())
        .create()
        .unwrap();
    let stale = db
        .begin_context()
        .unwrap()
        .context::<Typed529>()
        .unwrap()
        .with_idempotency_key(TransactionId::new(529_10))
        .unwrap();
    let live = db
        .begin_context()
        .unwrap()
        .context::<Typed529>()
        .unwrap()
        .with_idempotency_key(TransactionId::new(529_11))
        .unwrap();
    stale
        .add(Owner529 {
            id: Id::new(10),
            label: "stale".into(),
        })
        .unwrap();
    live.add(Owner529 {
        id: Id::new(11),
        label: "live".into(),
    })
    .unwrap();
    assert!(matches!(
        live.commit().unwrap(),
        CommitOutcome::Committed { .. }
    ));
    assert_eq!(stale.commit().unwrap_err().kind(), ErrorKind::StaleRevision);
    assert!(
        db.objects::<Owner529>()
            .unwrap()
            .get(Id::new(10))
            .unwrap()
            .is_none()
    );
    assert_eq!(
        db.objects::<Owner529>()
            .unwrap()
            .get(Id::new(11))
            .unwrap()
            .unwrap()
            .value()
            .label,
        "live"
    );
    drop(stale);
    drop(live);
    drop(db);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn native_context_preserves_exact_scalar_edit_and_commit_issuer() {
    let path = path();
    let db: SourceNativeDatabase466 = cfmd::native::builder(&path)
        .storage(Storage::Directory)
        .schema(Typed529::definition().unwrap())
        .create()
        .unwrap();
    let birth = db
        .context::<Typed529>()
        .unwrap()
        .with_idempotency_key(TransactionId::new(529_20))
        .unwrap();
    birth
        .add(Owner529 {
            id: Id::new(20),
            label: "before".into(),
        })
        .unwrap();
    birth.commit().unwrap();
    let changed = db
        .context::<Typed529>()
        .unwrap()
        .with_idempotency_key(TransactionId::new(529_21))
        .unwrap();
    assert_eq!(
        changed
            .require::<Owner529>(Id::new(20), SemanticRuleExpr::False)
            .unwrap_err()
            .kind(),
        ErrorKind::TransactionConflict
    );
    changed
        .require::<Owner529>(Id::new(20), SemanticRuleExpr::True)
        .unwrap();
    changed
        .set(
            Id::<Owner529>::new(20),
            |owner| owner.label(),
            "after".to_owned(),
        )
        .unwrap();
    assert_eq!(
        changed.get::<Owner529>(Id::new(20)).unwrap().unwrap().label,
        "after"
    );
    assert!(matches!(
        changed.commit().unwrap(),
        CommitOutcome::Committed { .. }
    ));
    assert_eq!(
        db.objects::<Owner529>()
            .unwrap()
            .get(Id::new(20))
            .unwrap()
            .unwrap()
            .value()
            .label,
        "after"
    );
    drop(changed);
    drop(birth);
    drop(db);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn typed_context_delete_uses_same_certified_source_issuer() {
    let path = path();
    let db = cfmd::native::builder(&path)
        .storage(cfmd::Storage::Directory)
        .schema(Typed529::definition().unwrap())
        .create()
        .unwrap();
    let created = db
        .context::<Typed529>()
        .unwrap()
        .with_idempotency_key(TransactionId::new(529_30))
        .unwrap();
    created
        .add(Owner529 {
            id: Id::new(30),
            label: "delete".into(),
        })
        .unwrap();
    created.commit().unwrap();
    let deleted = db
        .context::<Typed529>()
        .unwrap()
        .with_idempotency_key(TransactionId::new(529_31))
        .unwrap();
    deleted.remove_id::<Owner529>(Id::new(30)).unwrap();
    assert!(deleted.get::<Owner529>(Id::new(30)).unwrap().is_none());
    assert!(matches!(
        deleted.commit().unwrap(),
        CommitOutcome::Committed { .. }
    ));
    assert!(
        db.objects::<Owner529>()
            .unwrap()
            .get(Id::new(30))
            .unwrap()
            .is_none()
    );
    drop(deleted);
    drop(created);
    drop(db);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont1066_compiler_reuse_checks_exact_declaration_and_pinned_contract() {
    thread_local! { static DIFFERENT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
    struct Dynamic1066;
    impl CfmdSchema for Dynamic1066 {
        type DefinitionAuthority = SchemaAuthorityEmpty;
        fn definition() -> cfmd::Result<Schema> {
            if DIFFERENT.get() {
                Wrong529::definition()
            } else {
                Typed529::definition()
            }
        }
        fn __bind(_: Arc<ContextSource>) -> cfmd::Result<Self> {
            Ok(Self)
        }
    }
    let path = path();
    let db = cfmd::native::builder(&path)
        .storage(Storage::Directory)
        .schema(Typed529::definition().unwrap())
        .create()
        .unwrap();
    let pinned = db.context::<Dynamic1066>().unwrap();
    assert!(db.context::<Dynamic1066>().is_ok());
    DIFFERENT.set(true);
    assert_eq!(
        db.context::<Dynamic1066>().unwrap_err().kind(),
        ErrorKind::ContractNotRepresentable
    );
    assert!(pinned.get::<Owner529>(Id::new(1)).unwrap().is_none());
    DIFFERENT.set(false);
    assert!(db.context::<Dynamic1066>().is_ok());
    assert_eq!(
        db.context::<PinnedOld529>().unwrap_err().kind(),
        ErrorKind::ContractNotRepresentable
    );
    assert!(db.context::<Typed529>().is_ok());
    drop(pinned);
    drop(db);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont1076_generated_contract_does_not_cache_dynamic_field_metadata() {
    use cfmd::dynamic::{PrimitiveOrdering, Type, Value};
    use cfmd::{EntitySet, Object, ObjectEquivalence, ObjectValue, ValueCodec};
    thread_local! { static DIFFERENT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
    #[derive(Clone, Debug, PartialEq, Eq)]
    struct DynamicValue(i64);
    impl ValueCodec for DynamicValue {
        fn into_value(self) -> Value {
            self.0.into_value()
        }
        fn from_value(value: &Value) -> cfmd::Result<Self> {
            i64::from_value(value).map(Self)
        }
        fn accepts(ty: &Type) -> bool {
            i64::accepts(ty)
        }
    }
    impl ObjectValue for DynamicValue {
        fn object_type() -> Type {
            if DIFFERENT.get() {
                bool::object_type()
            } else {
                i64::object_type()
            }
        }
        fn equivalence() -> ObjectEquivalence {
            if DIFFERENT.get() {
                bool::equivalence()
            } else {
                i64::equivalence()
            }
        }
        fn ordering() -> Option<PrimitiveOrdering> {
            if DIFFERENT.get() {
                bool::ordering()
            } else {
                i64::ordering()
            }
        }
    }
    #[derive(Clone, Debug, PartialEq, Eq, CfmdEntity)]
    #[cfmd(key = "cont1076.dynamic", authoritative)]
    struct DynamicRecord {
        #[cfmd(id)]
        id: Id<DynamicRecord>,
        value: DynamicValue,
    }
    #[derive(CfmdSchema)]
    struct DynamicModel {
        records: EntitySet<DynamicRecord>,
    }
    assert!(!DynamicRecord::__STATIC_READ_BINDING1076);
    assert!(DynamicModel::__static_declared_type1076().is_none());
    let path = path();
    let db = cfmd::Database::builder(&path)
        .storage(Storage::Directory)
        .create_authoritative::<DynamicModel>()
        .unwrap();
    let pinned = db.context::<DynamicModel>().unwrap();
    assert!(pinned.records.get(Id::new(1)).unwrap().is_none());
    DIFFERENT.set(true);
    assert!(db.context::<DynamicModel>().is_err());
    assert!(pinned.records.get(Id::new(1)).is_err());
    DIFFERENT.set(false);
    assert!(db.context::<DynamicModel>().is_ok());
    drop(pinned);
    drop(db);
    std::fs::remove_dir_all(path).unwrap();
}
