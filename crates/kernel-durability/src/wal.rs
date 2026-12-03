#[cfg(any(test, feature = "legacy-testkit"))]
mod recovery;
mod runtime;
#[cfg(any(test, feature = "legacy-testkit"))]
mod simulated;

#[cfg(any(test, feature = "legacy-testkit"))]
pub use recovery::scan_wal;
#[cfg(any(test, feature = "legacy-testkit"))]
pub(crate) use recovery::{WalRegionScanSpec, scan_wal_stream_seeded, scan_wal_envelope_frontier};
#[cfg(any(test, feature = "legacy-testkit"))]
pub(crate) use recovery::certify_original_raw_suffix809;
pub(crate) use runtime::RuntimeRevisionWal;
#[cfg(any(test, feature = "legacy-testkit"))]
pub use simulated::SimulatedRevisionWal;

#[cfg(any(test, feature = "legacy-testkit"))]
pub(crate) const WAL_FRESHNESS_PREFIX_DOMAIN: &[u8] = b"CFMD-WAL-FRESHNESS-PREFIX-v1\0";
#[cfg(any(test, feature = "legacy-testkit"))]
pub(crate) fn wal_aad_context(
    kind: crate::wal_frame::RecordKind,
    lsn: u64,
    revision: kernel_types::RevisionId,
) -> [u8; 17] {
    let mut context = [0_u8; 17];
    context[0] = kind as u8;
    context[1..9].copy_from_slice(&lsn.to_le_bytes());
    context[9..17].copy_from_slice(&revision.raw().to_le_bytes());
    context
}
