use crate::runtime::DurabilityError;
use crate::single_file::compaction_io::SingleFileCompactionIoStep;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum StoreFaultPoint {
    AfterCheckpointSync,
    AfterWalSync,
    AfterMetadataSync,
    AfterPrerequisiteDirectorySync,
    AfterPendingManifestSync,
    AfterManifestRename,
    AfterManifestDirectorySync,
    BeforeCompactionRemove,
    AfterCompactionRemove,
    AfterCompactionDirectorySync,
    SingleFileCompaction(SingleFileCompactionIoStep),
    SingleFileCheckpoint(crate::single_file::SingleFileCheckpointFaultPoint),
}

pub(super) trait StoreFaultHook {
    fn hit(&mut self, point: StoreFaultPoint) -> Result<(), DurabilityError>;
}

pub(super) struct NoStoreFault;

impl StoreFaultHook for NoStoreFault {
    fn hit(&mut self, _point: StoreFaultPoint) -> Result<(), DurabilityError> {
        Ok(())
    }
}

#[derive(Debug, Default)]
pub(super) struct PublicationAttempt {
    manifest_authority_may_have_changed: bool,
}

impl PublicationAttempt {
    pub(super) fn mark_manifest_rename_attempted(&mut self) {
        self.manifest_authority_may_have_changed = true;
    }

    pub(super) fn requires_recovery_after_error(&self) -> bool {
        self.manifest_authority_may_have_changed
    }
}

#[cfg(feature = "test-crash697")]
pub(super) struct TestCrashBarrier697<'a> {
    pub target: u8,
    pub marker: &'a std::path::Path,
}

#[cfg(feature = "test-crash697")]
impl StoreFaultHook for TestCrashBarrier697<'_> {
    fn hit(&mut self, point: StoreFaultPoint) -> Result<(), DurabilityError> {
        let index = match point {
            StoreFaultPoint::AfterCheckpointSync => 0,
            StoreFaultPoint::AfterWalSync => 1,
            StoreFaultPoint::AfterMetadataSync => 2,
            StoreFaultPoint::AfterPrerequisiteDirectorySync => 3,
            StoreFaultPoint::AfterPendingManifestSync => 4,
            StoreFaultPoint::AfterManifestRename => 5,
            StoreFaultPoint::AfterManifestDirectorySync => 6,
            StoreFaultPoint::SingleFileCheckpoint(point) => match point {
                crate::single_file::SingleFileCheckpointFaultPoint::AfterWalSealed => 0,
                crate::single_file::SingleFileCheckpointFaultPoint::AfterReplicationAuthority => 1,
                crate::single_file::SingleFileCheckpointFaultPoint::AfterHistoricalSources => 2,
                crate::single_file::SingleFileCheckpointFaultPoint::AfterGenerationWritten => 3,
                crate::single_file::SingleFileCheckpointFaultPoint::AfterGenerationSynced => 4,
                crate::single_file::SingleFileCheckpointFaultPoint::AfterRootWritten => 5,
                crate::single_file::SingleFileCheckpointFaultPoint::AfterRootSynced => 6,
            },
            StoreFaultPoint::BeforeCompactionRemove => 7,
            StoreFaultPoint::AfterCompactionRemove => 8,
            StoreFaultPoint::AfterCompactionDirectorySync => 9,
            StoreFaultPoint::SingleFileCompaction(step) => match step {
                SingleFileCompactionIoStep::SealedRootWrite => 10,
                SingleFileCompactionIoStep::SealedRootSync => 11,
                SingleFileCompactionIoStep::StagingImageSync => 12,
                SingleFileCompactionIoStep::StagingRootWrite => 13,
                SingleFileCompactionIoStep::StagingRootSync => 14,
                SingleFileCompactionIoStep::FrontImageSync => 15,
                SingleFileCompactionIoStep::FinalRootWrite => 16,
                SingleFileCompactionIoStep::FinalRootSync => 17,
                SingleFileCompactionIoStep::TailSync => 18,
                SingleFileCompactionIoStep::JournalReopenRootWrite => 19,
                SingleFileCompactionIoStep::JournalReopenRootSync => 20,
                _ => return Ok(()),
            },
        };
        if index == self.target {
            let pending = self.marker.with_extension("pending697");
            let mut file = std::fs::File::create(&pending).map_err(DurabilityError::Io)?;
            use std::io::Write;
            write!(file, "{index}").map_err(DurabilityError::Io)?;
            file.sync_all().map_err(DurabilityError::Io)?;
            drop(file);
            std::fs::rename(&pending, self.marker).map_err(DurabilityError::Io)?;
            let started = std::time::Instant::now();
            while started.elapsed() < std::time::Duration::from_secs(60) {
                std::thread::park_timeout(std::time::Duration::from_secs(1));
            }
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "test-only checkpoint SIGKILL was not delivered",
            });
        }
        Ok(())
    }
}
