use std::collections::{BTreeMap, BTreeSet};

use sha2::{Digest, Sha256};

use crate::{
    CanonicalRowKey, RelExpr, RelQueryError, RelationDelta, SourceGammaSupportImage662,
    SourceGammaSupportKind662,
};

pub type SourceQuotientMasses711 =
    BTreeMap<kernel_types::SemanticId, BTreeMap<CanonicalRowKey, u64>>;

/// Source-class replay certificate. It never chooses a member of a noninjective
/// quotient class and therefore does not claim to recover occurrence identities
/// or materialized operator state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceQuotientMassReplay711 {
    initial_revision: kernel_types::RevisionId,
    revision: kernel_types::RevisionId,
    verified_steps: usize,
    masses: SourceQuotientMasses711,
    chronology_digest: [u8; 32],
}

impl SourceQuotientMassReplay711 {
    pub fn revision(&self) -> kernel_types::RevisionId {
        self.revision
    }
    pub fn initial_revision(&self) -> kernel_types::RevisionId {
        self.initial_revision
    }
    pub fn verified_steps(&self) -> usize {
        self.verified_steps
    }
    pub fn masses(&self) -> &SourceQuotientMasses711 {
        &self.masses
    }
    pub fn chronology_digest(&self) -> [u8; 32] {
        self.chronology_digest
    }

    pub fn replay(
        relations: &BTreeSet<kernel_types::SemanticId>,
        initial_revision: kernel_types::RevisionId,
        initial_images: &[SourceGammaSupportImage662],
        transitions: &[(
            kernel_types::RevisionId,
            BTreeMap<kernel_types::SemanticId, RelationDelta>,
            Vec<SourceGammaSupportImage662>,
        )],
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, RelQueryError> {
        let invalid = || RelQueryError::InconsistentIncrementalDelta;
        let mut masses = decode_quotient_images711(
            relations,
            initial_images,
            initial_revision,
            context,
            registry,
        )?;
        let mut hash = Sha256::new();
        hash.update(b"CFMD-source-quotient-masses-711-v1");
        hash.update(context.revision().schema.raw().to_le_bytes());
        hash.update(context.revision().environment.raw().to_le_bytes());
        hash.update(initial_revision.raw().to_le_bytes());
        hash_masses711(&mut hash, &masses);
        let mut previous = initial_revision;
        for (revision, deltas, images) in transitions {
            if *revision <= previous
                || deltas.is_empty()
                || deltas.keys().any(|id| !relations.contains(id))
            {
                return Err(invalid());
            }
            let issued =
                decode_quotient_images711(relations, images, *revision, context, registry)?;
            certify_quotient_step711(&mut masses, deltas, &issued, context, registry)?;
            hash.update(revision.raw().to_le_bytes());
            hash_masses711(&mut hash, &masses);
            previous = *revision;
        }
        Ok(Self {
            initial_revision,
            revision: previous,
            verified_steps: transitions.len(),
            masses,
            chronology_digest: hash.finalize().into(),
        })
    }
}

fn hash_masses711(hash: &mut Sha256, masses: &SourceQuotientMasses711) {
    hash.update((masses.len() as u64).to_le_bytes());
    for (relation, classes) in masses {
        hash.update(relation.raw().to_le_bytes());
        hash.update((classes.len() as u64).to_le_bytes());
        for (key, mass) in classes {
            let encoded = kernel_semantics::encode_canonical_eq_key_tuple(key);
            hash.update((encoded.len() as u64).to_le_bytes());
            hash.update(encoded);
            hash.update(mass.to_le_bytes());
        }
    }
}

pub(super) fn decode_quotient_images711(
    relations: &BTreeSet<kernel_types::SemanticId>,
    images: &[SourceGammaSupportImage662],
    at: kernel_types::RevisionId,
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<SourceQuotientMasses711, RelQueryError> {
    let invalid = || RelQueryError::InconsistentIncrementalDelta;
    if relations.is_empty() || images.len() != relations.len() {
        return Err(invalid());
    }
    let mut all = BTreeMap::new();
    let mut previous_relation = None;
    for image in images {
        if !relations.contains(&image.relation)
            || previous_relation.is_some_and(|last| image.relation <= last)
            || image.revision > at
            || image.schema_revision != context.revision().schema
            || image.environment_revision != context.revision().environment
            || image.encode().is_err()
        {
            return Err(invalid());
        }
        previous_relation = Some(image.relation);
        let ty = RelExpr::Scan(image.relation).typecheck(context, registry)?;
        if !matches!(ty.semantics, kernel_schema::RelationSemantics::Bag { .. }) {
            return Err(invalid());
        }
        let equivalences = super::relation_column_equivalences(&ty);
        let classes = match &image.support {
            SourceGammaSupportKind662::Current { classes, .. } => classes
                .iter()
                .map(|(key, handles)| (key, handles.len() as u64))
                .collect::<Vec<_>>(),
            SourceGammaSupportKind662::Historical { classes } => classes
                .iter()
                .map(|(key, mass)| (key, *mass))
                .collect::<Vec<_>>(),
        };
        let mut counts = BTreeMap::new();
        for (encoded, mass) in classes {
            if mass == 0 {
                return Err(invalid());
            }
            let keys =
                kernel_semantics::decode_canonical_eq_key_tuple(encoded).map_err(|_| invalid())?;
            if keys.len() != ty.columns.len()
                || kernel_semantics::encode_canonical_eq_key_tuple(&keys) != *encoded
            {
                return Err(invalid());
            }
            for (key, eq) in keys.iter().zip(equivalences) {
                let primitive = registry
                    .resolve_primitive_equivalence(context, *eq)
                    .map_err(|_| invalid())?
                    .ok_or_else(invalid)?;
                let matches_domain = match key {
                    kernel_semantics::CanonicalEqKey::TextAsciiCaseInsensitive(value) => {
                        matches!(
                            primitive.contract(),
                            kernel_semantics::EquivalenceModule::TextAsciiCaseInsensitive
                        ) && *value == value.to_ascii_lowercase()
                    }
                    _ => primitive.canonical_section(key).is_some(),
                };
                if !matches_domain {
                    return Err(invalid());
                }
            }
            if counts.insert(keys.into(), mass).is_some() {
                return Err(invalid());
            }
        }
        all.insert(image.relation, counts);
    }
    Ok(all)
}

pub(super) fn certify_quotient_step711(
    current: &mut SourceQuotientMasses711,
    deltas: &BTreeMap<kernel_types::SemanticId, RelationDelta>,
    expected: &SourceQuotientMasses711,
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<(), RelQueryError> {
    let invalid = || RelQueryError::InconsistentIncrementalDelta;
    if current.keys().ne(expected.keys()) || deltas.keys().any(|id| !current.contains_key(id)) {
        return Err(invalid());
    }
    for (relation, delta) in deltas {
        let ty = RelExpr::Scan(*relation).typecheck(context, registry)?;
        if ty != delta.result_type {
            return Err(invalid());
        }
        let eqs = super::relation_column_equivalences(&ty);
        let counts = current.get_mut(relation).ok_or_else(invalid)?;
        for removed in &delta.removed {
            let key = crate::canonical_row_key(removed, eqs, context, registry)?;
            let count = counts.get_mut(&key).ok_or_else(invalid)?;
            *count = count.checked_sub(1).ok_or_else(invalid)?;
            if *count == 0 {
                counts.remove(&key);
            }
        }
        for inserted in &delta.inserted {
            let key = crate::canonical_row_key(inserted, eqs, context, registry)?;
            let count = counts.entry(key).or_default();
            *count = count.checked_add(1).ok_or_else(invalid)?;
        }
    }
    if current != expected {
        return Err(invalid());
    }
    Ok(())
}
