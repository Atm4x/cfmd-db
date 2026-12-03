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
    let cold_count: usize = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "1024".into())
        .parse()?;
    let stages: usize = std::env::args()
        .nth(2)
        .unwrap_or_else(|| "32".into())
        .parse()?;
    let schema = Schema::builder()
        .object::<Seed>()
        .object::<Asset>()
        .object::<Hot>()
        .build()?;
    let db = Database::memory_from_schema(schema)?;
    let seed_ctx = db.context::<SeedSchema>()?;
    let assets = (0..cold_count).map(|i| Asset {
        id: Id::new((i + 10_000) as u128),
        label: "asset".into(),
    });
    seed_ctx.add(
        |s| &s.seeds,
        Seed::cfmd_new(Id::new(1), OwnedMany::new(assets)),
    )?;
    seed_ctx.commit()?;
    let ctx = db.context::<HotSchema>()?;
    let start = Instant::now();
    for i in 0..stages {
        ctx.add(
            |s| &s.hots,
            Hot {
                id: Id::new((i + 1_000_000) as u128),
                value: "hot".into(),
            },
        )?;
    }
    let stage_us = start.elapsed().as_secs_f64() * 1e6;
    let commit_start = Instant::now();
    ctx.commit()?;
    let commit_us = commit_start.elapsed().as_secs_f64() * 1e6;
    let us = start.elapsed().as_secs_f64() * 1e6;
    let snapshot = db.snapshot()?;
    if snapshot.objects::<Asset>()?.count()? != cold_count
        || snapshot.objects::<Hot>()?.count()? != stages
    {
        return Err("unexpected object cardinality".into());
    }
    println!(
        "cold_relation_full,cold={cold_count},stages={stages},us={us:.3},stage_us={stage_us:.3},commit_us={commit_us:.3}"
    );
    Ok(())
}
