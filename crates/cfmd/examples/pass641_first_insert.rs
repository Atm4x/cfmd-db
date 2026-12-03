use cfmd::{CfmdEntity, CfmdSchema, full::Database as Database, EntitySet, Id, OwnedMany, Schema};
use std::time::Instant;

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "bench637.seed")]
struct Seed {
    #[cfmd(id)]
    id: Id<Seed>,
    #[cfmd(orphan = "delete")]
    assets: OwnedMany<Asset>,
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "bench637.asset")]
struct Asset {
    #[cfmd(id)]
    id: Id<Asset>,
    label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "bench637.hot")]
struct Hot {
    #[cfmd(id)]
    id: Id<Hot>,
    value: String,
}

#[derive(CfmdSchema)]
struct SeedSchema {
    seeds: EntitySet<Seed>,
}

#[derive(CfmdSchema)]
struct HotSchema {
    hots: EntitySet<Hot>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let preseed = std::env::args()
        .nth(1)
        .is_some_and(|value| value == "preseed");
    let schema = Schema::builder()
        .object::<Seed>()
        .object::<Asset>()
        .object::<Hot>()
        .build()?;
    let db = Database::memory_from_schema(schema)?;
    if preseed {
        let seed = db.context::<SeedSchema>()?;
        seed.add(
            |s| &s.seeds,
            Seed::cfmd_new(Id::new(1), OwnedMany::new(Vec::<Asset>::new())),
        )?;
        seed.commit()?;
    }
    let ctx = db.context::<HotSchema>()?;
    let start = Instant::now();
    ctx.add(
        |s| &s.hots,
        Hot {
            id: Id::new(1_000_000),
            value: "hot".into(),
        },
    )?;
    let stage_us = start.elapsed().as_secs_f64() * 1e6;
    let committed = Instant::now();
    ctx.commit()?;
    let commit_us = committed.elapsed().as_secs_f64() * 1e6;
    let us = start.elapsed().as_secs_f64() * 1e6;
    if db.snapshot()?.objects::<Hot>()?.count()? != 1 {
        return Err("Hot cardinality mismatch".into());
    }
    println!(
        "first_insert,preseed={preseed},us={us:.3},stage_us={stage_us:.3},commit_us={commit_us:.3}"
    );
    Ok(())
}
