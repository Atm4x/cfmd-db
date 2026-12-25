use super::ReplicationAuthorityJournal;
use crate::{DurabilityError, ReceiverWitnessEnrollment980};

fn reject() -> DurabilityError {
    DurabilityError::Protocol {
        offset: 0,
        reason: "witness set is immutable after receiver enrollment",
    }
}

impl ReplicationAuthorityJournal {
    pub(crate) fn enrolled_receiver_witnesses980(&self) -> Option<&ReceiverWitnessEnrollment980> {
        self.receiver_witness_enrollment980.as_ref()
    }

    pub(crate) fn apply_receiver_witness_enrollment980(
        &mut self,
        enrollment: ReceiverWitnessEnrollment980,
    ) -> Result<(), DurabilityError> {
        if self
            .peer_auth_policy
            .as_ref()
            .is_none_or(|p| p.cluster != enrollment.cluster)
            || self.current_membership().is_none()
            || self.external_receiver_enrollment976.is_some()
            || self
                .receiver_witness_enrollment980
                .as_ref()
                .is_some_and(|v| v != &enrollment)
        {
            return Err(reject());
        }
        self.receiver_witness_enrollment980 = Some(enrollment);
        Ok(())
    }

    pub(crate) fn record_receiver_witness_enrollment980(
        &mut self,
        enrollment: ReceiverWitnessEnrollment980,
    ) -> Result<bool, DurabilityError> {
        if self.receiver_witness_enrollment980.as_ref() == Some(&enrollment) {
            return Ok(false);
        }
        if self.poisoned
            || self
                .peer_auth_policy
                .as_ref()
                .is_none_or(|p| p.cluster != enrollment.cluster)
            || self.current_membership().is_none()
            || self.receiver_witness_enrollment980.is_some()
            || self.external_receiver_enrollment976.is_some()
        {
            return Err(reject());
        }
        self.append_frame(
            crate::replication::codec::KIND_RECEIVER_WITNESS_ENROLLMENT980,
            &enrollment.encode(),
        )?;
        self.receiver_witness_enrollment980 = Some(enrollment);
        Ok(true)
    }
}
