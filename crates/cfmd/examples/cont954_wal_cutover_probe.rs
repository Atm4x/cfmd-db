use cfmd::dynamic::{
    EquivalenceId, PrimitiveEquivalence, Query, RelationId, RelationSchema, Type, Value,
};
use cfmd::{Database, ExactRelationMutation, Schema, Storage, TransactionId};

fn exercise(checkpoint: bool) -> Result<(), Box<dyn std::error::Error>> {
    let name = if checkpoint {
        "checkpoint"
    } else {
        "uncheckpointed"
    };
    let path = std::env::temp_dir().join(format!(
        "cfmd-cont954-directory-cutover-{}-{name}",
        std::process::id(),
    ));
    let _ = std::fs::remove_dir_all(&path);
    let relation = RelationId::new(954_001);
    let eq = EquivalenceId::new(954_002);
    let schema = Schema::builder()
        .revisions(1, 1)
        .equivalence(eq, PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag(relation, [Type::i64()], [eq]))
        .build()?;
    let db = Database::builder(&path)
        .storage(Storage::Directory)
        .schema(schema)
        .create()?;
    let epoch = db.source_epoch466()?;
    db.commit_exact_source_native466(
        TransactionId::new(954_003),
        &epoch,
        &[ExactRelationMutation {
            relation,
            inserted: vec![vec![Value::I64(42)]],
            removed: vec![],
        }],
    )?;
    if checkpoint {
        db.checkpoint_source_native466()?;
    }
    drop(db);
    let mut wal_files = std::fs::read_dir(&path)?
        .map(|entry| entry.map(|value| value.path()))
        .collect::<std::io::Result<Vec<_>>>()?;
    wal_files.retain(|value| {
        value
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with("wal-") && name.ends_with(".cfmw"))
    });
    wal_files.sort();
    let wal = wal_files
        .pop()
        .ok_or("native Directory has no original WAL generation to test")?;
    let hidden_wal = wal.with_extension("cfmw.hidden");
    std::fs::rename(&wal, &hidden_wal)?;
    let reopened = Database::builder(&path).storage(Storage::Directory).open();
    match reopened {
        Ok(db) => {
            let data = db.snapshot()?.execute(&Query::scan(relation))?;
            println!(
                "case={name} original_wal_removed=true reopened=true rows={:?}",
                data.rows()
            );
            if data.rows() != &[vec![Value::I64(42)]] {
                return Err("successful cold open silently lost a committed WAL effect".into());
            }
        }
        Err(error) => {
            println!("case={name} original_wal_removed=true reopened=false error={error:?}")
        }
    }
    std::fs::rename(&hidden_wal, &wal)?;
    let restored = Database::builder(&path)
        .storage(Storage::Directory)
        .open()?;
    let result = restored.snapshot()?.execute(&Query::scan(relation))?;
    assert_eq!(result.rows(), &[vec![Value::I64(42)]]);
    drop(restored);
    std::fs::remove_dir_all(path)?;
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    exercise(false)?;
    exercise(true)?;
    Ok(())
}
