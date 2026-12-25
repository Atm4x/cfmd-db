//! Operation-local accounting of the existing publication IO API boundaries.
//! These are successful Write/sync/link calls, not physical block-device IO.
use std::cell::Cell;
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;
use std::time::Instant;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ReplayCutPublicationIoH0009 {
    pub write_calls: u64,
    pub write_successes: u64,
    pub write_requested_bytes: u64,
    pub write_completed_bytes: u64,
    pub sync_all_calls: u64,
    pub sync_all_successes: u64,
    pub sync_all_elapsed_ns: u64,
    pub sync_data_calls: u64,
    pub sync_data_successes: u64,
    pub sync_data_elapsed_ns: u64,
    pub set_len_calls1290: u64,
    pub set_len_successes1290: u64,
    pub metadata_pages_written: u64,
    pub metadata_pages_linked: u64,
    pub metadata_bytes_linked: u64,
    pub metadata_page_hash_bytes: u64,
    pub checkpoint_chunks_written: u64,
    pub manifest_hash_read_calls: u64,
    pub manifest_hash_read_bytes: u64,
    pub single_file_generation_bytes: u64,
    pub single_file_stored_section_bytes: u64,
    pub staged_file_validations_h0012: u64,
    pub staged_table_validation_bytes_h0012: u64,
    pub staged_section_validations_h0012: u64,
    pub physical_digest_passes1167: u64,
    pub causal_validation_passes1167: u64,
    pub replay_image_commitment_passes1167: u64,
    pub replay_image_payload_bytes1167: u64,
    pub verified_payload_checks1167: u64,
}

thread_local! { static ACTIVE: Cell<Option<ReplayCutPublicationIoH0009>> = const { Cell::new(None) }; }
fn update(f: impl FnOnce(&mut ReplayCutPublicationIoH0009)) {
    ACTIVE.with(|cell| {
        if let Some(mut work) = cell.get() {
            f(&mut work);
            cell.set(Some(work));
        }
    });
}
fn active() -> bool {
    ACTIVE.with(|cell| cell.get().is_some())
}

pub(crate) struct PublicationIoScopeH0009 {
    previous: Option<ReplayCutPublicationIoH0009>,
    finished: bool,
    _thread: std::marker::PhantomData<std::rc::Rc<()>>,
}
impl PublicationIoScopeH0009 {
    pub(crate) fn start() -> Self {
        let previous = ACTIVE.with(|cell| cell.replace(Some(Default::default())));
        Self {
            previous,
            finished: false,
            _thread: std::marker::PhantomData,
        }
    }
    pub(crate) fn finish(mut self) -> ReplayCutPublicationIoH0009 {
        self.finished = true;
        ACTIVE.with(|cell| {
            cell.replace(self.previous)
                .expect("active publication IO scope")
        })
    }
}
impl Drop for PublicationIoScopeH0009 {
    fn drop(&mut self) {
        if !self.finished {
            ACTIVE.with(|cell| cell.set(self.previous));
        }
    }
}

pub(crate) fn write_all(file: &mut impl Write, bytes: &[u8]) -> io::Result<()> {
    update(|w| {
        w.write_calls += 1;
        w.write_requested_bytes += bytes.len() as u64;
    });
    let result = file.write_all(bytes);
    if result.is_ok() {
        update(|w| {
            w.write_successes += 1;
            w.write_completed_bytes += bytes.len() as u64;
        });
    }
    result
}
pub(crate) fn sync_all(file: &File) -> io::Result<()> {
    if !active() {
        return file.sync_all();
    }
    let start = Instant::now();
    update(|w| w.sync_all_calls += 1);
    let result = file.sync_all();
    update(|w| {
        w.sync_all_elapsed_ns = w
            .sync_all_elapsed_ns
            .saturating_add(start.elapsed().as_nanos().min(u64::MAX as u128) as u64);
        if result.is_ok() {
            w.sync_all_successes += 1;
        }
    });
    result
}
pub(crate) fn sync_data(file: &File) -> io::Result<()> {
    if !active() {
        return file.sync_data();
    }
    let start = Instant::now();
    update(|w| w.sync_data_calls += 1);
    let result = file.sync_data();
    update(|w| {
        w.sync_data_elapsed_ns = w
            .sync_data_elapsed_ns
            .saturating_add(start.elapsed().as_nanos().min(u64::MAX as u128) as u64);
        if result.is_ok() {
            w.sync_data_successes += 1;
        }
    });
    result
}
pub(crate) fn set_len1290(file: &File, len: u64) -> io::Result<()> {
    update(|w| w.set_len_calls1290 += 1);
    let result = file.set_len(len);
    if result.is_ok() {
        update(|w| w.set_len_successes1290 += 1);
    }
    result
}
pub(super) fn metadata_link(source: &Path, target: &Path, bytes: u32) -> io::Result<()> {
    std::fs::hard_link(source, target)?;
    update(|w| {
        w.metadata_pages_linked += 1;
        w.metadata_bytes_linked += u64::from(bytes);
    });
    Ok(())
}
pub(super) fn metadata_page_written() {
    update(|w| w.metadata_pages_written += 1);
}
pub(super) fn metadata_page_hash(bytes: usize) {
    update(|w| w.metadata_page_hash_bytes += bytes as u64);
}
pub(super) fn checkpoint_chunk_written() {
    update(|w| w.checkpoint_chunks_written += 1);
}
pub(super) fn manifest_hash_read(file: &mut impl Read, buf: &mut [u8]) -> io::Result<usize> {
    let result = file.read(buf);
    update(|w| {
        w.manifest_hash_read_calls += 1;
        if let Ok(n) = result {
            w.manifest_hash_read_bytes += n as u64;
        }
    });
    result
}
pub(crate) fn single_file_generation_written(bytes: u64, section_bytes: u64) {
    update(|w| {
        w.single_file_generation_bytes += bytes;
        w.single_file_stored_section_bytes += section_bytes;
    });
}

pub(super) fn staged_file_validated_h0012() {
    update(|w| w.staged_file_validations_h0012 += 1);
}
pub(crate) fn staged_table_validated_h0012(bytes: u64, sections: u64) {
    update(|w| {
        w.staged_table_validation_bytes_h0012 += bytes;
        w.staged_section_validations_h0012 += sections;
    });
}

pub(crate) fn physical_digest1167() {
    update(|w| w.physical_digest_passes1167 += 1);
}
pub(crate) fn causal_validation1167() {
    update(|w| w.causal_validation_passes1167 += 1);
}
pub(super) fn replay_image_commitment1167() {
    update(|w| w.replay_image_commitment_passes1167 += 1);
}
pub(super) fn replay_image_payload1167(bytes: usize) {
    update(|w| w.replay_image_payload_bytes1167 += bytes as u64);
}
pub(super) fn verified_payload_check1167() {
    update(|w| w.verified_payload_checks1167 += 1);
}
