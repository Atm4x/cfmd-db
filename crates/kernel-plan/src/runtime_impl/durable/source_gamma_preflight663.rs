const GAMMA_PREFLIGHT_MAGIC663: &[u8; 4] = b"GAC1";
const GAMMA_PREFLIGHT_MAX663: usize = 512 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SourceGammaEpochCoverage663 {
    source_revision: RevisionId,
    effect_id: u128,
    lineage_floor: Option<RevisionId>,
    pub(crate) cardinalities: [u64; 11],
}

impl SourceGammaEpochCoverage663 {
    fn issue(
        source_revision: RevisionId,
        effect_id: u128,
        index: &RuntimeRetainedEpochIndex,
    ) -> Self {
        Self {
            source_revision,
            effect_id,
            lineage_floor: index.lineage_floor,
            cardinalities: [
                index
                    .relation_supports
                    .iter()
                    .map(|(_, t)| t.len1568() as u64)
                    .sum(),
                index
                    .relation_deltas
                    .iter()
                    .map(|(_, t)| t.len() as u64)
                    .sum(),
                index.writes.timelines1703().map(|t| t.len() as u64).sum(),
                index.observations.iter().map(|(_, t)| t.len() as u64).sum(),
                index.joint_observation_groups.len() as u64,
                index.relational_observations.len() as u64,
                index.relational_capsule_keys.len() as u64,
                index.relational_capsules.len() as u64,
                index
                    .relational_routes
                    .iter()
                    .map(|(_, t)| t.iter().map(|(_, r)| r.len() as u64).sum::<u64>())
                    .sum(),
                index.exact_effects.len() as u64,
                index.relation_supports.len() as u64,
            ],
        }
    }
}

/// Source-bound prepublication envelope. The index cardinalities are explicit
/// completeness obligations, not a lossless representation of causal values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SourceGammaPreflight663 {
    head: RevisionId,
    pub(crate) historical_metadata: Vec<u8>,
    pub(crate) coverage: Vec<SourceGammaEpochCoverage663>,
    pub(crate) support_images: BTreeMap<(RevisionId, SemanticId, RevisionId), Vec<u8>>,
}

impl SourceGammaPreflight663 {
    fn invalid() -> DurabilityError {
        DurabilityError::Protocol {
            offset: 0,
            reason: "GAC1 historical Gamma preflight is malformed or not source-bound",
        }
    }

    pub(crate) fn encode(&self) -> Result<Vec<u8>, DurabilityError> {
        if self.coverage.is_empty() || self.historical_metadata.is_empty() {
            return Err(Self::invalid());
        }
        let mut out = Vec::new();
        out.extend_from_slice(GAMMA_PREFLIGHT_MAGIC663);
        out.extend_from_slice(&self.head.raw().to_le_bytes());
        encode_gamma_bytes663(&mut out, &self.historical_metadata)?;
        encode_gamma_len663(&mut out, self.coverage.len())?;
        let mut previous = None;
        for item in &self.coverage {
            if previous.is_some_and(|last| item.source_revision <= last)
                || item.source_revision > self.head
            {
                return Err(Self::invalid());
            }
            previous = Some(item.source_revision);
            out.extend_from_slice(&item.source_revision.raw().to_le_bytes());
            out.extend_from_slice(&item.effect_id.to_le_bytes());
            out.push(u8::from(item.lineage_floor.is_some()));
            if let Some(floor) = item.lineage_floor {
                out.extend_from_slice(&floor.raw().to_le_bytes());
            }
            for count in item.cardinalities {
                out.extend_from_slice(&count.to_le_bytes());
            }
        }
        encode_gamma_len663(&mut out, self.support_images.len())?;
        for ((source, relation, support_rev), bytes) in &self.support_images {
            if !self
                .coverage
                .iter()
                .any(|item| item.source_revision == *source)
            {
                return Err(Self::invalid());
            }
            let support = kernel_query::SourceGammaSupportImage662::decode(bytes)
                .map_err(|_| Self::invalid())?;
            if support.revision != *support_rev
                || support.relation != *relation
                || support.encode().map_err(|_| Self::invalid())? != *bytes
            {
                return Err(Self::invalid());
            }
            out.extend_from_slice(&source.raw().to_le_bytes());
            out.extend_from_slice(&relation.raw().to_le_bytes());
            out.extend_from_slice(&support_rev.raw().to_le_bytes());
            encode_gamma_bytes663(&mut out, bytes)?;
        }
        if out.len() > GAMMA_PREFLIGHT_MAX663 {
            return Err(Self::invalid());
        }
        Ok(out)
    }

    pub(crate) fn decode(bytes: &[u8]) -> Result<Self, DurabilityError> {
        if bytes.len() > GAMMA_PREFLIGHT_MAX663 || !bytes.starts_with(GAMMA_PREFLIGHT_MAGIC663) {
            return Err(Self::invalid());
        }
        let mut at = 4usize;
        let head = RevisionId::new(read_gamma_u64_663(bytes, &mut at)?);
        let historical_metadata = read_gamma_bytes663(bytes, &mut at)?.to_vec();
        let count = read_gamma_len663(bytes, &mut at)?;
        if count == 0 || count > (bytes.len() - at) / 113 {
            return Err(Self::invalid());
        }
        let mut coverage = Vec::with_capacity(count);
        for _ in 0..count {
            let source_revision = RevisionId::new(read_gamma_u64_663(bytes, &mut at)?);
            let effect_id = read_gamma_u128_663(bytes, &mut at)?;
            let flag = *bytes.get(at).ok_or_else(Self::invalid)?;
            at += 1;
            let lineage_floor = match flag {
                0 => None,
                1 => Some(RevisionId::new(read_gamma_u64_663(bytes, &mut at)?)),
                _ => return Err(Self::invalid()),
            };
            let mut cardinalities = [0; 11];
            for value in &mut cardinalities {
                *value = read_gamma_u64_663(bytes, &mut at)?;
            }
            coverage.push(SourceGammaEpochCoverage663 {
                source_revision,
                effect_id,
                lineage_floor,
                cardinalities,
            });
        }
        let count = read_gamma_len663(bytes, &mut at)?;
        if count > (bytes.len() - at) / 44 {
            return Err(Self::invalid());
        }
        let mut support_images = BTreeMap::new();
        for _ in 0..count {
            let key = (
                RevisionId::new(read_gamma_u64_663(bytes, &mut at)?),
                SemanticId::new(read_gamma_u128_663(bytes, &mut at)?),
                RevisionId::new(read_gamma_u64_663(bytes, &mut at)?),
            );
            let image = read_gamma_bytes663(bytes, &mut at)?.to_vec();
            if support_images.insert(key, image).is_some() {
                return Err(Self::invalid());
            }
        }
        if at != bytes.len() {
            return Err(Self::invalid());
        }
        let decoded = Self {
            head,
            historical_metadata,
            coverage,
            support_images,
        };
        if decoded.encode()? != bytes {
            return Err(Self::invalid());
        }
        Ok(decoded)
    }

    #[cfg(test)]
    pub(crate) fn epoch_count(&self) -> usize {
        self.coverage.len()
    }
    #[cfg(test)]
    pub(crate) fn support_images(
        &self,
    ) -> &BTreeMap<(RevisionId, SemanticId, RevisionId), Vec<u8>> {
        &self.support_images
    }
}

fn encode_gamma_len663(out: &mut Vec<u8>, len: usize) -> Result<(), DurabilityError> {
    out.extend_from_slice(
        &u64::try_from(len)
            .map_err(|_| SourceGammaPreflight663::invalid())?
            .to_le_bytes(),
    );
    Ok(())
}

fn encode_gamma_bytes663(out: &mut Vec<u8>, bytes: &[u8]) -> Result<(), DurabilityError> {
    if bytes.len() > GAMMA_PREFLIGHT_MAX663
        || out
            .len()
            .checked_add(bytes.len() + 8)
            .is_none_or(|n| n > GAMMA_PREFLIGHT_MAX663)
    {
        return Err(SourceGammaPreflight663::invalid());
    }
    encode_gamma_len663(out, bytes.len())?;
    out.extend_from_slice(bytes);
    Ok(())
}

fn read_gamma_bytes663<'a>(bytes: &'a [u8], at: &mut usize) -> Result<&'a [u8], DurabilityError> {
    let len = read_gamma_len663(bytes, at)?;
    let end = at
        .checked_add(len)
        .ok_or_else(SourceGammaPreflight663::invalid)?;
    let result = bytes
        .get(*at..end)
        .ok_or_else(SourceGammaPreflight663::invalid)?;
    *at = end;
    Ok(result)
}

fn read_gamma_len663(bytes: &[u8], at: &mut usize) -> Result<usize, DurabilityError> {
    usize::try_from(read_gamma_u64_663(bytes, at)?).map_err(|_| SourceGammaPreflight663::invalid())
}

fn read_gamma_u64_663(bytes: &[u8], at: &mut usize) -> Result<u64, DurabilityError> {
    let end = at
        .checked_add(8)
        .ok_or_else(SourceGammaPreflight663::invalid)?;
    let raw: [u8; 8] = bytes
        .get(*at..end)
        .ok_or_else(SourceGammaPreflight663::invalid)?
        .try_into()
        .map_err(|_| SourceGammaPreflight663::invalid())?;
    *at = end;
    Ok(u64::from_le_bytes(raw))
}

fn read_gamma_u128_663(bytes: &[u8], at: &mut usize) -> Result<u128, DurabilityError> {
    let end = at
        .checked_add(16)
        .ok_or_else(SourceGammaPreflight663::invalid)?;
    let raw: [u8; 16] = bytes
        .get(*at..end)
        .ok_or_else(SourceGammaPreflight663::invalid)?
        .try_into()
        .map_err(|_| SourceGammaPreflight663::invalid())?;
    *at = end;
    Ok(u128::from_le_bytes(raw))
}

impl DurableRuntime<kernel_revision::RowlessRevisionCandidate> {
    /// One pinned source root, one durable authority, one read-only preflight.
    /// Nonrelation causal values still require lossless persistence before cut.
    pub(crate) fn issue_source_gamma_preflight663(&self) -> Result<Vec<u8>, DurabilityError> {
        let cut = self.issue_source_historical_epoch_content626()?;
        let mut store = self
            .durability
            .lock()
            .map_err(|_| DurabilityError::Poisoned)?;
        let live = self
            .cell
            .snapshot()
            .map_err(|_| SourceGammaPreflight663::invalid())?;
        if !Arc::ptr_eq(&live.root, &cut.binding.pinned.root) {
            return Err(SourceGammaPreflight663::invalid());
        }
        cut.certify_against626(&store)?;
        let historical_metadata = store.issue_historical_generation_metadata660()?;
        store.certify_historical_generation_metadata660(&historical_metadata)?;
        let coverage = cut
            .indices
            .iter()
            .map(|(&source, index)| {
                let effect_id = cut
                    .binding
                    .pinned
                    .root()
                    .historical
                    .retained_schema_epochs
                    .get(&source)
                    .ok_or_else(SourceGammaPreflight663::invalid)?
                    .effect_id;
                Ok(SourceGammaEpochCoverage663::issue(source, effect_id, index))
            })
            .collect::<Result<Vec<_>, DurabilityError>>()?;
        let image = SourceGammaPreflight663 {
            head: cut.binding.pinned.root().revision.id(),
            historical_metadata,
            coverage,
            support_images: cut.source_support_images662()?,
        };
        let bytes = image.encode()?;
        if SourceGammaPreflight663::decode(&bytes)? != image {
            return Err(SourceGammaPreflight663::invalid());
        }
        Ok(bytes)
    }

    pub(crate) fn certify_source_gamma_preflight663(
        &self,
        candidate: &[u8],
    ) -> Result<(), DurabilityError> {
        SourceGammaPreflight663::decode(candidate)?;
        if self.issue_source_gamma_preflight663()? != candidate {
            return Err(SourceGammaPreflight663::invalid());
        }
        Ok(())
    }
}

#[cfg(test)]
mod source_gamma_codec_tests663 {
    use super::*;

    #[test]
    fn cont663_gac1_framing_is_canonical_and_bounded() {
        let epoch = SourceGammaEpochCoverage663 {
            source_revision: RevisionId::new(7),
            effect_id: 41,
            lineage_floor: Some(RevisionId::new(5)),
            cardinalities: [0; 11],
        };
        let image = SourceGammaPreflight663 {
            head: RevisionId::new(9),
            historical_metadata: vec![1, 0, 3],
            coverage: vec![epoch.clone()],
            support_images: BTreeMap::new(),
        };
        let bytes = image.encode().unwrap();
        assert_eq!(SourceGammaPreflight663::decode(&bytes).unwrap(), image);
        for length in 0..bytes.len() {
            assert!(SourceGammaPreflight663::decode(&bytes[..length]).is_err());
        }
        let mut unsorted = image.clone();
        unsorted.coverage.push(SourceGammaEpochCoverage663 {
            source_revision: RevisionId::new(6),
            ..epoch.clone()
        });
        assert!(unsorted.encode().is_err());
        let mut duplicated = image.clone();
        duplicated.coverage.push(epoch);
        assert!(duplicated.encode().is_err());
        let mut noncanonical = bytes.clone();
        noncanonical.push(0);
        assert!(SourceGammaPreflight663::decode(&noncanonical).is_err());
        let mut invalid_flag = bytes;
        invalid_flag[4 + 8 + 8 + 3 + 8 + 8 + 16] = 2;
        assert!(SourceGammaPreflight663::decode(&invalid_flag).is_err());
    }
}
