use cfmd::__private::{IntentJournal, TransactionId};
use cfmd::{CfmdEntity, CfmdSchema, full::Database as Database, EntitySet, Id, OwnedMany, Schema};
use std::time::Instant;

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "bench649.owner")]
struct Owner {
    #[cfmd(id)]
    id: Id<Owner>,
    name: String,
    #[cfmd(orphan = "delete")]
    assets: OwnedMany<Asset>,
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "bench649.asset")]
struct Asset {
    #[cfmd(id)]
    id: Id<Asset>,
    label: String,
}

#[derive(CfmdSchema)]
struct OwnerSchema {
    owners: EntitySet<Owner>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let n = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "64".into())
        .parse::<usize>()?;
    let schema = Schema::builder()
        .object::<Owner>()
        .object::<Asset>()
        .build()?;
    let db = Database::memory_from_schema(schema)?;
    let ctx = db.context::<OwnerSchema>()?;
    for i in 0..n {
        ctx.add(
            |s| &s.owners,
            Owner::cfmd_new(
                Id::new((i + 1) as u128),
                "owner".into(),
                OwnedMany::new([Asset {
                    id: Id::new((i + 10_000) as u128),
                    label: "asset".into(),
                }]),
            ),
        )?;
    }
    ctx.commit()?;

    let snapshot = db.snapshot()?;
    let owner = snapshot
        .objects::<Owner>()?
        .all()?
        .into_iter()
        .find(|owner| owner.id == Id::new(1))
        .ok_or("owner missing")?;
    let mut tx = IntentJournal::new().with_idempotency_key(TransactionId::new(64_900))?;
    let start = Instant::now();
    owner.assets.detach(&mut tx, Id::new(10_000))?;
    db.commit(&tx)?;
    let elapsed = start.elapsed().as_secs_f64() * 1e6;
    drop(snapshot);

    let snapshot = db.snapshot()?;
    let assets = snapshot.objects::<Asset>()?.count()?;
    if assets != n.saturating_sub(1) {
        return Err(format!(
            "orphan deletion mismatch: expected {}, got {assets}",
            n.saturating_sub(1)
        )
        .into());
    }
    println!("owned_orphan_delete,n={n},us={elapsed:.3}");
    Ok(())
}
