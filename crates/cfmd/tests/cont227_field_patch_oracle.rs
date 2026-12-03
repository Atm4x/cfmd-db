use cfmd::__private::IntentJournal;
use cfmd::{CfmdEntity, full::Database as Database, Id, Schema};

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont227.patch-oracle", authoritative)]
struct PatchItem {
    #[cfmd(id)]
    id: Id<PatchItem>,
    left: i64,
    right: i64,
}

#[test]
fn multi_field_multi_identity_patches_preserve_source_and_cold_reopen() {
    let path = std::env::temp_dir().join(format!(
        "cfmd-cont227-patch-oracle-{}.cfmd",
        std::process::id()
    ));
    let _ = std::fs::remove_file(&path);
    let database = Database::create(
        &path,
        Schema::builder().object::<PatchItem>().build().unwrap(),
    )
    .unwrap();
    let mut insert = IntentJournal::new();
    for id in 1_u128..=96 {
        database
            .objects::<PatchItem>()
            .unwrap()
            .add(
                &mut insert,
                PatchItem {
                    id: Id::new(id),
                    left: id as i64,
                    right: -(id as i64),
                },
            )
            .unwrap();
    }
    database.commit(&insert).unwrap();
    let retained = database.objects::<PatchItem>().unwrap();
    let mut patch = IntentJournal::new();
    for id in 1_u128..=32 {
        retained
            .set(
                &mut patch,
                Id::new(id),
                PatchItemFields::left,
                id as i64 + 1000,
            )
            .unwrap();
        retained
            .set(
                &mut patch,
                Id::new(id),
                PatchItemFields::right,
                id as i64 + 2000,
            )
            .unwrap();
    }
    database.commit(&patch).unwrap();
    let current = database.objects::<PatchItem>().unwrap();
    for id in 1_u128..=96 {
        let current_value = current.get(Id::new(id)).unwrap().unwrap();
        let retained_value = retained.get(Id::new(id)).unwrap().unwrap();
        let left = if id <= 32 {
            id as i64 + 1000
        } else {
            id as i64
        };
        let right = if id <= 32 {
            id as i64 + 2000
        } else {
            -(id as i64)
        };
        assert_eq!((current_value.left, current_value.right), (left, right));
        assert_eq!(
            (retained_value.left, retained_value.right),
            (id as i64, -(id as i64))
        );
    }
    drop(current);
    drop(retained);
    drop(patch);
    drop(insert);
    drop(database);
    let reopened = Database::open(&path).unwrap();
    let rows = reopened.objects::<PatchItem>().unwrap();
    assert_eq!(rows.count().unwrap(), 96);
    for id in 1_u128..=96 {
        let item = rows.get(Id::new(id)).unwrap().unwrap();
        let left = if id <= 32 {
            id as i64 + 1000
        } else {
            id as i64
        };
        let right = if id <= 32 {
            id as i64 + 2000
        } else {
            -(id as i64)
        };
        assert_eq!((item.left, item.right), (left, right));
    }
    drop(rows);
    drop(reopened);
    std::fs::remove_file(path).unwrap();
}
