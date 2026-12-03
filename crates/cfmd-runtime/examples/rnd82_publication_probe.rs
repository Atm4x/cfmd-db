//! Publication-only probe. This deliberately does NOT constitute database recovery:
//! WAL, schema, checkpoint state, read indexes and semantic effects are not reconstructed.
use std::{env, time::Instant};
use kernel_durability::SingleFileContainer;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file = env::args().nth(1).ok_or("usage: rnd82_publication_probe <single-file.cfmd>")?;
    let begin = Instant::now();
    let mut container = SingleFileContainer::open(&file).map_err(|e| format!("{e:?}"))?;
    let root_ms = begin.elapsed().as_secs_f64() * 1000.0;
    let view = container.generation_view().map_err(|e| format!("{e:?}"))?;
    println!("PUBLICATION_ONLY ms={:.3} root_ms={:.3} generation={} sequence={} sections={} journal_offset={} journal_end={:?}",
        begin.elapsed().as_secs_f64() * 1000.0, root_ms, view.generation, view.sequence,
        view.sections.len(), view.journal_offset, view.journal_end);
    Ok(())
}
