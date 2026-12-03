use cfmd::__private::IntentJournal;
use cfmd::{CfmdEntity, full::Database as Database, Id, Schema};
use std::{
    fs,
    io::{Read, Seek, SeekFrom, Write},
    path::PathBuf,
};

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "fault226.item", authoritative)]
struct Item {
    #[cfmd(id)]
    id: Id<Item>,
    value: i64,
}

fn observe(candidate: &PathBuf) -> String {
    match Database::open(candidate) {
        Ok(database) => {
            let objects = database
                .objects::<Item>()
                .expect("accepted image must have schema");
            let count = objects.count().expect("accepted image must be queryable");
            let value = objects
                .get(Id::new(1))
                .expect("accepted image must have valid identity")
                .map(|object| object.value);
            assert!(
                (count == 0 && value.is_none())
                    || (count == 1 && matches!(value, Some(11) | Some(22))),
                "accepted image is not a certified prefix: count={count}, value={value:?}"
            );
            format!("accepted:{count}:{value:?}")
        }
        Err(error) => format!("rejected:{error:?}"),
    }
}

#[test]
#[ignore]
fn torn_truncated_and_corrupt_completed_single_file_commit() {
    let directory = std::env::temp_dir().join(format!("cfmd-cont226-fault-{}", std::process::id()));
    fs::create_dir(&directory).unwrap();
    let source = directory.join("source.cfmd");
    {
        let database =
            Database::create(&source, Schema::builder().object::<Item>().build().unwrap()).unwrap();
        let objects = database.objects::<Item>().unwrap();
        let mut create = IntentJournal::new();
        objects
            .add(
                &mut create,
                Item {
                    id: Id::new(1),
                    value: 11,
                },
            )
            .unwrap();
        database.commit(&create).unwrap();
        let objects = database.objects::<Item>().unwrap();
        let mut update = IntentJournal::new();
        objects
            .set(&mut update, Id::new(1), ItemFields::value, 22)
            .unwrap();
        database.commit(&update).unwrap();
    }
    assert_eq!(observe(&source), "accepted:1:Some(22)");
    let bytes = fs::metadata(&source).unwrap().len();
    let mut accepted = 0;
    let mut rejected = 0;
    for &tail in &[
        1_u64, 2, 3, 4, 7, 8, 15, 16, 31, 32, 63, 64, 127, 128, 255, 256, 511, 512, 1023, 1024,
        2047, 2048,
    ] {
        if tail >= bytes {
            continue;
        }
        let candidate = directory.join(format!("truncate-{tail}.cfmd"));
        fs::copy(&source, &candidate).unwrap();
        fs::OpenOptions::new()
            .write(true)
            .open(&candidate)
            .unwrap()
            .set_len(bytes - tail)
            .unwrap();
        let verdict = observe(&candidate);
        println!("FAULT226,truncate,{tail},{verdict}");
        if verdict.starts_with("accepted:") {
            accepted += 1;
        } else {
            rejected += 1;
        }
        fs::remove_file(candidate).unwrap();
    }
    for &tail in &[0_u64, 1, 2, 3, 7, 15, 31, 63, 127, 255, 511, 1023, 2047] {
        if tail >= bytes {
            continue;
        }
        let candidate = directory.join(format!("corrupt-{tail}.cfmd"));
        fs::copy(&source, &candidate).unwrap();
        let mut file = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(&candidate)
            .unwrap();
        file.seek(SeekFrom::Start(bytes - 1 - tail)).unwrap();
        let mut byte = [0u8; 1];
        file.read_exact(&mut byte).unwrap();
        file.seek(SeekFrom::Current(-1)).unwrap();
        file.write_all(&[byte[0] ^ 0xa5]).unwrap();
        file.sync_all().unwrap();
        drop(file);
        let verdict = observe(&candidate);
        println!("FAULT226,corrupt,{tail},{verdict}");
        if verdict.starts_with("accepted:") {
            accepted += 1;
        } else {
            rejected += 1;
        }
        fs::remove_file(candidate).unwrap();
    }
    println!("FAULT226,SUMMARY,accepted={accepted},rejected={rejected},image_bytes={bytes}");
    fs::remove_file(source).unwrap();
    fs::remove_dir(directory).unwrap();
}
