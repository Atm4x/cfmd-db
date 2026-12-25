use kernel_auth::{Sha256Digest, sha256};

use super::ReplicationAuthorityJournal;
use crate::replication::ReplicaId;
use crate::replication::codec::KIND_TRANSPORT_COMMIT913;
use crate::replication_transport::ReplicationTransportFrame;
use crate::runtime::DurabilityError;

/// Exact local durable receiver evidence. This is not an independently signed
/// publication receipt and never authorizes recovery or Release on its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TransportSlotReceipt1012 {
    pub(crate) epoch: u64,
    pub(crate) sender: ReplicaId,
    pub(crate) sequence: u64,
    pub(crate) signature_digest: Sha256Digest,
    pub(crate) execution: [u8; 32],
    pub(crate) frame_digest: [u8; 32],
    pub(crate) target: [u8; 32],
    pub(crate) installed: [u8; 32],
    pub(crate) result: [u8; 32],
}

impl TransportSlotReceipt1012 {
    pub(crate) fn encode(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(216);
        bytes.extend_from_slice(&self.epoch.to_le_bytes());
        bytes.extend_from_slice(&self.sender.raw().to_le_bytes());
        bytes.extend_from_slice(&self.sequence.to_le_bytes());
        bytes.extend_from_slice(&self.signature_digest.0);
        for digest in [
            self.execution,
            self.frame_digest,
            self.target,
            self.installed,
            self.result,
        ] {
            bytes.extend_from_slice(&digest);
        }
        bytes
    }

    pub(crate) fn decode(bytes: &[u8]) -> Result<Self, &'static str> {
        if bytes.len() != 216 {
            return Err("transport execution slot length");
        }
        let number =
            |offset: usize| u64::from_le_bytes(bytes[offset..offset + 8].try_into().unwrap());
        let digest = |offset: usize| <[u8; 32]>::try_from(&bytes[offset..offset + 32]).unwrap();
        let receipt = Self {
            epoch: number(0),
            sender: ReplicaId::new(number(8)),
            sequence: number(16),
            signature_digest: Sha256Digest(digest(24)),
            execution: digest(56),
            frame_digest: digest(88),
            target: digest(120),
            installed: digest(152),
            result: digest(184),
        };
        if receipt.epoch == 0
            || receipt.sender.raw() == 0
            || receipt.sequence == 0
            || [
                receipt.signature_digest.0,
                receipt.execution,
                receipt.frame_digest,
                receipt.target,
                receipt.installed,
                receipt.result,
            ]
            .contains(&[0; 32])
        {
            return Err("transport execution slot zero field");
        }
        Ok(receipt)
    }
}

impl ReplicationAuthorityJournal {
    pub(crate) fn transport_slot1012(
        &self,
        execution: [u8; 32],
    ) -> Option<TransportSlotReceipt1012> {
        self.transport_slots1012
            .get(&execution)
            .copied()
            .or_else(|| {
                self.transport_lanes1015
                    .values()
                    .find_map(|lane| lane.slots.get(&execution).copied())
            })
    }

    fn validate_transport_slot1012(
        &self,
        receipt: &TransportSlotReceipt1012,
    ) -> Result<(), DurabilityError> {
        if self.strict_transport1015()
            || self.transport_slots1012.contains_key(&receipt.execution)
            || Self::transport_committed_sequence913(self, receipt.epoch, receipt.sender)
                .is_some_and(|last| receipt.sequence <= last)
            || self
                .current_membership()
                .is_none_or(|m| !m.members.contains(&receipt.sender))
            || self.peer_auth_policy.as_ref().is_none_or(|p| {
                p.trust_epoch != receipt.epoch || !p.peer_keys.contains_key(&receipt.sender)
            })
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "transport execution slot conflicts with durable state",
            });
        }
        TransportSlotReceipt1012::decode(&receipt.encode())
            .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
        Ok(())
    }

    fn insert_transport_slot1012(&mut self, receipt: TransportSlotReceipt1012) {
        self.transport_commits913.insert(
            (receipt.epoch, receipt.sender),
            (receipt.sequence, receipt.signature_digest),
        );
        self.transport_slots1012.insert(receipt.execution, receipt);
    }

    pub(super) fn apply_transport_slot1012(
        &mut self,
        receipt: TransportSlotReceipt1012,
    ) -> Result<(), DurabilityError> {
        self.validate_transport_slot1012(&receipt)?;
        self.insert_transport_slot1012(receipt);
        Ok(())
    }

    pub(crate) fn commit_transport_slot1012(
        &mut self,
        receipt: TransportSlotReceipt1012,
    ) -> Result<(), DurabilityError> {
        self.validate_transport_slot1012(&receipt)?;
        self.append_frame(
            crate::replication::codec::KIND_TRANSPORT_SLOT1012,
            &receipt.encode(),
        )?;
        self.insert_transport_slot1012(receipt);
        Ok(())
    }
}

impl ReplicationAuthorityJournal {
    pub(crate) fn transport_committed_sequence913(
        &self,
        epoch: u64,
        sender: ReplicaId,
    ) -> Option<u64> {
        self.transport_lanes1015
            .get(&(epoch, sender))
            .and_then(|lane| {
                lane.records
                    .last()
                    .map(|effect| effect.record.proposal.sequence())
            })
            .or_else(|| {
                self.transport_commits913
                    .get(&(epoch, sender))
                    .map(|(seq, _)| *seq)
            })
    }

    pub(crate) fn commit_transport_session913(
        &mut self,
        frame: &ReplicationTransportFrame,
        signature: &[u8; 64],
    ) -> Result<(), DurabilityError> {
        let epoch = frame.trust_epoch;
        let sender = frame.sender;
        let sequence = frame.sequence;
        if self.strict_transport1015()
            || self
                .current_membership()
                .is_none_or(|m| !m.members.contains(&sender))
            || self
                .peer_auth_policy
                .as_ref()
                .is_none_or(|p| p.trust_epoch != epoch || p.peer_keys.get(&sender).is_none())
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "transport commit requires current durable membership and peer policy",
            });
        }
        if self
            .transport_committed_sequence913(epoch, sender)
            .is_some_and(|last| sequence <= last)
            || sequence == 0
            || sender.raw() == 0
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "transport commit is not strictly monotone",
            });
        }
        let proof = sha256(signature);
        let mut payload = Vec::with_capacity(56);
        payload.extend_from_slice(&epoch.to_le_bytes());
        payload.extend_from_slice(&sender.raw().to_le_bytes());
        payload.extend_from_slice(&sequence.to_le_bytes());
        payload.extend_from_slice(&proof.0);
        self.append_frame(KIND_TRANSPORT_COMMIT913, &payload)?;
        self.transport_commits913
            .insert((epoch, sender), (sequence, proof));
        Ok(())
    }

    pub(super) fn decode_transport_commit913(
        payload: &[u8],
    ) -> Result<(u64, ReplicaId, u64, Sha256Digest), &'static str> {
        if payload.len() != 56 {
            return Err("transport commit payload length");
        }
        let epoch = u64::from_le_bytes(payload[0..8].try_into().map_err(|_| "epoch")?);
        let sender = ReplicaId::new(u64::from_le_bytes(
            payload[8..16].try_into().map_err(|_| "sender")?,
        ));
        let seq = u64::from_le_bytes(payload[16..24].try_into().map_err(|_| "sequence")?);
        let proof = Sha256Digest(payload[24..56].try_into().map_err(|_| "proof")?);
        if epoch == 0 || sender.raw() == 0 || seq == 0 {
            return Err("transport commit zero field");
        }
        Ok((epoch, sender, seq, proof))
    }

    pub(super) fn apply_transport_commit913(
        &mut self,
        epoch: u64,
        sender: ReplicaId,
        seq: u64,
        proof: Sha256Digest,
    ) -> Result<(), DurabilityError> {
        if self.strict_transport1015()
            || self
                .current_membership()
                .is_none_or(|m| !m.members.contains(&sender))
            || self
                .peer_auth_policy
                .as_ref()
                .is_none_or(|p| p.trust_epoch != epoch || p.peer_keys.get(&sender).is_none())
            || self
                .transport_committed_sequence913(epoch, sender)
                .is_some_and(|last| seq <= last)
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "transport replay violates durable membership or monotonic sequence",
            });
        }
        self.transport_commits913
            .insert((epoch, sender), (seq, proof));
        Ok(())
    }
}
