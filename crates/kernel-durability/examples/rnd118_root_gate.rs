use kernel_durability::{SingleFileContainer, SingleFileSectionKind};
use kernel_types::RevisionId;
use std::env;
use std::fs;
use std::time::Instant;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = env::args().collect::<Vec<_>>();
    if args.len() < 3 {
        return Err(
            "usage: rnd118_root_gate <path> <checkpoint-revision> [require-candidate]".into(),
        );
    }
    let base = RevisionId::new(args[2].parse()?);
    let started = Instant::now();
    let mut container = SingleFileContainer::open(&args[1]).map_err(|err| format!("{err:?}"))?;
    let container_ms = started.elapsed().as_secs_f64() * 1000.0;
    let view = container
        .generation_view()
        .map_err(|err| format!("{err:?}"))?;
    let has_root_section = view
        .sections
        .iter()
        .any(|item| item.kind == SingleFileSectionKind::CommittedHead);
    let candidate = container
        .read_current_committed_head_candidate()
        .map_err(|err| format!("{err:?}"))?;
    let head = container
        .read_committed_head()
        .map_err(|err| format!("{err:?}"))?;
    let envelope = container
        .inspect_committed_envelope(base)
        .map_err(|err| format!("{err:?}"))?;
    println!(
        "ROOT_GATE,container_ms={:.6},total_ms={:.6},bytes={},generation={},checkpoint={},wal_head={},commits={},wal_frames={},wal_bytes={},clean={},has_root_section={},has_stored_head={},has_current_candidate={}",
        container_ms,
        started.elapsed().as_secs_f64() * 1000.0,
        fs::metadata(&args[1])?.len(),
        view.generation,
        base.raw(),
        envelope.committed_head_candidate.raw(),
        envelope.committed_count,
        envelope.frame_count,
        envelope.scanned_wal_bytes,
        envelope.clean,
        has_root_section,
        head.is_some(),
        candidate.is_some()
    );
    if args.get(3).is_some_and(|arg| arg == "require-candidate") && candidate.is_none() {
        return Err(
            "RED: durable WAL head exists but current committed-root candidate is not published"
                .into(),
        );
    }
    Ok(())
}
