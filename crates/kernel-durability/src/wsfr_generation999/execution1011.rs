use super::*;

const EXECUTION_DOMAIN: &[u8] = b"CFMD/WSFR/RESOURCE-EXECUTION/1013/V2\0";
const COMPLETION_DOMAIN: &[u8] = b"CFMD/WSFR/RESOURCE-COMPLETION/1013/V2\0";
const EXECUTION_BYTES: usize = 4 + 5 * 32 + 1 + 64;
const COMPLETION_BYTES: usize = 4 + 3 * 32 + 64;
const TARGET_INTENT_DOMAIN: &[u8] = b"CFMD/WSFR/TARGET-PUBLICATION-INTENT/1013/V1\0";
const TARGET_INTENT_BYTES: usize = 4 + 4 * 32 + 64;
const TARGET_INTENT_FILE: &str = "target.wxi3";
const EXECUTION_FILE: &str = "execution.wgx1";
const COMPLETION_FILE: &str = "completion.wxc1";

/// Non-cloneable binding returned only while the admitted local owner is held.
pub(crate) struct ExecutionBinding1011 {
    digest: [u8; 32],
    target: bool,
}

impl ExecutionBinding1011 {
    pub(crate) fn digest1012(&self) -> [u8; 32] {
        self.digest
    }
    #[cfg(test)]
    pub(crate) fn fixture(context: [u8; 32]) -> Self {
        Self {
            digest: context,
            target: false,
        }
    }
    #[cfg(test)]
    pub(crate) fn target_fixture(context: [u8; 32]) -> Self {
        Self {
            digest: context,
            target: true,
        }
    }
}

/// The owner-signed local publication intention is not an independent custodian
/// receipt. It binds one execution to one verified staging inode and destination.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TargetIntent1013 {
    pub(crate) destination: [u8; 32],
    pub(crate) staging: [u8; 32],
    pub(crate) source: [u8; 32],
}
impl TargetIntent1013 {
    fn payload(&self, execution: [u8; 32]) -> Vec<u8> {
        let mut bytes = b"WXI3".to_vec();
        for value in [execution, self.destination, self.staging, self.source] {
            bytes.extend_from_slice(&value);
        }
        bytes
    }
    pub(crate) fn commitment(&self, execution: [u8; 32]) -> [u8; 32] {
        let mut bytes = TARGET_INTENT_DOMAIN.to_vec();
        bytes.extend_from_slice(&self.payload(execution));
        sha256(&bytes).0
    }
}

fn sign(domain: &[u8], mut payload: Vec<u8>, reader: &SigningKey) -> Vec<u8> {
    let mut message = domain.to_vec();
    message.extend_from_slice(&payload);
    payload.extend_from_slice(&reader.sign(&message).to_bytes());
    payload
}

fn verify(domain: &[u8], bytes: &[u8], key: [u8; 32]) -> Result<(), DurabilityError> {
    let (payload, signature) = bytes.split_at(bytes.len() - 64);
    let mut message = domain.to_vec();
    message.extend_from_slice(payload);
    strict_verify(key, &message, signature.try_into().unwrap())
}

fn decode_target_intent1014(
    bytes: &[u8],
    execution: [u8; 32],
    principal: [u8; 32],
) -> Result<TargetIntent1013, DurabilityError> {
    if bytes.len() != TARGET_INTENT_BYTES || &bytes[..4] != b"WXI3" || bytes[4..36] != execution {
        return Err(invalid("WSFR target intent does not bind exact execution"));
    }
    verify(TARGET_INTENT_DOMAIN, bytes, principal)?;
    let intent = TargetIntent1013 {
        destination: bytes[36..68].try_into().unwrap(),
        staging: bytes[68..100].try_into().unwrap(),
        source: bytes[100..132].try_into().unwrap(),
    };
    if [intent.destination, intent.staging, intent.source].contains(&[0; 32]) {
        return Err(invalid("WSFR target intent has zero commitment"));
    }
    Ok(intent)
}

pub(super) fn verify_target_execution_evidence1014(
    bytes: &WsfrTargetEvidenceBytes1014<'_>,
    reservation: &WsfrGenerationReservation999,
    principal: [u8; 32],
) -> Result<([u8; 32], [u8; 32], TargetIntent1013), DurabilityError> {
    let e = bytes.execution;
    if e.len() != EXECUTION_BYTES
        || &e[..4] != b"WGX2"
        || e[164] != 1
        || e[4..36] != sha256(bytes.request).0
        || e[36..68] != reservation.head
        || e[68..100] != sha256(bytes.finalized_cohort).0
        || e[100..132] != sha256(bytes.finalized_ack).0
        || e[132..164] == [0; 32]
    {
        return Err(invalid(
            "WSFR independent target execution binding mismatch",
        ));
    }
    verify(EXECUTION_DOMAIN, e, principal)?;
    let digest = sha256(e).0;
    let intent = decode_target_intent1014(bytes.intent, digest, principal)?;
    Ok((digest, e[132..164].try_into().unwrap(), intent))
}

impl WsfrAdmissionJournal1005 {
    fn execution_prefix1011(
        &self,
        admission: &VerifiedFinalizedAdmission1012,
    ) -> Result<Vec<u8>, DurabilityError> {
        let request = read_bounded1005(&self.directory.join("request.wgj1"), JOURNAL_BYTES1005)?
            .ok_or_else(|| invalid("WSFR execution lost original admission request"))?;
        let mut prefix = b"WGX2".to_vec();
        prefix.extend_from_slice(&sha256(&request).0);
        prefix.extend_from_slice(&admission.reservation.head);
        prefix.extend_from_slice(&sha256(&admission.frame).0);
        prefix.extend_from_slice(&sha256(&admission.ack).0);
        Ok(prefix)
    }

    pub(crate) fn bind_execution1011(
        &self,
        witnesses: &[crate::WsfrWitness982<'_>],
        reader: &SigningKey,
        authority: &TcpWsfrGenerationAuthorityClient999,
        expected: &WsfrGenerationReservation999,
        context: [u8; 32],
        target: bool,
    ) -> Result<ExecutionBinding1011, DurabilityError> {
        if context == [0; 32]
            || reader.verifying_key().to_bytes() != self.principal
            || self.directory.join(COMPLETION_FILE).try_exists()?
            || self.directory.join("release.cw98").try_exists()?
        {
            return Err(invalid(
                "WSFR execution requires an incomplete unreleased exact owner",
            ));
        }
        // A process may have retained a session while a copied journal released
        // its grant. Re-observe the exact live certificate after resource admission.
        let admission = self.read_verified_finalized_admission1012(witnesses)?;
        if &admission.reservation != expected {
            return Err(invalid("WSFR execution certificate changed"));
        }
        let mut payload = self.execution_prefix1011(&admission)?;
        payload.extend_from_slice(&context);
        payload.push(u8::from(target));
        let candidate = sign(EXECUTION_DOMAIN, payload, reader);
        let previous = read_bounded1005(&self.directory.join(EXECUTION_FILE), EXECUTION_BYTES)?;
        if previous.as_ref().is_some_and(|bytes| bytes != &candidate) {
            return Err(invalid(
                "WSFR execution role, target or admission binding changed",
            ));
        }
        self.observe_finalized_execution1012(&admission, witnesses, reader, authority)?;
        if previous.is_none() {
            publish_journal1005(&self.directory, EXECUTION_FILE, &candidate)?;
        }
        File::open(&self.directory)?.sync_all()?;
        Ok(ExecutionBinding1011 {
            digest: sha256(&candidate).0,
            target,
        })
    }

    fn read_execution1011(
        &self,
        admission: &VerifiedFinalizedAdmission1012,
    ) -> Result<Option<Vec<u8>>, DurabilityError> {
        let Some(bytes) = read_bounded1005(&self.directory.join(EXECUTION_FILE), EXECUTION_BYTES)?
        else {
            return Ok(None);
        };
        let prefix = self.execution_prefix1011(admission)?;
        if bytes.len() != EXECUTION_BYTES
            || !bytes.starts_with(&prefix)
            || bytes[prefix.len()..prefix.len() + 32] == [0; 32]
            || bytes[prefix.len() + 32] > 1
        {
            return Err(invalid("WSFR execution record invalid or re-bound"));
        }
        verify(EXECUTION_DOMAIN, &bytes, self.principal)?;
        Ok(Some(bytes))
    }

    fn read_target_intent1013(
        &self,
        execution: [u8; 32],
    ) -> Result<Option<TargetIntent1013>, DurabilityError> {
        let Some(bytes) = read_bounded1005(
            &self.directory.join(TARGET_INTENT_FILE),
            TARGET_INTENT_BYTES,
        )?
        else {
            return Ok(None);
        };
        Ok(Some(decode_target_intent1014(
            &bytes,
            execution,
            self.principal,
        )?))
    }

    pub(crate) fn prepare_target_intent1013(
        &self,
        reader: &SigningKey,
        binding: &ExecutionBinding1011,
        intent: TargetIntent1013,
    ) -> Result<(), DurabilityError> {
        if !binding.target
            || reader.verifying_key().to_bytes() != self.principal
            || [intent.destination, intent.staging, intent.source].contains(&[0; 32])
            || self.directory.join(COMPLETION_FILE).try_exists()?
            || self.directory.join("release.cw98").try_exists()?
        {
            return Err(invalid(
                "WSFR target intent requires incomplete target execution",
            ));
        }
        let execution = read_bounded1005(&self.directory.join(EXECUTION_FILE), EXECUTION_BYTES)?
            .ok_or_else(|| invalid("WSFR target intent lacks execution"))?;
        if execution.len() != EXECUTION_BYTES
            || sha256(&execution).0 != binding.digest
            || execution[EXECUTION_BYTES - 65] != 1
        {
            return Err(invalid("WSFR target intent execution changed"));
        }
        verify(EXECUTION_DOMAIN, &execution, self.principal)?;
        match self.read_target_intent1013(binding.digest)? {
            Some(old) if old == intent => {}
            Some(_) => {
                return Err(invalid(
                    "WSFR target intent cannot rebind destination or staging",
                ));
            }
            None => publish_journal1005(
                &self.directory,
                TARGET_INTENT_FILE,
                &sign(TARGET_INTENT_DOMAIN, intent.payload(binding.digest), reader),
            )?,
        }
        File::open(&self.directory)?.sync_all()?;
        Ok(())
    }

    pub(crate) fn complete_execution1011(
        &self,
        witnesses: &[crate::WsfrWitness982<'_>],
        reader: &SigningKey,
        binding: ExecutionBinding1011,
        result: [u8; 32],
        target_intent: Option<TargetIntent1013>,
    ) -> Result<(), DurabilityError> {
        if result == [0; 32]
            || reader.verifying_key().to_bytes() != self.principal
            || self.directory.join("release.cw98").try_exists()?
        {
            return Err(invalid(
                "WSFR completion requires exact unreleased execution",
            ));
        }
        let admission = self.read_verified_finalized_admission1012(witnesses)?;
        let execution = self
            .read_execution1011(&admission)?
            .ok_or_else(|| invalid("WSFR completion lacks durable execution binding"))?;
        if sha256(&execution).0 != binding.digest
            || execution[EXECUTION_BYTES - 65] != u8::from(binding.target)
        {
            return Err(invalid(
                "WSFR completion token belongs to a different execution",
            ));
        }
        let retained = self.read_target_intent1013(binding.digest)?;
        if binding.target != target_intent.is_some() || retained != target_intent {
            return Err(invalid(
                "WSFR completion lacks exact retained target intention",
            ));
        }
        let intent_commitment =
            target_intent.map_or([0; 32], |intent| intent.commitment(binding.digest));
        let mut payload = b"WXC2".to_vec();
        payload.extend_from_slice(&binding.digest);
        payload.extend_from_slice(&result);
        payload.extend_from_slice(&intent_commitment);
        let candidate = sign(COMPLETION_DOMAIN, payload, reader);
        match read_bounded1005(&self.directory.join(COMPLETION_FILE), COMPLETION_BYTES)? {
            Some(bytes) if bytes == candidate => {}
            Some(_) => return Err(invalid("WSFR durable completion changed")),
            None => publish_journal1005(&self.directory, COMPLETION_FILE, &candidate)?,
        }
        File::open(&self.directory)?.sync_all()?;
        Ok(())
    }

    pub(crate) fn completion_phase1020(
        &self,
        execution: [u8; 32],
        result: [u8; 32],
        intent: TargetIntent1013,
    ) -> Result<(bool, bool), DurabilityError> {
        let completion = read_bounded1005(&self.directory.join(COMPLETION_FILE), COMPLETION_BYTES)?;
        let releasing = read_bounded1005(&self.directory.join("release.cw98"), OP_BYTES)?.is_some();
        if let Some(bytes) = &completion {
            if bytes.len() != COMPLETION_BYTES
                || &bytes[..4] != b"WXC2"
                || bytes[4..36] != execution
                || bytes[36..68] != result
                || bytes[68..100] != intent.commitment(execution)
            {
                return Err(invalid(
                    "target recovery completion differs from exact publication",
                ));
            }
            verify(COMPLETION_DOMAIN, bytes, self.principal)?;
        } else if releasing {
            return Err(invalid("target recovery Release without completion"));
        }
        Ok((completion.is_some(), releasing))
    }

    pub(crate) fn complete_recovered_target1020(
        &self,
        witnesses: &[crate::WsfrWitness982<'_>],
        reader: &SigningKey,
        execution: [u8; 32],
        result: [u8; 32],
        intent: TargetIntent1013,
    ) -> Result<(), DurabilityError> {
        let (completed, _) = self.completion_phase1020(execution, result, intent)?;
        if !completed {
            self.complete_execution1011(
                witnesses,
                reader,
                ExecutionBinding1011 {
                    digest: execution,
                    target: true,
                },
                result,
                Some(intent),
            )?;
        }
        Ok(())
    }

    pub(super) fn require_execution_completion1011(
        &self,
        admission: &VerifiedFinalizedAdmission1012,
    ) -> Result<(), DurabilityError> {
        let execution = self.read_execution1011(admission)?;
        let completion = read_bounded1005(&self.directory.join(COMPLETION_FILE), COMPLETION_BYTES)?;
        // Only old in-crate protocol fixtures, never production owner release.
        #[cfg(test)]
        if execution.is_none() && completion.is_none() {
            return Ok(());
        }
        let execution =
            execution.ok_or_else(|| invalid("WSFR Release lacks resource execution"))?;
        let completion =
            completion.ok_or_else(|| invalid("WSFR Release lacks durable completion"))?;
        if completion.len() != COMPLETION_BYTES
            || &completion[..4] != b"WXC2"
            || completion[4..36] != sha256(&execution).0
            || completion[36..68] == [0; 32]
        {
            return Err(invalid("WSFR Release completion is invalid or re-bound"));
        }
        let digest = sha256(&execution).0;
        let intent = self.read_target_intent1013(digest)?;
        if (execution[EXECUTION_BYTES - 65] == 1) != intent.is_some()
            || completion[68..100] != intent.map_or([0; 32], |value| value.commitment(digest))
        {
            return Err(invalid(
                "WSFR Release target intent differs from completion",
            ));
        }
        verify(COMPLETION_DOMAIN, &completion, self.principal)
    }
}
