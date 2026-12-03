use cfmd::__private::IntentJournal;
use cfmd::{CfmdEntity, CfmdSchema, full::Database as Database, EntitySet, Id};
use std::{hint::black_box, time::Instant};

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "bench108.item", authoritative)]
struct Item {
    #[cfmd(id)]
    id: Id<Item>,
    value: i64,
}
#[derive(CfmdSchema)]
struct BenchSchema {
    items: EntitySet<Item>,
}

fn timed<F: FnMut()>(mut f: F, repeats: usize) -> f64 {
    let mut v = Vec::with_capacity(repeats);
    for _ in 0..repeats {
        let t = Instant::now();
        f();
        v.push(t.elapsed().as_nanos());
    }
    v.sort_unstable();
    v[repeats / 2] as f64 / 1000.0
}
#[test]
#[ignore]
fn public_crud() {
    for n in [1000usize, 10000, 20000] {
        if std::env::var("CONT108_N")
            .ok()
            .is_some_and(|v| v != n.to_string())
        {
            continue;
        }
        let db = Database::memory::<BenchSchema>().unwrap();
        for start in (1..=n).step_by(100) {
            let objects = db.objects::<Item>().unwrap();
            let mut tx = IntentJournal::new();
            for id in start..=(start + 99).min(n) {
                objects
                    .add(
                        &mut tx,
                        Item {
                            id: Id::new(id as u128),
                            value: (id % 23) as i64,
                        },
                    )
                    .unwrap();
            }
            db.commit(&tx).unwrap();
        }
        let objects = db.objects::<Item>().unwrap();
        let actual_count = objects.count().unwrap();
        let actual_all = objects.all().unwrap();
        println!(
            "CFMD_SEED,{n},count={actual_count},scan={}",
            actual_all.len()
        );
        assert_eq!(actual_count, n);
        assert_eq!(actual_all.len(), n);
        let mid = objects
            .get(Id::new((n / 2) as u128))
            .unwrap()
            .expect("seeded identity must resolve");
        assert_eq!(mid.id.raw(), (n / 2) as u128);
        assert_eq!(mid.value, ((n / 2) % 23) as i64);
        assert!(
            objects
                .get(Id::new((n + 100_000) as u128))
                .unwrap()
                .is_none()
        );
        let p = timed(
            || {
                black_box(objects.get(Id::new((n / 2) as u128)).unwrap());
            },
            55,
        );
        println!("CFMD_CRUD,{n},point,{p:.3}");
        let p = timed(
            || {
                black_box(objects.count().unwrap());
            },
            55,
        );
        println!("CFMD_CRUD,{n},count,{p:.3}");
        let p = timed(
            || {
                black_box(objects.all().unwrap());
            },
            15,
        );
        println!("CFMD_CRUD,{n},scan,{p:.3}");
        if std::env::var_os("CONT109_READ_ONLY").is_some() {
            continue;
        }
        let mut insert = Vec::new();
        let mut delete = Vec::new();
        for i in 0..22 {
            let entity = Item {
                id: Id::new(n as u128 + 10 + i as u128),
                value: 12,
            };
            let objects = db.objects::<Item>().unwrap();
            let mut tx = IntentJournal::new();
            objects.add(&mut tx, entity.clone()).unwrap();
            let t = Instant::now();
            db.commit(&tx).unwrap();
            insert.push(t.elapsed().as_nanos());
            let objects = db.objects::<Item>().unwrap();
            let mut tx = IntentJournal::new();
            objects.remove(&mut tx, entity).unwrap();
            let t = Instant::now();
            match db.commit(&tx) {
                Ok(_) => delete.push(t.elapsed().as_nanos()),
                Err(e) => {
                    println!("CFMD_DELETE_BLOCKED,{n},{e:?}");
                    break;
                }
            }
        }
        insert.sort_unstable();
        delete.sort_unstable();
        if insert.len() > 11 {
            println!("CFMD_CRUD,{n},insert,{:.3}", insert[11] as f64 / 1000.0);
        } else {
            println!("CFMD_CRUD,{n},insert,OPEN");
        }
        if delete.len() > 11 {
            println!("CFMD_CRUD,{n},delete,{:.3}", delete[11] as f64 / 1000.0);
        } else {
            println!("CFMD_CRUD,{n},delete,OPEN");
        }
    }
}

#[test]
fn indexed_identity_retains_source_across_committed_changes() {
    let db = Database::memory::<BenchSchema>().unwrap();
    let empty = db.objects::<Item>().unwrap();
    assert!(empty.get(Id::new(1)).unwrap().is_none());

    let first = Item {
        id: Id::new(1),
        value: 17,
    };
    let second = Item {
        id: Id::new(2),
        value: 29,
    };
    let mut tx = IntentJournal::new();
    empty.add(&mut tx, first.clone()).unwrap();
    empty.add(&mut tx, second.clone()).unwrap();
    db.commit(&tx).unwrap();

    let retained = db.objects::<Item>().unwrap();
    assert_eq!(retained.get(Id::new(1)).unwrap(), Some(first.clone()));
    assert_eq!(retained.get(Id::new(2)).unwrap(), Some(second.clone()));
    assert!(retained.get(Id::new(3)).unwrap().is_none());

    let third = Item {
        id: Id::new(3),
        value: 53,
    };
    let mut next = IntentJournal::new();
    retained.remove(&mut next, first.clone()).unwrap();
    retained.add(&mut next, third.clone()).unwrap();
    db.commit(&next).unwrap();

    let current = db.objects::<Item>().unwrap();
    assert!(current.get(Id::new(1)).unwrap().is_none());
    assert_eq!(current.get(Id::new(2)).unwrap(), Some(second));
    assert_eq!(current.get(Id::new(3)).unwrap(), Some(third));
    assert_eq!(retained.get(Id::new(1)).unwrap(), Some(first));
    assert!(retained.get(Id::new(3)).unwrap().is_none());
    assert!(empty.get(Id::new(1)).unwrap().is_none());
}
