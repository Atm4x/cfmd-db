use std::collections::BTreeMap;

use super::{ReplicationAuthorityJournal, TransportSlotReceipt1012};
use crate::replication::ReplicaId;
use crate::wsfr_generation999::TargetIntent1013;
use crate::{
    DurabilityError, TransportLanePins1014, TransportSequencePhase1014, TransportSequenceRecord1014,
};

fn invalid(reason: &'static str) -> DurabilityError {
    DurabilityError::Protocol { offset: 0, reason }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct TransportLaneCheckpoint1015 {
    pub(super) pins: TransportLanePins1014,
    pub(super) genesis: Vec<u8>,
    pub(super) records: Vec<LocalTransportEffect1015>,
    pub(super) slots: BTreeMap<[u8; 32], TransportSlotReceipt1012>,
}
impl TransportLaneCheckpoint1015 {
    pub(super) fn decode_genesis(payload: &[u8]) -> Result<Self, DurabilityError> {
        use crate::transport_sequence1014::{QUERY_LEN, REPLY_LEN};
        let n = 4 + TransportLanePins1014::ENCODED_LEN1015;
        if payload.len() != n + QUERY_LEN + REPLY_LEN || &payload[..4] != b"TLP9" {
            return Err(invalid("strict lane genesis proof shape"));
        }
        let pins = TransportLanePins1014::decode_pins1015(&payload[4..n])?;
        let query = crate::TransportSequenceQuery1014::decode(&payload[n..n + QUERY_LEN], &pins)?;
        query.verify_receiver1015(&pins)?;
        let reply =
            crate::TransportSequenceReply1014::decode(&payload[n + QUERY_LEN..], &query, &pins)?;
        if query.sequence() != 1
            || query.checkpoint() != (0, [0; 32])
            || reply.highwater != 0
            || reply.committed_head != [0; 32]
            || !reply.quiescent1015()
            || reply.record.is_some()
        {
            return Err(invalid("strict lane genesis is not empty"));
        }
        Ok(Self {
            pins,
            genesis: payload.to_vec(),
            records: Vec::new(),
            slots: BTreeMap::new(),
        })
    }
    pub(super) fn append(&mut self, effect: LocalTransportEffect1015) {
        if let Some(slot) = effect.slot(&self.pins) {
            self.slots.insert(slot.execution, slot);
        }
        self.records.push(effect);
    }
    fn validate(&self, effect: &LocalTransportEffect1015) -> Result<(), DurabilityError> {
        let record = &effect.record;
        let previous = self.records.last().map(|e| &e.record);
        let (sequence, head, index) = previous.map_or((0, [0; 32], 0), |r| {
            (r.proposal.sequence(), r.head(), r.index())
        });
        if record.proposal.sequence() <= sequence || record.proposal.previous() != head {
            return Err(invalid("anchored transport is not the exact next commit"));
        }
        match &effect.target {
            None if record.phase == TransportSequencePhase1014::Ordinary
                && (record.proposal.is_peer_evidence1017() == effect.peer_frame1018.is_some())
                && record.previous_event() == head
                && index.checked_add(1) == Some(record.index()) =>
            {
                Ok(())
            }
            Some((prepared, intent))
                if (effect.peer_frame1018.is_some() == effect.target_evidence1020.is_some())
                    && record.phase == TransportSequencePhase1014::TargetCommitted
                    && prepared.phase == TransportSequencePhase1014::Prepared
                    && prepared.proposal == record.proposal
                    && prepared.previous_event() == head
                    && index.checked_add(1) == Some(prepared.index())
                    && prepared.index().checked_add(1) == Some(record.index())
                    && record.previous_event() == prepared.head()
                    && ![intent.destination, intent.staging, intent.source].contains(&[0; 32])
                    && intent.commitment(record.proposal.execution())
                        == record.proposal.intent() =>
            {
                Ok(())
            }
            _ => Err(invalid(
                "anchored transport event/target reservation mismatch",
            )),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct LocalTransportEffect1015 {
    pub(super) record: TransportSequenceRecord1014,
    pub(super) target: Option<(TransportSequenceRecord1014, TargetIntent1013)>,
    pub(super) peer_frame1018: Option<Vec<u8>>,
    pub(super) target_evidence1020: Option<Vec<u8>>,
    pub(super) historical_evidence1025: Option<Vec<u8>>,
}
impl LocalTransportEffect1015 {
    pub(super) fn peer1018(record: TransportSequenceRecord1014, frame: Vec<u8>) -> Self {
        Self {
            record,
            target: None,
            peer_frame1018: Some(frame),
            target_evidence1020: None,
            historical_evidence1025: None,
        }
    }

    pub(super) fn historical1025(
        record: TransportSequenceRecord1014,
        frame: Vec<u8>,
        evidence: Vec<u8>,
    ) -> Self {
        Self {
            record,
            target: None,
            peer_frame1018: Some(frame),
            target_evidence1020: None,
            historical_evidence1025: Some(evidence),
        }
    }

    pub(super) fn target1020(
        record: TransportSequenceRecord1014,
        prepared: TransportSequenceRecord1014,
        intent: TargetIntent1013,
        frame: Vec<u8>,
        evidence: Vec<u8>,
    ) -> Self {
        Self {
            record,
            target: Some((prepared, intent)),
            peer_frame1018: Some(frame),
            target_evidence1020: Some(evidence),
            historical_evidence1025: None,
        }
    }

    pub(super) fn slot(&self, pins: &TransportLanePins1014) -> Option<TransportSlotReceipt1012> {
        let (_, intent) = self.target.as_ref()?;
        let observation = self.record.observation.as_ref()?;
        Some(TransportSlotReceipt1012 {
            epoch: pins.epoch,
            sender: ReplicaId::new(pins.sender),
            sequence: self.record.proposal.sequence(),
            signature_digest: self.record.proposal.signature_digest1015(),
            execution: self.record.proposal.execution(),
            frame_digest: self.record.proposal.frame_digest(),
            target: intent.destination,
            installed: observation.installed(),
            result: observation.result(),
        })
    }
}

pub(super) fn encode_commit1015(
    pins: &TransportLanePins1014,
    effect: &LocalTransportEffect1015,
) -> Vec<u8> {
    let mut b = b"TLC9".to_vec();
    b.extend_from_slice(&pins.epoch.to_le_bytes());
    b.extend_from_slice(&pins.sender.to_le_bytes());
    b.push(if effect.historical_evidence1025.is_some() {
        4
    } else if effect.target_evidence1020.is_some() {
        3
    } else if effect.peer_frame1018.is_some() {
        2
    } else {
        u8::from(effect.target.is_some())
    });
    b.extend_from_slice(effect.record.encode());
    if let Some((prepared, intent)) = &effect.target {
        b.extend_from_slice(prepared.encode());
        for digest in [intent.destination, intent.staging, intent.source] {
            b.extend_from_slice(&digest);
        }
    }
    if let Some(frame) = &effect.peer_frame1018 {
        if let Some(evidence) = effect
            .target_evidence1020
            .as_ref()
            .or(effect.historical_evidence1025.as_ref())
        {
            crate::transport_sequence1014::append_material1019(&mut b, frame, evidence);
        } else {
            b.extend_from_slice(frame);
        }
    }
    b
}

pub(super) fn decode_commit1015(
    lanes: &BTreeMap<(u64, ReplicaId), TransportLaneCheckpoint1015>,
    payload: &[u8],
) -> Result<((u64, ReplicaId), LocalTransportEffect1015), DurabilityError> {
    if payload.len() < 21 || &payload[..4] != b"TLC9" {
        return Err(invalid("anchored transport commit shape"));
    }
    let epoch = u64::from_le_bytes(payload[4..12].try_into().unwrap());
    let sender = ReplicaId::new(u64::from_le_bytes(payload[12..20].try_into().unwrap()));
    let key = (epoch, sender);
    let lane = lanes
        .get(&key)
        .ok_or_else(|| invalid("anchored transport lane not provisioned"))?;
    let n = crate::transport_sequence1014::RECORD_LEN;
    let (record, target, peer_frame1018, target_evidence1020, historical_evidence1025) =
        match payload[20] {
            0 if payload.len() == 21 + n => (
                TransportSequenceRecord1014::decode(&payload[21..], &lane.pins)?,
                None,
                None,
                None,
                None,
            ),
            #[cfg(test)]
            1 if payload.len() == 21 + 2 * n + 96
                && lane.pins.target_roster_commitment1019
                    == crate::transport_sequence1014::test_roster1019() =>
            {
                let record = TransportSequenceRecord1014::decode(&payload[21..21 + n], &lane.pins)?;
                let prepared =
                    TransportSequenceRecord1014::decode(&payload[21 + n..21 + 2 * n], &lane.pins)?;
                let tail = &payload[21 + 2 * n..];
                let intent = TargetIntent1013 {
                    destination: tail[..32].try_into().unwrap(),
                    staging: tail[32..64].try_into().unwrap(),
                    source: tail[64..].try_into().unwrap(),
                };
                (record, Some((prepared, intent)), None, None, None)
            }
            2 if payload.len() > 21 + n
                && payload.len() <= crate::binary_codec::MAX_CANONICAL_PAYLOAD_LEN - 4096 =>
            {
                let record = TransportSequenceRecord1014::decode(&payload[21..21 + n], &lane.pins)?;
                let frame = &payload[21 + n..];
                let signed = record.proposal.verify_preimage1017(frame, &lane.pins)?;
                super::joint_transport1018::ordinary_peer1018(&signed)?;
                (record, None, Some(frame.to_vec()), None, None)
            }
            3 if payload.len() > 21 + 2 * n + 96
                && payload.len() <= crate::binary_codec::MAX_CANONICAL_PAYLOAD_LEN - 4096 =>
            {
                let record = TransportSequenceRecord1014::decode(&payload[21..21 + n], &lane.pins)?;
                let prepared =
                    TransportSequenceRecord1014::decode(&payload[21 + n..21 + 2 * n], &lane.pins)?;
                let tail = &payload[21 + 2 * n..];
                let intent = TargetIntent1013 {
                    destination: tail[..32].try_into().unwrap(),
                    staging: tail[32..64].try_into().unwrap(),
                    source: tail[64..96].try_into().unwrap(),
                };
                let (frame, evidence) = crate::transport_sequence1014::material1019(&tail[96..])?;
                let signed = record.proposal.verify_preimage1017(frame, &lane.pins)?;
                record
                    .proposal
                    .verify_evidence_digest1019(evidence, &lane.pins)?;
                super::joint_transport1018::verify_target_projection1020(
                    &signed, &record, intent, evidence,
                )?;
                (
                    record,
                    Some((prepared, intent)),
                    Some(frame.to_vec()),
                    Some(evidence.to_vec()),
                    None,
                )
            }
            4 if payload.len() > 21 + n
                && payload.len() <= crate::binary_codec::MAX_CANONICAL_PAYLOAD_LEN - 4096 =>
            {
                let record = TransportSequenceRecord1014::decode(&payload[21..21 + n], &lane.pins)?;
                let (frame, evidence) =
                    crate::transport_sequence1014::material1019(&payload[21 + n..])?;
                let signed = record
                    .proposal
                    .verify_material1025(frame, evidence, &lane.pins)?;
                crate::historical_ack1025::historical_peer1025(&signed)?;
                if evidence.is_empty() {
                    return Err(invalid("joint historical ACK lacks resource projection"));
                }
                (
                    record,
                    None,
                    Some(frame.to_vec()),
                    None,
                    Some(evidence.to_vec()),
                )
            }
            _ => return Err(invalid("anchored transport effect shape")),
        };
    let effect = LocalTransportEffect1015 {
        record,
        target,
        peer_frame1018,
        target_evidence1020,
        historical_evidence1025,
    };
    lane.validate(&effect)?;
    if let Some(slot) = effect.slot(&lane.pins) {
        TransportSlotReceipt1012::decode(&slot.encode()).map_err(invalid)?;
        if lanes
            .values()
            .any(|other| other.slots.contains_key(&slot.execution))
        {
            return Err(invalid("anchored target execution already bound"));
        }
    }
    Ok((key, effect))
}

pub(super) fn append_decoded1015(
    lanes: &mut BTreeMap<(u64, ReplicaId), TransportLaneCheckpoint1015>,
    payload: &[u8],
) -> Result<(), DurabilityError> {
    let (key, effect) = decode_commit1015(lanes, payload)?;
    lanes.get_mut(&key).expect("validated lane").append(effect);
    Ok(())
}

impl ReplicationAuthorityJournal {
    pub(crate) fn strict_transport1015(&self) -> bool {
        !self.transport_lanes1015.is_empty()
    }

    pub(crate) fn transport_lane_pins1015(
        &self,
        epoch: u64,
        sender: ReplicaId,
    ) -> Option<TransportLanePins1014> {
        self.transport_lanes1015
            .get(&(epoch, sender))
            .map(|lane| lane.pins)
    }

    pub(crate) fn transport_checkpoint1015(
        &self,
        epoch: u64,
        sender: ReplicaId,
    ) -> Option<&TransportSequenceRecord1014> {
        self.transport_lanes1015
            .get(&(epoch, sender))
            .and_then(|lane| lane.records.last().map(|e| &e.record))
    }

    pub(super) fn validate_lane_policy1015(
        &self,
        pins: &TransportLanePins1014,
    ) -> Result<(), DurabilityError> {
        pins.validate()?;
        let sender = ReplicaId::new(pins.sender);
        if self
            .current_membership()
            .is_none_or(|m| m.epoch != pins.membership_epoch || !m.members.contains(&sender))
            || self.peer_auth_policy.as_ref().is_none_or(|p| {
                p.trust_epoch != pins.epoch
                    || p.cluster.0 != pins.cluster
                    || p.peer_keys.get(&sender) != Some(&kernel_auth::key_id(&pins.sender_key))
            })
        {
            return Err(invalid(
                "transport lane differs from current durable membership or peer policy",
            ));
        }
        Ok(())
    }

    fn validate_new_lane1015(&self, pins: &TransportLanePins1014) -> Result<(), DurabilityError> {
        self.validate_lane_policy1015(pins)?;
        if self
            .transport_lanes1015
            .contains_key(&(pins.epoch, ReplicaId::new(pins.sender)))
            || self
                .transport_commits913
                .keys()
                .any(|(epoch, _)| *epoch >= pins.epoch)
            || self.source_historical_acks923.values().any(|signed| {
                signed.trust_epoch == pins.epoch
                    && crate::replication::codec::evidence_voter(&signed.evidence).raw()
                        == pins.sender
            })
        {
            return Err(invalid(
                "cannot provision over existing lane or infer checkpoint from local highwater",
            ));
        }
        Ok(())
    }

    pub(super) fn apply_transport_lane1015(
        &mut self,
        payload: &[u8],
    ) -> Result<(), DurabilityError> {
        let lane = TransportLaneCheckpoint1015::decode_genesis(payload)?;
        self.validate_new_lane1015(&lane.pins)?;
        self.transport_lanes1015
            .insert((lane.pins.epoch, ReplicaId::new(lane.pins.sender)), lane);
        Ok(())
    }

    pub(crate) fn provision_transport_lane1015(
        &mut self,
        pins: TransportLanePins1014,
        query: &crate::TransportSequenceQuery1014,
        reply: &crate::TransportSequenceReply1014,
    ) -> Result<(), DurabilityError> {
        self.validate_new_lane1015(&pins)?;
        let mut payload = b"TLP9".to_vec();
        payload.extend_from_slice(&pins.bytes());
        payload.extend_from_slice(query.encode());
        payload.extend_from_slice(reply.encode());
        let lane = TransportLaneCheckpoint1015::decode_genesis(&payload)?;
        self.append_frame(crate::replication::codec::KIND_TRANSPORT_LANE1015, &payload)?;
        self.transport_lanes1015
            .insert((pins.epoch, ReplicaId::new(pins.sender)), lane);
        Ok(())
    }

    pub(super) fn apply_anchored_transport1015(
        &mut self,
        payload: &[u8],
    ) -> Result<(), DurabilityError> {
        let (key, effect) = decode_commit1015(&self.transport_lanes1015, payload)?;
        if effect.peer_frame1018.is_some() {
            return Err(invalid("peer effect requires joint journal record"));
        }
        let pins = self.transport_lanes1015[&key].pins;
        self.validate_lane_policy1015(&pins)?;
        if effect
            .slot(&pins)
            .is_some_and(|slot| self.transport_slots1012.contains_key(&slot.execution))
        {
            return Err(invalid(
                "anchored execution conflicts with prior local slot",
            ));
        }
        self.transport_lanes1015
            .get_mut(&key)
            .expect("validated lane")
            .append(effect);
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn commit_anchored_target_fixture1015(
        &mut self,
        pins: &TransportLanePins1014,
        prepared: &TransportSequenceRecord1014,
        record: &TransportSequenceRecord1014,
        intent: TargetIntent1013,
    ) -> Result<(), DurabilityError> {
        self.validate_lane_policy1015(pins)?;
        let key = (pins.epoch, ReplicaId::new(pins.sender));
        if self.transport_lane_pins1015(key.0, key.1).as_ref() != Some(pins) {
            return Err(invalid(
                "anchored target pins differ from durable provisioning",
            ));
        }
        let effect = LocalTransportEffect1015 {
            record: record.clone(),
            target: Some((prepared.clone(), intent)),
            peer_frame1018: None,
            target_evidence1020: None,
            historical_evidence1025: None,
        };
        let payload = encode_commit1015(pins, &effect);
        let (_, verified) = decode_commit1015(&self.transport_lanes1015, &payload)?;
        if verified
            .slot(pins)
            .is_some_and(|slot| self.transport_slots1012.contains_key(&slot.execution))
        {
            return Err(invalid(
                "anchored execution conflicts with prior local slot",
            ));
        }
        self.append_frame(
            crate::replication::codec::KIND_TRANSPORT_ANCHORED1015,
            &payload,
        )?;
        self.transport_lanes1015
            .get_mut(&key)
            .expect("validated lane")
            .append(verified);
        Ok(())
    }

    pub(crate) fn commit_anchored_transport1015(
        &mut self,
        pins: &TransportLanePins1014,
        record: &TransportSequenceRecord1014,
    ) -> Result<(), DurabilityError> {
        self.validate_lane_policy1015(pins)?;
        let key = (pins.epoch, ReplicaId::new(pins.sender));
        if self.transport_lane_pins1015(key.0, key.1).as_ref() != Some(pins) {
            return Err(invalid(
                "anchored commit pins differ from durable provisioning",
            ));
        }
        let effect = LocalTransportEffect1015 {
            record: record.clone(),
            target: None,
            peer_frame1018: None,
            target_evidence1020: None,
            historical_evidence1025: None,
        };
        let payload = encode_commit1015(pins, &effect);
        let (_, verified) = decode_commit1015(&self.transport_lanes1015, &payload)?;
        self.append_frame(
            crate::replication::codec::KIND_TRANSPORT_ANCHORED1015,
            &payload,
        )?;
        self.transport_lanes1015
            .get_mut(&key)
            .expect("validated lane")
            .append(verified);
        Ok(())
    }
}
