use cfmd::__private::TransactionId;
use cfmd::{CfmdEntity, full::Database as Database, Id, Schema};
use std::{fs, time::Instant};

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont212.update", authoritative)]
struct UpdateItem {
    #[cfmd(id)]
    id: Id<UpdateItem>,
    value: i64,
    other: i64,
}

#[test]
#[ignore]
fn cont212_public_mixed_update() {
    for n in [64_usize, 512, 4096] {
        if std::env::var("CONT212_N")
            .ok()
            .is_some_and(|s| s != n.to_string())
        {
            continue;
        }
        let path =
            std::env::temp_dir().join(format!("cfmd-cont212-{}-{n}.cfmd", std::process::id()));
        let _ = fs::remove_file(&path);
        let db = Database::create(
            &path,
            Schema::builder().object::<UpdateItem>().build().unwrap(),
        )
        .unwrap();
        for start in (0..n).step_by(128) {
            let objs = db.objects::<UpdateItem>().unwrap();
            let mut tx = cfmd::__private::IntentJournal::new();
            for i in start..(start + 128).min(n) {
                objs.add(
                    &mut tx,
                    UpdateItem {
                        id: Id::new(i as u128 + 1),
                        value: i as i64,
                        other: (i % 29) as i64,
                    },
                )
                .unwrap();
            }
            db.commit(&tx).unwrap();
        }
        let mut commits = Vec::new();
        let mut plans = Vec::new();
        for i in 0..16_u128 {
            let snapshot = db.snapshot().unwrap();
            let begin = Instant::now();
            let plan = snapshot
                .objects::<UpdateItem>()
                .unwrap()
                .where_(|item| item.id().eq(Id::new(1)))
                .update_plan(|mut item| {
                    item.value = 10000 + i as i64;
                    item.other = -(i as i64);
                    item
                })
                .unwrap();
            plans.push(begin.elapsed().as_micros() as u64);
            drop(snapshot);
            let begin = Instant::now();
            db.commit_plan(&plan, TransactionId::new(980000 + i))
                .unwrap();
            commits.push(begin.elapsed().as_micros() as u64);
        }
        commits.sort_unstable();
        plans.sort_unstable();
        let size = fs::metadata(&path).unwrap().len();
        drop(db);
        let begin = Instant::now();
        let db = Database::open(&path).unwrap();
        let open = begin.elapsed().as_micros() as u64;
        let result = db
            .objects::<UpdateItem>()
            .unwrap()
            .get(Id::new(1))
            .unwrap()
            .unwrap();
        assert_eq!(result.value, 10015);
        assert_eq!(result.other, -15);
        assert_eq!(db.objects::<UpdateItem>().unwrap().count().unwrap(), n);
        println!(
            "CONT212_PUBLIC,n={n},commit_us={},p95_us={},plan_us={},reopen_us={open},file_bytes={size}",
            commits[8], commits[15], plans[8]
        );
        drop(db);
        fs::remove_file(path).unwrap();
    }
}
