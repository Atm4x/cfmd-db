use std::{env,time::Instant};
use kernel_durability::SingleFileContainer;
use kernel_types::RevisionId;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    let path = args.get(1).ok_or("usage: rnd94_frontier_probe file.cfmd checkpoint_rev")?;
    let checkpoint_rev = args.get(2).ok_or("missing checkpoint_rev")?.parse::<u64>()?;
    let t=Instant::now();
    let mut container=SingleFileContainer::open(path).map_err(|e|format!("{e:?}"))?;
    let open_ms=t.elapsed().as_secs_f64()*1000.0;
    let frontier=container.inspect_committed_envelope(RevisionId::new(checkpoint_rev)).map_err(|e|format!("{e:?}"))?;
    println!("ROOT_ENVELOPE root_ms={open_ms:.3} total_ms={:.3} generation={} checkpoint={} head_candidate={} commits={} frames={} scanned_bytes={} clean={}",
        t.elapsed().as_secs_f64()*1000.0, frontier.generation, frontier.checkpoint_revision.raw(),frontier.committed_head_candidate.raw(),frontier.committed_count,frontier.frame_count,frontier.scanned_wal_bytes,frontier.clean);
    Ok(())
}
