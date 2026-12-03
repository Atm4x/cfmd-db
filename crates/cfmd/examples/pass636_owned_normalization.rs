use cfmd::{CfmdEntity, CfmdSchema, full::Database as Database, EntitySet, Id, OwnedMany, Schema};
use std::time::Instant;

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "bench636.owner")]
struct Owner {
    #[cfmd(id)]
    id: Id<Owner>,
    name: String,
    #[cfmd(orphan = "delete")]
    assets: OwnedMany<Asset>,
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "bench636.asset")]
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
    let runs = std::env::args()
        .nth(2)
        .unwrap_or_else(|| "5".into())
        .parse::<usize>()?;
    let mut durations = Vec::new();
    for _ in 0..runs {
        let schema = Schema::builder()
            .object::<Owner>()
            .object::<Asset>()
            .build()?;
        let db = Database::memory_from_schema(schema)?;
        let ctx = db.context::<OwnerSchema>()?;
        let start = Instant::now();
        for i in 0..n {
            ctx.add(
                |s| &s.owners,
                Owner::cfmd_new(
                    Id::new((i + 1) as u128),
                    "name".into(),
                    OwnedMany::new([Asset {
                        id: Id::new((i + 10_000) as u128),
                        label: "asset".into(),
                    }]),
                ),
            )?;
        }
        ctx.commit()?;
        durations.push(start.elapsed().as_secs_f64() * 1e6);
        let snapshot = db.snapshot()?;
        let owners = snapshot.objects::<Owner>()?;
        if owners.count()? != n {
            return Err("invalid owner count".into());
        }
        let assets = snapshot.objects::<Asset>()?;
        if assets.count()? != n {
            return Err("invalid asset count".into());
        }
    }
    durations.sort_by(f64::total_cmp);
    println!(
        "owned_full_transaction,n={n},runs={runs},median_us={:.3}",
        durations[durations.len() / 2]
    );
    Ok(())
}
