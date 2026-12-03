use cfmd::__private::{IntentJournal, TransactionId};
use cfmd::{CfmdEntity, CfmdSchema, full::Database as Database, EntitySet, Id, OwnedMany, Schema};
use std::time::Instant;

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "bench651.owner")]
struct Owner {
    #[cfmd(id)]
    id: Id<Owner>,
    name: String,
    #[cfmd(orphan = "delete")]
    assets: OwnedMany<Asset>,
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "bench651.asset")]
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
    let cold = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "0".into())
        .parse::<usize>()?;
    let samples = std::env::args()
        .nth(2)
        .unwrap_or_else(|| "101".into())
        .parse::<usize>()?;
    let total = cold.checked_add(samples).ok_or("fixture size overflow")?;
    let schema = Schema::builder()
        .object::<Owner>()
        .object::<Asset>()
        .build()?;
    let db = Database::memory_from_schema(schema)?;
    let ctx = db.context::<OwnerSchema>()?;
    for i in 0..total {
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
    for i in 0..samples {
        let snapshot = db.snapshot()?;
        let owner = snapshot
            .objects::<Owner>()?
            .get(Id::new((i + 1) as u128))?
            .ok_or("owner missing")?;
        let mut tx =
            IntentJournal::new().with_idempotency_key(TransactionId::new(65_100 + i as u128))?;
        let start = Instant::now();
        owner
            .assets
            .detach(&mut tx, Id::new((i + 10_000) as u128))?;
        db.commit(&tx)?;
        let elapsed = start.elapsed().as_secs_f64() * 1e6;
        drop(snapshot);
        println!("cfmd_owned_orphan_delete,cold={cold},sample={i},us={elapsed:.3}");
    }
    let snapshot = db.snapshot()?;
    let assets = snapshot.objects::<Asset>()?.count()?;
    if assets != cold {
        return Err(format!("orphan deletion mismatch: expected {cold}, got {assets}").into());
    }
    Ok(())
}
