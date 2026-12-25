use super::ReplicationAuthorityJournal;
use crate::runtime::DurabilityError;
use crate::source_external_fence974::{ReceiverExternalEnrollment976, encode_enrollment976};

fn invalid() -> DurabilityError {
    DurabilityError::Protocol {
        offset: 0,
        reason: "receiver external authority must match the original policy and immutable enrollment",
    }
}

impl ReplicationAuthorityJournal {
    pub(crate) fn enrolled_receiver_external976(&self) -> Option<ReceiverExternalEnrollment976> {
        self.external_receiver_enrollment976
    }

    pub(crate) fn apply_external_receiver_enrollment976(
        &mut self,
        enrollment: ReceiverExternalEnrollment976,
    ) -> Result<(), DurabilityError> {
        if self
            .peer_auth_policy
            .as_ref()
            .is_none_or(|policy| policy.cluster != enrollment.cluster)
            || self.current_membership().is_none()
            || self.receiver_witness_enrollment980.is_some()
            || self
                .external_receiver_enrollment976
                .is_some_and(|prior| prior != enrollment)
        {
            return Err(invalid());
        }
        self.external_receiver_enrollment976 = Some(enrollment);
        Ok(())
    }

    pub(crate) fn record_external_receiver_enrollment976(
        &mut self,
        enrollment: ReceiverExternalEnrollment976,
    ) -> Result<bool, DurabilityError> {
        if self.external_receiver_enrollment976 == Some(enrollment) {
            return Ok(false);
        }
        if self
            .peer_auth_policy
            .as_ref()
            .is_none_or(|policy| policy.cluster != enrollment.cluster)
            || self.current_membership().is_none()
            || self.external_receiver_enrollment976.is_some()
            || self.receiver_witness_enrollment980.is_some()
        {
            return Err(invalid());
        }
        self.append_frame(
            crate::replication::codec::KIND_RECEIVER_EXTERNAL_ENROLLMENT976,
            &encode_enrollment976(enrollment),
        )?;
        self.external_receiver_enrollment976 = Some(enrollment);
        Ok(true)
    }
}
