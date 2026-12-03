use std::{env, time::Instant};
use kernel_durability::DurableRevisionStore;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file = env::args().nth(1).ok_or("usage: rnd82_durability_head <file>")?;
    let at = Instant::now();
    let (store, _scan) = DurableRevisionStore::open_single_file(&file).map_err(|e| format!("{e:?}"))?;
    println!("DURABILITY_OPEN ms={:.3} head={:?} checkpoint={:?} causal_floor={:?}",
        at.elapsed().as_secs_f64() * 1000.0,
        store.durable_head(), store.checkpoint_revision().id(), store.causal_coverage_root());
    Ok(())
}
