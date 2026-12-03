use cfmd::__private::IntentJournal;
use cfmd::{CfmdEntity, full::Database as Database, Id, Schema};

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont230.overlap.item", authoritative)]
struct Item {
    #[cfmd(id)]
    id: Id<Item>,
    left: i64,
    right: i64,
}

fn path(case: &str) -> std::path::PathBuf {
    let file = std::env::temp_dir().join(format!(
        "cfmd-cont230-{case}-{}-{}.cfmd",
        std::process::id(),
        std::thread::current().name().unwrap_or("unnamed")
    ));
    let _ = std::fs::remove_file(&file);
    file
}

fn item(id: u128, left: i64, right: i64) -> Item {
    Item {
        id: Id::new(id),
        left,
        right,
    }
}

fn create(case: &str) -> (std::path::PathBuf, Database) {
    let file = path(case);
    let db = Database::create(&file, Schema::builder().object::<Item>().build().unwrap()).unwrap();
    let objects = db.objects::<Item>().unwrap();
    let mut seed = IntentJournal::new();
    objects.add(&mut seed, item(1, 11, 12)).unwrap();
    objects.add(&mut seed, item(2, 21, 22)).unwrap();
    db.commit(&seed).unwrap();
    (file, db)
}

#[test]
fn patch_replacement_same_identity_is_atomic_and_preserves_unpatched_fields() {
    let (file, db) = create("replace");
    let retained = db.objects::<Item>().unwrap();
    let mut tx = IntentJournal::new();
    retained.remove(&mut tx, item(1, 11, 12)).unwrap();
    retained.add(&mut tx, item(1, 100, 200)).unwrap();
    retained
        .set(&mut tx, Id::new(1), ItemFields::left, 777)
        .unwrap();
    retained
        .set(&mut tx, Id::new(2), ItemFields::right, 888)
        .unwrap();
    db.commit(&tx).unwrap();
    let live = db.objects::<Item>().unwrap();
    assert_eq!(live.get(Id::new(1)).unwrap(), Some(item(1, 777, 200)));
    assert_eq!(live.get(Id::new(2)).unwrap(), Some(item(2, 21, 888)));
    assert_eq!(retained.get(Id::new(1)).unwrap(), Some(item(1, 11, 12)));
    assert_eq!(retained.get(Id::new(2)).unwrap(), Some(item(2, 21, 22)));
    drop(live);
    drop(retained);
    drop(tx);
    drop(db);
    let reopened = Database::open(&file).unwrap();
    let live = reopened.objects::<Item>().unwrap();
    assert_eq!(live.count().unwrap(), 2);
    assert_eq!(live.get(Id::new(1)).unwrap(), Some(item(1, 777, 200)));
    assert_eq!(live.get(Id::new(2)).unwrap(), Some(item(2, 21, 888)));
    drop(live);
    drop(reopened);
    std::fs::remove_file(file).unwrap();
}

#[test]
fn patch_removed_without_replacement_fails_without_publishing() {
    let (file, db) = create("deleted");
    let objects = db.objects::<Item>().unwrap();
    let mut tx = IntentJournal::new();
    objects.remove(&mut tx, item(1, 11, 12)).unwrap();
    objects
        .set(&mut tx, Id::new(1), ItemFields::left, 777)
        .unwrap();
    let result = db.commit(&tx);
    assert!(result.is_err(), "patch of deleted identity was accepted");
    assert_eq!(objects.get(Id::new(1)).unwrap(), Some(item(1, 11, 12)));
    drop(objects);
    drop(tx);
    drop(db);
    let reopened = Database::open(&file).unwrap();
    let live = reopened.objects::<Item>().unwrap();
    assert_eq!(live.count().unwrap(), 2);
    assert_eq!(live.get(Id::new(1)).unwrap(), Some(item(1, 11, 12)));
    drop(live);
    drop(reopened);
    std::fs::remove_file(file).unwrap();
}

#[test]
fn inserted_identity_patch_is_source_bound_not_implicitly_staged() {
    let (file, db) = create("inserted");
    let objects = db.objects::<Item>().unwrap();
    let mut tx = IntentJournal::new();
    objects.add(&mut tx, item(3, 31, 32)).unwrap();
    let denied = objects.set(&mut tx, Id::new(3), ItemFields::right, 999);
    assert!(
        denied.is_err(),
        "source-bound patch unexpectedly admitted a newly inserted ID"
    );
    db.commit(&tx).unwrap();
    let live = db.objects::<Item>().unwrap();
    assert_eq!(live.get(Id::new(3)).unwrap(), Some(item(3, 31, 32)));
    drop(live);
    drop(objects);
    drop(tx);
    drop(db);
    let reopened = Database::open(&file).unwrap();
    let live = reopened.objects::<Item>().unwrap();
    assert_eq!(live.get(Id::new(3)).unwrap(), Some(item(3, 31, 32)));
    drop(live);
    drop(reopened);
    std::fs::remove_file(file).unwrap();
}

#[derive(cfmd::CfmdSchema)]
struct ItemSchema {
    items: cfmd::EntitySet<Item>,
}

#[test]
fn scoped_staged_insert_then_patch_preserves_single_transition() {
    let (file, db) = create("scoped");
    let scope = db.context::<ItemSchema>().unwrap();
    scope.add(|schema| &schema.items, item(3, 31, 32)).unwrap();
    assert_eq!(scope.items.require(Id::new(3)).unwrap(), item(3, 31, 32));
    scope
        .set(|schema| &schema.items, Id::new(3), ItemFields::right, 999)
        .unwrap();
    scope.commit().unwrap();
    let current = db.objects::<Item>().unwrap();
    assert_eq!(current.get(Id::new(3)).unwrap(), Some(item(3, 31, 999)));
    drop(current);
    drop(scope);
    drop(db);
    let reopened = Database::open(&file).unwrap();
    assert_eq!(
        reopened.objects::<Item>().unwrap().get(Id::new(3)).unwrap(),
        Some(item(3, 31, 999))
    );
    drop(reopened);
    std::fs::remove_file(file).unwrap();
}

#[test]
fn scoped_patch_then_replacement_same_identity_is_one_atomic_transition() {
    let (file, db) = create("scoped-replace");
    let old = db.objects::<Item>().unwrap();
    let scope = db.context::<ItemSchema>().unwrap();
    scope
        .set(|schema| &schema.items, Id::new(1), ItemFields::left, 777)
        .unwrap();
    scope
        .remove(|schema| &schema.items, item(1, 777, 12))
        .unwrap();
    scope
        .add(|schema| &schema.items, item(1, 300, 400))
        .unwrap();
    scope.commit().unwrap();
    let live = db.objects::<Item>().unwrap();
    assert_eq!(live.get(Id::new(1)).unwrap(), Some(item(1, 300, 400)));
    assert_eq!(old.get(Id::new(1)).unwrap(), Some(item(1, 11, 12)));
    drop(live);
    drop(old);
    drop(scope);
    drop(db);
    let reopened = Database::open(&file).unwrap();
    assert_eq!(
        reopened.objects::<Item>().unwrap().get(Id::new(1)).unwrap(),
        Some(item(1, 300, 400))
    );
    drop(reopened);
    std::fs::remove_file(file).unwrap();
}

#[test]
fn scoped_patch_two_fields_then_delete_preserves_retained_and_cold_reopen() {
    let (file, db) = create("scoped-multi-delete");
    let retained = db.objects::<Item>().unwrap();
    let scope = db.context::<ItemSchema>().unwrap();
    scope
        .set(|s| &s.items, Id::new(1), ItemFields::left, 777)
        .unwrap();
    scope
        .set(|s| &s.items, Id::new(1), ItemFields::right, 888)
        .unwrap();
    scope.remove(|s| &s.items, item(1, 777, 888)).unwrap();
    scope.commit().unwrap();
    assert_eq!(db.objects::<Item>().unwrap().get(Id::new(1)).unwrap(), None);
    assert_eq!(retained.get(Id::new(1)).unwrap(), Some(item(1, 11, 12)));
    drop(retained);
    drop(scope);
    drop(db);
    let reopened = Database::open(&file).unwrap();
    assert_eq!(
        reopened.objects::<Item>().unwrap().get(Id::new(1)).unwrap(),
        None
    );
    drop(reopened);
    std::fs::remove_file(file).unwrap();
}

#[test]
fn scoped_invalid_staged_removal_does_not_pollute_cumulative_intent() {
    let (file, db) = create("scoped-fail-atomic");
    let scope = db.context::<ItemSchema>().unwrap();
    scope
        .set(|s| &s.items, Id::new(1), ItemFields::left, 777)
        .unwrap();
    assert!(scope.remove(|s| &s.items, item(1, 11, 12)).is_err());
    assert_eq!(scope.items.require(Id::new(1)).unwrap(), item(1, 777, 12));
    scope.remove(|s| &s.items, item(1, 777, 12)).unwrap();
    scope.commit().unwrap();
    assert_eq!(db.objects::<Item>().unwrap().get(Id::new(1)).unwrap(), None);
    drop(scope);
    drop(db);
    let reopened = Database::open(&file).unwrap();
    assert_eq!(
        reopened.objects::<Item>().unwrap().get(Id::new(1)).unwrap(),
        None
    );
    drop(reopened);
    std::fs::remove_file(file).unwrap();
}

#[test]
fn scoped_remove_cancels_only_its_own_field_patch() {
    let (file, db) = create("scoped-independent");
    let scope = db.context::<ItemSchema>().unwrap();
    scope
        .set(|s| &s.items, Id::new(1), ItemFields::left, 777)
        .unwrap();
    scope
        .set(|s| &s.items, Id::new(2), ItemFields::right, 888)
        .unwrap();
    scope.remove(|s| &s.items, item(1, 777, 12)).unwrap();
    scope.commit().unwrap();
    let objects = db.objects::<Item>().unwrap();
    assert_eq!(objects.get(Id::new(1)).unwrap(), None);
    assert_eq!(objects.get(Id::new(2)).unwrap(), Some(item(2, 21, 888)));
    drop(objects);
    drop(scope);
    drop(db);
    let reopened = Database::open(&file).unwrap();
    assert_eq!(
        reopened.objects::<Item>().unwrap().get(Id::new(2)).unwrap(),
        Some(item(2, 21, 888))
    );
    drop(reopened);
    std::fs::remove_file(file).unwrap();
}
