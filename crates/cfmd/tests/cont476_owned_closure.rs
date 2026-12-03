use std::sync::atomic::{AtomicU64, Ordering};
use cfmd::{CfmdEntity, full::Database as Database, Id, Many, OwnedMany, Object, Ref, Schema, SourceManyEdgeAction474};
use cfmd::__private::{RowCodec, TransactionId};

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont476.leaf", authoritative)]
struct Leaf476 {
    #[cfmd(id)] id: Id<Leaf476>,
    title: String,
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont476.spare", authoritative)]
struct Spare476 {
    #[cfmd(id)] id: Id<Spare476>,
    label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont476.branch", authoritative)]
struct Branch476 {
    #[cfmd(id)] id: Id<Branch476>,
    #[cfmd(orphan = "delete")]
    leaves: OwnedMany<Leaf476>,
    kept: OwnedMany<Spare476>,
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont476.tree", authoritative)]
struct Tree476 {
    #[cfmd(id)] id: Id<Tree476>,
    #[cfmd(orphan = "delete")]
    branches: OwnedMany<Branch476>,
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont476.observer", authoritative)]
struct Observer476 {
    #[cfmd(id)] id: Id<Observer476>,
    observed: Many<Leaf476>,
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont476.witness", authoritative)]
struct Witness476 {
    #[cfmd(id)] id: Id<Witness476>,
    target: Option<Ref<Leaf476>>,
}

fn initial(with_reference: bool) -> (cfmd::SourceNativeDatabase466, std::path::PathBuf) {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let path = std::env::temp_dir().join(format!("cfmd-cont476-{}-{}",
        std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    std::fs::create_dir_all(&path).unwrap();
    let full = Database::create(&path, Schema::builder().object::<Leaf476>()
        .object::<Branch476>().object::<Tree476>().object::<Witness476>()
        .object::<Spare476>().object::<Observer476>()
        .build().unwrap()).unwrap();
    let mut plan = full.plan().unwrap();
    for id in [1, 2] {
        plan.create_object(Leaf476::relation_id(), Leaf476 {
            id: Id::new(id), title: format!("leaf-{id}"),
        }.into_row()).unwrap();
    }
    for id in [10, 11] {
        plan.create_object(Branch476::relation_id(), Branch476 {
            id: Id::new(id), leaves: OwnedMany::empty(), kept: OwnedMany::empty(),
        }.into_row()).unwrap();
    }
    plan.create_object(Spare476::relation_id(), Spare476 {
        id: Id::new(3), label: "keep-me".to_owned(),
    }.into_row()).unwrap();
    plan.create_object(Tree476::relation_id(), Tree476 {
        id: Id::new(20), branches: OwnedMany::empty(),
    }.into_row()).unwrap();
    plan.create_object(Observer476::relation_id(), Observer476 {
        id: Id::new(40), observed: Many::empty(),
    }.into_row()).unwrap();
    if with_reference {
        plan.create_object(Witness476::relation_id(), Witness476 {
            id: Id::new(30), target: Some(Ref::new(Id::new(1))),
        }.into_row()).unwrap();
    }
    full.commit_plan(&plan, TransactionId::new(476_100)).unwrap();
    drop(plan);
    full.checkpoint_for_source_handoff470().unwrap();
    (full.into_source_native_authority470().unwrap(), path)
}

fn attach(db: &cfmd::SourceNativeDatabase466) {
    let root = db.objects::<Tree476>().unwrap();
    let edge = root.stage_owned_edge475::<Branch476>("branches", Id::new(10),
        None, Some(Id::new(20))).unwrap();
    db.commit_source_owned_edge475(TransactionId::new(476_101), edge).unwrap();
    let branch = db.objects::<Branch476>().unwrap();
    let edge = branch.stage_owned_edge475::<Leaf476>("leaves", Id::new(1),
        None, Some(Id::new(10))).unwrap();
    db.commit_source_owned_edge475(TransactionId::new(476_102), edge).unwrap();
    let kept = db.objects::<Branch476>().unwrap().stage_owned_edge475::<Spare476>(
        "kept", Id::new(3), None, Some(Id::new(10))).unwrap();
    db.commit_source_owned_edge475(TransactionId::new(476_110), kept).unwrap();
    let observation = db.objects::<Observer476>().unwrap().stage_many_edge474::<Leaf476>(
        Id::new(40), "observed", Id::new(1), SourceManyEdgeAction474::Attach).unwrap();
    db.commit_source_many_edge474(TransactionId::new(476_111), observation).unwrap();
}

#[test]
fn source_orphan_closure_transitive_deletion_reopen_and_old_pinned_snapshot() {
    let (db, path) = initial(false);
    attach(&db);
    let pinned = db.objects::<Tree476>().unwrap();
    let closure = pinned.stage_owned_orphan_closure476::<Branch476>(
        "branches", Id::new(10), Id::new(20)).unwrap();
    assert_eq!(closure.deleted_objects(), 2);
    assert_eq!(closure.changed_relations(), 6);
    db.commit_source_owned_closure476(TransactionId::new(476_103), closure).unwrap();
    assert!(db.objects::<Leaf476>().unwrap().get(Id::new(1)).unwrap().is_none());
    assert!(db.objects::<Branch476>().unwrap().get(Id::new(10)).unwrap().is_none());
    assert!(db.objects::<Branch476>().unwrap().get(Id::new(11)).unwrap().is_some());
    assert!(db.objects::<Leaf476>().unwrap().get(Id::new(2)).unwrap().is_some());
    assert!(db.objects::<Spare476>().unwrap().get(Id::new(3)).unwrap().is_some());
    assert_eq!(db.objects::<Observer476>().unwrap().get(Id::new(40)).unwrap()
        .unwrap().value().observed.count().unwrap(), 0);
    assert_eq!(db.objects::<Tree476>().unwrap().get(Id::new(20)).unwrap()
        .unwrap().value().branches.count().unwrap(), 0);
    assert_eq!(pinned.get(Id::new(20)).unwrap().unwrap()
        .value().branches.count().unwrap(), 1);
    db.checkpoint_source_native466().unwrap();
    drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert!(reopened.objects::<Leaf476>().unwrap().get(Id::new(1)).unwrap().is_none());
    assert!(reopened.objects::<Spare476>().unwrap().get(Id::new(3)).unwrap().is_some());
    assert_eq!(reopened.objects::<Observer476>().unwrap().get(Id::new(40)).unwrap()
        .unwrap().value().observed.count().unwrap(), 0);
    assert!(reopened.objects::<Branch476>().unwrap().get(Id::new(10)).unwrap().is_none());
    drop(reopened); drop(pinned);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn source_orphan_closure_rejects_dangling_external_reference() {
    let (db, path) = initial(false);
    attach(&db);
    // Verify a closure formed earlier cannot be rebound to another epoch.
    let old = db.objects::<Tree476>().unwrap().stage_owned_orphan_closure476::<Branch476>(
        "branches", Id::new(10), Id::new(20)).unwrap();
    let edge = db.objects::<Tree476>().unwrap().stage_owned_edge475::<Branch476>(
        "branches", Id::new(11), None, Some(Id::new(20))).unwrap();
    db.commit_source_owned_edge475(TransactionId::new(476_104), edge).unwrap();
    assert!(db.commit_source_owned_closure476(TransactionId::new(476_105), old).is_err());
    assert!(db.objects::<Leaf476>().unwrap().get(Id::new(1)).unwrap().is_some());
    drop(db);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn source_orphan_closure_external_reference_fails_before_wal() {
    let (db, path) = initial(true);
    attach(&db);
    assert!(db.objects::<Branch476>().unwrap().stage_owned_orphan_closure476::<Spare476>(
        "kept", Id::new(3), Id::new(10)).is_err());
    assert!(db.objects::<Tree476>().unwrap().stage_owned_orphan_closure476::<Branch476>(
        "branches", Id::new(10), Id::new(20)).is_err());
    assert!(db.objects::<Leaf476>().unwrap().get(Id::new(1)).unwrap().is_some());
    assert_eq!(db.objects::<Tree476>().unwrap().get(Id::new(20)).unwrap()
        .unwrap().value().branches.count().unwrap(), 1);
    drop(db);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn source_orphan_closure_cannot_cross_database_owner() {
    let (db, path) = initial(false);
    let (other, other_path) = initial(false);
    attach(&db);
    attach(&other);
    let foreign = other.objects::<Tree476>().unwrap().stage_owned_orphan_closure476::<Branch476>(
        "branches", Id::new(10), Id::new(20)).unwrap();
    assert!(db.commit_source_owned_closure476(TransactionId::new(476_106), foreign).is_err());
    assert!(db.objects::<Branch476>().unwrap().get(Id::new(10)).unwrap().is_some());
    drop(db); drop(other);
    std::fs::remove_dir_all(path).unwrap();
    std::fs::remove_dir_all(other_path).unwrap();
}

#[test]
fn cont477_source_intent_publishes_owned_fixed_point_from_formation_snapshot() {
    let (db, path) = initial(false);
    attach(&db);
    let old = db.objects::<Tree476>().unwrap();
    let mut intent = db.source_intent472().unwrap()
        .with_idempotency_key(TransactionId::new(477_001)).unwrap();
    intent.detach_source_owned_orphans477::<Tree476, Branch476>(
        "branches", Id::new(10), Id::new(20)).unwrap();
    assert!(!intent.is_empty());
    db.commit_source_intent477(&intent).unwrap();
    assert!(db.objects::<Branch476>().unwrap().get(Id::new(10)).unwrap().is_none());
    assert!(db.objects::<Leaf476>().unwrap().get(Id::new(1)).unwrap().is_none());
    assert!(db.objects::<Spare476>().unwrap().get(Id::new(3)).unwrap().is_some());
    assert_eq!(old.get(Id::new(20)).unwrap().unwrap().value().branches.count().unwrap(), 1);
    db.checkpoint_source_native466().unwrap();
    drop(old); drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert!(reopened.objects::<Leaf476>().unwrap().get(Id::new(1)).unwrap().is_none());
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont477_source_closure_journal_rejects_foreign_and_stale_and_mixed_intents() {
    let (db, path) = initial(false);
    attach(&db);
    let (foreign, foreign_path) = initial(false);
    attach(&foreign);
    let closure = foreign.objects::<Tree476>().unwrap()
        .stage_owned_orphan_closure476::<Branch476>(
            "branches", Id::new(10), Id::new(20)).unwrap();
    let mut local_journal = db.source_intent472().unwrap();
    assert!(local_journal.add_source_owned_closure477(closure).is_err());
    assert!(local_journal.is_empty());
    let mut staged = db.source_intent472().unwrap();
    staged.detach_source_owned_orphans477::<Tree476, Branch476>(
        "branches", Id::new(10), Id::new(20)).unwrap();
    assert!(staged.detach_source_owned_orphans477::<Tree476, Branch476>(
        "branches", Id::new(10), Id::new(20)).is_err());
    assert!(staged.set_source_scalar473::<Leaf476, _, _, _>(
        Id::new(2), |leaf| leaf.title(), "changed".to_owned()).is_err());
    let new_edge = db.objects::<Tree476>().unwrap().stage_owned_edge475::<Branch476>(
        "branches", Id::new(11), None, Some(Id::new(20))).unwrap();
    db.commit_source_owned_edge475(TransactionId::new(477_003), new_edge).unwrap();
    assert!(db.commit_source_intent477(&staged).is_err());
    assert!(db.objects::<Leaf476>().unwrap().get(Id::new(1)).unwrap().is_some());
    drop(staged); drop(local_journal); drop(db); drop(foreign);
    std::fs::remove_dir_all(path).unwrap();
    std::fs::remove_dir_all(foreign_path).unwrap();
}

#[test]
fn source_owned_candidate478_reuses_exact_physical_effect_and_reopens() {
    let (db, path) = initial(false);
    attach(&db);
    let closure = db.objects::<Tree476>().unwrap()
        .stage_owned_orphan_closure476::<Branch476>("branches", Id::new(10), Id::new(20)).unwrap();
    let candidate = db.preview_source_owned_closure478(&closure).unwrap();
    let preview = candidate.preview();
    assert_eq!(preview.touched_relations, 6);
    assert_eq!(preview.source_revision.raw() + 1, preview.target_revision.raw());
    let probes = [Leaf476::relation_id(), Branch476::relation_id(),
        Spare476::relation_id(), Tree476::relation_id(), Observer476::relation_id()];
    let predicted = probes.iter().map(|relation| {
        candidate.execute(&cfmd::dynamic::Query::scan(*relation)).unwrap().rows().to_vec()
    }).collect::<Vec<_>>();
    assert_eq!(predicted[0].len(), 1);
    assert_eq!(predicted[1].len(), 1);
    assert_eq!(predicted[2].len(), 1);
    assert_eq!(predicted[3].len(), 1);
    db.commit_source_owned_closure476(TransactionId::new(478_001), candidate.clone().into_closure()).unwrap();
    for (relation, expected) in probes.iter().zip(&predicted) {
        assert_eq!(db.query_source_native466(&cfmd::dynamic::Query::scan(*relation)).unwrap().rows(), expected);
        assert_eq!(candidate.execute(&cfmd::dynamic::Query::scan(*relation)).unwrap().rows(), expected);
    }
    assert!(db.preview_source_owned_closure478(&closure).is_err());
    db.checkpoint_source_native466().unwrap();
    drop(candidate); drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    for (relation, expected) in probes.iter().zip(&predicted) {
        assert_eq!(reopened.query_source_native466(&cfmd::dynamic::Query::scan(*relation)).unwrap().rows(), expected);
    }
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont484_root_death_detaches_explicit_many_and_retires_lifecycle() {
    let (db, path) = initial(false);
    attach(&db);
    // A root with a non-owning Many edge can be deleted atomically without
    // deleting its referenced target or leaving zombie carrier membership.
    let old = db.objects::<Observer476>().unwrap();
    let closure = old.stage_delete_object_graph484(Id::new(40)).unwrap();
    assert_eq!(closure.deleted_objects(), 1);
    assert_eq!(closure.changed_relations(), 2);
    let mut journal = db.source_intent472().unwrap()
        .with_idempotency_key(TransactionId::new(484_101)).unwrap();
    journal.delete_source_object_graph484::<Observer476>(Id::new(40)).unwrap();
    db.commit_source_intent477(&journal).unwrap();
    assert!(db.objects::<Observer476>().unwrap().get(Id::new(40)).unwrap().is_none());
    assert!(db.objects::<Leaf476>().unwrap().get(Id::new(1)).unwrap().is_some());
    assert_eq!(old.get(Id::new(40)).unwrap().unwrap().value().observed.count().unwrap(), 1);
    // Rebirth with same typed identity proves lifecycle/carrier retirement.
    let mut birth = db.plan().unwrap();
    birth.create_flat481(Observer476 { id: Id::new(40), observed: Many::empty() }).unwrap();
    db.commit_plan(&birth, TransactionId::new(484_109)).unwrap();
    db.checkpoint_source_native466().unwrap();
    drop(journal); drop(birth); drop(old); drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert_eq!(reopened.objects::<Observer476>().unwrap().get(Id::new(40)).unwrap()
        .unwrap().value().observed.count().unwrap(), 0);
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont484_root_death_rejects_existing_owner_dangling_refs_and_stale_epoch() {
    let (db, path) = initial(true);
    attach(&db);
    // The branch cannot be explicitly deleted while it still has an owner.
    assert!(db.objects::<Branch476>().unwrap()
        .stage_delete_object_graph484(Id::new(10)).is_err());
    // The tree's removal would cascade to Leaf 1, which has an external Ref.
    assert!(db.objects::<Tree476>().unwrap()
        .stage_delete_object_graph484(Id::new(20)).is_err());
    assert!(db.objects::<Tree476>().unwrap().get(Id::new(20)).unwrap().is_some());
    drop(db);
    std::fs::remove_dir_all(path).unwrap();

    let (db, path) = initial(false);
    attach(&db);
    let old = db.objects::<Observer476>().unwrap().stage_delete_object_graph484(Id::new(40)).unwrap();
    let added = db.objects::<Tree476>().unwrap().stage_owned_edge475::<Branch476>(
        "branches", Id::new(11), None, Some(Id::new(20))).unwrap();
    db.commit_source_owned_edge475(TransactionId::new(484_102), added).unwrap();
    assert!(db.commit_source_owned_closure476(TransactionId::new(484_103), old).is_err());
    assert!(db.objects::<Tree476>().unwrap().get(Id::new(20)).unwrap().is_some());
    drop(db);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont484_root_death_with_inline_ref_must_clear_model_mirror_before_rebirth() {
    let (db, path) = initial(true);
    let closure = db.objects::<Witness476>().unwrap()
        .stage_delete_object_graph484(Id::new(30)).unwrap();
    assert_eq!(closure.deleted_objects(), 1);
    db.commit_source_owned_closure476(TransactionId::new(484_310), closure).unwrap();
    assert!(db.objects::<Witness476>().unwrap().get(Id::new(30)).unwrap().is_none());
    let mut plan = db.plan().unwrap();
    plan.create_flat481(Witness476 {
        id: Id::new(30), target: Some(Ref::new(Id::new(2))),
    }).unwrap();
    db.commit_plan(&plan, TransactionId::new(484_311)).unwrap();
    assert_eq!(db.objects::<Witness476>().unwrap().get(Id::new(30)).unwrap()
        .unwrap().value().target.as_ref().unwrap().id().raw(), 2);
    db.checkpoint_source_native466().unwrap();
    drop(plan); drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert_eq!(reopened.objects::<Witness476>().unwrap().get(Id::new(30)).unwrap()
        .unwrap().value().target.as_ref().unwrap().id().raw(), 2);
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont485_multi_root_death_retires_lifecycle_and_allows_rebirth() {
    let (db, path) = initial(false);
    attach(&db);
    let closure = db.objects::<Tree476>().unwrap()
        .stage_delete_object_graph484(Id::new(20)).unwrap();
    assert_eq!(closure.deleted_objects(), 3);
    let result = db.commit_source_owned_closure476(TransactionId::new(485_001), closure);
    assert!(result.is_ok(), "multi lifecycle should be source committed: {result:?}");
    assert!(db.objects::<Tree476>().unwrap().get(Id::new(20)).unwrap().is_none());
    assert!(db.objects::<Branch476>().unwrap().get(Id::new(10)).unwrap().is_none());
    assert!(db.objects::<Leaf476>().unwrap().get(Id::new(1)).unwrap().is_none());
    assert!(db.objects::<Spare476>().unwrap().get(Id::new(3)).unwrap().is_some());
    let mut rebirth = db.plan().unwrap();
    rebirth.create_flat481(Tree476 { id: Id::new(20), branches: OwnedMany::empty() }).unwrap();
    rebirth.create_flat481(Branch476 { id: Id::new(10), leaves: OwnedMany::empty(), kept: OwnedMany::empty() }).unwrap();
    rebirth.create_flat481(Leaf476 { id: Id::new(1), title: "reborn".into() }).unwrap();
    db.commit_plan(&rebirth, TransactionId::new(485_002)).unwrap();
    db.checkpoint_source_native466().unwrap();
    drop(rebirth); drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert!(reopened.objects::<Tree476>().unwrap().get(Id::new(20)).unwrap().is_some());
    assert_eq!(reopened.objects::<Leaf476>().unwrap().get(Id::new(1)).unwrap().unwrap().value().title, "reborn");
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont485_two_same_type_descendants_are_canonical_and_reborn() {
    let (db, path) = initial(false);
    attach(&db);
    let old = db.objects::<Tree476>().unwrap();
    let edge = db.objects::<Tree476>().unwrap()
        .stage_owned_edge475::<Branch476>("branches", Id::new(11), None, Some(Id::new(20))).unwrap();
    db.commit_source_owned_edge475(TransactionId::new(485_030), edge).unwrap();
    let edge = db.objects::<Branch476>().unwrap()
        .stage_owned_edge475::<Leaf476>("leaves", Id::new(2), None, Some(Id::new(10))).unwrap();
    db.commit_source_owned_edge475(TransactionId::new(485_031), edge).unwrap();
    let closure = db.objects::<Tree476>().unwrap()
        .stage_delete_object_graph484(Id::new(20)).unwrap();
    assert_eq!(closure.deleted_objects(), 5);
    db.commit_source_owned_closure476(TransactionId::new(485_032), closure).unwrap();
    for id in [1, 2] {
        assert!(db.objects::<Leaf476>().unwrap().get(Id::new(id)).unwrap().is_none());
    }
    for id in [10, 11] {
        assert!(db.objects::<Branch476>().unwrap().get(Id::new(id)).unwrap().is_none());
    }
    assert!(db.objects::<Tree476>().unwrap().get(Id::new(20)).unwrap().is_none());
    assert!(db.objects::<Spare476>().unwrap().get(Id::new(3)).unwrap().is_some());
    assert_eq!(old.get(Id::new(20)).unwrap().unwrap().value().branches.count().unwrap(), 1);
    let mut rebirth = db.plan().unwrap();
    for id in [10, 11] {
        rebirth.create_flat481(Branch476 { id: Id::new(id), leaves: OwnedMany::empty(), kept: OwnedMany::empty() }).unwrap();
    }
    for id in [1, 2] {
        rebirth.create_flat481(Leaf476 { id: Id::new(id), title: format!("again-{id}") }).unwrap();
    }
    db.commit_plan(&rebirth, TransactionId::new(485_033)).unwrap();
    db.checkpoint_source_native466().unwrap();
    drop(rebirth); drop(old); drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert_eq!(reopened.objects::<Leaf476>().unwrap().get(Id::new(2)).unwrap().unwrap().value().title, "again-2");
    assert!(reopened.objects::<Branch476>().unwrap().get(Id::new(11)).unwrap().is_some());
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont485_orphan_detach_retires_model_membership_and_can_rebirth() {
    let (db, path) = initial(false);
    attach(&db);
    let pinned = db.objects::<Tree476>().unwrap();
    let closure = pinned.stage_owned_orphan_closure476::<Branch476>(
        "branches", Id::new(10), Id::new(20)).unwrap();
    assert_eq!(closure.deleted_objects(), 2);
    db.commit_source_owned_closure476(TransactionId::new(485_041), closure).unwrap();
    assert!(db.objects::<Branch476>().unwrap().get(Id::new(10)).unwrap().is_none());
    assert!(db.objects::<Leaf476>().unwrap().get(Id::new(1)).unwrap().is_none());
    let mut rebirth = db.plan().unwrap();
    rebirth.create_flat481(Branch476 { id: Id::new(10), leaves: OwnedMany::empty(), kept: OwnedMany::empty() }).unwrap();
    rebirth.create_flat481(Leaf476 { id: Id::new(1), title: "again".into() }).unwrap();
    db.commit_plan(&rebirth, TransactionId::new(485_042)).unwrap();
    db.checkpoint_source_native466().unwrap();
    drop(rebirth); drop(pinned); drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert!(reopened.objects::<Branch476>().unwrap().get(Id::new(10)).unwrap().is_some());
    assert_eq!(reopened.objects::<Leaf476>().unwrap().get(Id::new(1)).unwrap().unwrap().value().title, "again");
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont485_multiple_reference_births_have_canonical_model_fields_and_reopen() {
    let (db, path) = initial(false);
    let mut plan = db.plan().unwrap();
    for (id, target) in [(31, 2), (32, 1), (33, 2)] {
        plan.create_flat481(Witness476 {
            id: Id::new(id), target: Some(Ref::new(Id::new(target))),
        }).unwrap();
    }
    db.commit_plan(&plan, TransactionId::new(485_060)).unwrap();
    for (id, target) in [(31, 2), (32, 1), (33, 2)] {
        assert_eq!(db.objects::<Witness476>().unwrap().get(Id::new(id)).unwrap()
            .unwrap().value().target.as_ref().unwrap().id().raw(), target);
    }
    db.checkpoint_source_native466().unwrap();
    drop(plan); drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert_eq!(reopened.objects::<Witness476>().unwrap().get(Id::new(32)).unwrap()
        .unwrap().value().target.as_ref().unwrap().id().raw(), 1);
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont547_orphan_fixed_point_retry_precedes_stale_epoch_and_recovers() {
    use cfmd::{CommitOutcome, ErrorKind};
    let (db, path) = initial(false);
    attach(&db);
    let pinned = db.objects::<Tree476>().unwrap();
    let closure = pinned.stage_owned_orphan_closure476::<Branch476>(
        "branches", Id::new(10), Id::new(20),
    ).unwrap();
    let changed = db.objects::<Observer476>().unwrap()
        .stage_delete_object_graph484(Id::new(40)).unwrap();
    let initial = db.snapshot().unwrap().revision().raw();
    let txid = TransactionId::new(547_001);
    let committed = db.commit_source_owned_closure476(txid, closure.clone()).unwrap();
    assert!(matches!(committed, CommitOutcome::Committed { revision } if revision.raw() == initial + 1));
    let mut independent = db.plan().unwrap();
    independent.create_flat481(Spare476 {
        id: Id::new(4), label: "unrelated".to_owned(),
    }).unwrap();
    db.commit_plan(&independent, TransactionId::new(547_003)).unwrap();
    db.checkpoint_source_native466().unwrap();
    assert!(matches!(db.commit_source_owned_closure476(txid, closure.clone()).unwrap(),
        CommitOutcome::AlreadyCommitted { revision } if revision.raw() == initial + 1));
    assert_eq!(db.commit_source_owned_closure476(txid, changed.clone())
        .unwrap_err().kind(), ErrorKind::TransactionConflict);
    assert_eq!(db.commit_source_owned_closure476(TransactionId::new(547_002), closure)
        .unwrap_err().kind(), ErrorKind::StaleRevision);
    assert!(db.objects::<Branch476>().unwrap().get(Id::new(10)).unwrap().is_none());
    assert!(db.objects::<Leaf476>().unwrap().get(Id::new(1)).unwrap().is_none());
    assert!(db.objects::<Observer476>().unwrap().get(Id::new(40)).unwrap().is_some());
    drop(pinned); drop(changed); drop(independent); drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory)
        .open().unwrap();
    assert!(reopened.objects::<Branch476>().unwrap().get(Id::new(10)).unwrap().is_none());
    assert!(reopened.objects::<Leaf476>().unwrap().get(Id::new(1)).unwrap().is_none());
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont547_owned_graph_journal_retry_uses_original_durable_intent() {
    use cfmd::{CommitOutcome, ErrorKind};
    let (db, path) = initial(false);
    attach(&db);
    let mut journal = db.source_intent472().unwrap()
        .with_idempotency_key(TransactionId::new(547_011)).unwrap();
    journal.delete_source_object_graph484::<Observer476>(Id::new(40)).unwrap();
    let source = db.snapshot().unwrap().revision().raw();
    assert!(matches!(db.commit(&journal).unwrap(),
        CommitOutcome::Committed { revision } if revision.raw() == source + 1));
    assert!(matches!(db.commit(&journal).unwrap(),
        CommitOutcome::AlreadyCommitted { revision } if revision.raw() == source + 1));
    let mut changed = db.source_intent472().unwrap()
        .with_idempotency_key(TransactionId::new(547_011)).unwrap();
    changed.source_plan484().unwrap().create_flat481(Observer476 {
        id: Id::new(41), observed: Many::empty(),
    }).unwrap();
    assert_eq!(db.commit(&changed).unwrap_err().kind(), ErrorKind::TransactionConflict);
    assert!(db.objects::<Observer476>().unwrap().get(Id::new(40)).unwrap().is_none());
    drop(journal); drop(changed); drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory)
        .open().unwrap();
    assert!(reopened.objects::<Observer476>().unwrap().get(Id::new(40)).unwrap().is_none());
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont675_owned_cascade_head_inverse_restores_exact_object_graph() {
    use cfmd::CommitOutcome;
    let (db, path) = initial(false);
    attach(&db);
    let closure = db.objects::<Tree476>().unwrap().stage_owned_orphan_closure476::<Branch476>(
        "branches", Id::new(10), Id::new(20)).unwrap();
    let deleted = db.commit_source_owned_closure476(TransactionId::new(674_200), closure).unwrap();
    assert!(matches!(deleted, CommitOutcome::Committed { .. }));
    assert!(db.objects::<Branch476>().unwrap().get(Id::new(10)).unwrap().is_none());
    assert!(db.objects::<Leaf476>().unwrap().get(Id::new(1)).unwrap().is_none());
    let ticket = db.source_head_mixed_inverse672().unwrap().expect("source inverse selector");
    let before = db.snapshot().unwrap().revision();
    let txid = TransactionId::new(674_201);
    assert!(matches!(db.commit_head_mixed_inverse672(txid, &ticket).unwrap(),
        CommitOutcome::Committed { revision } if revision.raw() == before.raw() + 1));
    assert!(matches!(db.commit_head_mixed_inverse672(txid, &ticket).unwrap(),
        CommitOutcome::AlreadyCommitted { .. }));
    assert_eq!(db.objects::<Tree476>().unwrap().get(Id::new(20)).unwrap()
        .unwrap().value().branches.count().unwrap(), 1);
    assert_eq!(db.objects::<Tree476>().unwrap().get(Id::new(20)).unwrap()
        .unwrap().value().branches.one().unwrap().id, Id::new(10));
    let branch = db.objects::<Branch476>().unwrap().get(Id::new(10)).unwrap().unwrap();
    assert_eq!(branch.value().leaves.count().unwrap(), 1);
    assert_eq!(branch.value().kept.count().unwrap(), 1);
    assert_eq!(branch.value().leaves.one().unwrap().id, Id::new(1));
    assert_eq!(branch.value().kept.one().unwrap().id, Id::new(3));
    assert_eq!(db.objects::<Observer476>().unwrap().get(Id::new(40)).unwrap()
        .unwrap().value().observed.count().unwrap(), 1);
    assert_eq!(db.objects::<Observer476>().unwrap().get(Id::new(40)).unwrap()
        .unwrap().value().observed.one().unwrap().id, Id::new(1));
    assert_eq!(db.objects::<Leaf476>().unwrap().get(Id::new(1)).unwrap()
        .unwrap().value().title, "leaf-1");
    assert!(db.objects::<Leaf476>().unwrap().get(Id::new(2)).unwrap().is_some());
    assert!(db.objects::<Branch476>().unwrap().get(Id::new(11)).unwrap().is_some());
    assert!(db.objects::<Spare476>().unwrap().get(Id::new(3)).unwrap().is_some());
    let after = db.snapshot().unwrap().revision();
    drop(branch);
    drop(db);
    let wal_reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory)
        .open().unwrap();
    assert_eq!(wal_reopened.snapshot().unwrap().revision(), after);
    assert_eq!(wal_reopened.objects::<Tree476>().unwrap().get(Id::new(20)).unwrap()
        .unwrap().value().branches.one().unwrap().id, Id::new(10));
    assert_eq!(wal_reopened.objects::<Branch476>().unwrap().get(Id::new(10)).unwrap()
        .unwrap().value().leaves.one().unwrap().id, Id::new(1));
    assert_eq!(wal_reopened.objects::<Observer476>().unwrap().get(Id::new(40)).unwrap()
        .unwrap().value().observed.one().unwrap().id, Id::new(1));
    wal_reopened.checkpoint_source_native466().unwrap();
    drop(wal_reopened);
    let cold = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert_eq!(cold.snapshot().unwrap().revision(), after);
    assert_eq!(cold.objects::<Tree476>().unwrap().get(Id::new(20)).unwrap()
        .unwrap().value().branches.count().unwrap(), 1);
    assert_eq!(cold.objects::<Branch476>().unwrap().get(Id::new(10)).unwrap()
        .unwrap().value().leaves.count().unwrap(), 1);
    assert_eq!(cold.objects::<Branch476>().unwrap().get(Id::new(10)).unwrap()
        .unwrap().value().kept.count().unwrap(), 1);
    assert_eq!(cold.objects::<Observer476>().unwrap().get(Id::new(40)).unwrap()
        .unwrap().value().observed.count().unwrap(), 1);
    assert!(cold.objects::<Leaf476>().unwrap().get(Id::new(1)).unwrap().is_some());
    assert!(matches!(cold.commit_head_mixed_inverse672(txid, &ticket).unwrap(),
        CommitOutcome::AlreadyCommitted { revision } if revision == after));
    assert!(cold.commit_head_mixed_inverse672(TransactionId::new(674_202), &ticket).is_err());
    assert_eq!(cold.snapshot().unwrap().revision(), after);
    drop(cold);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont676_historical_owned_inverse_preserves_independent_model_and_relation_history() {
    use cfmd::CommitOutcome;
    let (db, path) = initial(false);
    attach(&db);
    let closure = db.objects::<Tree476>().unwrap().stage_owned_orphan_closure476::<Branch476>(
        "branches", Id::new(10), Id::new(20)).unwrap();
    db.commit_source_owned_closure476(TransactionId::new(676_100), closure).unwrap();
    let ticket = db.source_head_mixed_inverse672().unwrap().unwrap();

    let mut unrelated = db.plan().unwrap();
    unrelated.create_flat481(Spare476 { id: Id::new(4), label: "later".into() }).unwrap();
    unrelated.create_flat481(Witness476 { id: Id::new(31),
        target: Some(Ref::new(Id::new(2))) }).unwrap();
    db.commit_plan(&unrelated, TransactionId::new(676_101)).unwrap();
    drop(unrelated);
    let observation = db.objects::<Observer476>().unwrap().stage_many_edge474::<Leaf476>(
        Id::new(40), "observed", Id::new(2), SourceManyEdgeAction474::Attach).unwrap();
    db.commit_source_many_edge474(TransactionId::new(676_102), observation).unwrap();
    let before = db.snapshot().unwrap().revision().raw();
    let txid = TransactionId::new(676_103);
    assert!(matches!(db.commit_historical_mixed_inverse676(txid, &ticket).unwrap(),
        CommitOutcome::Committed { revision } if revision.raw() == before + 1));
    assert!(matches!(db.commit_historical_mixed_inverse676(txid, &ticket).unwrap(),
        CommitOutcome::AlreadyCommitted { .. }));
    assert!(db.objects::<Branch476>().unwrap().get(Id::new(10)).unwrap().is_some());
    assert!(db.objects::<Leaf476>().unwrap().get(Id::new(1)).unwrap().is_some());
    assert_eq!(db.objects::<Tree476>().unwrap().get(Id::new(20)).unwrap()
        .unwrap().value().branches.one().unwrap().id, Id::new(10));
    assert_eq!(db.objects::<Branch476>().unwrap().get(Id::new(10)).unwrap()
        .unwrap().value().leaves.one().unwrap().id, Id::new(1));
    assert_eq!(db.objects::<Observer476>().unwrap().get(Id::new(40)).unwrap()
        .unwrap().value().observed.count().unwrap(), 2);
    assert_eq!(db.objects::<Spare476>().unwrap().get(Id::new(4)).unwrap()
        .unwrap().value().label, "later");
    assert_eq!(db.objects::<Witness476>().unwrap().get(Id::new(31)).unwrap()
        .unwrap().value().target.as_ref().unwrap().id(), Id::new(2));
    drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert!(matches!(reopened.commit_historical_mixed_inverse676(txid, &ticket).unwrap(),
        CommitOutcome::AlreadyCommitted { .. }));
    reopened.checkpoint_source_native466().unwrap();
    drop(reopened);
    let cold = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert!(matches!(cold.commit_historical_mixed_inverse676(txid, &ticket).unwrap(),
        CommitOutcome::AlreadyCommitted { .. }));
    assert_eq!(cold.objects::<Observer476>().unwrap().get(Id::new(40)).unwrap()
        .unwrap().value().observed.count().unwrap(), 2);
    assert_eq!(cold.objects::<Spare476>().unwrap().get(Id::new(4)).unwrap()
        .unwrap().value().label, "later");
    assert_eq!(cold.objects::<Witness476>().unwrap().get(Id::new(31)).unwrap()
        .unwrap().value().target.as_ref().unwrap().id(), Id::new(2));
    assert!(cold.commit_historical_mixed_inverse676(TransactionId::new(676_104), &ticket).is_err());
    drop(cold);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont676_historical_owned_inverse_rejects_rebirth_aba_on_deleted_entity() {
    let (db, path) = initial(false);
    attach(&db);
    let closure = db.objects::<Tree476>().unwrap().stage_owned_orphan_closure476::<Branch476>(
        "branches", Id::new(10), Id::new(20)).unwrap();
    db.commit_source_owned_closure476(TransactionId::new(676_200), closure).unwrap();
    let ticket = db.source_head_mixed_inverse672().unwrap().unwrap();

    let mut rebirth = db.plan().unwrap();
    rebirth.create_flat481(Leaf476 { id: Id::new(1), title: "intervening".into() }).unwrap();
    db.commit_plan(&rebirth, TransactionId::new(676_201)).unwrap();
    drop(rebirth);
    let delete = db.objects::<Leaf476>().unwrap().stage_delete_object_graph484(Id::new(1)).unwrap();
    db.commit_source_owned_closure476(TransactionId::new(676_202), delete).unwrap();
    let before = db.causal_history639().unwrap();
    assert!(db.commit_historical_mixed_inverse676(TransactionId::new(676_203), &ticket).is_err());
    assert_eq!(db.causal_history639().unwrap(), before);
    assert!(db.objects::<Leaf476>().unwrap().get(Id::new(1)).unwrap().is_none());
    assert!(db.objects::<Branch476>().unwrap().get(Id::new(10)).unwrap().is_none());
    drop(db);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont676_historical_mixed_wal_cuts_preserve_atomic_graph_and_unrelated_model() {
    let (db, path) = initial(false);
    attach(&db);
    let closure = db.objects::<Tree476>().unwrap().stage_owned_orphan_closure476::<Branch476>(
        "branches", Id::new(10), Id::new(20)).unwrap();
    db.commit_source_owned_closure476(TransactionId::new(676_300), closure).unwrap();
    let ticket = db.source_head_mixed_inverse672().unwrap().unwrap();
    let mut unrelated = db.plan().unwrap();
    unrelated.create_flat481(Spare476 { id: Id::new(4), label: "independent".into() }).unwrap();
    db.commit_plan(&unrelated, TransactionId::new(676_301)).unwrap();
    drop(unrelated);
    let wal = std::fs::read_dir(&path).unwrap().map(|entry| entry.unwrap().path())
        .filter(|file| file.extension().is_some_and(|ext| ext == "cfmw")
            && std::fs::metadata(file).unwrap().len() > 0).max().unwrap();
    let before = std::fs::read(&wal).unwrap();
    let txid = TransactionId::new(676_302);
    db.commit_historical_mixed_inverse676(txid, &ticket).unwrap();
    let after = std::fs::read(&wal).unwrap();
    assert!(after.len() > before.len());
    drop(db);
    let mut pre = 0;
    let mut post = 0;
    for cut in [before.len(), before.len() + 1, (before.len() + after.len()) / 2,
        after.len() - 1, after.len()] {
        let probe = std::env::temp_dir().join(format!("cfmd-676-wal-{}-{cut}", std::process::id()));
        std::fs::create_dir_all(&probe).unwrap();
        for entry in std::fs::read_dir(&path).unwrap() {
            let entry = entry.unwrap();
            if entry.file_type().unwrap().is_file() {
                let dest = probe.join(entry.file_name());
                if entry.path() == wal {
                    std::fs::write(dest, &after[..cut]).unwrap();
                } else {
                    std::fs::copy(entry.path(), dest).unwrap();
                }
            }
        }
        if let Ok(recovered) = cfmd::native::builder(&probe)
            .storage(cfmd::Storage::Directory).open() {
            let leaf = recovered.objects::<Leaf476>().unwrap().get(Id::new(1)).unwrap().is_some();
            let branch = recovered.objects::<Branch476>().unwrap().get(Id::new(10)).unwrap().is_some();
            assert_eq!(leaf, branch);
            assert_eq!(recovered.objects::<Spare476>().unwrap().get(Id::new(4)).unwrap()
                .unwrap().value().label, "independent");
            if leaf {
                post += 1;
                assert_eq!(recovered.objects::<Tree476>().unwrap().get(Id::new(20)).unwrap()
                    .unwrap().value().branches.one().unwrap().id, Id::new(10));
                assert_eq!(recovered.objects::<Observer476>().unwrap().get(Id::new(40)).unwrap()
                    .unwrap().value().observed.count().unwrap(), 1);
                assert!(matches!(recovered.commit_historical_mixed_inverse676(txid, &ticket).unwrap(),
                    cfmd::CommitOutcome::AlreadyCommitted { .. }));
            } else {
                pre += 1;
                assert_eq!(recovered.objects::<Tree476>().unwrap().get(Id::new(20)).unwrap()
                    .unwrap().value().branches.count().unwrap(), 0);
                assert_eq!(recovered.objects::<Observer476>().unwrap().get(Id::new(40)).unwrap()
                    .unwrap().value().observed.count().unwrap(), 0);
            }
        }
        std::fs::remove_dir_all(probe).unwrap();
    }
    assert!(pre > 0 && post > 0);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont676_historical_mixed_rejects_new_external_reference_to_inverse_deleted_object() {
    let (db, path) = initial(false);
    let mut create = db.plan().unwrap();
    create.create_flat481(Leaf476 { id: Id::new(3), title: "short-lived".into() }).unwrap();
    db.commit_plan(&create, TransactionId::new(676_400)).unwrap();
    drop(create);
    let ticket = db.source_head_mixed_inverse672().unwrap().expect("mixed object creation");
    let mut witness = db.plan().unwrap();
    witness.create_flat481(Witness476 { id: Id::new(31),
        target: Some(Ref::new(Id::new(3))) }).unwrap();
    db.commit_plan(&witness, TransactionId::new(676_401)).unwrap();
    drop(witness);
    let before = db.causal_history639().unwrap();
    assert!(db.commit_historical_mixed_inverse676(TransactionId::new(676_402), &ticket).is_err());
    assert_eq!(db.causal_history639().unwrap(), before);
    assert_eq!(db.objects::<Leaf476>().unwrap().get(Id::new(3)).unwrap()
        .unwrap().value().title, "short-lived");
    assert_eq!(db.objects::<Witness476>().unwrap().get(Id::new(31)).unwrap()
        .unwrap().value().target.as_ref().unwrap().id(), Id::new(3));
    drop(db);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont677_historical_inverse_preserves_same_carrier_disjoint_object_birth() {
    use cfmd::CommitOutcome;
    let (db, path) = initial(false);
    attach(&db);
    let closure = db.objects::<Tree476>().unwrap().stage_owned_orphan_closure476::<Branch476>(
        "branches", Id::new(10), Id::new(20)).unwrap();
    db.commit_source_owned_closure476(TransactionId::new(677_100), closure).unwrap();
    let ticket = db.source_head_mixed_inverse672().unwrap().unwrap();
    let mut plan = db.plan().unwrap();
    plan.create_flat481(Leaf476 { id: Id::new(3), title: "new-independent-leaf".into() }).unwrap();
    db.commit_plan(&plan, TransactionId::new(677_101)).unwrap();
    drop(plan);
    let previous = db.snapshot().unwrap().revision();
    let txid = TransactionId::new(677_102);
    assert!(matches!(db.commit_historical_mixed_inverse676(txid, &ticket).unwrap(),
        CommitOutcome::Committed { revision } if revision.raw() == previous.raw() + 1));
    assert!(db.objects::<Leaf476>().unwrap().get(Id::new(1)).unwrap().is_some());
    assert_eq!(db.objects::<Leaf476>().unwrap().get(Id::new(3)).unwrap()
        .unwrap().value().title, "new-independent-leaf");
    assert!(matches!(db.commit_historical_mixed_inverse676(txid, &ticket).unwrap(),
        CommitOutcome::AlreadyCommitted { .. }));
    drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert!(reopened.objects::<Leaf476>().unwrap().get(Id::new(1)).unwrap().is_some());
    assert_eq!(reopened.objects::<Leaf476>().unwrap().get(Id::new(3)).unwrap()
        .unwrap().value().title, "new-independent-leaf");
    reopened.checkpoint_source_native466().unwrap();
    drop(reopened);
    let cold = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert!(matches!(cold.commit_historical_mixed_inverse676(txid, &ticket).unwrap(),
        CommitOutcome::AlreadyCommitted { .. }));
    assert_eq!(cold.objects::<Leaf476>().unwrap().get(Id::new(3)).unwrap()
        .unwrap().value().title, "new-independent-leaf");
    assert!(cold.commit_historical_mixed_inverse676(TransactionId::new(677_103), &ticket).is_err());
    drop(cold);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont677_historical_inverse_retire_created_object_preserves_same_carrier_birth() {
    use cfmd::CommitOutcome;
    let (db, path) = initial(false);
    let mut original = db.plan().unwrap();
    original.create_flat481(Leaf476 { id: Id::new(3), title: "temporary".into() }).unwrap();
    db.commit_plan(&original, TransactionId::new(677_200)).unwrap();
    drop(original);
    let ticket = db.source_head_mixed_inverse672().unwrap().unwrap();
    let mut later = db.plan().unwrap();
    later.create_flat481(Leaf476 { id: Id::new(4), title: "keep".into() }).unwrap();
    db.commit_plan(&later, TransactionId::new(677_201)).unwrap();
    drop(later);
    let txid = TransactionId::new(677_202);
    assert!(matches!(db.commit_historical_mixed_inverse676(txid, &ticket).unwrap(),
        CommitOutcome::Committed { .. }));
    assert!(db.objects::<Leaf476>().unwrap().get(Id::new(3)).unwrap().is_none());
    assert_eq!(db.objects::<Leaf476>().unwrap().get(Id::new(4)).unwrap()
        .unwrap().value().title, "keep");
    db.checkpoint_source_native466().unwrap();
    drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert!(reopened.objects::<Leaf476>().unwrap().get(Id::new(3)).unwrap().is_none());
    assert_eq!(reopened.objects::<Leaf476>().unwrap().get(Id::new(4)).unwrap()
        .unwrap().value().title, "keep");
    assert!(matches!(reopened.commit_historical_mixed_inverse676(txid, &ticket).unwrap(),
        CommitOutcome::AlreadyCommitted { .. }));
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont677_historical_inverse_preserves_scalar_write_on_kept_object() {
    use cfmd::CommitOutcome;
    let (db, path) = initial(false);
    attach(&db);
    let closure = db.objects::<Tree476>().unwrap().stage_owned_orphan_closure476::<Branch476>(
        "branches", Id::new(10), Id::new(20)).unwrap();
    db.commit_source_owned_closure476(TransactionId::new(677_300), closure).unwrap();
    let ticket = db.source_head_mixed_inverse672().unwrap().unwrap();
    let mut suffix = db.plan().unwrap();
    suffix.set_scalar(Id::<Spare476>::new(3), |spare| spare.label(),
        "updated-after-detach".to_string()).unwrap();
    db.commit_plan(&suffix, TransactionId::new(677_301)).unwrap();
    drop(suffix);
    let txid = TransactionId::new(677_302);
    assert!(matches!(db.commit_historical_mixed_inverse676(txid, &ticket).unwrap(),
        CommitOutcome::Committed { .. }));
    assert!(db.objects::<Leaf476>().unwrap().get(Id::new(1)).unwrap().is_some());
    assert_eq!(db.objects::<Spare476>().unwrap().get(Id::new(3)).unwrap()
        .unwrap().value().label, "updated-after-detach");
    assert_eq!(db.objects::<Branch476>().unwrap().get(Id::new(10)).unwrap()
        .unwrap().value().kept.one().unwrap().id, Id::new(3));
    db.checkpoint_source_native466().unwrap();
    drop(db);
    let cold = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert!(matches!(cold.commit_historical_mixed_inverse676(txid, &ticket).unwrap(),
        CommitOutcome::AlreadyCommitted { .. }));
    assert_eq!(cold.objects::<Spare476>().unwrap().get(Id::new(3)).unwrap()
        .unwrap().value().label, "updated-after-detach");
    drop(cold);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont677_historical_mixed_inverse_rejects_equal_value_after_occurrence_rebirth() {
    let (db, path) = initial(false);
    let mut original = db.plan().unwrap();
    original.create_flat481(Leaf476 { id: Id::new(3), title: "initial".into() }).unwrap();
    db.commit_plan(&original, TransactionId::new(677_400)).unwrap();
    drop(original);
    let ticket = db.source_head_mixed_inverse672().unwrap().expect("created mixed object");
    let mut modified = db.plan().unwrap();
    modified.set_scalar(Id::<Leaf476>::new(3), |leaf| leaf.title(), "changed".to_string()).unwrap();
    db.commit_plan(&modified, TransactionId::new(677_401)).unwrap();
    drop(modified);
    let prior = db.causal_history639().unwrap();
    assert!(db.commit_historical_mixed_inverse676(TransactionId::new(677_402), &ticket).is_err());
    assert_eq!(db.causal_history639().unwrap(), prior);
    let mut restored = db.plan().unwrap();
    restored.set_scalar(Id::<Leaf476>::new(3), |leaf| leaf.title(), "initial".to_string()).unwrap();
    db.commit_plan(&restored, TransactionId::new(677_403)).unwrap();
    drop(restored);
    let after = db.causal_history639().unwrap();
    let txid = TransactionId::new(677_404);
    assert!(db.commit_historical_mixed_inverse676(txid, &ticket).is_err());
    assert_eq!(db.causal_history639().unwrap(), after);
    assert_eq!(db.objects::<Leaf476>().unwrap().get(Id::new(3)).unwrap()
        .unwrap().value().title, "initial");
    drop(db);
    let cold = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert!(cold.commit_historical_mixed_inverse676(txid, &ticket).is_err());
    assert_eq!(cold.objects::<Leaf476>().unwrap().get(Id::new(3)).unwrap()
        .unwrap().value().title, "initial");
    drop(cold);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont677_historical_mixed_preserves_container_presence_boundary() {
    let (db, path) = initial(false);
    let mut original = db.plan().unwrap();
    original.create_flat481(Witness476 { id: Id::new(31), target: None }).unwrap();
    db.commit_plan(&original, TransactionId::new(677_500)).unwrap();
    drop(original);
    let ticket = db.source_head_mixed_inverse672().unwrap().expect("mixed first witness birth");
    let mut suffix = db.plan().unwrap();
    suffix.create_flat481(Witness476 { id: Id::new(32), target: None }).unwrap();
    db.commit_plan(&suffix, TransactionId::new(677_501)).unwrap();
    drop(suffix);
    let before = db.causal_history639().unwrap();
    assert!(db.commit_historical_mixed_inverse676(TransactionId::new(677_502), &ticket).is_err());
    assert_eq!(db.causal_history639().unwrap(), before);
    assert!(db.objects::<Witness476>().unwrap().get(Id::new(31)).unwrap().is_some());
    assert!(db.objects::<Witness476>().unwrap().get(Id::new(32)).unwrap().is_some());
    drop(db);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont679_historical_owned_inverse_preserves_disjoint_sibling_on_same_parent() {
    use cfmd::CommitOutcome;
    let (db, path) = initial(false);
    attach(&db);
    let closure = db.objects::<Tree476>().unwrap().stage_owned_orphan_closure476::<Branch476>(
        "branches", Id::new(10), Id::new(20)).unwrap();
    db.commit_source_owned_closure476(TransactionId::new(679_100), closure).unwrap();
    let ticket = db.source_head_mixed_inverse672().unwrap().unwrap();
    let sibling = db.objects::<Tree476>().unwrap().stage_owned_edge475::<Branch476>(
        "branches", Id::new(11), None, Some(Id::new(20))).unwrap();
    db.commit_source_owned_edge475(TransactionId::new(679_101), sibling).unwrap();
    let before = db.snapshot().unwrap().revision().raw();
    let txid = TransactionId::new(679_102);
    assert!(matches!(db.commit_historical_mixed_inverse676(txid, &ticket).unwrap(),
        CommitOutcome::Committed { revision } if revision.raw() == before + 1));
    assert_eq!(db.objects::<Tree476>().unwrap().get(Id::new(20)).unwrap()
        .unwrap().value().branches.count().unwrap(), 2);
    assert!(db.objects::<Branch476>().unwrap().get(Id::new(10)).unwrap().is_some());
    assert!(db.objects::<Branch476>().unwrap().get(Id::new(11)).unwrap().is_some());
    assert!(db.objects::<Leaf476>().unwrap().get(Id::new(1)).unwrap().is_some());
    drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert!(matches!(reopened.commit_historical_mixed_inverse676(txid, &ticket).unwrap(),
        CommitOutcome::AlreadyCommitted { .. }));
    assert_eq!(reopened.objects::<Tree476>().unwrap().get(Id::new(20)).unwrap()
        .unwrap().value().branches.count().unwrap(), 2);
    reopened.checkpoint_source_native466().unwrap();
    drop(reopened);
    let cold = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert_eq!(cold.objects::<Tree476>().unwrap().get(Id::new(20)).unwrap()
        .unwrap().value().branches.count().unwrap(), 2);
    assert!(matches!(cold.commit_historical_mixed_inverse676(txid, &ticket).unwrap(),
        CommitOutcome::AlreadyCommitted { .. }));
    drop(cold);
    std::fs::remove_dir_all(path).unwrap();
}


#[test]
fn cont679_historical_owned_inverse_rejects_retired_shared_parent() {
    let (db, path) = initial(false);
    attach(&db);
    let closure = db.objects::<Tree476>().unwrap().stage_owned_orphan_closure476::<Branch476>(
        "branches", Id::new(10), Id::new(20)).unwrap();
    db.commit_source_owned_closure476(TransactionId::new(679_300), closure).unwrap();
    let ticket = db.source_head_mixed_inverse672().unwrap().unwrap();
    let retire = db.objects::<Tree476>().unwrap()
        .stage_delete_object_graph484(Id::new(20)).unwrap();
    db.commit_source_owned_closure476(TransactionId::new(679_301), retire).unwrap();
    let before = db.causal_history639().unwrap();
    let txid = TransactionId::new(679_302);
    assert!(db.commit_historical_mixed_inverse676(txid, &ticket).is_err());
    assert_eq!(db.causal_history639().unwrap(), before);
    assert!(db.objects::<Tree476>().unwrap().get(Id::new(20)).unwrap().is_none());
    assert!(db.objects::<Branch476>().unwrap().get(Id::new(10)).unwrap().is_none());
    assert!(db.objects::<Leaf476>().unwrap().get(Id::new(1)).unwrap().is_none());
    drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert!(reopened.commit_historical_mixed_inverse676(txid, &ticket).is_err());
    assert!(reopened.objects::<Tree476>().unwrap().get(Id::new(20)).unwrap().is_none());
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}
