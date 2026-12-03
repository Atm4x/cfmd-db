use std::sync::atomic::{AtomicU64, Ordering};
use cfmd::{CfmdEntity, full::Database as Database, Id, Ref, Object, Schema, SourceScalarPatchBatch473};
use cfmd::__private::{RowCodec, TransactionId};

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont473.atomic.person", authoritative)]
struct Person473 {
    #[cfmd(id)] id: Id<Person473>,
    priority: i64,
    score: i64,
    label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont473.atomic.link", authoritative)]
struct Link473 {
    #[cfmd(id)] id: Id<Link473>,
    target: Ref<Person473>,
}

fn staged_database() -> (cfmd::SourceNativeDatabase466, std::path::PathBuf) {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let path = std::env::temp_dir().join(format!("cfmd-cont473-{}-{}",
        std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    let full = Database::create(&path,
        Schema::builder().object::<Person473>().object::<Link473>().build().unwrap()).unwrap();
    let mut plan = full.plan().unwrap();
    for (id, priority) in [(1, 10), (2, 20)] {
        plan.create_object(Person473::relation_id(), Person473 {
            id: Id::new(id), priority, score: priority + 100,
            label: format!("person-{id}"),
        }.into_row()).unwrap();
    }
    plan.create_object(Link473::relation_id(), Link473 {
        id: Id::new(3), target: Ref::new(Id::new(1)),
    }.into_row()).unwrap();
    full.commit_plan(&plan, TransactionId::new(473_001)).unwrap();
    drop(plan);
    full.checkpoint_for_source_handoff470().unwrap();
    (full.into_source_native_authority470().unwrap(), path)
}

#[test]
fn atomic_scalar_batch_preserves_source_isolation_and_reopens() {
    let (db, path) = staged_database();
    let old = db.snapshot().unwrap().detach_source_native468().unwrap();
    let people = old.source_objects469::<Person473>().unwrap();
    let mut builder = people.patch473(Id::new(1)).unwrap();
    builder.set(|person| person.priority(), 11).unwrap();
    builder.set(|person| person.score(), 211).unwrap();
    assert!(builder.set(|person| person.priority(), 12).is_err());
    assert!(builder.set(|person| person.id(), Id::new(9)).is_err());
    let first = builder.finish().unwrap();
    let second = people.stage_scalar_patch472(Id::new(2), |person| person.label(),
        String::from("two-new")).unwrap();
    let mut batch = SourceScalarPatchBatch473::from_patch(first.clone());
    assert!(batch.append(first).is_err());
    batch.append(second).unwrap();
    let current = db.objects::<Person473>().unwrap();
    let unchanged = current.get(Id::new(1)).unwrap().unwrap();
    assert_eq!((unchanged.value().priority, unchanged.value().score), (10, 110));
    assert!(db.commit_source_scalar_batch473(TransactionId::new(473_002), batch).is_ok());
    let current = db.objects::<Person473>().unwrap();
    let changed = current.get(Id::new(1)).unwrap().unwrap();
    assert_eq!((changed.value().priority, changed.value().score), (11, 211));
    assert_eq!(current.get(Id::new(2)).unwrap().unwrap().value().label, "two-new");
    assert_eq!((people.get(Id::new(1)).unwrap().unwrap().value().priority,
        people.get(Id::new(1)).unwrap().unwrap().value().score), (10, 110));
    assert_eq!(people.get(Id::new(2)).unwrap().unwrap().value().label, "person-2");
    assert!(db.commit_source_scalar_patch472(TransactionId::new(473_003),
        people.stage_scalar_patch472(Id::new(1), |person| person.score(), 300).unwrap()).is_err());
    assert!(current.patch473(Id::new(1)).unwrap().finish().is_err());
    assert!(current.stage_scalar_patch472(Id::new(1), |person| person.priority(), 11).is_err());
    assert!(db.objects::<Link473>().unwrap().stage_scalar_patch472(
        Id::new(3), |link| link.target(), Ref::new(Id::new(2))).is_err());
    db.checkpoint_source_native466().unwrap();
    drop(changed); drop(unchanged); drop(current); drop(people);
    drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    let current = reopened.objects::<Person473>().unwrap();
    assert_eq!(current.get(Id::new(1)).unwrap().unwrap().value().score, 211);
    assert_eq!(current.get(Id::new(2)).unwrap().unwrap().value().label, "two-new");
    assert_eq!(old.source_objects469::<Person473>().unwrap()
        .get(Id::new(1)).unwrap().unwrap().value().score, 110);
    drop(current); drop(reopened); drop(old);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn mixed_epoch_or_owner_batch_is_rejected_before_commit() {
    let (db, path) = staged_database();
    let (foreign, foreign_path) = staged_database();
    let before = db.objects::<Person473>().unwrap();
    let first = before.stage_scalar_patch472(Id::new(1), |p| p.priority(), 15).unwrap();
    let foreign_patch = foreign.objects::<Person473>().unwrap()
        .stage_scalar_patch472(Id::new(2), |p| p.priority(), 25).unwrap();
    let mut foreign_journal_attempt = db.source_intent472().unwrap();
    assert!(foreign_journal_attempt.add_source_scalar_patch473(foreign_patch.clone()).is_err());
    assert!(foreign_journal_attempt.is_empty());
    let mut batch = SourceScalarPatchBatch473::from_patch(first);
    assert!(batch.append(foreign_patch).is_err());
    let update = before.stage_scalar_patch472(Id::new(2), |p| p.priority(), 25).unwrap();
    db.commit_source_scalar_patch472(TransactionId::new(473_004), update).unwrap();
    let changed_epoch = db.objects::<Person473>().unwrap().stage_scalar_patch472(
        Id::new(2), |p| p.score(), 203).unwrap();
    assert!(batch.append(changed_epoch).is_err());
    assert!(db.commit_source_scalar_batch473(TransactionId::new(473_005), batch).is_err());
    assert_eq!(db.objects::<Person473>().unwrap().get(Id::new(1)).unwrap()
        .unwrap().value().priority, 10);
    drop(before); drop(db); drop(foreign);
    std::fs::remove_dir_all(path).unwrap();
    std::fs::remove_dir_all(foreign_path).unwrap();
}

#[test]
fn source_intent_stages_atomic_multi_object_updates_without_full_plan() {
    let (db, path) = staged_database();
    let mut journal = db.source_intent472().unwrap()
        .with_idempotency_key(TransactionId::new(473_006)).unwrap();
    let held = journal.clone();
    assert!(journal.is_empty());
    journal.set_source_scalar473::<Person473, _, _, _>(
        Id::new(1), |person| person.priority(), 13).unwrap();
    journal.set_source_scalar473::<Person473, _, _, _>(
        Id::new(2), |person| person.score(), 223).unwrap();
    assert!(!journal.is_empty());
    assert!(journal.set_source_scalar473::<Person473, _, _, _>(
        Id::new(1), |person| person.score(), 213).is_err());
    assert!(journal.require(Id::<Person473>::new(1),
        cfmd::SemanticRuleExpr::True).is_err());
    assert!(db.commit_source_intent473(&journal).is_ok());
    assert_eq!(db.objects::<Person473>().unwrap().get(Id::new(1)).unwrap()
        .unwrap().value().priority, 13);
    assert_eq!(db.objects::<Person473>().unwrap().get(Id::new(2)).unwrap()
        .unwrap().value().score, 223);
    assert_eq!(held.source_objects472::<Person473>().unwrap()
        .get(Id::new(1)).unwrap().unwrap().value().priority, 10);
    assert!(matches!(db.commit_source_intent473(&journal).unwrap(),
        cfmd::CommitOutcome::AlreadyCommitted { .. }));
    db.checkpoint_source_native466().unwrap();
    drop(held); drop(journal); drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert_eq!(reopened.objects::<Person473>().unwrap().get(Id::new(2)).unwrap()
        .unwrap().value().score, 223);
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn source_native_scalar_candidate478_has_pinned_preview_without_full_plan() {
    let (db, path) = staged_database();
    let before = db.objects::<Person473>().unwrap();
    let first = before.stage_scalar_patch472(Id::new(1), |p| p.priority(), 17).unwrap();
    let second = before.stage_scalar_patch472(Id::new(2), |p| p.score(), 227).unwrap();
    let mut batch = SourceScalarPatchBatch473::from_patch(first);
    batch.append(second).unwrap();
    let candidate = db.preview_source_scalar_batch478(&batch).unwrap();
    let preview = candidate.preview();
    assert_eq!(preview.source_revision.raw() + 1, preview.target_revision.raw());
    assert_eq!(preview.touched_relations, 1);
    assert_eq!((preview.inserted_occurrences, preview.removed_occurrences), (2, 2));
    let query = cfmd::dynamic::Query::scan(Person473::relation_id());
    let proposed = candidate.execute(&query).unwrap();
    assert_eq!(proposed.rows().len(), 2);
    assert_eq!(db.query_source_native466(&query).unwrap().rows().len(), 2);
    let priority = cfmd::dynamic::Value::I64(17);
    let score = cfmd::dynamic::Value::I64(227);
    assert!(proposed.rows().iter().any(|row| row.get(1) == Some(&priority)));
    assert!(proposed.rows().iter().any(|row| row.get(2) == Some(&score)));
    assert!(!db.query_source_native466(&query).unwrap().rows().iter()
        .any(|row| row.get(1) == Some(&priority)));
    db.commit_source_scalar_batch473(TransactionId::new(473_478), candidate.clone().into_batch()).unwrap();
    assert_eq!(candidate.execute(&query).unwrap().rows(), db.query_source_native466(&query).unwrap().rows());
    assert!(db.preview_source_scalar_batch478(&batch).is_err());
    db.checkpoint_source_native466().unwrap();
    drop(candidate); drop(before); drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert_eq!(reopened.query_source_native466(&query).unwrap().rows(), proposed.rows());
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}
