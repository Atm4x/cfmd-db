use kernel_durability::{SingleFileCommittedHead, SingleFileContainer, SingleFileSectionInput};
use kernel_types::RevisionId;
use std::env;
use std::fs;
use std::time::Instant;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        return Err("usage: rnd96_single_file_head <create MB | open> <path>".into());
    }
    let path = &args[2];
    if args[1] == "create" {
        let megabytes: usize = args.get(3).ok_or("missing MB")?.parse()?;
        let mut image = vec![0_u8; megabytes * 1024 * 1024];
        for (i, byte) in image.iter_mut().enumerate().step_by(4096) {
            *byte = ((i / 4096) % 251) as u8;
        }
        let head = SingleFileCommittedHead {
            checkpoint_revision: RevisionId::new(1),
            head_revision: RevisionId::new(1),
            causal_floor: RevisionId::new(1),
            next_wal_lsn: 1,
            schema_root_digest: [1; 32],
            physical_root_digest: [2; 32],
            history_root_digest: [3; 32],
            receipt_root_digest: [4; 32],
        };
        let bytes = head.encode().map_err(|e| format!("{e:?}"))?;
        let _ = fs::remove_file(path);
        let sections = [
            SingleFileSectionInput::physical_realization(&image),
            SingleFileSectionInput::committed_head(&bytes),
        ];
        let start = Instant::now();
        let container =
            SingleFileContainer::create(path, &sections).map_err(|e| format!("{e:?}"))?;
        println!(
            "CREATE_MB {} ms={:.3} generation={} file_bytes={}",
            megabytes,
            start.elapsed().as_secs_f64() * 1e3,
            container.generation(),
            fs::metadata(path)?.len()
        );
    } else if args[1] == "open" {
        let start = Instant::now();
        let mut container = SingleFileContainer::open(path).map_err(|e| format!("{e:?}"))?;
        let open_ms = start.elapsed().as_secs_f64() * 1e3;
        let head = container
            .read_current_committed_head_candidate()
            .map_err(|e| format!("{e:?}"))?
            .ok_or("no current committed head")?;
        println!(
            "OPEN ms={open_ms:.3} with_head_ms={:.3} head_revision={} file_bytes={}",
            start.elapsed().as_secs_f64() * 1e3,
            head.head_revision.raw(),
            fs::metadata(path)?.len()
        );
    } else {
        return Err("unknown operation".into());
    }
    Ok(())
}
