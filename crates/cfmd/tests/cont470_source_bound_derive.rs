use std::sync::atomic::{AtomicU64, Ordering};
use cfmd::{CfmdEntity, full::Database as Database, Id, Ref, Many, Object, Schema};
use cfmd::__private::{RowCodec, TransactionId};

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont470.derive-child", authoritative)]
struct Child470 { #[cfmd(id)] pub id: Id<Child470>, pub priority: i64 }

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont470.derive-owner", authoritative)]
struct Owner470 {
    #[cfmd(id)] pub id: Id<Owner470>,
    pub favorite: Ref<Child470>,
    pub optional: Option<Ref<Child470>>,
    pub children: Many<Child470>,
}

#[test]
fn derived_ref_optional_ref_and_many_load_after_consuming_full_owner() {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let path = std::env::temp_dir().join(format!("cfmd-cont470-derive-{}-{}",
        std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    let full = Database::create(&path, Schema::builder().object::<Child470>()
        .object::<Owner470>().build().unwrap()).unwrap();
    let mut plan = full.plan().unwrap();
    plan.create_object(Child470::relation_id(), Child470 {
        id: Id::new(7), priority: 70,
    }.into_row()).unwrap();
    plan.create_object(Child470::relation_id(), Child470 {
        id: Id::new(8), priority: 80,
    }.into_row()).unwrap();
    plan.create_object(Owner470::relation_id(), Owner470 {
        id: Id::new(31), favorite: Ref::new(Id::new(7)),
        optional: Some(Ref::new(Id::new(8))), children: Many::empty(),
    }.into_row()).unwrap();
    full.commit_plan(&plan, TransactionId::new(470_001)).unwrap();
    drop(plan);
    for (offset, id) in [7u128,8u128].into_iter().enumerate() {
        let mut many = Many::<Child470>::__new();
        many.__bind(full.snapshot().unwrap(),
            cfmd::__private::many_relation_id::<Owner470>("children"), 31,
            Owner470::type_id(),
            cfmd::__private::identity_equivalence_id::<Owner470>().unwrap(),
            cfmd::__private::identity_equivalence_id::<Child470>().unwrap());
        let attach = many.__attach(Id::new(id)).unwrap();
        full.commit_plan(&attach, TransactionId::new(470_002 + offset as u128)).unwrap();
    }
    full.checkpoint_for_source_handoff470().unwrap();
    let db = full.into_source_native_authority470().unwrap();
    let detached = db.snapshot().unwrap().detach_source_native468().unwrap();
    let source_intent = db.source_intent472().unwrap();
    assert!(source_intent.is_snapshot_bound());
    assert_eq!(source_intent.origin_revision(), Some(detached.revision()));
    assert!(source_intent.objects::<Owner470>().is_err());
    assert_eq!(source_intent.source_objects472::<Owner470>().unwrap()
        .query().unwrap().where_(|row| row.favorite().priority().eq(70))
        .count().unwrap(), 1);
    assert_eq!(source_intent.clone().source_objects472::<Child470>().unwrap()
        .get(Id::new(8)).unwrap().unwrap().value().priority, 80);
    let another_full = Database::memory_from_schema(Schema::builder().object::<Child470>()
        .object::<Owner470>().build().unwrap()).unwrap();
    let mut mixing_attempt = source_intent.clone();
    assert!(mixing_attempt.add_plan(another_full.plan().unwrap()).is_err());
    drop(another_full);
    assert_eq!(db.objects::<Child470>().unwrap().query().unwrap().count().unwrap(), 2);
    assert_eq!(db.objects::<Owner470>().unwrap().query().unwrap()
        .where_(|row| row.favorite().priority().eq(70)).one().unwrap().id.raw(), 31);
    assert_eq!(db.snapshot().unwrap().objects::<Owner470>().unwrap()
        .query().unwrap().where_(|row| row.id().eq(Id::new(31))).count().unwrap(), 1);
    let owner = detached.source_objects469::<Owner470>().unwrap()
        .get(Id::new(31)).unwrap().unwrap();
    assert!(owner.value().favorite.is_bound());
    assert_eq!(owner.value().favorite.load().unwrap().priority, 70);
    assert_eq!(owner.value().optional.as_ref().unwrap().load().unwrap().priority, 80);
    assert!(owner.value().children.is_bound());
    assert_eq!(owner.value().children.load().unwrap().iter()
        .map(|child| child.priority).collect::<Vec<_>>(), vec![70, 80]);
    assert_eq!(owner.value().children.query().unwrap().count().unwrap(), 2);
    assert_eq!(owner.value().favorite.query().unwrap().one().unwrap().priority, 70);
    let favorite = owner.value().favorite.source_query471().unwrap();
    assert_eq!(favorite.count().unwrap(), 1);
    assert_eq!(favorite.clone().where_(|child| child.priority().eq(70)).one().unwrap().priority, 70);
    assert_eq!(favorite.where_(|child| child.priority().eq(80)).count().unwrap(), 0);
    let children = owner.value().children.source_query471().unwrap();
    assert_eq!(children.count().unwrap(), 2);
    assert_eq!(owner.value().children.count().unwrap(), 2);
    assert_eq!(children.clone().where_(|child| child.priority().eq(80)).one().unwrap().id.raw(), 8);
    assert_eq!(children.clone().where_(|child| child.priority().eq(70)).first_or_none().unwrap().unwrap().id.raw(), 7);
    assert!(children.clone().where_(|child| child.priority().eq(99)).one_or_none().unwrap().is_none());
    assert!(children.one().is_err());
    assert!(owner.value().optional.as_ref().unwrap().source_query471().unwrap()
        .where_(|child| child.priority().eq(80)).one_or_none().unwrap().is_some());
    let stale_patch = db.objects::<Child470>().unwrap().stage_scalar_patch472(
        Id::new(8), |child| child.priority(), 81).unwrap();
    assert!(db.objects::<Owner470>().unwrap().stage_scalar_patch472(
        Id::new(31), |owner| owner.favorite(), Ref::new(Id::new(8))).is_err());
    let scalar_patch = db.objects::<Child470>().unwrap().stage_scalar_patch472(
        Id::new(7), |child| child.priority(), 71).unwrap();
    assert!(db.commit_source_scalar_patch472(TransactionId::new(472_001), scalar_patch).is_ok());
    assert!(db.commit_source_scalar_patch472(TransactionId::new(472_002), stale_patch).is_err());
    assert_eq!(db.objects::<Child470>().unwrap().get(Id::new(7)).unwrap().unwrap().value().priority, 71);
    assert_eq!(source_intent.source_objects472::<Child470>().unwrap()
        .get(Id::new(7)).unwrap().unwrap().value().priority, 70);
    db.checkpoint_source_native466().unwrap();
    drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    let current = reopened.snapshot().unwrap().detach_source_native468().unwrap();
    let owner2 = current.source_objects469::<Owner470>().unwrap()
        .get(Id::new(31)).unwrap().unwrap();
    assert_eq!(owner2.value().children.load().unwrap().len(), 2);
    assert_eq!(reopened.objects::<Child470>().unwrap()
        .get(Id::new(7)).unwrap().unwrap().value().priority, 71);
    assert_eq!(source_intent.source_objects472::<Owner470>().unwrap()
        .get(Id::new(31)).unwrap().unwrap().value().favorite.load().unwrap().priority, 70);
    assert_eq!(owner.value().favorite.load().unwrap().priority, 70);
    assert_eq!(owner.value().children.query().unwrap().count().unwrap(), 2);
    assert_eq!(owner2.value().children.query().unwrap()
        .where_(|child| child.priority().eq(71)).count().unwrap(), 1);
    drop(owner2); drop(current); drop(reopened); drop(owner); drop(detached); drop(source_intent);
    std::fs::remove_dir_all(path).unwrap();
}
