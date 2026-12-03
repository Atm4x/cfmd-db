use cfmd::__private::IntentJournal;
use cfmd::{CfmdEntity, full::Database as Database, Id, Schema};
use std::{env, path::Path};

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont229.crash.item", authoritative)]
struct CrashItem {
    #[cfmd(id)]
    id: Id<CrashItem>,
    value: i64,
}

fn add(db: &Database, id: u128, value: i64) {
    let objects = db.objects::<CrashItem>().unwrap();
    let mut tx = IntentJournal::new();
    objects
        .add(
            &mut tx,
            CrashItem {
                id: Id::new(id),
                value,
            },
        )
        .unwrap();
    db.commit(&tx).unwrap();
}

fn validate(path: &Path) -> i64 {
    let db = Database::open(path).unwrap();
    let objects = db.objects::<CrashItem>().unwrap();
    assert_eq!(objects.count().unwrap(), 2);
    let value = objects.get(Id::new(1)).unwrap().unwrap().value;
    let second = objects.get(Id::new(2)).unwrap();
    let third = objects.get(Id::new(3)).unwrap();
    match value {
        111 => {
            assert_eq!(second.unwrap().value, 222);
            assert!(third.is_none());
        }
        999 => {
            assert!(second.is_none());
            assert_eq!(third.unwrap().value, 333);
        }
        _ => panic!("non-prefix value {value}"),
    }
    eprintln!("CONT229_RECOVERED_VALUE={value}");
    value
}

#[test]
#[ignore]
fn crash_probe() {
    let path = env::var("CONT229_FILE").unwrap();
    let path = Path::new(&path);
    match env::var("CONT229_MODE").unwrap().as_str() {
        "setup" => {
            let db = Database::create(
                path,
                Schema::builder().object::<CrashItem>().build().unwrap(),
            )
            .unwrap();
            add(&db, 1, 111);
            add(&db, 2, 222);
            drop(db);
            assert_eq!(validate(path), 111);
        }
        "update" => {
            let db = Database::open(path).unwrap();
            let objects = db.objects::<CrashItem>().unwrap();
            let mut tx = IntentJournal::new();
            objects
                .set(&mut tx, Id::new(1), CrashItemFields::value, 999)
                .unwrap();
            objects
                .remove(
                    &mut tx,
                    CrashItem {
                        id: Id::new(2),
                        value: 222,
                    },
                )
                .unwrap();
            objects
                .add(
                    &mut tx,
                    CrashItem {
                        id: Id::new(3),
                        value: 333,
                    },
                )
                .unwrap();
            db.commit(&tx).unwrap();
            drop(objects);
            drop(db);
        }
        "verify" => {
            validate(path);
        }
        other => panic!("invalid crash probe mode {other}"),
    }
}

#[test]
fn mixed_field_patch_delete_insert_retains_history() {
    let path = env::temp_dir().join(format!("cfmd-cont229-atomic-{}.cfmd", std::process::id()));
    let db = Database::create(
        &path,
        Schema::builder().object::<CrashItem>().build().unwrap(),
    )
    .unwrap();
    add(&db, 1, 111);
    add(&db, 2, 222);
    let retained = db.objects::<CrashItem>().unwrap();
    let mut tx = IntentJournal::new();
    retained
        .set(&mut tx, Id::new(1), CrashItemFields::value, 999)
        .unwrap();
    retained
        .remove(
            &mut tx,
            CrashItem {
                id: Id::new(2),
                value: 222,
            },
        )
        .unwrap();
    retained
        .add(
            &mut tx,
            CrashItem {
                id: Id::new(3),
                value: 333,
            },
        )
        .unwrap();
    db.commit(&tx).unwrap();
    let current = db.objects::<CrashItem>().unwrap();
    assert_eq!(current.get(Id::new(1)).unwrap().unwrap().value, 999);
    assert!(current.get(Id::new(2)).unwrap().is_none());
    assert_eq!(current.get(Id::new(3)).unwrap().unwrap().value, 333);
    assert_eq!(retained.get(Id::new(1)).unwrap().unwrap().value, 111);
    assert_eq!(retained.get(Id::new(2)).unwrap().unwrap().value, 222);
    assert!(retained.get(Id::new(3)).unwrap().is_none());
    drop(current);
    drop(retained);
    drop(tx);
    drop(db);
    assert_eq!(validate(&path), 999);
    std::fs::remove_file(path).unwrap();
}
