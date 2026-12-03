const RELATIONAL_SOURCE_MAGIC665: &[u8; 4] = b"RSI1";
const RELATIONAL_SOURCE_MAX665: usize = 64 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
struct SourceRelationalIdentity665 {
    head: RevisionId,
    effect_id: u128,
    observation_id: u32,
    observed_revision: RevisionId,
    query_identity: Vec<u8>,
    support_images: Vec<(SemanticId, Vec<u8>)>,
}

impl SourceRelationalIdentity665 {
    fn invalid() -> DurabilityError {
        DurabilityError::Protocol {
            offset: 0,
            reason: "RSI1 relational observation identity is malformed or not source-bound",
        }
    }

    fn encode(&self) -> Result<Vec<u8>, DurabilityError> {
        if self.observed_revision > self.head
            || self.query_identity.is_empty()
            || self.support_images.is_empty()
        {
            return Err(Self::invalid());
        }
        let mut out = Vec::new();
        out.extend_from_slice(RELATIONAL_SOURCE_MAGIC665);
        out.extend_from_slice(&self.head.raw().to_le_bytes());
        out.extend_from_slice(&self.effect_id.to_le_bytes());
        out.extend_from_slice(&self.observation_id.to_le_bytes());
        out.extend_from_slice(&self.observed_revision.raw().to_le_bytes());
        encode_gamma_bytes663(&mut out, &self.query_identity)?;
        encode_gamma_len663(&mut out, self.support_images.len())?;
        let mut last_relation = None;
        for (relation, bytes) in &self.support_images {
            if last_relation.is_some_and(|last| *relation <= last) {
                return Err(Self::invalid());
            }
            last_relation = Some(*relation);
            let support = kernel_query::SourceGammaSupportImage662::decode(bytes)
                .map_err(|_| Self::invalid())?;
            if support.relation != *relation || support.revision > self.observed_revision {
                return Err(Self::invalid());
            }
            out.extend_from_slice(&relation.raw().to_le_bytes());
            encode_gamma_bytes663(&mut out, bytes)?;
        }
        if out.len() > RELATIONAL_SOURCE_MAX665 {
            return Err(Self::invalid());
        }
        Ok(out)
    }

    fn decode(bytes: &[u8]) -> Result<Self, DurabilityError> {
        if bytes.len() > RELATIONAL_SOURCE_MAX665 || !bytes.starts_with(RELATIONAL_SOURCE_MAGIC665)
        {
            return Err(Self::invalid());
        }
        let mut offset = 4;
        let head = RevisionId::new(read_gamma_u64_663(bytes, &mut offset)?);
        let effect_id = read_gamma_u128_663(bytes, &mut offset)?;
        let observation_id = read_gamma_u32_665(bytes, &mut offset)?;
        let observed_revision = RevisionId::new(read_gamma_u64_663(bytes, &mut offset)?);
        let query_identity = read_gamma_bytes663(bytes, &mut offset)?.to_vec();
        let count = read_gamma_len663(bytes, &mut offset)?;
        if count > (bytes.len() - offset) / 24 {
            return Err(Self::invalid());
        }
        let mut support_images = Vec::with_capacity(count);
        for _ in 0..count {
            let relation = SemanticId::new(read_gamma_u128_663(bytes, &mut offset)?);
            let image = read_gamma_bytes663(bytes, &mut offset)?.to_vec();
            support_images.push((relation, image));
        }
        let decoded = Self {
            head,
            effect_id,
            observation_id,
            observed_revision,
            query_identity,
            support_images,
        };
        if offset != bytes.len() || decoded.encode()? != bytes {
            return Err(Self::invalid());
        }
        Ok(decoded)
    }
}

fn read_gamma_u32_665(bytes: &[u8], offset: &mut usize) -> Result<u32, DurabilityError> {
    let end = offset
        .checked_add(4)
        .ok_or_else(SourceRelationalIdentity665::invalid)?;
    let raw: [u8; 4] = bytes
        .get(*offset..end)
        .ok_or_else(SourceRelationalIdentity665::invalid)?
        .try_into()
        .map_err(|_| SourceRelationalIdentity665::invalid())?;
    *offset = end;
    Ok(u32::from_le_bytes(raw))
}

impl SourceRelationalIdentity665 {
    fn from_causal_source<'a>(
        head: RevisionId,
        effect_id: u128,
        observation_id: u32,
        capsule: &RelCausalCapsule,
        support_at: impl Fn(SemanticId) -> Option<&'a kernel_query::RelationSupportWitness>,
    ) -> Result<Self, DurabilityError> {
        let observed_revision = capsule.revision();
        let query_identity = kernel_durability::canonical_rel_expr_identity(capsule.query())
            .map_err(|_| Self::invalid())?;
        let mut support_images = Vec::new();
        for relation in capsule.source_relations() {
            let support = support_at(relation).ok_or_else(Self::invalid)?;
            let image = kernel_query::SourceGammaSupportImage662::issue(support)
                .map_err(|_| Self::invalid())?;
            let bytes = image.encode().map_err(|_| Self::invalid())?;
            support_images.push((relation, bytes));
        }
        Ok(Self {
            head,
            effect_id,
            observation_id,
            observed_revision,
            query_identity,
            support_images,
        })
    }
}

impl RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate> {
    fn source_relational_identity665(
        &self,
        target_revision: RevisionId,
        observation_id: u32,
    ) -> Result<Option<SourceRelationalIdentity665>, DurabilityError> {
        let mut result = None;
        let mut found = 0usize;
        if let Some(effect_id) = self.historical.exact_effects.get(&target_revision) {
            let key = RuntimeRelationalObservationRef {
                effect_id: *effect_id,
                observation_id,
            };
            if let Some(indexed) = self.historical.relational_observations.get(&key) {
                let capsule = self
                    .historical
                    .relational_capsules
                    .get(&indexed.capsule_ref)
                    .ok_or_else(SourceRelationalIdentity665::invalid)?;
                result = Some(SourceRelationalIdentity665::from_causal_source(
                    self.revision.id(),
                    *effect_id,
                    observation_id,
                    capsule,
                    |relation| self.historical.support_at(capsule.revision(), relation),
                )?);
                found += 1;
            }
        }
        for (_, epoch) in self.historical.retained_schema_epochs.iter() {
            let index = &epoch.index;
            if let Some(effect_id) = index.exact_effects.get(&target_revision) {
                let key = RuntimeRelationalObservationRef {
                    effect_id: *effect_id,
                    observation_id,
                };
                if let Some(indexed) = index.relational_observations.get(&key) {
                    let capsule = index
                        .relational_capsules
                        .get(&indexed.capsule_ref)
                        .ok_or_else(SourceRelationalIdentity665::invalid)?;
                    result = Some(SourceRelationalIdentity665::from_causal_source(
                        self.revision.id(),
                        *effect_id,
                        observation_id,
                        capsule,
                        |relation| index.support_at(capsule.revision(), relation),
                    )?);
                    found += 1;
                }
            }
        }
        if found > 1 {
            return Err(SourceRelationalIdentity665::invalid());
        }
        Ok(result)
    }

    pub(crate) fn issue_source_relational_identity665(
        &self,
        target_revision: RevisionId,
        observation_id: u32,
    ) -> Result<Option<Vec<u8>>, DurabilityError> {
        self.source_relational_identity665(target_revision, observation_id)?
            .map(|image| image.encode())
            .transpose()
    }

    pub(crate) fn certify_source_relational_identity665(
        &self,
        target_revision: RevisionId,
        observation_id: u32,
        candidate: &[u8],
    ) -> Result<(), DurabilityError> {
        let decoded = SourceRelationalIdentity665::decode(candidate)?;
        if decoded.observation_id != observation_id
            || self.source_relational_identity665(target_revision, observation_id)? != Some(decoded)
        {
            return Err(SourceRelationalIdentity665::invalid());
        }
        Ok(())
    }
}

impl DurableRuntime<kernel_revision::RowlessRevisionCandidate> {
    pub(crate) fn issue_certified_relational_identity665(
        &self,
        target_revision: RevisionId,
        observation_id: u32,
    ) -> Result<Option<Vec<u8>>, DurabilityError> {
        let store = self
            .durability
            .lock()
            .map_err(|_| DurabilityError::Poisoned)?;
        let pinned = self
            .cell
            .snapshot()
            .map_err(|_| SourceRelationalIdentity665::invalid())?;
        if store.requires_recovery()
            || store.durable_head() != pinned.revision_id()
            || pinned.root().physical.revision() != pinned.revision_id()
        {
            return Err(SourceRelationalIdentity665::invalid());
        }
        let Some(bytes) = pinned
            .root()
            .issue_source_relational_identity665(target_revision, observation_id)?
        else {
            return Ok(None);
        };
        let image = SourceRelationalIdentity665::decode(&bytes)?;
        let receipt = store
            .revision_effect_record(kernel_change::RevisionEffectId(image.effect_id))
            .ok_or_else(SourceRelationalIdentity665::invalid)?;
        if receipt.validate_identity().is_err() || receipt.target_revision != target_revision {
            return Err(SourceRelationalIdentity665::invalid());
        }
        let observation = receipt
            .intent
            .relational_causal_observations()
            .iter()
            .find(|o| o.observation_id == observation_id)
            .ok_or_else(SourceRelationalIdentity665::invalid)?;
        if let Some(expected) = observation.plan_factor_count_commitment700 {
            let images = image.support_images.iter().map(|(relation, bytes)| {
                kernel_query::SourceGammaSupportImage662::decode(bytes)
                    .map(|decoded| (*relation, decoded))
                    .map_err(|_| SourceRelationalIdentity665::invalid())
            }).collect::<Result<Vec<_>, _>>()?;
            if observation.source_transition_epoch != Some(1)
                || source_plan_factor_count_digest700(
                    &observation.query, observation.observed_revision, 1, &images,
                ).map_err(|_| SourceRelationalIdentity665::invalid())? != expected {
                return Err(SourceRelationalIdentity665::invalid());
            }
        }
        verify_multi_root_source_receipts703(
            receipt.intent.relational_causal_observations(), |revision, relations| {
                if revision != image.observed_revision {
                    return Err(SourceRelationalIdentity665::invalid());
                }
                relations.iter().map(|relation| {
                    let bytes = image.support_images.iter()
                        .find(|(key, _)| key == relation)
                        .map(|(_, bytes)| bytes).ok_or_else(SourceRelationalIdentity665::invalid)?;
                    Ok((*relation, kernel_query::SourceGammaSupportImage662::decode(bytes)
                        .map_err(|_| SourceRelationalIdentity665::invalid())?))
                }).collect()
            },
        )?;
        verify_mixed_count_sum_receipts707(
            receipt.intent.relational_causal_observations(), |revision, relations| {
                if revision != image.observed_revision {
                    return Err(SourceRelationalIdentity665::invalid());
                }
                relations.iter().map(|relation| {
                    let bytes = image.support_images.iter()
                        .find(|(key, _)| key == relation)
                        .map(|(_, bytes)| bytes).ok_or_else(SourceRelationalIdentity665::invalid)?;
                    Ok((*relation, kernel_query::SourceGammaSupportImage662::decode(bytes)
                        .map_err(|_| SourceRelationalIdentity665::invalid())?))
                }).collect()
            },
        )?;
        if !observation.intent_prefix.is_empty()
            || observation.observed_revision != image.observed_revision
            || kernel_durability::canonical_rel_expr_identity(&observation.query)
                .map_err(|_| SourceRelationalIdentity665::invalid())?
                != image.query_identity
        {
            return Err(SourceRelationalIdentity665::invalid());
        }
        Ok(Some(bytes))
    }
}
