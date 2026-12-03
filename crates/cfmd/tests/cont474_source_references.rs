use std::sync::atomic::{AtomicU64, Ordering};
use cfmd::{CfmdEntity, full::Database as Database, Id, Ref, Many, OwnedMany, Object, Schema, SourceManyEdgeAction474};
use cfmd::__private::{RowCodec, TransactionId};

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont474.reference.target", authoritative)]
struct Target474 {
    #[cfmd(id)] id: Id<Target474>,
    name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont474.reference.owner", authoritative)]
struct Owner474 {
    #[cfmd(id)] id: Id<Owner474>,
    target: Ref<Target474>,
    optional: Option<Ref<Target474>>,
    members: Many<Target474>,
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont474.reference.owned", authoritative)]
struct OwnedOwner474 {
    #[cfmd(id)] id: Id<OwnedOwner474>,
    #[cfmd(orphan = "delete")]
    members: OwnedMany<Target474>,
}

fn staged() -> (cfmd::SourceNativeDatabase466, std::path::PathBuf) {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let path = std::env::temp_dir().join(format!("cfmd-cont474-{}-{}",
        std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    let full = Database::create(&path,
        Schema::builder().object::<Target474>().object::<Owner474>().object::<OwnedOwner474>().build().unwrap()).unwrap();
    let mut plan = full.plan().unwrap();
    for id in [1, 2] {
        plan.create_object(Target474::relation_id(), Target474 {
            id: Id::new(id), name: format!("target-{id}"),
        }.into_row()).unwrap();
    }
    plan.create_object(Owner474::relation_id(), Owner474 {
        id: Id::new(3), target: Ref::new(Id::new(1)),
        optional: Some(Ref::new(Id::new(1))), members: Many::empty(),
    }.into_row()).unwrap();
    plan.create_object(OwnedOwner474::relation_id(), OwnedOwner474 {
        id: Id::new(4), members: OwnedMany::empty(),
    }.into_row()).unwrap();
    full.commit_plan(&plan, TransactionId::new(474_001)).unwrap();
    drop(plan);
    full.checkpoint_for_source_handoff470().unwrap();
    (full.into_source_native_authority470().unwrap(), path)
}

#[test]
fn typed_source_reference_rewrite_reopens_and_preserves_pinned_reader() {
    let (db, path) = staged();
    let old = db.snapshot().unwrap().detach_source_native468().unwrap();
    let objects = old.source_objects469::<Owner474>().unwrap();
    let reference = objects.stage_reference_patch474(Id::new(3),
        |owner| owner.target(), Ref::new(Id::new(2))).unwrap();
    assert!(objects.stage_reference_patch474(Id::new(3),
        |owner| owner.target(), Ref::new(Id::new(9))).is_err());
    assert!(objects.stage_reference_patch474(Id::new(3),
        |owner| owner.target(), Ref::new(Id::new(1))).is_err());
    assert!(db.commit_source_reference_patch474(TransactionId::new(474_002), reference).is_ok());
    assert_eq!(db.objects::<Owner474>().unwrap().get(Id::new(3)).unwrap().unwrap()
        .value().target.id().raw(), 2);
    assert_eq!(objects.get(Id::new(3)).unwrap().unwrap().value().target.id().raw(), 1);
    assert_eq!(objects.get(Id::new(3)).unwrap().unwrap().value().target.load().unwrap().id.raw(), 1);
    let optional = db.objects::<Owner474>().unwrap().stage_reference_patch474(
        Id::new(3), |owner| owner.optional(), None::<Ref<Target474>>).unwrap();
    db.commit_source_reference_patch474(TransactionId::new(474_003), optional).unwrap();
    assert!(db.objects::<Owner474>().unwrap().get(Id::new(3)).unwrap()
        .unwrap().value().optional.is_none());
    db.checkpoint_source_native466().unwrap();
    drop(db);
    let reopen = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert_eq!(reopen.objects::<Owner474>().unwrap().get(Id::new(3)).unwrap()
        .unwrap().value().target.id().raw(), 2);
    assert!(reopen.objects::<Owner474>().unwrap().get(Id::new(3)).unwrap()
        .unwrap().value().optional.is_none());
    assert_eq!(objects.get(Id::new(3)).unwrap().unwrap().value().target.id().raw(), 1);
    drop(reopen); drop(objects); drop(old);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn stale_and_cross_database_reference_writes_fail_closed() {
    let (db, path) = staged();
    let (foreign, foreign_path) = staged();
    let pinned = db.objects::<Owner474>().unwrap();
    let stale = pinned.stage_reference_patch474(Id::new(3),
        |owner| owner.target(), Ref::new(Id::new(2))).unwrap();
    let foreign_patch = foreign.objects::<Owner474>().unwrap().stage_reference_patch474(
        Id::new(3), |owner| owner.target(), Ref::new(Id::new(2))).unwrap();
    assert!(db.commit_source_reference_patch474(TransactionId::new(474_004), foreign_patch).is_err());
    let valid = pinned.stage_reference_patch474(Id::new(3),
        |owner| owner.optional(), None::<Ref<Target474>>).unwrap();
    db.commit_source_reference_patch474(TransactionId::new(474_005), valid).unwrap();
    assert!(db.commit_source_reference_patch474(TransactionId::new(474_006), stale).is_err());
    assert_eq!(db.objects::<Owner474>().unwrap().get(Id::new(3)).unwrap()
        .unwrap().value().target.id().raw(), 1);
    drop(pinned); drop(db); drop(foreign);
    std::fs::remove_dir_all(path).unwrap();
    std::fs::remove_dir_all(foreign_path).unwrap();
}

#[test]
fn nonowned_many_attach_detach_is_source_certified_and_reopens() {
    let (db, path) = staged();
    let pinned = db.snapshot().unwrap().detach_source_native468().unwrap();
    let owners = pinned.source_objects469::<Owner474>().unwrap();
    let first = owners.stage_many_edge474(Id::new(3), "members", Id::<Target474>::new(1),
        SourceManyEdgeAction474::Attach).unwrap();
    assert!(owners.stage_many_edge474(Id::new(3), "members", Id::<Target474>::new(9),
        SourceManyEdgeAction474::Attach).is_err());
    db.commit_source_many_edge474(TransactionId::new(474_007), first).unwrap();
    assert_eq!(db.objects::<Owner474>().unwrap().get(Id::new(3)).unwrap()
        .unwrap().value().members.count().unwrap(), 1);
    assert_eq!(owners.get(Id::new(3)).unwrap().unwrap().value().members.count().unwrap(), 0);
    assert!(db.objects::<Owner474>().unwrap().stage_many_edge474(
        Id::new(3), "members", Id::<Target474>::new(1),
        SourceManyEdgeAction474::Attach).is_err());
    let stale = owners.stage_many_edge474(Id::new(3), "members", Id::<Target474>::new(2),
        SourceManyEdgeAction474::Attach).unwrap();
    assert!(db.commit_source_many_edge474(TransactionId::new(474_008), stale).is_err());
    let current = db.objects::<Owner474>().unwrap();
    let second = current.stage_many_edge474(Id::new(3), "members", Id::<Target474>::new(2),
        SourceManyEdgeAction474::Attach).unwrap();
    db.commit_source_many_edge474(TransactionId::new(474_010), second).unwrap();
    assert_eq!(db.objects::<Owner474>().unwrap().get(Id::new(3)).unwrap()
        .unwrap().value().members.count().unwrap(), 2);
    let current = db.objects::<Owner474>().unwrap();
    let detach = current.stage_many_edge474(Id::new(3), "members", Id::<Target474>::new(1),
        SourceManyEdgeAction474::Detach).unwrap();
    db.commit_source_many_edge474(TransactionId::new(474_009), detach).unwrap();
    assert_eq!(db.objects::<Owner474>().unwrap().get(Id::new(3)).unwrap()
        .unwrap().value().members.count().unwrap(), 1);
    assert_eq!(db.objects::<Owner474>().unwrap().get(Id::new(3)).unwrap()
        .unwrap().value().members.load().unwrap()[0].id.raw(), 2);
    db.checkpoint_source_native466().unwrap();
    drop(current); drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert_eq!(reopened.objects::<Owner474>().unwrap().get(Id::new(3)).unwrap()
        .unwrap().value().members.count().unwrap(), 1);
    drop(reopened);drop(owners);drop(pinned);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn owned_many_requires_closure_and_is_not_accepted_as_plain_edge_delta() {
    let (db, path) = staged();
    let owner = db.objects::<OwnedOwner474>().unwrap();
    let attempt = owner.stage_many_edge474(Id::new(4), "members", Id::<Target474>::new(1),
        SourceManyEdgeAction474::Attach);
    assert!(attempt.is_err());
    assert_eq!(db.objects::<OwnedOwner474>().unwrap().get(Id::new(4)).unwrap()
        .unwrap().value().members.count().unwrap(), 0);
    drop(owner); drop(db);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn source_graph_candidate478_previews_typed_reference_and_many_on_one_pinned_root() {
    let (db, path) = staged();
    let query = cfmd::dynamic::Query::scan(Owner474::relation_id());
    let staged = db.objects::<Owner474>().unwrap().stage_reference_patch474(
        Id::new(3), |owner| owner.target(), Ref::new(Id::new(2))).unwrap();
    let candidate = db.preview_source_graph_patch478(staged).unwrap();
    let preview = candidate.preview();
    assert_eq!(preview.touched_relations, 1);
    assert_eq!(preview.inserted_occurrences, 1);
    let proposed = candidate.execute(&query).unwrap();
    assert_ne!(proposed.rows(), db.query_source_native466(&query).unwrap().rows());
    db.commit_source_graph_patch478(TransactionId::new(478_002), candidate.clone().into_patch()).unwrap();
    assert_eq!(candidate.execute(&query).unwrap().rows(), db.query_source_native466(&query).unwrap().rows());
    let edge = db.objects::<Owner474>().unwrap().stage_many_edge474(
        Id::new(3), "members", Id::<Target474>::new(1), SourceManyEdgeAction474::Attach).unwrap();
    let candidate = db.preview_source_graph_patch478(edge).unwrap();
    let edge_relation = candidate.touched_relations()[0];
    let edge_query = cfmd::dynamic::Query::scan(edge_relation);
    let expected = candidate.execute(&edge_query).unwrap();
    assert_eq!(expected.rows().len(), 1);
    assert!(db.query_source_native466(&edge_query).unwrap().rows().is_empty());
    db.commit_source_graph_patch478(TransactionId::new(478_003), candidate.clone().into_patch()).unwrap();
    assert_eq!(candidate.execute(&edge_query).unwrap().rows(), db.query_source_native466(&edge_query).unwrap().rows());
    db.checkpoint_source_native466().unwrap();
    drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert_eq!(reopened.query_source_native466(&edge_query).unwrap().rows(), expected.rows());
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont524_standard_rowless_commit_plan_rejects_empty_source_formation_without_wal() {
    let (db, path) = staged();
    let empty = db.plan().unwrap();
    let before = db.snapshot().unwrap().revision();
    assert_eq!(db.commit_plan(&empty, TransactionId::new(524_001))
        .unwrap_err().kind(), cfmd::ErrorKind::InvalidPlan);
    assert_eq!(db.snapshot().unwrap().revision(), before);
    drop(empty);
    drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert_eq!(reopened.snapshot().unwrap().revision(), before);
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont479_source_plan_coalesces_object_rewrites_and_edges_in_one_wal() {
    let (db, path) = staged();
    let old = db.snapshot().unwrap().detach_source_native468().unwrap();
    let mut plan = db.plan().unwrap();
    plan.set_reference(Id::<Owner474>::new(3), |owner| owner.target(), Ref::<Target474>::new(Id::new(2))).unwrap();
    plan.set_reference(Id::<Owner474>::new(3), |owner| owner.optional(), None::<Ref<Target474>>).unwrap();
    plan.change_many(Id::<Owner474>::new(3), "members", Id::<Target474>::new(1),
        SourceManyEdgeAction474::Attach).unwrap();
    let candidate = plan.candidate().unwrap();
    let preview = candidate.preview();
    assert_eq!(preview.touched_relations, 2);
    assert_eq!(preview.removed_occurrences, 1);
    assert_eq!(preview.inserted_occurrences, 2);
    let owners = cfmd::dynamic::Query::scan(Owner474::relation_id());
    let proposed = candidate.execute(&owners).unwrap();
    assert_ne!(proposed.rows(), db.query_source_native466(&owners).unwrap().rows());
    db.commit_plan(&plan, TransactionId::new(479_001)).unwrap();
    assert!(matches!(db.commit_plan(&plan, TransactionId::new(479_001)).unwrap(),
        cfmd::CommitOutcome::AlreadyCommitted { .. } | cfmd::CommitOutcome::AlreadySatisfied { .. }));
    assert_eq!(candidate.execute(&owners).unwrap().rows(), db.query_source_native466(&owners).unwrap().rows());
    let after = db.objects::<Owner474>().unwrap().get(Id::new(3)).unwrap().unwrap();
    assert_eq!(after.value().target.id().raw(), 2);
    assert!(after.value().optional.is_none());
    assert_eq!(after.value().members.count().unwrap(), 1);
    let before = old.source_objects469::<Owner474>().unwrap().get(Id::new(3)).unwrap().unwrap();
    assert_eq!(before.value().target.id().raw(), 1);
    assert!(before.value().optional.is_some());
    assert_eq!(before.value().members.count().unwrap(), 0);
    assert!(db.commit_plan(&plan, TransactionId::new(479_002)).is_err());
    db.checkpoint_source_native466().unwrap();
    drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert_eq!(reopened.objects::<Owner474>().unwrap().get(Id::new(3)).unwrap().unwrap()
        .value().members.count().unwrap(), 1);
    assert_eq!(reopened.objects::<Owner474>().unwrap().get(Id::new(3)).unwrap().unwrap()
        .value().target.id().raw(), 2);
    drop(reopened); drop(plan); drop(candidate); drop(before); drop(after); drop(old);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont479_source_plan_rejects_conflicting_and_foreign_effects() {
    let (db, path) = staged();
    let (foreign, foreign_path) = staged();
    let mut plan = db.plan().unwrap();
    plan.set_reference(Id::<Owner474>::new(3), |owner| owner.target(), Ref::<Target474>::new(Id::new(2))).unwrap();
    assert!(plan.set_reference(Id::<Owner474>::new(3), |owner| owner.target(),
        Ref::<Target474>::new(Id::new(2))).is_err());
    assert_eq!(plan.candidate().unwrap().preview().touched_relations, 1);
    assert!(foreign.commit_plan(&plan, TransactionId::new(479_003)).is_err());
    let mut edges = db.plan().unwrap();
    edges.change_many(Id::<Owner474>::new(3), "members", Id::<Target474>::new(1),
        SourceManyEdgeAction474::Attach).unwrap();
    assert!(edges.change_many(Id::<Owner474>::new(3), "members", Id::<Target474>::new(1),
        SourceManyEdgeAction474::Attach).is_err());
    assert_eq!(edges.candidate().unwrap().preview().inserted_occurrences, 1);
    drop(edges); drop(plan); drop(db); drop(foreign);
    std::fs::remove_dir_all(path).unwrap();
    std::fs::remove_dir_all(foreign_path).unwrap();
}

#[test]
fn cont480_canonical_mixed_row_and_field_share_one_source_wal() {
    use cfmd::dynamic::{FieldId, Type};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let path = std::env::temp_dir().join(format!("cfmd-cont480-{}-{}",
        std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    let model_field = FieldId::new(480_001);
    let full = Database::create(&path, Schema::builder()
        .object::<Target474>().object::<Owner474>().object::<OwnedOwner474>()
        .__entity_field(model_field, Target474::type_id(), Type::i64()).build().unwrap()).unwrap();
    let mut seed = full.plan().unwrap();
    seed.create_object(Target474::relation_id(), Target474 {
        id: Id::new(1), name: "target-1".to_string(),
    }.into_row()).unwrap();
    seed.create_object(Target474::relation_id(), Target474 {
        id: Id::new(2), name: "target-2".to_string(),
    }.into_row()).unwrap();
    seed.create_object(Owner474::relation_id(), Owner474 {
        id: Id::new(3), target: Ref::new(Id::new(1)),
        optional: None, members: Many::empty(),
    }.into_row()).unwrap();
    full.commit_plan(&seed, TransactionId::new(480_002)).unwrap();
    drop(seed);
    full.checkpoint_for_source_handoff470().unwrap();
    let db = full.into_source_native_authority470().unwrap();
    let old = db.snapshot().unwrap().detach_source_native468().unwrap();
    let mut plan = db.plan().unwrap();
    plan.set_nonrelation_field480::<Target474, i64>(Id::new(1), model_field, 45)
        .expect("source-issued nonrelation coordinate exists");
    assert!(plan.set_nonrelation_field480::<Target474, i64>(Id::new(1), model_field, 46).is_err());
    plan.set_reference::<Owner474, Target474, _, _, _>(
        Id::new(3), |owner| owner.target(), Ref::new(Id::new(2)),
    ).unwrap();
    let candidate = plan.candidate().unwrap();
    let query = cfmd::dynamic::Query::scan(Owner474::relation_id());
    let preview = candidate.execute(&query).unwrap();
    assert!(db.commit_plan(&plan, TransactionId::new(480_003)).is_ok());
    assert_eq!(candidate.execute(&query).unwrap().rows(), preview.rows());
    assert_eq!(db.objects::<Owner474>().unwrap().get(Id::new(3)).unwrap().unwrap().value().target.id().raw(), 2);
    assert_eq!(old.source_objects469::<Owner474>().unwrap().get(Id::new(3)).unwrap().unwrap().value().target.id().raw(), 1);
    db.checkpoint_source_native466().unwrap();
    drop(plan);drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert_eq!(reopened.objects::<Owner474>().unwrap().get(Id::new(3)).unwrap().unwrap().value().target.id().raw(), 2);
    let mut no_op = reopened.plan().unwrap();
    assert!(no_op.set_nonrelation_field480::<Target474, i64>(Id::new(1), model_field, 45).is_err());
    assert!(no_op.set_nonrelation_field480::<Owner474, i64>(Id::new(3), model_field, 99).is_err());
    assert!(no_op.set_nonrelation_field480::<Target474, i64>(Id::new(1), FieldId::new(999999), 99).is_err());
    let mut only_model = reopened.plan().unwrap();
    only_model.set_nonrelation_field480::<Target474, i64>(Id::new(1), model_field, 47).unwrap();
    let candidate = only_model.candidate().unwrap();
    assert_eq!(candidate.preview().touched_relations, 0);
    assert_eq!(candidate.preview().inserted_occurrences, 0);
    assert_eq!(candidate.preview().removed_occurrences, 0);
    let before = reopened.query_source_native466(&query).unwrap();
    assert_eq!(candidate.execute(&query).unwrap().rows(), before.rows());
    reopened.commit_plan(&only_model, TransactionId::new(480_004)).unwrap();
    assert_eq!(reopened.query_source_native466(&query).unwrap().rows(), before.rows());
    assert!(reopened.plan().unwrap().set_nonrelation_field480::<Target474, i64>(Id::new(1), model_field, 47).is_err());
    reopened.checkpoint_source_native466().unwrap();
    drop(candidate);drop(only_model);drop(no_op);drop(reopened);drop(old);
    let reopened2 = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert!(reopened2.plan().unwrap().set_nonrelation_field480::<Target474, i64>(Id::new(1), model_field, 47).is_err());
    drop(reopened2);std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont481_flat_object_lifecycle_uses_one_rowless_mixed_successor() {
    let (db, path) = staged();
    let old = db.snapshot().unwrap().detach_source_native468().unwrap();
    let mut birth = db.plan().unwrap();
    birth.create_flat481(Target474 { id: Id::new(81), name: "born".into() }).unwrap();
    assert!(birth.create_flat481(Target474 { id: Id::new(81), name: "duplicate".into() }).is_err());
    assert!(birth.create_flat481(Target474 { id: Id::new(1), name: "existing".into() }).is_err());
    let query = cfmd::dynamic::Query::scan(Target474::relation_id());
    let candidate = birth.candidate().unwrap();
    assert_eq!(candidate.preview().inserted_occurrences, 1);
    let expected = candidate.execute(&query).unwrap();
    assert_eq!(expected.rows().len(), 3);
    db.commit_plan(&birth, TransactionId::new(481_001)).unwrap();
    assert_eq!(db.query_source_native466(&query).unwrap().rows(), expected.rows());
    assert!(old.source_objects469::<Target474>().unwrap().get(Id::new(81)).unwrap().is_none());
    let mut death = db.plan().unwrap();
    death.delete_flat481(Id::<Target474>::new(81)).unwrap();
    assert!(death.delete_flat481(Id::<Target474>::new(81)).is_err());
    assert!(death.delete_flat481(Id::<Target474>::new(999)).is_err());
    db.commit_plan(&death, TransactionId::new(481_002)).unwrap();
    assert!(db.objects::<Target474>().unwrap().get(Id::new(81)).unwrap().is_none());
    // Another owner's required Ref still targets 1; no lifecycle delete
    // can produce a dangling source-independent historical reference.
    let mut forbidden = db.plan().unwrap();
    forbidden.delete_flat481(Id::<Target474>::new(1)).unwrap();
    assert!(db.commit_plan(&forbidden, TransactionId::new(481_003)).is_err());
    assert!(db.objects::<Target474>().unwrap().get(Id::new(1)).unwrap().is_some());
    db.checkpoint_source_native466().unwrap();
    drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert!(reopened.objects::<Target474>().unwrap().get(Id::new(81)).unwrap().is_none());
    assert_eq!(reopened.query_source_native466(&query).unwrap().rows().len(), 2);
    drop(reopened); drop(forbidden); drop(death); drop(birth); drop(old);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont481_flat_lifecycle_batch_preview_idempotence_and_stale_certification() {
    let (db, path) = staged();
    let (foreign, foreign_path) = staged();
    let old = db.snapshot().unwrap().detach_source_native468().unwrap();
    let mut plan = db.plan().unwrap();
    plan.create_flat481(Target474 { id: Id::new(91), name: "created".into() }).unwrap();
    plan.delete_flat481(Id::<Target474>::new(2)).unwrap();
    assert!(plan.delete_flat481(Id::<Target474>::new(2)).is_err());
    let query = cfmd::dynamic::Query::scan(Target474::relation_id());
    let preview = plan.candidate().unwrap();
    assert_eq!(preview.preview().inserted_occurrences, 1);
    assert_eq!(preview.preview().removed_occurrences, 1);
    assert_eq!(preview.execute(&query).unwrap().rows().len(), 2);
    assert!(foreign.commit_plan(&plan, TransactionId::new(481_020)).is_err());
    db.commit_plan(&plan, TransactionId::new(481_021)).unwrap();
    assert_eq!(db.query_source_native466(&query).unwrap().rows(), preview.execute(&query).unwrap().rows());
    assert_eq!(old.source_objects469::<Target474>().unwrap().get(Id::new(2)).unwrap()
        .unwrap().value().name, "target-2");
    assert!(matches!(db.commit_plan(&plan, TransactionId::new(481_021)).unwrap(),
        cfmd::CommitOutcome::AlreadyCommitted { .. } | cfmd::CommitOutcome::AlreadySatisfied { .. }));
    assert!(db.commit_plan(&plan, TransactionId::new(481_022)).is_err());
    db.checkpoint_source_native466().unwrap();
    drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert!(reopened.objects::<Target474>().unwrap().get(Id::new(2)).unwrap().is_none());
    assert_eq!(reopened.objects::<Target474>().unwrap().get(Id::new(91)).unwrap()
        .unwrap().value().name, "created");
    drop(reopened); drop(old); drop(plan); drop(preview); drop(foreign);
    std::fs::remove_dir_all(path).unwrap();
    std::fs::remove_dir_all(foreign_path).unwrap();
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont482.ref.only", authoritative)]
struct RefOnly482 {
    #[cfmd(id)] id: Id<RefOnly482>,
    target: Ref<Target474>,
    optional: Option<Ref<Target474>>,
}

#[test]
fn cont482_experimental_direct_ref_birth() {
    let path = std::env::temp_dir().join(format!("cfmd-cont482-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    let full = Database::create(&path, Schema::builder()
        .object::<Target474>().object::<RefOnly482>().build().unwrap()).unwrap();
    let mut setup = full.plan().unwrap();
    setup.create_object(Target474::relation_id(), Target474 { id: Id::new(1), name: "target".into() }.into_row()).unwrap();
    full.commit_plan(&setup, TransactionId::new(482_010)).unwrap();
    drop(setup);
    full.checkpoint_for_source_handoff470().unwrap();
    let db = full.into_source_native_authority470().unwrap();
    let mut plan = db.plan().unwrap();
    let created = RefOnly482 { id: Id::new(482), target: Ref::new(Id::new(1)), optional: None };
    plan.create_flat481(created).unwrap();
    assert!(plan.create_flat481(RefOnly482 { id: Id::new(490), target: Ref::new(Id::new(999)), optional: None }).is_err());
    assert!(plan.create_flat481(RefOnly482 { id: Id::new(491), target: Ref::new(Id::new(1)), optional: Some(Ref::new(Id::new(999))) }).is_err());
    let attempt = db.commit_plan(&plan, TransactionId::new(482_011));
    eprintln!("REFERENCE_BIRTH_RESULT: {attempt:?}");
    assert!(attempt.is_ok(), "direct Ref birth failed: {attempt:?}");
    let born = db.objects::<RefOnly482>().unwrap().get(Id::new(482)).unwrap().unwrap();
    assert_eq!(born.value().target.id().raw(), 1);
    assert!(born.value().optional.is_none());
    assert!(db.objects::<RefOnly482>().unwrap().get(Id::new(999)).unwrap().is_none());
    db.checkpoint_source_native466().unwrap();
    drop(born); drop(plan); drop(db);
    let db = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert_eq!(db.objects::<RefOnly482>().unwrap().get(Id::new(482)).unwrap().unwrap()
        .value().target.id().raw(), 1);
    let old = db.snapshot().unwrap().detach_source_native468().unwrap();
    let mut death = db.plan().unwrap();
    death.create_flat481(RefOnly482 { id: Id::new(500), target: Ref::new(Id::new(1)), optional: Some(Ref::new(Id::new(1))) }).unwrap();
    assert!(db.commit_plan(&death, TransactionId::new(482_012)).is_ok());
    let optional = db.objects::<RefOnly482>().unwrap().get(Id::new(500)).unwrap().unwrap();
    assert_eq!(optional.value().optional.as_ref().unwrap().id().raw(), 1);
    drop(optional);
    let mut delete = db.plan().unwrap();
    delete.delete_flat481(Id::<RefOnly482>::new(482)).unwrap();
    let deleted = db.commit_plan(&delete, TransactionId::new(482_013));
    assert!(deleted.is_ok(), "direct Ref delete failed: {deleted:?}");
    assert!(db.objects::<RefOnly482>().unwrap().get(Id::new(482)).unwrap().is_none());
    assert_eq!(old.source_objects469::<RefOnly482>().unwrap().get(Id::new(482)).unwrap().unwrap()
        .value().target.id().raw(), 1);
    db.checkpoint_source_native466().unwrap();
    drop(old); drop(death); drop(delete); drop(db);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont483_explicit_empty_many_and_owned_many_lifecycle_is_source_certified() {
    let (db, path) = staged();
    let old = db.snapshot().unwrap().detach_source_native468().unwrap();

    let mut birth = db.plan().unwrap();
    // Both collections are explicit fields; only their edge payload is separate.
    birth.create_flat481(Owner474 {
        id: Id::new(483), target: Ref::new(Id::new(1)),
        optional: None, members: Many::empty(),
    }).unwrap();
    birth.create_flat481(OwnedOwner474 {
        id: Id::new(484), members: OwnedMany::empty(),
    }).unwrap();
    // A nonempty detached graph must not be silently discarded by into_row().
    assert!(birth.create_flat481(Owner474 {
        id: Id::new(485), target: Ref::new(Id::new(1)), optional: None,
        members: Many::new([Target474 { id: Id::new(486), name: "pending".into() }]),
    }).is_err());
    assert!(birth.create_flat481(OwnedOwner474 {
        id: Id::new(487), members: OwnedMany::new([Target474 {
            id: Id::new(488), name: "pending-owned".into(),
        }]),
    }).is_err());
    db.commit_plan(&birth, TransactionId::new(483_001)).unwrap();
    assert_eq!(db.objects::<Owner474>().unwrap().get(Id::new(483)).unwrap().unwrap()
        .value().members.count().unwrap(), 0);
    assert_eq!(db.objects::<OwnedOwner474>().unwrap().get(Id::new(484)).unwrap().unwrap()
        .value().members.count().unwrap(), 0);
    assert!(old.source_objects469::<Owner474>().unwrap().get(Id::new(483)).unwrap().is_none());

    let mut death = db.plan().unwrap();
    death.delete_flat481(Id::<Owner474>::new(483)).unwrap();
    death.delete_flat481(Id::<OwnedOwner474>::new(484)).unwrap();
    db.commit_plan(&death, TransactionId::new(483_002)).unwrap();
    assert!(db.objects::<Owner474>().unwrap().get(Id::new(483)).unwrap().is_none());
    assert!(db.objects::<OwnedOwner474>().unwrap().get(Id::new(484)).unwrap().is_none());

    // Ordinary explicit Many edges must prevent silent owner deletion.
    let edge = db.objects::<Owner474>().unwrap().stage_many_edge474(
        Id::new(3), "members", Id::<Target474>::new(1), SourceManyEdgeAction474::Attach).unwrap();
    db.commit_source_many_edge474(TransactionId::new(483_003), edge).unwrap();
    assert!(db.plan().unwrap().delete_flat481(Id::<Owner474>::new(3)).is_err());
    let owned = db.objects::<OwnedOwner474>().unwrap().stage_owned_edge475(
        "members", Id::<Target474>::new(2), None, Some(Id::new(4))).unwrap();
    db.commit_source_owned_edge475(TransactionId::new(483_004), owned).unwrap();
    assert!(db.plan().unwrap().delete_flat481(Id::<OwnedOwner474>::new(4)).is_err());

    db.checkpoint_source_native466().unwrap();
    drop(birth); drop(death); drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert_eq!(reopened.objects::<Owner474>().unwrap().get(Id::new(3)).unwrap().unwrap()
        .value().members.count().unwrap(), 1);
    assert_eq!(reopened.objects::<OwnedOwner474>().unwrap().get(Id::new(4)).unwrap().unwrap()
        .value().members.count().unwrap(), 1);
    drop(reopened); drop(old);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont483_newborn_owner_and_explicit_many_edges_are_one_atomic_wal() {
    let (db, path) = staged();
    let pinned = db.snapshot().unwrap().detach_source_native468().unwrap();
    let mut plan = db.plan().unwrap();
    plan.create_flat481(Owner474 {
        id: Id::new(4831), target: Ref::new(Id::new(1)),
        optional: None, members: Many::empty(),
    }).unwrap();
    plan.attach_newborn_many483(Id::<Owner474>::new(4831), "members", Id::<Target474>::new(1)).unwrap();
    plan.attach_newborn_many483(Id::<Owner474>::new(4831), "members", Id::<Target474>::new(2)).unwrap();
    assert!(plan.attach_newborn_many483(Id::<Owner474>::new(4831),
        "members", Id::<Target474>::new(1)).is_err());
    assert!(plan.attach_newborn_many483(Id::<Owner474>::new(4832),
        "members", Id::<Target474>::new(1)).is_err());
    assert!(plan.attach_newborn_many483(Id::<Owner474>::new(4831),
        "members", Id::<Target474>::new(999)).is_err());
    assert!(plan.attach_newborn_many483(Id::<Owner474>::new(4831),
        "unknown", Id::<Target474>::new(1)).is_err());
    assert!(plan.attach_newborn_many483(Id::<Owner474>::new(4831),
        "members", Id::<Owner474>::new(3)).is_err());
    let candidate = plan.candidate().unwrap();
    assert!(candidate.preview().inserted_occurrences >= 3);
    let owner_query = cfmd::dynamic::Query::scan(Owner474::relation_id());
    let edge_query = cfmd::dynamic::Query::scan(
        Owner474::many_fields().into_iter().find(|f| f.name() == "members").unwrap().relation());
    let predicted_owner = candidate.execute(&owner_query).unwrap();
    let predicted_edges = candidate.execute(&edge_query).unwrap();
    db.commit_plan(&plan, TransactionId::new(483_010)).unwrap();
    assert_eq!(predicted_owner.rows(), db.query_source_native466(&owner_query).unwrap().rows());
    assert_eq!(predicted_edges.rows(), db.query_source_native466(&edge_query).unwrap().rows());
    let born = db.objects::<Owner474>().unwrap().get(Id::new(4831)).unwrap().unwrap();
    assert_eq!(born.value().members.count().unwrap(), 2);
    assert_eq!(born.value().members.load().unwrap().len(), 2);
    assert!(pinned.source_objects469::<Owner474>().unwrap().get(Id::new(4831)).unwrap().is_none());
    db.checkpoint_source_native466().unwrap();
    drop(born); drop(db); drop(plan);
    let reopen = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert_eq!(reopen.objects::<Owner474>().unwrap().get(Id::new(4831)).unwrap().unwrap()
        .value().members.count().unwrap(), 2);
    drop(reopen);drop(pinned);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont483_newborn_owned_owner_has_global_b1_exclusivity_and_reopens() {
    let (db, path) = staged();
    let source = db.snapshot().unwrap().detach_source_native468().unwrap();
    let mut plan = db.plan().unwrap();
    plan.create_flat481(OwnedOwner474 {
        id: Id::new(4834), members: OwnedMany::empty(),
    }).unwrap();
    plan.create_flat481(OwnedOwner474 {
        id: Id::new(4835), members: OwnedMany::empty(),
    }).unwrap();
    assert!(plan.attach_newborn_many483(Id::<OwnedOwner474>::new(4834),
        "members", Id::<Target474>::new(1)).is_err());
    plan.attach_newborn_owned483(Id::<OwnedOwner474>::new(4834),
        "members", Id::<Target474>::new(1)).unwrap();
    assert!(plan.attach_newborn_owned483(Id::<OwnedOwner474>::new(4835),
        "members", Id::<Target474>::new(1)).is_err());
    assert!(plan.attach_newborn_owned483(Id::<OwnedOwner474>::new(4835),
        "members", Id::<Target474>::new(999)).is_err());
    db.commit_plan(&plan, TransactionId::new(483_020)).unwrap();
    assert_eq!(db.objects::<OwnedOwner474>().unwrap().get(Id::new(4834)).unwrap().unwrap()
        .value().members.count().unwrap(), 1);
    assert_eq!(db.objects::<OwnedOwner474>().unwrap().get(Id::new(4835)).unwrap().unwrap()
        .value().members.count().unwrap(), 0);
    assert!(db.plan().unwrap().attach_newborn_owned483(
        Id::<OwnedOwner474>::new(4834), "members", Id::<Target474>::new(2)).is_err());
    let mut additional = db.plan().unwrap();
    additional.create_flat481(OwnedOwner474 {
        id: Id::new(4836), members: OwnedMany::empty(),
    }).unwrap();
    assert!(additional.attach_newborn_owned483(Id::<OwnedOwner474>::new(4836),
        "members", Id::<Target474>::new(1)).is_err());
    // Source-alive is insufficient when another staged effect kills the target.
    additional.delete_flat481(Id::<Target474>::new(2)).unwrap();
    assert!(additional.attach_newborn_owned483(Id::<OwnedOwner474>::new(4836),
        "members", Id::<Target474>::new(2)).is_err());
    db.checkpoint_source_native466().unwrap();
    drop(additional); drop(db);drop(plan);
    let reopen = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert_eq!(reopen.objects::<OwnedOwner474>().unwrap().get(Id::new(4834)).unwrap().unwrap()
        .value().members.count().unwrap(), 1);
    assert!(source.source_objects469::<OwnedOwner474>().unwrap().get(Id::new(4834)).unwrap().is_none());
    drop(reopen);drop(source);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont484_source_journal_stages_ref_many_scalar_one_rowless_wal() {
    let (db, path) = staged();
    let old = db.objects::<Owner474>().unwrap();
    let mut journal = db.source_intent472().unwrap()
        .with_idempotency_key(TransactionId::new(484_201)).unwrap();
    assert!(journal.is_empty());
    let source_plan = journal.source_plan484().unwrap();
    assert!(source_plan.is_empty484());
    source_plan.set_reference(Id::<Owner474>::new(3), |o| o.target(),
        Ref::<Target474>::new(Id::new(2))).unwrap();
    source_plan.set_reference(Id::<Owner474>::new(3), |o| o.optional(),
        None::<Ref<Target474>>).unwrap();
    source_plan.change_many(Id::<Owner474>::new(3), "members", Id::<Target474>::new(1),
        SourceManyEdgeAction474::Attach).unwrap();
    let candidate = source_plan.candidate().unwrap();
    assert_eq!(candidate.preview().touched_relations, 2);
    assert!(!journal.is_empty());
    assert!(journal.set_source_scalar473::<Target474, _, _, _>(
        Id::new(2), |t| t.name(), "forbidden".to_owned()).is_err());
    let q = cfmd::dynamic::Query::scan(Owner474::relation_id());
    let expected = candidate.execute(&q).unwrap();
    db.commit_source_intent477(&journal).unwrap();
    assert_eq!(db.query_source_native466(&q).unwrap().rows(), expected.rows());
    assert_eq!(db.objects::<Owner474>().unwrap().get(Id::new(3)).unwrap()
        .unwrap().value().members.count().unwrap(), 1);
    assert_eq!(old.get(Id::new(3)).unwrap().unwrap().value().members.count().unwrap(), 0);
    assert!(matches!(db.commit_source_intent477(&journal).unwrap(),
        cfmd::CommitOutcome::AlreadyCommitted { .. } | cfmd::CommitOutcome::AlreadySatisfied { .. }));
    db.checkpoint_source_native466().unwrap();
    drop(old); drop(candidate); drop(journal); drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert_eq!(reopened.query_source_native466(&q).unwrap().rows(), expected.rows());
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont484_source_plan_journal_rejects_legacy_and_stale_formation() {
    let (db, path) = staged();
    let mut journal = db.source_intent472().unwrap();
    let plan = journal.source_plan484().unwrap();
    plan.set_reference(Id::<Owner474>::new(3), |o| o.target(),
        Ref::<Target474>::new(Id::new(2))).unwrap();
    assert!(journal.delete_source_object_graph484::<Target474>(Id::new(1)).is_err());
    let mut competing = db.plan().unwrap();
    competing.set_reference(Id::<Owner474>::new(3), |o| o.optional(),
        None::<Ref<Target474>>).unwrap();
    db.commit_plan(&competing, TransactionId::new(484_202)).unwrap();
    assert!(db.commit_source_intent477(&journal).is_err());
    assert_eq!(db.objects::<Owner474>().unwrap().get(Id::new(3)).unwrap()
        .unwrap().value().target.id().raw(), 1);
    drop(db); drop(journal); drop(competing);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont484_source_journal_newborn_owner_and_existing_target_one_wal() {
    let (db, path) = staged();
    let mut journal = db.source_intent472().unwrap()
        .with_idempotency_key(TransactionId::new(484_211)).unwrap();
    let plan = journal.source_plan484().unwrap();
    plan.create_flat481(OwnedOwner474 {
        id: Id::new(4841), members: OwnedMany::empty(),
    }).unwrap();
    plan.attach_newborn_owned483(Id::<OwnedOwner474>::new(4841),
        "members", Id::<Target474>::new(2)).unwrap();
    let relation = OwnedOwner474::many_fields().into_iter()
        .find(|r| r.name() == "members").unwrap().relation();
    let candidate = plan.candidate().unwrap();
    let expected = candidate.execute(&cfmd::dynamic::Query::scan(relation)).unwrap();
    assert_eq!(expected.rows().len(), 1);
    db.commit_source_intent477(&journal).unwrap();
    assert_eq!(db.query_source_native466(&cfmd::dynamic::Query::scan(relation)).unwrap().rows(),
        expected.rows());
    assert_eq!(db.objects::<OwnedOwner474>().unwrap().get(Id::new(4841)).unwrap()
        .unwrap().value().members.count().unwrap(), 1);
    db.checkpoint_source_native466().unwrap();
    drop(journal); drop(candidate); drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert_eq!(reopened.objects::<OwnedOwner474>().unwrap().get(Id::new(4841)).unwrap()
        .unwrap().value().members.count().unwrap(), 1);
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont488_scoped_rowless_read_your_writes_failure_atomicity_and_reopen() {
    let (db, path) = staged();
    let query = cfmd::dynamic::Query::scan(Owner474::relation_id());
    let base = db.query_source_native466(&query).unwrap();
    let many_relation = Owner474::many_fields().into_iter().find(|r| r.name() == "members").unwrap().relation();
    let many_query = cfmd::dynamic::Query::scan(many_relation);
    let mut scope = db.scope488().unwrap();
    assert_eq!(scope.execute(&query).unwrap().rows(), base.rows());
    assert!(!scope.has_staged_effects());
    assert!(scope.preview().is_err());
    scope.stage(|draft, before| {
        assert_eq!(before.execute(&query)?.rows(), base.rows());
        draft.set_reference(Id::<Owner474>::new(3), |o| o.target(),
            Ref::<Target474>::new(Id::new(2)))?;
        Ok(())
    }).unwrap();
    let first = scope.read();
    let first_rows = first.execute(&query).unwrap();
    assert_ne!(first_rows.rows(), base.rows());
    scope.stage(|draft, prior| {
        assert_eq!(prior.execute(&query)?.rows(), first_rows.rows());
        draft.change_many(Id::<Owner474>::new(3), "members", Id::<Target474>::new(1),
            SourceManyEdgeAction474::Attach)?;
        Ok(())
    }).unwrap();
    assert_eq!(scope.preview().unwrap().touched_relations, 2);
    let combined = scope.execute(&query).unwrap();
    assert_eq!(first.execute(&query).unwrap().rows(), first_rows.rows());
    assert_eq!(combined.rows(), first_rows.rows());
    assert_eq!(first.execute(&many_query).unwrap().rows().len(), 0);
    assert_eq!(scope.execute(&many_query).unwrap().rows().len(), 1);
    let rejected = scope.stage(|draft, previous| {
        assert_eq!(previous.execute(&query)?.rows(), combined.rows());
        draft.set_reference(Id::<Owner474>::new(3), |o| o.optional(),
            None::<Ref<Target474>>)?;
        draft.change_many(Id::<Owner474>::new(3), "members", Id::<Target474>::new(999),
            SourceManyEdgeAction474::Attach)?;
        Ok(())
    });
    assert!(rejected.is_err());
    assert_eq!(scope.execute(&query).unwrap().rows(), combined.rows());
    assert_eq!(scope.execute(&many_query).unwrap().rows().len(), 1);
    assert_eq!(scope.preview().unwrap().touched_relations, 2);
    assert_eq!(db.query_source_native466(&query).unwrap().rows(), base.rows());
    assert!(matches!(scope.commit(&db, TransactionId::new(488_001)).unwrap(),
        cfmd::CommitOutcome::Committed { .. }));
    assert_eq!(db.query_source_native466(&query).unwrap().rows(), combined.rows());
    assert_eq!(db.query_source_native466(&many_query).unwrap().rows().len(), 1);
    assert!(matches!(scope.commit(&db, TransactionId::new(488_001)).unwrap(),
        cfmd::CommitOutcome::AlreadyCommitted { .. } | cfmd::CommitOutcome::AlreadySatisfied { .. }));
    assert!(scope.commit(&db, TransactionId::new(488_002)).is_err());
    assert_eq!(scope.execute(&query).unwrap().rows(), combined.rows());
    db.checkpoint_source_native466().unwrap();
    drop(scope); drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert_eq!(reopened.query_source_native466(&query).unwrap().rows(), combined.rows());
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont488_scope_rejects_foreign_owner_stale_epoch_and_empty_commit() {
    let (db, path) = staged();
    let (foreign, foreign_path) = staged();
    let mut empty = db.scope488().unwrap();
    assert!(empty.commit(&db, TransactionId::new(488_010)).is_err());
    let query = cfmd::dynamic::Query::scan(Owner474::relation_id());
    let formation = empty.formation_revision();
    empty.stage(|draft, _| {
        draft.set_reference(Id::<Owner474>::new(3), |o| o.target(),
            Ref::<Target474>::new(Id::new(2)))?;
        Ok(())
    }).unwrap();
    assert_eq!(empty.formation_revision(), formation);
    assert!(empty.commit(&foreign, TransactionId::new(488_011)).is_err());
    let prior = empty.execute(&query).unwrap();
    let mut competing = db.plan().unwrap();
    competing.set_reference(Id::<Owner474>::new(3), |o| o.optional(), None::<Ref<Target474>>).unwrap();
    db.commit_plan(&competing, TransactionId::new(488_012)).unwrap();
    assert!(empty.commit(&db, TransactionId::new(488_013)).is_err());
    assert_eq!(empty.execute(&query).unwrap().rows(), prior.rows());
    assert_ne!(db.query_source_native466(&query).unwrap().rows(), prior.rows());
    drop(empty); drop(competing); drop(db); drop(foreign);
    std::fs::remove_dir_all(path).unwrap();
    std::fs::remove_dir_all(foreign_path).unwrap();
}

#[test]
fn cont488_scope_newborn_owned_many_staged_atomically() {
    let (db, path) = staged();
    let relation = OwnedOwner474::many_fields().into_iter()
        .find(|r| r.name() == "members").unwrap().relation();
    let query = cfmd::dynamic::Query::scan(relation);
    let mut scope = db.scope488().unwrap();
    scope.stage(|draft, _| {
        draft.create_flat481(OwnedOwner474 { id: Id::new(4881), members: OwnedMany::empty() })?;
        Ok(())
    }).unwrap();
    let newborn = scope.read();
    scope.stage(|draft, _| {
        draft.attach_newborn_owned483(Id::<OwnedOwner474>::new(4881), "members", Id::<Target474>::new(1))?;
        Ok(())
    }).unwrap();
    assert!(newborn.execute(&query).unwrap().rows().is_empty());
    assert_eq!(scope.execute(&query).unwrap().rows().len(), 1);
    let expected = scope.execute(&query).unwrap();
    scope.commit(&db, TransactionId::new(488_020)).unwrap();
    assert_eq!(db.query_source_native466(&query).unwrap().rows(), expected.rows());
    assert_eq!(db.objects::<OwnedOwner474>().unwrap().get(Id::new(4881)).unwrap().unwrap()
        .value().members.count().unwrap(), 1);
    drop(newborn); drop(scope); drop(db);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont488_scope_pins_physical_without_retaining_durable_writer() {
    let (db, path) = staged();
    let query = cfmd::dynamic::Query::scan(Owner474::relation_id());
    let mut scope = db.scope488().unwrap();
    scope.stage(|draft, _| {
        draft.set_reference(Id::<Owner474>::new(3), |o| o.target(),
            Ref::<Target474>::new(Id::new(2)))?;
        Ok(())
    }).unwrap();
    let expected = scope.execute(&query).unwrap();
    let formation = scope.formation_revision();
    drop(db);
    assert_eq!(scope.formation_revision(), formation);
    assert_eq!(scope.execute(&query).unwrap().rows(), expected.rows());
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    // A reopened DB has a new database owner even at an equal durable epoch;
    // a retained source scope cannot silently publish into it.
    assert!(scope.commit(&reopened, TransactionId::new(488_030)).is_err());
    assert_ne!(reopened.query_source_native466(&query).unwrap().rows(), expected.rows());
    drop(reopened); drop(scope);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont489_rowless_scoped_causal_observations_are_persisted_with_exact_prefix() {
    let (db, path) = staged();
    let query = cfmd::dynamic::Query::scan(Owner474::relation_id());
    let many_relation = Owner474::many_fields().into_iter()
        .find(|field| field.name() == "members").unwrap().relation();
    let many_query = cfmd::dynamic::Query::scan(many_relation);
    let mut scope = db.scope488().unwrap();
    let initial = scope.observe489(&query).unwrap();
    assert_eq!(scope.observation_count489(), 1);
    assert_eq!(initial.rows(), db.query_source_native466(&query).unwrap().rows());
    assert!(scope.observe489(&cfmd::dynamic::Query::scan(cfmd::dynamic::RelationId::new(999999))).is_err());
    assert_eq!(scope.observation_count489(), 1);
    scope.stage(|draft, previous| {
        assert_eq!(previous.execute(&query)?.rows(), initial.rows());
        draft.set_reference(Id::<Owner474>::new(3), |owner| owner.target(),
            Ref::<Target474>::new(Id::new(2)))?;
        Ok(())
    }).unwrap();
    let after_ref = scope.observe489(&query).unwrap();
    assert_ne!(after_ref.rows(), initial.rows());
    scope.stage(|draft, _| {
        draft.change_many(Id::<Owner474>::new(3), "members", Id::<Target474>::new(1),
            SourceManyEdgeAction474::Attach)?;
        Ok(())
    }).unwrap();
    let after_many = scope.observe489(&many_query).unwrap();
    assert_eq!(after_many.rows().len(), 1);
    assert_eq!(scope.observation_count489(), 3);
    let rejected = scope.stage(|draft, _| {
        draft.change_many(Id::<Owner474>::new(3), "members", Id::<Target474>::new(999),
            SourceManyEdgeAction474::Attach)?;
        Ok(())
    });
    assert!(rejected.is_err());
    assert_eq!(scope.observation_count489(), 3);
    let outcome = scope.commit(&db, TransactionId::new(489_001));
    assert!(outcome.is_ok(), "causal source-native WAL rejected: {outcome:?}");
    assert_eq!(db.query_source_native466(&query).unwrap().rows(), after_ref.rows());
    assert_eq!(db.query_source_native466(&many_query).unwrap().rows(), after_many.rows());
    assert!(matches!(scope.commit(&db, TransactionId::new(489_001)).unwrap(),
        cfmd::CommitOutcome::AlreadyCommitted { .. } | cfmd::CommitOutcome::AlreadySatisfied { .. }));
    db.checkpoint_source_native466().unwrap();
    drop(scope); drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert_eq!(reopened.query_source_native466(&many_query).unwrap().rows(), after_many.rows());
    assert_eq!(reopened.query_source_native466(&query).unwrap().rows(), after_ref.rows());
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont489_rowless_scoped_causal_commit_rejects_stale_source() {
    let (db, path) = staged();
    let query = cfmd::dynamic::Query::scan(Owner474::relation_id());
    let mut scope = db.scope488().unwrap();
    scope.observe489(&query).unwrap();
    scope.stage(|draft, _| {
        draft.set_reference(Id::<Owner474>::new(3), |owner| owner.target(),
            Ref::<Target474>::new(Id::new(2)))?;
        Ok(())
    }).unwrap();
    let changed = scope.observe489(&query).unwrap();
    let mut competing = db.plan().unwrap();
    competing.set_reference(Id::<Owner474>::new(3), |owner| owner.optional(), None::<Ref<Target474>>).unwrap();
    db.commit_plan(&competing, TransactionId::new(489_002)).unwrap();
    assert!(scope.commit(&db, TransactionId::new(489_003)).is_err());
    assert_eq!(scope.execute(&query).unwrap().rows(), changed.rows());
    drop(scope); drop(competing); drop(db);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont489_scoped_causal_stage_is_atomic_and_reader_sealed() {
    let (db, path) = staged();
    let query = cfmd::dynamic::Query::scan(Owner474::relation_id());
    let mut scope = db.scope488().unwrap();
    let mut escaped: Option<cfmd::SourceScopedRead488> = None;
    assert!(scope.stage(|draft, read| {
        assert_eq!(read.observe489(&query)?.rows(), read.execute(&query)?.rows());
        escaped = Some(read.clone());
        draft.set_reference(Id::<Owner474>::new(3), |owner| owner.target(),
            Ref::<Target474>::new(Id::new(2)))?;
        draft.change_many(Id::<Owner474>::new(3), "members", Id::<Target474>::new(999),
            SourceManyEdgeAction474::Attach)?;
        Ok(())
    }).is_err());
    assert_eq!(scope.observation_count489(), 0);
    assert!(escaped.take().unwrap().observe489(&query).is_err());
    assert!(!scope.has_staged_effects());
    scope.stage(|draft, prior| {
        assert_eq!(prior.observe489(&query)?.rows(), prior.execute(&query)?.rows());
        draft.set_reference(Id::<Owner474>::new(3), |owner| owner.target(),
            Ref::<Target474>::new(Id::new(2)))?;
        Ok(())
    }).unwrap();
    assert_eq!(scope.observation_count489(), 1);
    let updated = scope.execute(&query).unwrap();
    let mut accepted_reader = None;
    scope.stage(|draft, read| {
        accepted_reader = Some(read.clone());
        assert_eq!(read.observe489(&query)?.rows(), updated.rows());
        draft.change_many(Id::<Owner474>::new(3), "members", Id::<Target474>::new(1),
            SourceManyEdgeAction474::Attach)?;
        Ok(())
    }).unwrap();
    assert_eq!(scope.observation_count489(), 2);
    assert!(accepted_reader.unwrap().observe489(&query).is_err());
    assert!(scope.commit(&db, TransactionId::new(489_010)).is_ok());
    assert_eq!(db.query_source_native466(&query).unwrap().rows(), updated.rows());
    drop(scope); drop(db);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont490_typed_flat_scope_captures_guard_and_publishes_from_speculative_world() {
    let (db, path) = staged();
    let mut scope = db.scope488().unwrap();
    let first = scope.get_flat490::<Target474>(Id::new(1)).unwrap().unwrap();
    assert_eq!(first.name, "target-1");
    assert!(scope.get_flat490::<Target474>(Id::new(490)).unwrap().is_none());
    assert!(scope.require_flat490::<Target474>(Id::new(1),
        |row| row.is_some_and(|object| object.name == "wrong")).is_err());
    assert_eq!(scope.observation_count489(), 0);
    scope.require_flat490::<Target474>(Id::new(1),
        |row| row.is_some_and(|object| object.name == "target-1")).unwrap();
    assert_eq!(scope.observation_count489(), 1);

    let mut escaped = None;
    scope.stage(|draft, read| {
        assert_eq!(read.get_flat490::<Target474>(Id::new(2))?.unwrap().name, "target-2");
        read.require_flat490::<Target474>(Id::new(490), |row| row.is_none())?;
        escaped = Some(read.clone());
        draft.create_flat481(Target474 { id: Id::new(490), name: "speculative".into() })?;
        Ok(())
    }).unwrap();
    assert!(escaped.unwrap().require_flat490::<Target474>(Id::new(490), |_| true).is_err());
    assert_eq!(scope.observation_count489(), 2);
    assert_eq!(scope.get_flat490::<Target474>(Id::new(490)).unwrap().unwrap().name, "speculative");
    // This observation is bound to the staged intent prefix that created 490.
    scope.require_flat490::<Target474>(Id::new(490),
        |row| row.is_some_and(|object| object.name == "speculative")).unwrap();
    assert_eq!(scope.observation_count489(), 3);
    assert!(scope.stage(|draft, read| {
        read.require_flat490::<Target474>(Id::new(490), |row|
            row.is_some_and(|object| object.name == "speculative"))?;
        draft.create_flat481(Target474 { id: Id::new(490), name: "conflict".into() })?;
        Ok(())
    }).is_err());
    assert_eq!(scope.observation_count489(), 3);
    assert_eq!(scope.get_flat490::<Target474>(Id::new(490)).unwrap().unwrap().name, "speculative");
    assert!(scope.commit(&db, TransactionId::new(490_001)).is_ok());
    assert_eq!(db.objects::<Target474>().unwrap().get(Id::new(490)).unwrap().unwrap().value().name,
        "speculative");
    assert!(matches!(scope.commit(&db, TransactionId::new(490_001)).unwrap(),
        cfmd::CommitOutcome::AlreadyCommitted { .. } | cfmd::CommitOutcome::AlreadySatisfied { .. }));
    db.checkpoint_source_native466().unwrap();
    drop(scope); drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert_eq!(reopened.objects::<Target474>().unwrap().get(Id::new(490)).unwrap().unwrap().value().name,
        "speculative");
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont490_typed_requirements_fail_closed_on_unbound_many_and_rejected_stage() {
    let (db, path) = staged();
    let mut scope = db.scope488().unwrap();
    // No fake hydration of explicit Many/OwnedMany: those are actual schema
    // relations and require their own source-certified speculative edge binder.
    assert!(scope.get_flat490::<Owner474>(Id::new(3)).is_err());
    assert!(scope.require_flat490::<OwnedOwner474>(Id::new(4), |_| true).is_err());
    assert_eq!(scope.observation_count489(), 0);
    let mut escaped = None;
    assert!(scope.stage(|draft, read| {
        escaped = Some(read.clone());
        read.require_flat490::<Target474>(Id::new(1),
            |row| row.is_some_and(|object| object.name == "not-target-1"))?;
        draft.create_flat481(Target474 { id: Id::new(491), name: "must-not-appear".into() })?;
        Ok(())
    }).is_err());
    assert!(escaped.unwrap().require_flat490::<Target474>(Id::new(1), |_| true).is_err());
    assert!(!scope.has_staged_effects());
    assert_eq!(scope.observation_count489(), 0);
    assert!(scope.get_flat490::<Target474>(Id::new(491)).unwrap().is_none());
    drop(scope); drop(db);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont490_speculative_many_ids_use_declared_edge_source_and_durable_causal_guard() {
    let (db, path) = staged();
    let mut scope = db.scope488().unwrap();
    let old_reader = scope.read();
    assert!(scope.many_targets490::<Owner474, Target474>(Id::new(3), "members").unwrap().is_empty());
    let mut retained = None;
    scope.stage(|draft, read| {
        retained = Some(read.clone());
        assert!(read.require_many_targets490::<Owner474, Target474>(Id::new(3), "members",
            |members| !members.is_empty()).is_err());
        read.require_many_targets490::<Owner474, Target474>(Id::new(3), "members",
            |members| members.is_empty())?;
        draft.change_many(Id::<Owner474>::new(3), "members", Id::<Target474>::new(1),
            SourceManyEdgeAction474::Attach)?;
        Ok(())
    }).unwrap();
    assert_eq!(scope.observation_count489(), 1);
    assert!(retained.unwrap().observe_many_targets490::<Owner474, Target474>(Id::new(3), "members").is_err());
    assert!(old_reader.many_targets490::<Owner474, Target474>(Id::new(3), "members").unwrap().is_empty());
    assert_eq!(scope.many_targets490::<Owner474, Target474>(Id::new(3), "members").unwrap(),
        vec![Id::<Target474>::new(1)]);
    assert!(scope.require_many_targets490::<Owner474, Target474>(Id::new(3), "members",
        |members| members.is_empty()).is_err());
    assert_eq!(scope.observation_count489(), 1);
    scope.require_many_targets490::<Owner474, Target474>(Id::new(3), "members",
        |members| members == [Id::<Target474>::new(1)]).unwrap();
    assert_eq!(scope.observation_count489(), 2);
    assert!(scope.many_targets490::<Owner474, OwnedOwner474>(Id::new(3), "members").is_err());
    assert!(scope.many_targets490::<Owner474, Target474>(Id::new(3), "not-declared").is_err());
    assert!(scope.commit(&db, TransactionId::new(490_020)).is_ok());
    assert_eq!(db.objects::<Owner474>().unwrap().get(Id::new(3)).unwrap().unwrap()
        .value().members.count().unwrap(), 1);
    db.checkpoint_source_native466().unwrap();
    drop(scope); drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert_eq!(reopened.objects::<Owner474>().unwrap().get(Id::new(3)).unwrap().unwrap()
        .value().members.count().unwrap(), 1);
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont490_explicit_owned_many_newborn_has_speculative_typed_edge_receipt() {
    let (db, path) = staged();
    let mut scope = db.scope488().unwrap();
    scope.stage(|draft, read| {
        assert!(read.many_targets490::<OwnedOwner474, Target474>(Id::new(4900), "members")?.is_empty());
        draft.create_flat481(OwnedOwner474 { id: Id::new(4900), members: OwnedMany::empty() })?;
        draft.attach_newborn_owned483(Id::<OwnedOwner474>::new(4900), "members", Id::<Target474>::new(2))?;
        Ok(())
    }).unwrap();
    assert!(scope.get_flat490::<OwnedOwner474>(Id::new(4900)).is_err());
    assert_eq!(scope.many_targets490::<OwnedOwner474, Target474>(Id::new(4900), "members").unwrap(),
        vec![Id::<Target474>::new(2)]);
    scope.require_many_targets490::<OwnedOwner474, Target474>(Id::new(4900), "members",
        |members| members == [Id::<Target474>::new(2)]).unwrap();
    assert_eq!(scope.observation_count489(), 1);
    assert!(scope.commit(&db, TransactionId::new(490_030)).is_ok());
    assert_eq!(db.objects::<OwnedOwner474>().unwrap().get(Id::new(4900)).unwrap().unwrap()
        .value().members.count().unwrap(), 1);
    drop(scope); drop(db);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont491_semantic_rule_guard_reuses_kernel_evaluator_with_durable_prefix() {
    let (db, path) = staged();
    let mut scope = db.scope488().unwrap();
    let pass = Target474::rule(|target| target.name().rule().length(8, Some(8)));
    let reject = Target474::rule(|target| target.name().rule().length(20, None));
    assert!(scope.require_rule491::<Target474>(Id::new(9999), pass.clone()).is_err());
    assert!(scope.require_rule491::<Target474>(Id::new(1), reject.clone()).is_err());
    assert_eq!(scope.observation_count489(), 0);
    scope.require_rule491::<Target474>(Id::new(1), pass.clone()).unwrap();
    assert_eq!(scope.observation_count489(), 1);
    // Rules do not pretend to hydrate explicit Many/OwnedMany fields: only
    // the Physical inline owner occurrence is evaluated and certified.
    scope.require_rule491::<Owner474>(Id::new(3), cfmd::SemanticRuleExpr::True).unwrap();
    assert!(scope.require_rule491::<Owner474>(Id::new(3), cfmd::SemanticRuleExpr::False).is_err());
    assert_eq!(scope.observation_count489(), 2);

    scope.stage(|draft, read| {
        read.require_rule491::<Target474>(Id::new(2), pass.clone())?;
        draft.create_flat481(Target474 { id: Id::new(4911), name: "target-3".into() })?;
        Ok(())
    }).unwrap();
    assert_eq!(scope.observation_count489(), 3);
    scope.require_rule491::<Target474>(Id::new(4911), pass).unwrap();
    assert_eq!(scope.observation_count489(), 4);
    assert!(scope.commit(&db, TransactionId::new(491_001)).is_ok());
    assert!(matches!(scope.commit(&db, TransactionId::new(491_001)).unwrap(),
        cfmd::CommitOutcome::AlreadyCommitted { .. } | cfmd::CommitOutcome::AlreadySatisfied { .. }));
    db.checkpoint_source_native466().unwrap();
    drop(scope); drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert_eq!(reopened.objects::<Target474>().unwrap().get(Id::new(4911)).unwrap().unwrap().value().name,
        "target-3");
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont491_failed_rule_stage_and_retained_reader_have_no_durable_obligations() {
    let (db, path) = staged();
    let mut scope = db.scope488().unwrap();
    let mut escaped = None;
    let pass = Target474::rule(|target| target.name().rule().length(8, Some(8)));
    let failed = scope.stage(|draft, read| {
        read.require_rule491::<Target474>(Id::new(1), pass.clone())?;
        escaped = Some(read.clone());
        draft.create_flat481(Target474 { id: Id::new(4912), name: "target-4".into() })?;
        read.require_rule491::<Target474>(Id::new(1), cfmd::SemanticRuleExpr::False)
    });
    assert!(failed.is_err());
    assert_eq!(scope.observation_count489(), 0);
    assert!(!scope.has_staged_effects());
    assert!(escaped.unwrap().require_rule491::<Target474>(Id::new(1), pass.clone()).is_err());
    assert!(scope.require_rule491::<Target474>(Id::new(1),
        cfmd::SemanticRuleExpr::I64Range {
            value: cfmd::RuleValueExpr::Field(Target474::__field_id("missing-column")),
            min: Some(1), max: None,
        }).is_err());
    assert_eq!(scope.observation_count489(), 0);
    scope.stage(|draft, read| {
        assert!(read.require_rule491::<Target474>(Id::new(1),
            cfmd::SemanticRuleExpr::False).is_err());
        read.require_rule491::<Target474>(Id::new(1), pass.clone())?;
        draft.create_flat481(Target474 { id: Id::new(4912), name: "target-4".into() })?;
        Ok(())
    }).unwrap();
    assert_eq!(scope.observation_count489(), 1);
    assert!(scope.commit(&db, TransactionId::new(491_002)).is_ok());
    assert!(db.objects::<Target474>().unwrap().get(Id::new(4912)).unwrap().is_some());
    drop(scope); drop(db);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont491_direct_ref_uses_speculative_target_and_two_durable_receipts() {
    let (db, path) = staged();
    let mut scope = db.scope488().unwrap();
    let old = scope.read();
    assert_eq!(scope.get_reference_flat491::<Owner474, Target474>(Id::new(3), "target")
        .unwrap().unwrap().name, "target-1");
    scope.stage(|draft, read| {
        read.require_reference_flat491::<Owner474, Target474>(Id::new(3), "target",
            |value| value.is_some_and(|target| target.name == "target-1"))?;
        draft.set_reference(Id::<Owner474>::new(3), |owner| owner.target(),
            Ref::<Target474>::new(Id::new(2)))?;
        draft.set_reference(Id::<Owner474>::new(3), |owner| owner.optional(),
            None::<Ref<Target474>>)?;
        Ok(())
    }).unwrap();
    assert_eq!(scope.observation_count489(), 2);
    assert_eq!(scope.get_reference_flat491::<Owner474, Target474>(Id::new(3), "target")
        .unwrap().unwrap().name, "target-2");
    assert_eq!(old.get_reference_flat491::<Owner474, Target474>(Id::new(3), "target")
        .unwrap().unwrap().name, "target-1");
    assert!(scope.get_reference_flat491::<Owner474, Target474>(Id::new(3), "optional")
        .unwrap().is_none());
    scope.require_reference_flat491::<Owner474, Target474>(Id::new(3), "target",
        |value| value.is_some_and(|target| target.name == "target-2")).unwrap();
    assert_eq!(scope.observation_count489(), 4);
    scope.require_reference_flat491::<Owner474, Target474>(Id::new(3), "optional",
        |value| value.is_none()).unwrap();
    assert_eq!(scope.observation_count489(), 5);
    assert!(scope.require_reference_flat491::<Owner474, Target474>(Id::new(3), "optional",
        |value| value.is_some()).is_err());
    assert!(scope.get_reference_flat491::<Owner474, OwnedOwner474>(Id::new(3), "target").is_err());
    assert!(scope.get_reference_flat491::<Owner474, Target474>(Id::new(3), "members").is_err());
    assert_eq!(scope.observation_count489(), 5);
    scope.commit(&db, TransactionId::new(491_003)).unwrap();
    db.checkpoint_source_native466().unwrap();
    drop(scope); drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert_eq!(reopened.objects::<Owner474>().unwrap().get(Id::new(3)).unwrap().unwrap()
        .value().target.id().raw(), 2);
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont491_reference_guard_stage_rollback_and_sealing_are_atomic() {
    let (db, path) = staged();
    let mut scope = db.scope488().unwrap();
    let mut escaped = None;
    let failing = scope.stage(|draft, read| {
        read.require_reference_flat491::<Owner474, Target474>(Id::new(3), "target",
            |value| value.is_some_and(|target| target.name == "target-1"))?;
        escaped = Some(read.clone());
        draft.set_reference(Id::<Owner474>::new(3), |owner| owner.target(),
            Ref::<Target474>::new(Id::new(2)))?;
        read.require_reference_flat491::<Owner474, Target474>(Id::new(3), "target",
            |_| false)
    });
    assert!(failing.is_err());
    assert_eq!(scope.observation_count489(), 0);
    assert!(!scope.has_staged_effects());
    assert!(escaped.unwrap().require_reference_flat491::<Owner474, Target474>(Id::new(3), "target",
        |_| true).is_err());
    scope.stage(|draft, read| {
        assert!(read.require_reference_flat491::<Owner474, Target474>(Id::new(3), "missing",
            |_| true).is_err());
        assert!(read.require_reference_flat491::<Owner474, Target474>(Id::new(3), "target",
            |_| false).is_err());
        read.require_reference_flat491::<Owner474, Target474>(Id::new(3), "target",
            |value| value.is_some_and(|target| target.name == "target-1"))?;
        draft.set_reference(Id::<Owner474>::new(3), |owner| owner.target(),
            Ref::<Target474>::new(Id::new(2)))?;
        Ok(())
    }).unwrap();
    assert_eq!(scope.observation_count489(), 2);
    scope.commit(&db, TransactionId::new(491_004)).unwrap();
    drop(scope); drop(db);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont492_speculative_object_binds_recursive_ref_many_from_one_view() {
    let (db, path) = staged();
    let mut scope = db.scope488().unwrap();
    let before = scope.get_object492::<Owner474>(Id::new(3)).unwrap().unwrap();
    assert_eq!(before.target.load().unwrap().name, "target-1");
    assert_eq!(before.optional.as_ref().unwrap().load().unwrap().name, "target-1");
    assert!(before.members.load().unwrap().is_empty());
    assert!(before.members.is_bound());
    scope.stage(|draft, read| {
        let owner = read.get_object492::<Owner474>(Id::new(3))?.unwrap();
        assert_eq!(owner.target.load()?.name, "target-1");
        draft.set_reference(Id::<Owner474>::new(3), |o| o.target(), Ref::<Target474>::new(Id::new(2)))?;
        draft.set_reference(Id::<Owner474>::new(3), |o| o.optional(), None::<Ref<Target474>>)?;
        draft.change_many(Id::<Owner474>::new(3), "members", Id::<Target474>::new(1),
            SourceManyEdgeAction474::Attach)?;
        Ok(())
    }).unwrap();
    let current = scope.get_object492::<Owner474>(Id::new(3)).unwrap().unwrap();
    assert_eq!(current.target.id().raw(), 2);
    assert_eq!(current.target.load().unwrap().name, "target-2");
    assert!(current.optional.is_none());
    assert_eq!(current.members.count().unwrap(), 1);
    assert_eq!(current.members.load().unwrap()[0].name, "target-1");
    assert_eq!(before.target.load().unwrap().name, "target-1");
    assert_eq!(before.members.count().unwrap(), 0);
    // Old reader cannot silently follow newly staged edges.
    assert_eq!(before.members.load().unwrap().len(), 0);
    assert!(scope.commit(&db, TransactionId::new(492_001)).is_ok());
    db.checkpoint_source_native466().unwrap();
    drop(scope); drop(db);
    let reopen = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    let owner = reopen.scope488().unwrap().get_object492::<Owner474>(Id::new(3)).unwrap().unwrap();
    assert_eq!(owner.target.load().unwrap().name, "target-2");
    assert_eq!(owner.members.load().unwrap()[0].name, "target-1");
    drop(owner); drop(reopen); drop(before);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont492_owned_many_binds_newborn_and_cloned_reader_is_immutable() {
    let (db, path) = staged();
    let mut scope = db.scope488().unwrap();
    let old = scope.read();
    scope.stage(|draft, _| {
        draft.create_flat481(OwnedOwner474 { id: Id::new(4920), members: OwnedMany::empty() })?;
        draft.attach_newborn_owned483(Id::<OwnedOwner474>::new(4920), "members", Id::<Target474>::new(2))?;
        Ok(())
    }).unwrap();
    assert!(old.get_object492::<OwnedOwner474>(Id::new(4920)).unwrap().is_none());
    let owner = scope.get_object492::<OwnedOwner474>(Id::new(4920)).unwrap().unwrap();
    assert!(owner.members.is_bound());
    assert_eq!(owner.members.count().unwrap(), 1);
    assert_eq!(owner.members.load().unwrap()[0].name, "target-2");
    assert_eq!(owner.members.query().unwrap().one().unwrap().name, "target-2");
    assert_eq!(owner.members.where_(|member| member.name().eq("target-2".to_owned())).unwrap().count().unwrap(), 1);
    assert!(scope.get_flat490::<OwnedOwner474>(Id::new(4920)).is_err());
    scope.commit(&db, TransactionId::new(492_002)).unwrap();
    db.checkpoint_source_native466().unwrap();
    drop(scope); drop(db);
    let reopen = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert_eq!(reopen.scope488().unwrap().get_object492::<OwnedOwner474>(Id::new(4920)).unwrap().unwrap()
        .members.load().unwrap()[0].name, "target-2");
    drop(reopen); drop(owner); drop(old);
    std::fs::remove_dir_all(path).unwrap();
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont492.self-referencing.tree", authoritative)]
struct Node492 {
    #[cfmd(id)] id: Id<Node492>,
    name: String,
    next: Option<Ref<Node492>>,
    peers: Many<Node492>,
}

#[test]
fn cont492_recursive_cycles_remain_lazy_and_read_from_one_source() {
    let path = std::env::temp_dir().join(format!("cfmd-cont492-cycle-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    let full = Database::create(&path, Schema::builder().object::<Node492>().build().unwrap()).unwrap();
    let mut original = full.plan().unwrap();
    for (id, next) in [(1, 2), (2, 1)] {
        original.create_object(Node492::relation_id(), Node492 {
            id: Id::new(id), name: format!("node-{id}"),
            next: Some(Ref::new(Id::new(next))), peers: Many::empty(),
        }.into_row()).unwrap();
    }
    full.commit_plan(&original, TransactionId::new(492_010)).unwrap();
    drop(original);
    full.checkpoint_for_source_handoff470().unwrap();
    let db = full.into_source_native_authority470().unwrap();
    let mut scope = db.scope488().unwrap();
    let root = scope.get_object492::<Node492>(Id::new(1)).unwrap().unwrap();
    let second = root.next.as_ref().unwrap().load().unwrap();
    assert_eq!(second.name, "node-2");
    assert_eq!(second.next.as_ref().unwrap().load().unwrap().name, "node-1");
    assert_eq!(root.peers.count().unwrap(), 0);
    scope.stage(|draft, _| {
        draft.change_many(Id::<Node492>::new(1), "peers", Id::<Node492>::new(2),
            SourceManyEdgeAction474::Attach)?;
        Ok(())
    }).unwrap();
    let staged = scope.get_object492::<Node492>(Id::new(1)).unwrap().unwrap();
    assert_eq!(staged.peers.load().unwrap()[0].next.as_ref().unwrap().load().unwrap().name,
        "node-1");
    assert_eq!(root.peers.count().unwrap(), 0);
    assert!(scope.commit(&db, TransactionId::new(492_011)).is_ok());
    db.checkpoint_source_native466().unwrap();
    drop(scope); drop(db);
    let opened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert_eq!(opened.scope488().unwrap().get_object492::<Node492>(Id::new(1)).unwrap().unwrap()
        .peers.load().unwrap()[0].name, "node-2");
    drop(root); drop(second); drop(staged); drop(opened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont493_lazy_graph_reads_capture_one_source_issued_causal_prefix() {
    let (db, path) = staged();
    let mut scope = db.scope488().unwrap();
    let earlier = scope.get_object492::<Owner474>(Id::new(3)).unwrap().unwrap();
    scope.stage(|draft, _| {
        draft.change_many(Id::<Owner474>::new(3), "members", Id::<Target474>::new(1),
            SourceManyEdgeAction474::Attach)?;
        draft.set_reference(Id::<Owner474>::new(3), |owner| owner.target(), Ref::<Target474>::new(Id::new(2)))?;
        Ok(())
    }).unwrap();
    let mut escaped = None;
    scope.stage(|draft, read| {
        let owner = read.get_object492::<Owner474>(Id::new(3))?.unwrap();
        assert_eq!(owner.target.load()?.name, "target-2");
        assert_eq!(owner.members.load()?[0].name, "target-1");
        assert_eq!(owner.members.count()?, 1);
        escaped = Some(owner);
        draft.set_reference(Id::<Owner474>::new(3), |owner| owner.optional(), None::<Ref<Target474>>)?;
        Ok(())
    }).unwrap();
    // One owner, one direct target, one Many membership, one Many target,
    // plus the explicit edge count: no second source or hidden full Revision.
    assert_eq!(scope.observation_count489(), 5);
    let escaped = escaped.unwrap();
    assert!(escaped.target.load().is_err());
    assert!(escaped.members.load().is_err());
    assert!(escaped.members.count().is_err());
    assert_eq!(earlier.target.load().unwrap().name, "target-1");
    assert!(earlier.members.load().unwrap().is_empty());
    scope.commit(&db, TransactionId::new(493_001)).unwrap();
    db.checkpoint_source_native466().unwrap();
    drop(scope); drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    let committed = reopened.scope488().unwrap().get_object492::<Owner474>(Id::new(3)).unwrap().unwrap();
    assert_eq!(committed.target.load().unwrap().name, "target-2");
    assert_eq!(committed.members.load().unwrap().len(), 1);
    assert!(committed.optional.is_none());
    drop(committed); drop(reopened); drop(escaped); drop(earlier);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont493_rejected_stage_discards_recursive_lazy_causal_read_group() {
    let (db, path) = staged();
    let mut scope = db.scope488().unwrap();
    let mut escaped = None;
    assert!(scope.stage(|_draft, read| {
        let owner = read.get_object492::<Owner474>(Id::new(3))?.unwrap();
        assert_eq!(owner.target.load()?.name, "target-1");
        assert!(owner.members.load()?.is_empty());
        escaped = Some(owner);
        read.require_many_targets490::<Owner474, Target474>(Id::new(3), "members", |_| false)?;
        Ok(())
    }).is_err());
    assert_eq!(scope.observation_count489(), 0);
    assert!(!scope.has_staged_effects());
    assert!(escaped.unwrap().target.load().is_err());
    // No failed-stage receipts can leak into a later accepted transaction.
    scope.stage(|draft, _| {
        draft.set_reference(Id::<Owner474>::new(3), |o| o.target(), Ref::new(Id::new(2)))?;
        Ok(())
    }).unwrap();
    assert_eq!(scope.observation_count489(), 0);
    scope.commit(&db, TransactionId::new(493_002)).unwrap();
    drop(scope); drop(db);
    let opened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert_eq!(opened.scope488().unwrap().get_object492::<Owner474>(Id::new(3)).unwrap().unwrap()
        .target.id().raw(), 2);
    drop(opened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont493_recursive_lazy_cycle_records_only_visited_occurrences() {
    let path = std::env::temp_dir().join(format!("cfmd-cont493-cycle-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    let full = Database::create(&path, Schema::builder().object::<Node492>().build().unwrap()).unwrap();
    let mut initial = full.plan().unwrap();
    for (id, next) in [(1, 2), (2, 1)] {
        initial.create_object(Node492::relation_id(), Node492 {
            id: Id::new(id), name: format!("node-{id}"),
            next: Some(Ref::new(Id::new(next))), peers: Many::empty(),
        }.into_row()).unwrap();
    }
    full.commit_plan(&initial, TransactionId::new(493_010)).unwrap();
    drop(initial);
    full.checkpoint_for_source_handoff470().unwrap();
    let db = full.into_source_native_authority470().unwrap();
    let mut scope = db.scope488().unwrap();
    scope.stage(|draft, read| {
        let first = read.get_object492::<Node492>(Id::new(1))?.unwrap();
        let second = first.next.as_ref().unwrap().load()?;
        assert_eq!(second.name, "node-2");
        assert_eq!(second.next.as_ref().unwrap().load()?.name, "node-1");
        draft.change_many(Id::<Node492>::new(1), "peers", Id::<Node492>::new(2),
            SourceManyEdgeAction474::Attach)?;
        Ok(())
    }).unwrap();
    assert_eq!(scope.observation_count489(), 3);
    scope.commit(&db, TransactionId::new(493_011)).unwrap();
    db.checkpoint_source_native466().unwrap();
    drop(scope); drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert_eq!(reopened.scope488().unwrap().get_object492::<Node492>(Id::new(1)).unwrap().unwrap()
        .peers.load().unwrap()[0].name, "node-2");
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont493_owned_many_lazy_load_records_atomic_membership_and_target() {
    let (db, path) = staged();
    let mut scope = db.scope488().unwrap();
    scope.stage(|draft, _| {
        draft.create_flat481(OwnedOwner474 { id: Id::new(4930), members: OwnedMany::empty() })?;
        draft.attach_newborn_owned483(Id::<OwnedOwner474>::new(4930), "members", Id::<Target474>::new(2))?;
        Ok(())
    }).unwrap();
    scope.stage(|_draft, read| {
        let owner = read.get_object492::<OwnedOwner474>(Id::new(4930))?.unwrap();
        assert_eq!(owner.members.load()?[0].name, "target-2");
        Ok(())
    }).unwrap();
    assert_eq!(scope.observation_count489(), 3);
    scope.commit(&db, TransactionId::new(493_020)).unwrap();
    drop(scope); drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert_eq!(reopened.scope488().unwrap().get_object492::<OwnedOwner474>(Id::new(4930)).unwrap()
        .unwrap().members.load().unwrap()[0].name, "target-2");
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont494_source_scoped_guard_digest_is_canonical_and_part_of_wal_retry_identity() {
    let (db, path) = staged();
    let pass = Target474::rule(|t| t.name().rule().length(8, Some(8)));
    let different = cfmd::SemanticRuleExpr::True;
    let mut first = db.scope488().unwrap();
    let mut reordered = db.scope488().unwrap();
    let mut changed = db.scope488().unwrap();
    for scope in [&mut first, &mut reordered, &mut changed] {
        scope.stage(|plan, _| {
            plan.create_flat481(Target474 { id: Id::new(4940), name: "new-4940".into() })?;
            Ok(())
        }).unwrap();
    }
    assert!(first.guard_digest494().is_none());
    first.require_rule491::<Target474>(Id::new(1), pass.clone()).unwrap();
    first.require_rule491::<Target474>(Id::new(2), different.clone()).unwrap();
    reordered.require_rule491::<Target474>(Id::new(2), different.clone()).unwrap();
    reordered.require_rule491::<Target474>(Id::new(1), pass.clone()).unwrap();
    reordered.require_rule491::<Target474>(Id::new(1), pass.clone()).unwrap();
    changed.require_rule491::<Target474>(Id::new(1), different.clone()).unwrap();
    changed.require_rule491::<Target474>(Id::new(2), different).unwrap();
    let digest = first.guard_digest494().unwrap();
    assert_eq!(Some(digest), reordered.guard_digest494());
    assert_ne!(Some(digest), changed.guard_digest494());
    first.commit(&db, TransactionId::new(494_001)).unwrap();
    assert!(matches!(first.commit(&db, TransactionId::new(494_001)).unwrap(),
        cfmd::CommitOutcome::AlreadyCommitted { .. } | cfmd::CommitOutcome::AlreadySatisfied { .. }));
    // Same Physical effect, revision and txid, but different declarative
    // requirement: the kernel must never certify this as an idempotent retry.
    assert!(changed.commit(&db, TransactionId::new(494_001)).is_err());
    db.checkpoint_source_native466().unwrap();
    drop(first); drop(reordered); drop(changed); drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert!(reopened.scope488().unwrap().get_object492::<Target474>(Id::new(4940)).unwrap().is_some());
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont494_failed_stages_do_not_change_guard_digest_or_register_late_rules() {
    let (db, path) = staged();
    let mut scope = db.scope488().unwrap();
    let pass = Target474::rule(|t| t.name().rule().length(8, Some(8)));
    let mut escaped = None;
    assert!(scope.stage(|plan, read| {
        read.require_rule491::<Target474>(Id::new(1), pass.clone())?;
        escaped = Some(read.clone());
        plan.create_flat481(Target474 { id: Id::new(4941), name: "new-4941".into() })?;
        read.require_rule491::<Target474>(Id::new(1), cfmd::SemanticRuleExpr::False)
    }).is_err());
    assert!(scope.guard_digest494().is_none());
    assert_eq!(scope.observation_count489(), 0);
    assert!(escaped.unwrap().require_rule491::<Target474>(Id::new(1), pass.clone()).is_err());
    scope.stage(|plan, read| {
        read.require_rule491::<Target474>(Id::new(1), pass.clone())?;
        assert!(read.require_rule491::<Target474>(Id::new(1), cfmd::SemanticRuleExpr::False).is_err());
        plan.create_flat481(Target474 { id: Id::new(4941), name: "new-4941".into() })?;
        Ok(())
    }).unwrap();
    assert!(scope.guard_digest494().is_some());
    assert_eq!(scope.observation_count489(), 1);
    assert!(scope.commit(&db, TransactionId::new(494_002)).is_ok());
    drop(scope); drop(db);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont495_passive_rule_on_newborn_future_world_is_guarded_and_durable() {
    let (db, path) = staged();
    let pass = Target474::rule(|t| t.name().rule().length(8, Some(8)));
    let deny = Target474::rule(|t| t.name().rule().length(20, None));
    let mut scope = db.scope488().unwrap();
    scope.passive_require_rule495::<Target474>(Id::new(4950), pass.clone()).unwrap();
    assert_eq!(scope.passive_requirement_count495(), 1);
    assert_eq!(scope.observation_count489(), 0);
    scope.stage(|plan, _| {
        plan.create_flat481(Target474 { id: Id::new(4950), name: "target-5".into() })?;
        Ok(())
    }).unwrap();
    assert!(scope.commit(&db, TransactionId::new(495_001)).is_ok());
    assert!(matches!(scope.commit(&db, TransactionId::new(495_001)).unwrap(),
        cfmd::CommitOutcome::AlreadyCommitted { .. } | cfmd::CommitOutcome::AlreadySatisfied { .. }));
    assert_eq!(scope.observation_count489(), 0);
    let mut changed = db.scope488().unwrap();
    changed.passive_require_rule495::<Target474>(Id::new(4951), deny).unwrap();
    changed.stage(|plan, _| {
        plan.create_flat481(Target474 { id: Id::new(4951), name: "target-6".into() })?;
        Ok(())
    }).unwrap();
    assert!(changed.commit(&db, TransactionId::new(495_002)).is_err());
    assert_eq!(changed.observation_count489(), 0);
    assert!(db.scope488().unwrap().get_object492::<Target474>(Id::new(4951)).unwrap().is_none());
    db.checkpoint_source_native466().unwrap();
    drop(changed); drop(scope); drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert_eq!(reopened.scope488().unwrap().get_object492::<Target474>(Id::new(4950)).unwrap()
        .unwrap().name, "target-5");
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont495_passive_rule_is_future_sensitive_and_digest_is_order_independent() {
    let (db, path) = staged();
    let pass = Target474::rule(|t| t.name().rule().length(8, Some(8)));
    let mut first = db.scope488().unwrap();
    let mut reorder = db.scope488().unwrap();
    let mut changed = db.scope488().unwrap();
    first.passive_require_rule495::<Target474>(Id::new(4952), pass.clone()).unwrap();
    first.passive_require_rule495::<Target474>(Id::new(1), pass.clone()).unwrap();
    reorder.passive_require_rule495::<Target474>(Id::new(1), pass.clone()).unwrap();
    reorder.passive_require_rule495::<Target474>(Id::new(4952), pass.clone()).unwrap();
    reorder.passive_require_rule495::<Target474>(Id::new(4952), pass.clone()).unwrap();
    changed.passive_require_rule495::<Target474>(Id::new(4952), cfmd::SemanticRuleExpr::True).unwrap();
    assert_eq!(first.guard_digest494(), reorder.guard_digest494());
    assert_ne!(first.guard_digest494(), changed.guard_digest494());
    for scope in [&mut first, &mut reorder, &mut changed] {
        scope.stage(|draft, _| {
            draft.create_flat481(Target474 { id: Id::new(4952), name: "target-7".into() })?;
            Ok(())
        }).unwrap();
    }
    assert!(first.commit(&db, TransactionId::new(495_003)).is_ok());
    assert!(changed.commit(&db, TransactionId::new(495_003)).is_err());
    assert_eq!(db.scope488().unwrap().get_object492::<Target474>(Id::new(4952)).unwrap()
        .unwrap().name, "target-7");
    drop(first); drop(reorder); drop(changed); drop(db);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont495_source_journal_passive_require_accepts_future_birth_and_reopens() {
    let (db, path) = staged();
    let mut journal = db.source_intent472().unwrap().with_idempotency_key(
        TransactionId::new(495_010)).unwrap();
    let rule = Target474::rule(|t| t.name().rule().length(8, Some(8)));
    // The future object does not exist when the old public journal.require
    // contract is declared. Only its final staged successor can satisfy it.
    journal.require::<Target474>(Id::new(4953), rule).unwrap();
    journal.source_plan484().unwrap().create_flat481(Target474 {
        id: Id::new(4953), name: "target-8".into(),
    }).unwrap();
    assert!(db.commit_source_intent477(&journal).is_ok());
    assert!(matches!(db.commit_source_intent477(&journal).unwrap(),
        cfmd::CommitOutcome::AlreadyCommitted { .. } | cfmd::CommitOutcome::AlreadySatisfied { .. }));
    db.checkpoint_source_native466().unwrap();
    drop(journal); drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert_eq!(reopened.scope488().unwrap().get_object492::<Target474>(Id::new(4953)).unwrap()
        .unwrap().name, "target-8");
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont495_source_journal_false_future_requirement_rejects_atomic_effect() {
    let (db, path) = staged();
    let mut journal = db.source_intent472().unwrap();
    journal.source_plan484().unwrap().create_flat481(Target474 {
        id: Id::new(4954), name: "target-9".into(),
    }).unwrap();
    journal.require::<Target474>(Id::new(4954), cfmd::SemanticRuleExpr::False).unwrap();
    assert!(db.commit_source_intent477(&journal).is_err());
    assert!(db.scope488().unwrap().get_object492::<Target474>(Id::new(4954)).unwrap().is_none());
    // A requirement may never be sent through the independently staged
    // scalar-batch issuer, which has no combined causal prefix.
    let mut incompatible = db.source_intent472().unwrap();
    incompatible.require::<Target474>(Id::new(1), cfmd::SemanticRuleExpr::True).unwrap();
    assert!(incompatible.source_plan484().is_ok());
    drop(journal); drop(incompatible); drop(db);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont495_source_journal_changed_passive_guard_same_txid_fails_closed() {
    let (db, path) = staged();
    let txid = TransactionId::new(495_020);
    let mut first = db.source_intent472().unwrap().with_idempotency_key(txid).unwrap();
    let mut altered = db.source_intent472().unwrap().with_idempotency_key(txid).unwrap();
    let qualified = Target474::rule(|t| t.name().rule().length(8, Some(8)));
    first.require::<Target474>(Id::new(4955), qualified).unwrap();
    altered.require::<Target474>(Id::new(4955), cfmd::SemanticRuleExpr::True).unwrap();
    for journal in [&mut first, &mut altered] {
        journal.source_plan484().unwrap().create_flat481(Target474 {
            id: Id::new(4955), name: "target-A".into(),
        }).unwrap();
    }
    assert!(db.commit_source_intent477(&first).is_ok());
    assert!(db.commit_source_intent477(&altered).is_err());
    assert_eq!(db.scope488().unwrap().get_object492::<Target474>(Id::new(4955)).unwrap()
        .unwrap().name, "target-A");
    drop(first); drop(altered); drop(db);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont496_source_stable_fields_are_issued_in_same_rowless_guarded_wal() {
    let (db, path) = staged();
    let mut scope = db.scope488().unwrap();
    scope.stage(|plan, _| {
        plan.create_flat481(Target474 { id: Id::new(4960), name: "new-4960".into() })?;
        Ok(())
    }).unwrap();
    let predicate = Target474::rule(|t| t.name().rule().length(8, Some(8)));
    scope.require_rule491::<Target474>(Id::new(1), predicate.clone()).unwrap();
    scope.passive_require_rule495::<Target474>(Id::new(2), predicate).unwrap();
    // Lifecycle + identity Field/ObjectField + name Field/ObjectField for
    // each of the two untouched Physical source occurrences.
    assert_eq!(scope.source_stable_guard_coordinate_count496().unwrap(), 10);
    assert_eq!(scope.observation_count489(), 1);
    scope.commit(&db, TransactionId::new(496_001)).unwrap();
    assert!(matches!(scope.commit(&db, TransactionId::new(496_001)).unwrap(),
        cfmd::CommitOutcome::AlreadyCommitted { .. } | cfmd::CommitOutcome::AlreadySatisfied { .. }));
    db.checkpoint_source_native466().unwrap();
    drop(scope); drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert!(reopened.scope488().unwrap().get_object492::<Target474>(Id::new(4960)).unwrap().is_some());
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont496_newborn_and_locally_rewritten_guards_do_not_forge_source_coordinates() {
    let (db, path) = staged();
    let mut scope = db.scope488().unwrap();
    scope.stage(|plan, _| {
        plan.set_scalar::<Target474, String, _, _>(
            Id::new(1), |target| target.name(), "changed-1".into())?;
        plan.create_flat481(Target474 { id: Id::new(4961), name: "new-4961".into() })?;
        Ok(())
    }).unwrap();
    let updated = Target474::rule(|t| t.name().rule().length(9, Some(9)));
    scope.require_rule491::<Target474>(Id::new(1), updated.clone()).unwrap();
    scope.passive_require_rule495::<Target474>(Id::new(4961),
        Target474::rule(|t| t.name().rule().length(8, Some(8)))).unwrap();
    assert_eq!(scope.source_stable_guard_coordinate_count496().unwrap(), 0);
    // These guards are still durably certified by exact-stage and final-prefix
    // relational causal capsules; a source-epoch exact-value claim is invalid.
    scope.commit(&db, TransactionId::new(496_002)).unwrap();
    assert_eq!(db.scope488().unwrap().get_object492::<Target474>(Id::new(1))
        .unwrap().unwrap().name, "changed-1");
    db.checkpoint_source_native466().unwrap();
    drop(scope); drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert_eq!(reopened.scope488().unwrap().get_object492::<Target474>(Id::new(4961))
        .unwrap().unwrap().name, "new-4961");
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont496_rejected_stage_never_accumulates_coordinate_guard_obligations() {
    let (db, path) = staged();
    let mut scope = db.scope488().unwrap();
    let mut escaped = None;
    assert!(scope.stage(|plan, read| {
        read.require_rule491::<Target474>(Id::new(1),
            Target474::rule(|t| t.name().rule().length(8, Some(8))))?;
        escaped = Some(read.clone());
        plan.create_flat481(Target474 { id: Id::new(4962), name: "new-4962".into() })?;
        plan.create_flat481(Target474 { id: Id::new(1), name: "duplicate".into() })?;
        Ok(())
    }).is_err());
    assert_eq!(scope.source_stable_guard_coordinate_count496().unwrap(), 0);
    assert!(escaped.unwrap().require_rule491::<Target474>(Id::new(1),
        cfmd::SemanticRuleExpr::True).is_err());
    assert_eq!(scope.observation_count489(), 0);
    assert!(scope.guard_digest494().is_none());
    drop(scope); drop(db);
    std::fs::remove_dir_all(path).unwrap();
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont497.joint.guard.pair", authoritative)]
struct JointGuard497 {
    #[cfmd(id)] id: Id<JointGuard497>,
    left: String,
    right: String,
}

fn joint_guard_formation497() -> (cfmd::SourceNativeDatabase466, std::path::PathBuf) {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let path = std::env::temp_dir().join(format!("cfmd-cont497-joint-{}-{}",
        std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    let full = Database::create(&path,
        Schema::builder().object::<JointGuard497>().build().unwrap()).unwrap();
    let mut plan = full.plan().unwrap();
    for id in [1, 2] {
        plan.create_object(JointGuard497::relation_id(), JointGuard497 {
            id: Id::new(id), left: "alpha".into(), right: "bravo".into(),
        }.into_row()).unwrap();
    }
    full.commit_plan(&plan, TransactionId::new(497_001)).unwrap();
    drop(plan);
    full.checkpoint_for_source_handoff470().unwrap();
    (full.into_source_native_authority470().unwrap(), path)
}

fn two_field_rule497() -> cfmd::SemanticRuleExpr {
    cfmd::SemanticRuleExpr::And(vec![
        JointGuard497::rule(|value| value.left().rule().length(5, Some(5))),
        JointGuard497::rule(|value| value.right().rule().length(5, Some(5))),
    ])
}

#[test]
fn cont497_source_stable_joint_guards_survive_wal_and_reopen() {
    let (db, path) = joint_guard_formation497();
    let mut scope = db.scope488().unwrap();
    scope.stage(|plan, _| {
        plan.create_flat481(JointGuard497 { id: Id::new(3),
            left: "delta".into(), right: "omega".into() })?;
        Ok(())
    }).unwrap();
    scope.require_rule491::<JointGuard497>(Id::new(1), two_field_rule497()).unwrap();
    scope.passive_require_rule495::<JointGuard497>(Id::new(2), two_field_rule497()).unwrap();
    assert_eq!(scope.source_stable_joint_guard_count497().unwrap(), 2);
    assert_eq!(scope.source_stable_guard_coordinate_count496().unwrap(), 14);
    scope.commit(&db, TransactionId::new(497_002)).unwrap();
    assert!(matches!(scope.commit(&db, TransactionId::new(497_002)).unwrap(),
        cfmd::CommitOutcome::AlreadyCommitted { .. } | cfmd::CommitOutcome::AlreadySatisfied { .. }));
    db.checkpoint_source_native466().unwrap();
    drop(scope); drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert!(reopened.scope488().unwrap().get_object492::<JointGuard497>(Id::new(3)).unwrap().is_some());
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont497_joint_groups_never_certify_rewritten_or_unborn_source_rows() {
    let (db, path) = joint_guard_formation497();
    let mut scope = db.scope488().unwrap();
    scope.stage(|plan, _| {
        plan.set_scalar::<JointGuard497, String, _, _>(Id::new(1),
            |value| value.left(), "modified".into())?;
        plan.create_flat481(JointGuard497 { id: Id::new(3),
            left: "delta".into(), right: "omega".into() })?;
        Ok(())
    }).unwrap();
    scope.require_rule491::<JointGuard497>(Id::new(1), two_field_rule497()).unwrap_err();
    // New stage requires a predicate that actually matches the modified row.
    let valid = cfmd::SemanticRuleExpr::And(vec![
        JointGuard497::rule(|value| value.left().rule().length(5, Some(5))),
        JointGuard497::rule(|value| value.right().rule().length(5, Some(5))),
    ]);
    scope.require_rule491::<JointGuard497>(Id::new(3), valid.clone()).unwrap();
    scope.passive_require_rule495::<JointGuard497>(Id::new(3), valid).unwrap();
    assert_eq!(scope.source_stable_joint_guard_count497().unwrap(), 0);
    assert_eq!(scope.source_stable_guard_coordinate_count496().unwrap(), 0);
    scope.commit(&db, TransactionId::new(497_003)).unwrap();
    drop(scope); drop(db);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont497_rejected_stage_discards_joint_guard_proofs_and_digest() {
    let (db, path) = joint_guard_formation497();
    let mut scope = db.scope488().unwrap();
    assert!(scope.stage(|plan, read| {
        read.require_rule491::<JointGuard497>(Id::new(1), two_field_rule497())?;
        plan.create_flat481(JointGuard497 { id: Id::new(1),
            left: "delta".into(), right: "omega".into() })?;
        Ok(())
    }).is_err());
    assert_eq!(scope.source_stable_joint_guard_count497().unwrap(), 0);
    assert_eq!(scope.source_stable_guard_coordinate_count496().unwrap(), 0);
    assert!(scope.guard_digest494().is_none());
    assert_eq!(scope.observation_count489(), 0);
    drop(scope); drop(db);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont528_reference_rewrite_cannot_launder_relationship_change_through_write_field() {
    use cfmd::{Permission, PermissionSet, PrincipalId, Session, ErrorKind};
    let (db, path) = staged();
    let schema = Schema::builder().object::<Target474>().object::<Owner474>()
        .object::<OwnedOwner474>().build().unwrap();
    let relation = Owner474::relation_id();
    let reference_field = schema.relations().find(|item| item.id() == relation)
        .unwrap().column_ids()[1];
    let session = Session::new(PrincipalId::new(528_474), PermissionSet::new()
        .with(Permission::Read).with(Permission::ModelRead)
        .with(Permission::WriteField { relation, field: reference_field }));
    let writer = db.session(session);
    let mut plan = writer.plan().unwrap();
    plan.set_reference(Id::<Owner474>::new(3), |owner| owner.target(),
        Ref::<Target474>::new(Id::new(2))).unwrap();
    assert_eq!(writer.commit_plan(&plan, TransactionId::new(528_474))
        .unwrap_err().kind(), ErrorKind::PermissionDenied);
    writer.session().refresh_permissions(PermissionSet::new()
        .with(Permission::Read).with(Permission::ModelRead)
        .with(Permission::WriteRelation(relation))).unwrap();
    assert!(writer.commit_plan(&plan, TransactionId::new(528_474)).is_ok());
    drop(plan);
    drop(writer);
    drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert_eq!(reopened.objects::<Owner474>().unwrap().get(Id::new(3)).unwrap()
        .unwrap().value().target.id().raw(), 2);
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont673_public_native_mixed_inverse_restores_object_and_relation_atomically() {
    let (db, path) = staged();
    let original = db.objects::<Owner474>().unwrap().get(Id::new(3)).unwrap().unwrap()
        .value().target.id().raw();
    let mut plan = db.plan().unwrap();
    plan.create_flat481(Target474 {
        id: Id::new(9), name: "newborn".into(),
    }).unwrap();
    plan.set_reference::<Owner474, Target474, _, _, _>(
        Id::new(3), |owner| owner.target(), Ref::new(Id::new(2)),
    ).unwrap();
    db.commit_plan(&plan, TransactionId::new(673_001)).unwrap();
    drop(plan);
    let ticket = db.source_head_mixed_inverse672().unwrap().expect("mixed source HEAD");
    assert!(ticket.occurrence_count() > 0);
    assert!(matches!(db.commit_head_mixed_inverse672(TransactionId::new(673_002), &ticket).unwrap(),
        cfmd::CommitOutcome::Committed { .. }));
    assert_eq!(db.objects::<Owner474>().unwrap().get(Id::new(3)).unwrap().unwrap()
        .value().target.id().raw(), original);
    assert!(db.objects::<Target474>().unwrap().get(Id::new(9)).unwrap().is_none());
    assert!(matches!(db.commit_head_mixed_inverse672(TransactionId::new(673_002), &ticket).unwrap(),
        cfmd::CommitOutcome::AlreadyCommitted { .. }));
    drop(db);
    let db = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert_eq!(db.objects::<Owner474>().unwrap().get(Id::new(3)).unwrap().unwrap()
        .value().target.id().raw(), original);
    assert!(db.objects::<Target474>().unwrap().get(Id::new(9)).unwrap().is_none());
    assert!(matches!(db.commit_head_mixed_inverse672(TransactionId::new(673_002), &ticket).unwrap(),
        cfmd::CommitOutcome::AlreadyCommitted { .. }));
    drop(db);
    std::fs::remove_dir_all(path).unwrap();
}


#[test]
fn cont674_mixed_object_fields_reference_and_many_inverse_is_exact() {
    let (db, path) = staged();
    let mut plan = db.plan().unwrap();
    plan.create_flat481(Target474 { id: Id::new(9), name: "newborn".into() }).unwrap();
    plan.set_reference(Id::<Owner474>::new(3), |owner| owner.target(), Ref::<Target474>::new(Id::new(2))).unwrap();
    plan.set_reference(Id::<Owner474>::new(3), |owner| owner.optional(), None::<Ref<Target474>>).unwrap();
    plan.change_many(Id::<Owner474>::new(3), "members", Id::<Target474>::new(2),
        SourceManyEdgeAction474::Attach).unwrap();
    db.commit_plan(&plan, TransactionId::new(674_001)).unwrap();
    drop(plan);
    let changed = db.objects::<Owner474>().unwrap().get(Id::new(3)).unwrap().unwrap();
    assert_eq!(changed.value().target.id().raw(), 2);
    assert!(changed.value().optional.is_none());
    assert_eq!(changed.value().members.count().unwrap(), 1);
    drop(changed);
    let ticket = db.source_head_mixed_inverse672().unwrap().expect("certified mixed effect");
    assert!(matches!(db.commit_head_mixed_inverse672(TransactionId::new(674_002), &ticket).unwrap(),
        cfmd::CommitOutcome::Committed { .. }));
    let owner = db.objects::<Owner474>().unwrap().get(Id::new(3)).unwrap().unwrap();
    assert_eq!(owner.value().target.id().raw(), 1);
    assert_eq!(owner.value().optional.as_ref().unwrap().id().raw(), 1);
    assert_eq!(owner.value().members.count().unwrap(), 0);
    assert!(db.objects::<Target474>().unwrap().get(Id::new(9)).unwrap().is_none());
    drop(owner);
    db.checkpoint_source_native466().unwrap();
    drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    let owner = reopened.objects::<Owner474>().unwrap().get(Id::new(3)).unwrap().unwrap();
    assert_eq!(owner.value().target.id().raw(), 1);
    assert_eq!(owner.value().optional.as_ref().unwrap().id().raw(), 1);
    assert_eq!(owner.value().members.count().unwrap(), 0);
    assert!(reopened.objects::<Target474>().unwrap().get(Id::new(9)).unwrap().is_none());
    assert!(matches!(reopened.commit_head_mixed_inverse672(TransactionId::new(674_002), &ticket).unwrap(),
        cfmd::CommitOutcome::AlreadyCommitted { .. }));
    drop(owner);
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont674_mixed_inverse_crash_worker() {
    let Ok(path) = std::env::var("CFMD_CONT674_CRASH_DIR") else { return; };
    let mode = std::env::var("CFMD_CONT674_CRASH_MODE").unwrap();
    let dir = std::path::PathBuf::from(path);
    let db = cfmd::native::builder(&dir).storage(cfmd::Storage::Directory).open().unwrap();
    let ticket = db.source_head_mixed_inverse672().unwrap().unwrap();
    if mode == "after" {
        assert!(matches!(db.commit_head_mixed_inverse672(TransactionId::new(674_100), &ticket).unwrap(),
            cfmd::CommitOutcome::Committed { .. }));
    } else {
        assert_eq!(mode, "before");
    }
    std::fs::write(dir.join("cont674_ready"), mode.as_bytes()).unwrap();
    loop { std::thread::park(); }
}

#[test]
fn cont674_real_process_kills_before_and_after_mixed_commit_recover_atomically() {
    for mode in ["before", "after"] {
        let (db, dir) = staged();
        let mut plan = db.plan().unwrap();
        plan.create_flat481(Target474 { id: Id::new(9), name: "newborn".into() }).unwrap();
        plan.set_reference(Id::<Owner474>::new(3), |owner| owner.target(),
            Ref::<Target474>::new(Id::new(2))).unwrap();
        plan.set_reference(Id::<Owner474>::new(3), |owner| owner.optional(),
            None::<Ref<Target474>>).unwrap();
        plan.change_many(Id::<Owner474>::new(3), "members", Id::<Target474>::new(2),
            SourceManyEdgeAction474::Attach).unwrap();
        db.commit_plan(&plan, TransactionId::new(674_099)).unwrap();
        let ticket = db.source_head_mixed_inverse672().unwrap().unwrap();
        drop(plan);
        drop(db);
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "cont674_mixed_inverse_crash_worker", "--nocapture"])
            .env("CFMD_CONT674_CRASH_DIR", &dir)
            .env("CFMD_CONT674_CRASH_MODE", mode)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn().unwrap();
        let ready = dir.join("cont674_ready");
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
        while !ready.exists() && std::time::Instant::now() < deadline {
            if let Some(status) = child.try_wait().unwrap() {
                panic!("worker exited before ready: {status}");
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(ready.exists(), "worker never reached {mode} crash barrier");
        assert_eq!(std::fs::read(&ready).unwrap(), mode.as_bytes());
        child.kill().unwrap();
        assert!(!child.wait().unwrap().success());
        let reopened = cfmd::native::builder(&dir).storage(cfmd::Storage::Directory).open().unwrap();
        let owner = reopened.objects::<Owner474>().unwrap().get(Id::new(3)).unwrap().unwrap();
        let expected_target = if mode == "before" { 2 } else { 1 };
        assert_eq!(owner.value().target.id().raw(), expected_target);
        assert_eq!(owner.value().optional.is_none(), mode == "before");
        assert_eq!(owner.value().members.count().unwrap(), if mode == "before" { 1 } else { 0 });
        assert_eq!(reopened.objects::<Target474>().unwrap().get(Id::new(9)).unwrap().is_some(),
            mode == "before");
        drop(owner);
        let outcome = reopened.commit_head_mixed_inverse672(TransactionId::new(674_100), &ticket).unwrap();
        if mode == "before" {
            assert!(matches!(outcome, cfmd::CommitOutcome::Committed { .. }));
        } else {
            assert!(matches!(outcome, cfmd::CommitOutcome::AlreadyCommitted { .. }));
        }
        reopened.checkpoint_source_native466().unwrap();
        drop(reopened);
        let cold = cfmd::native::builder(&dir).storage(cfmd::Storage::Directory).open().unwrap();
        let owner = cold.objects::<Owner474>().unwrap().get(Id::new(3)).unwrap().unwrap();
        assert_eq!(owner.value().target.id().raw(), 1);
        assert!(owner.value().optional.is_some());
        assert_eq!(owner.value().members.count().unwrap(), 0);
        assert!(cold.objects::<Target474>().unwrap().get(Id::new(9)).unwrap().is_none());
        assert!(matches!(cold.commit_head_mixed_inverse672(TransactionId::new(674_100), &ticket).unwrap(),
            cfmd::CommitOutcome::AlreadyCommitted { .. }));
        drop(owner);
        drop(cold);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
