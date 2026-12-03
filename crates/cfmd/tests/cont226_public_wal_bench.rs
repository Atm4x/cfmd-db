use cfmd::__private::IntentJournal;
use cfmd::{CfmdEntity, full::Database as Database, Id, Schema};
use std::{fs, time::Instant};

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "bench226.item", authoritative)]
struct Item {
    #[cfmd(id)]
    id: Id<Item>,
    value: i64,
}

fn rss_kib() -> u64 {
    let status = fs::read_to_string("/proc/self/status").unwrap();
    status
        .lines()
        .find_map(|line| {
            line.strip_prefix("VmRSS:")
                .and_then(|v| v.split_whitespace().next())
        })
        .unwrap()
        .parse()
        .unwrap()
}

fn percentiles(samples: &[u128]) -> (u128, u128) {
    let mut values = samples.to_vec();
    values.sort_unstable();
    (
        values[values.len() / 2],
        values[(values.len() * 95).div_ceil(100) - 1],
    )
}

#[test]
#[ignore]
fn public_wal_crud_bench() {
    let n: usize = std::env::var("CONT226_N").unwrap().parse().unwrap();
    let h: usize = std::env::var("CONT226_H").unwrap().parse().unwrap();
    let delta: usize = std::env::var("CONT226_DELTA").unwrap().parse().unwrap();
    let count: usize = std::env::var("CONT226_SAMPLES")
        .unwrap_or_else(|_| "25".into())
        .parse()
        .unwrap();
    assert!(delta > 0 && delta <= n && count > 0);
    let path = std::env::temp_dir().join(format!(
        "cfmd-cont226-{}-{n}-{h}-{delta}.cfmd",
        std::process::id()
    ));
    let db = Database::create(&path, Schema::builder().object::<Item>().build().unwrap()).unwrap();
    let rss_empty = rss_kib();
    for start in (1..=n).step_by(128) {
        let objects = db.objects::<Item>().unwrap();
        let mut tx = IntentJournal::new();
        for id in start..=(start + 127).min(n) {
            objects
                .add(
                    &mut tx,
                    Item {
                        id: Id::new(id as u128),
                        value: id as i64,
                    },
                )
                .unwrap();
        }
        db.commit(&tx).unwrap();
    }
    let rss_seeded = rss_kib();
    let mut retained = Vec::new();
    for version in 0..h {
        let objects = db.objects::<Item>().unwrap();
        retained.push(objects.clone());
        let mut tx = IntentJournal::new();
        objects
            .set(
                &mut tx,
                Id::new(1),
                ItemFields::value,
                10_000 + version as i64,
            )
            .unwrap();
        db.commit(&tx).unwrap();
    }
    let rss_retained = rss_kib();
    let mut inserts = Vec::new();
    let mut deletes = Vec::new();
    let mut updates = Vec::new();
    for cycle in 0..count {
        let mut tx = IntentJournal::new();
        let objects = db.objects::<Item>().unwrap();
        for pos in 0..delta {
            objects
                .add(
                    &mut tx,
                    Item {
                        id: Id::new((n + 100 + cycle * delta + pos) as u128),
                        value: 500,
                    },
                )
                .unwrap();
        }
        let clock = Instant::now();
        db.commit(&tx).unwrap();
        inserts.push(clock.elapsed().as_micros());
        let mut tx = IntentJournal::new();
        let objects = db.objects::<Item>().unwrap();
        for pos in 0..delta {
            objects
                .set(
                    &mut tx,
                    Id::new((pos + 2) as u128),
                    ItemFields::value,
                    30_000 + cycle as i64,
                )
                .unwrap();
        }
        let clock = Instant::now();
        db.commit(&tx).unwrap();
        updates.push(clock.elapsed().as_micros());
        let mut tx = IntentJournal::new();
        let objects = db.objects::<Item>().unwrap();
        for pos in 0..delta {
            objects
                .remove(
                    &mut tx,
                    Item {
                        id: Id::new((n + 100 + cycle * delta + pos) as u128),
                        value: 500,
                    },
                )
                .unwrap();
        }
        let clock = Instant::now();
        db.commit(&tx).unwrap();
        deletes.push(clock.elapsed().as_micros());
    }
    assert_eq!(db.objects::<Item>().unwrap().count().unwrap(), n);
    for i in 1..=h {
        assert!(retained[i - 1].get(Id::new(1)).unwrap().is_some());
    }
    let rss_after = rss_kib();
    let file_bytes = fs::metadata(&path).unwrap().len();
    drop(retained);
    drop(db);
    let clock = Instant::now();
    let reopened = Database::open(&path).unwrap();
    assert_eq!(reopened.objects::<Item>().unwrap().count().unwrap(), n);
    assert_eq!(
        reopened
            .objects::<Item>()
            .unwrap()
            .get(Id::new(2))
            .unwrap()
            .unwrap()
            .value,
        30_000 + (count - 1) as i64
    );
    let open_us = clock.elapsed().as_micros();
    drop(reopened);
    fs::remove_file(path).unwrap();
    for (op, samples) in [
        ("insert", inserts),
        ("update", updates),
        ("delete", deletes),
    ] {
        if std::env::var_os("CFMD_RND135_PUBLIC_SAMPLES").is_some() {
            for (cycle, sample_us) in samples.iter().enumerate() {
                println!("CFMD135_SAMPLE,{n},{h},{delta},{op},{cycle},{sample_us}");
            }
        }
        let (p50, p95) = percentiles(&samples);
        println!(
            "CFMD226,{n},{h},{delta},{op},{p50},{p95},{count},{rss_empty},{rss_seeded},{rss_retained},{rss_after},{open_us},{file_bytes}"
        );
    }
}
