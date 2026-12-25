//! One atomic local authority transaction for an ordinary peer transport event.
//! The canonical frame is the deterministic effect program; no independent
//! effect append is allowed. Existing semantic transition logic executes on a
//! detached snapshot, not on the live authority or its persistence backend.
use super::transport_lane1015::{LocalTransportEffect1015, decode_commit1015, encode_commit1015};
use super::{ReplicationAuthorityJournal, ReplicationAuthoritySemanticSnapshot};
use crate::{
    DurabilityError, ReplicationPeerEvidence, ReplicationTransportPayload,
    SignedReplicationPeerEvidence, SignedReplicationTransportFrame, TransportLanePins1014,
    TransportSequenceRecord1014,
};
use kernel_auth::TrustRootSet;

fn invalid(reason: &'static str) -> DurabilityError {
    DurabilityError::Protocol { offset: 0, reason }
}

pub(super) fn ordinary_peer1018(
    signed: &SignedReplicationTransportFrame,
) -> Result<&SignedReplicationPeerEvidence, DurabilityError> {
    match &signed.frame.payload {
        ReplicationTransportPayload::PeerEvidence(peer)
            if !matches!(
                &peer.evidence,
                ReplicationPeerEvidence::SourceIssue(_)
                    | ReplicationPeerEvidence::HistoricalOwnerAck923(_)
            ) =>
        {
            Ok(peer)
        }
        _ => Err(invalid(
            "joint transport requires ordinary peer evidence without external resource preflight",
        )),
    }
}

pub(super) fn target_peer1020(
    signed: &SignedReplicationTransportFrame,
) -> Result<&SignedReplicationPeerEvidence, DurabilityError> {
    match &signed.frame.payload {
        ReplicationTransportPayload::PeerEvidence(peer)
            if matches!(&peer.evidence, ReplicationPeerEvidence::SourceIssue(_)) =>
        {
            Ok(peer)
        }
        _ => Err(invalid("joint target requires exact SourceIssue")),
    }
}

// The independently signed record attests successful roster/evidence verification.
// Replay still checks exact preimages, all local binding fields and the result
// derivation, rather than accepting an unbound historical high-water.
pub(super) fn verify_target_projection1020(
    signed: &SignedReplicationTransportFrame,
    record: &TransportSequenceRecord1014,
    intent: crate::wsfr_generation999::TargetIntent1013,
    evidence: &[u8],
) -> Result<(), DurabilityError> {
    use crate::store::owner_resource1011::{
        completion1011, target_completion1013, target_source_commitment1013,
    };
    let peer = target_peer1020(signed)?;
    let ReplicationPeerEvidence::SourceIssue(issue) = &peer.evidence else {
        unreachable!()
    };
    let original = crate::transport_sequence1014::evidence_parts1019(evidence)?;
    let execution = record.proposal.execution();
    let observation = record
        .observation
        .as_ref()
        .ok_or_else(|| invalid("joint target lacks physical observation"))?;
    if original.execution.len() != 229
        || original.intent.len() != 196
        || &original.execution[..4] != b"WGX2"
        || original.execution[164] != 1
        || &original.intent[..4] != b"WXI3"
        || kernel_auth::sha256(original.execution).0 != execution
        || original.intent[4..36] != execution
        || original.intent[36..68] != intent.destination
        || original.intent[68..100] != intent.staging
        || original.intent[100..132] != intent.source
        || intent.source != target_source_commitment1013(issue)
        || intent.commitment(execution) != record.proposal.intent()
        || observation.result()
            != target_completion1013(
                completion1011(
                    4,
                    original.execution[132..164].try_into().unwrap(),
                    issue,
                    Some(observation.installed()),
                ),
                intent,
                execution,
            )
    {
        return Err(invalid(
            "joint target exact source/intent/observation mismatch",
        ));
    }
    Ok(())
}

impl ReplicationAuthorityJournal {
    fn stage_joint_peer1018(
        &self,
        pins: &TransportLanePins1014,
        signed: &SignedReplicationTransportFrame,
        target: bool,
        historical: Option<&[u8]>,
    ) -> Result<ReplicationAuthoritySemanticSnapshot, DurabilityError> {
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        self.ensure_semantic_base_complete()?;
        self.validate_lane_policy1015(pins)?;
        let sender = crate::ReplicaId::new(pins.sender);
        if self.transport_lane_pins1015(pins.epoch, sender) != Some(*pins)
            || signed.frame.sender != sender
            || signed.frame.trust_epoch != pins.epoch
            || signed.frame.cluster.0 != pins.cluster
        {
            return Err(invalid(
                "joint transport differs from exact provisioned lane",
            ));
        }
        let peer = if let Some(evidence) = historical {
            if target {
                return Err(invalid("historical ACK cannot be target reservation"));
            }
            let (peer, ack) = crate::historical_ack1025::historical_peer1025(signed)?;
            let birth = crate::historical_ack1025::HistoricalAckProjection1025::verify(
                evidence, ack, pins,
            )?;
            if self.original_birth_proof922(&ack.source) != Some(birth) {
                return Err(invalid("historical ACK original birth differs"));
            }
            peer
        } else if target {
            target_peer1020(signed)?
        } else {
            ordinary_peer1018(signed)?
        };
        // Reconstructed from independently pinned public key, never from the
        // request. The live facade additionally authenticates its trust roots.
        let roots = TrustRootSet::bootstrap(pins.epoch, &[pins.sender_key])
            .map_err(|_| invalid("joint transport pinned trust root"))?;
        let mut detached = Self::open_single_file(&self.path, &[], &[])?;
        ReplicationAuthoritySemanticSnapshot::capture(self).restore(&mut detached);
        detached.record_authenticated_peer_evidence_inner923(
            &roots,
            peer.clone(),
            historical.is_some(),
        )?;
        Ok(ReplicationAuthoritySemanticSnapshot::capture(&detached))
    }

    pub(crate) fn preflight_joint_peer1018(
        &self,
        pins: &TransportLanePins1014,
        signed: &SignedReplicationTransportFrame,
    ) -> Result<(), DurabilityError> {
        let frame = crate::replication_transport::encode_retained_transport1017(signed)?;
        if frame.len()
            > crate::binary_codec::MAX_CANONICAL_PAYLOAD_LEN
                - 4096
                - 21
                - crate::transport_sequence1014::RECORD_LEN
        {
            return Err(DurabilityError::PayloadTooLarge);
        }
        self.stage_joint_peer1018(pins, signed, false, None)
            .map(|_| ())
    }

    pub(crate) fn preflight_joint_historical1025(
        &self,
        pins: &TransportLanePins1014,
        signed: &SignedReplicationTransportFrame,
        proof: &crate::historical_ack1025::HistoricalAckProjection1025,
    ) -> Result<(), DurabilityError> {
        let frame = crate::replication_transport::encode_retained_transport1017(signed)?;
        if frame.len() + proof.bytes().len() + 8
            > crate::binary_codec::MAX_CANONICAL_PAYLOAD_LEN
                - 4096
                - 21
                - crate::transport_sequence1014::RECORD_LEN
        {
            return Err(DurabilityError::PayloadTooLarge);
        }
        self.stage_joint_peer1018(pins, signed, false, Some(proof.bytes()))
            .map(|_| ())
    }

    fn validate_joint_transport1018(
        &self,
        payload: &[u8],
    ) -> Result<
        (
            (u64, crate::ReplicaId),
            LocalTransportEffect1015,
            ReplicationAuthoritySemanticSnapshot,
        ),
        DurabilityError,
    > {
        let (key, effect) = decode_commit1015(&self.transport_lanes1015, payload)?;
        let pins = self.transport_lanes1015[&key].pins;
        let frame = effect
            .peer_frame1018
            .as_ref()
            .ok_or_else(|| invalid("joint commit lacks exact peer frame"))?;
        let signed = effect.record.proposal.verify_preimage1017(frame, &pins)?;
        let stage = self.stage_joint_peer1018(
            &pins,
            &signed,
            effect.target.is_some(),
            effect.historical_evidence1025.as_deref(),
        )?;
        if effect
            .slot(&pins)
            .is_some_and(|slot| self.transport_slots1012.contains_key(&slot.execution))
        {
            return Err(invalid("joint target execution conflicts with prior slot"));
        }
        Ok((key, effect, stage))
    }

    pub(crate) fn preflight_joint_target1020(
        &self,
        pins: &TransportLanePins1014,
        signed: &SignedReplicationTransportFrame,
    ) -> Result<(), DurabilityError> {
        self.stage_joint_peer1018(pins, signed, true, None)
            .map(|_| ())
    }

    pub(crate) fn commit_joint_target1020(
        &mut self,
        pins: &TransportLanePins1014,
        prepared: &TransportSequenceRecord1014,
        record: &TransportSequenceRecord1014,
        intent: crate::wsfr_generation999::TargetIntent1013,
        frame: &[u8],
        evidence: &[u8],
    ) -> Result<(), DurabilityError> {
        let effect = LocalTransportEffect1015::target1020(
            record.clone(),
            prepared.clone(),
            intent,
            frame.to_vec(),
            evidence.to_vec(),
        );
        let payload = encode_commit1015(pins, &effect);
        let (key, effect, stage) = self.validate_joint_transport1018(&payload)?;
        if self.transport_lanes1015[&key].pins != *pins {
            return Err(invalid("joint target pin mismatch"));
        }
        self.append_frame(
            crate::replication::codec::KIND_TRANSPORT_JOINT1018,
            &payload,
        )?;
        stage.restore(self);
        self.transport_lanes1015
            .get_mut(&key)
            .expect("validated lane")
            .append(effect);
        Ok(())
    }

    pub(super) fn apply_joint_transport1018(
        &mut self,
        payload: &[u8],
    ) -> Result<(), DurabilityError> {
        let (key, effect, stage) = self.validate_joint_transport1018(payload)?;
        stage.restore(self);
        self.transport_lanes1015
            .get_mut(&key)
            .expect("validated lane")
            .append(effect);
        Ok(())
    }

    pub(crate) fn commit_joint_historical1025(
        &mut self,
        pins: &TransportLanePins1014,
        record: &TransportSequenceRecord1014,
        signed: &SignedReplicationTransportFrame,
        proof: &crate::historical_ack1025::HistoricalAckProjection1025,
    ) -> Result<(), DurabilityError> {
        let effect = LocalTransportEffect1015::historical1025(
            record.clone(),
            crate::replication_transport::encode_retained_transport1017(signed)?,
            proof.bytes().to_vec(),
        );
        let payload = encode_commit1015(pins, &effect);
        let (key, effect, stage) = self.validate_joint_transport1018(&payload)?;
        if self.transport_lanes1015[&key].pins != *pins {
            return Err(invalid("joint historical pin mismatch"));
        }
        self.append_frame(
            crate::replication::codec::KIND_TRANSPORT_JOINT1018,
            &payload,
        )?;
        stage.restore(self);
        self.transport_lanes1015
            .get_mut(&key)
            .expect("validated lane")
            .append(effect);
        Ok(())
    }

    pub(crate) fn commit_joint_transport1018(
        &mut self,
        pins: &TransportLanePins1014,
        record: &TransportSequenceRecord1014,
        signed: &SignedReplicationTransportFrame,
    ) -> Result<(), DurabilityError> {
        let effect = LocalTransportEffect1015::peer1018(
            record.clone(),
            crate::replication_transport::encode_retained_transport1017(signed)?,
        );
        let payload = encode_commit1015(pins, &effect);
        let (key, effect, stage) = self.validate_joint_transport1018(&payload)?;
        if self.transport_lanes1015[&key].pins != *pins {
            return Err(invalid("joint transport pin mismatch"));
        }
        self.append_frame(
            crate::replication::codec::KIND_TRANSPORT_JOINT1018,
            &payload,
        )?;
        stage.restore(self);
        self.transport_lanes1015
            .get_mut(&key)
            .expect("validated lane")
            .append(effect);
        Ok(())
    }
}

#[cfg(all(test, target_os = "linux"))]
pub(crate) fn joint_crash1018(point: &str) {
    if std::env::var("CFMD_CONT1018_KILL").ok().as_deref() == Some(point) {
        let status = std::process::Command::new("kill")
            .arg("-9")
            .arg(std::process::id().to_string())
            .status()
            .unwrap();
        assert!(status.success());
        std::process::abort();
    }
}
