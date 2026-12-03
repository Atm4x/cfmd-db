use cfmd::__private::IntentJournal;
use cfmd::{CfmdEntity, full::Database as Database, Id, Schema};
use std::{fs, hint::black_box, time::Instant};

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "bench202.item", authoritative)]
struct Item {
    #[cfmd(id)]
    id: Id<Item>,
    value: i64,
}

#[test]
#[ignore]
fn public_file_crud() {
    for n in [64_usize, 512, 4096] {
        if std::env::var("CONT202_N")
            .ok()
            .is_some_and(|value| value != n.to_string())
        {
            continue;
        }
        let path = std::env::temp_dir().join(format!(
            "cfmd-cont202-file-crud-{}-{n}.cfmd",
            std::process::id()
        ));
        if path.exists() {
            fs::remove_file(&path).unwrap();
        }
        let db =
            Database::create(&path, Schema::builder().object::<Item>().build().unwrap()).unwrap();
        for start in (0..n).step_by(128) {
            let objects = db.objects::<Item>().unwrap();
            let mut tx = IntentJournal::new();
            for index in start..(start + 128).min(n) {
                objects
                    .add(
                        &mut tx,
                        Item {
                            id: Id::new((index + 1) as u128),
                            value: index as i64,
                        },
                    )
                    .unwrap();
            }
            db.commit(&tx).unwrap();
        }
        let mut insert_us = Vec::new();
        let mut delete_us = Vec::new();
        for index in 0..12_u128 {
            let item = Item {
                id: Id::new(n as u128 + 10 + index),
                value: 23,
            };
            let objects = db.objects::<Item>().unwrap();
            let mut tx = IntentJournal::new();
            objects.add(&mut tx, item.clone()).unwrap();
            let start = Instant::now();
            db.commit(&tx).unwrap();
            insert_us.push(start.elapsed().as_micros());
            let objects = db.objects::<Item>().unwrap();
            let mut tx = IntentJournal::new();
            objects.remove(&mut tx, item).unwrap();
            let start = Instant::now();
            db.commit(&tx).unwrap();
            delete_us.push(start.elapsed().as_micros());
        }
        insert_us.sort_unstable();
        delete_us.sort_unstable();
        let file_bytes = fs::metadata(&path).unwrap().len();
        drop(db);
        let start = Instant::now();
        let reopened = Database::open(&path).unwrap();
        let open_us = start.elapsed().as_micros();
        let objects = reopened.objects::<Item>().unwrap();
        assert_eq!(objects.count().unwrap(), n);
        assert!(objects.get(Id::new(1)).unwrap().is_some());
        assert!(objects.get(Id::new(n as u128)).unwrap().is_some());
        for index in 0..12_u128 {
            assert!(
                objects
                    .get(Id::new(n as u128 + 10 + index))
                    .unwrap()
                    .is_none(),
                "removed object reappeared after cold reopen"
            );
        }
        black_box(objects.get(Id::new(1)).unwrap());
        println!(
            "CFMD_FILE,{n},insert_us={},delete_us={},open_us={open_us},file_bytes={file_bytes}",
            insert_us[6], delete_us[6]
        );
        drop(reopened);
        fs::remove_file(path).unwrap();
    }
}
