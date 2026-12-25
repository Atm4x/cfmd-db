use super::{DurableModelDelta, DurableRevisionChange, DurableRevisionEffectRecord};
use kernel_model::{Carrier, CarrierOwner, Value};
use kernel_semantics::{
    CarrierCommitEffect, CarrierInverseRequirement640 as HistoryRequirement676,
    CarrierMutation as HistoryMutation676,
};
use kernel_types::{RevisionId, SemanticId, SemanticRevision};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

struct HistoricalModelFootprint676 {
    touched_entities: BTreeSet<kernel_types::EntityId>,
    lifecycle_barriers: BTreeSet<kernel_types::EntityId>,
    fields: BTreeSet<(SemanticId, kernel_types::EntityId)>,
    carriers: BTreeMap<SemanticId, HistoricalCarrierMembers677>,
    ownership: BTreeMap<kernel_types::EntityId, HistoricalCarrierMembers677>,
}

struct HistoricalCarrierMembers677 {
    members: BTreeSet<kernel_types::EntityId>,
    container_absence: bool,
}

impl HistoricalCarrierMembers677 {
    fn record(
        &mut self,
        inserted: &[kernel_types::EntityId],
        removed: &[kernel_types::EntityId],
        present: bool,
    ) {
        self.members.extend(inserted.iter().copied());
        self.members.extend(removed.iter().copied());
        self.container_absence |= !present;
    }

    fn conflicts(&self, other: &Self) -> bool {
        self.container_absence
            || other.container_absence
            || !self.members.is_disjoint(&other.members)
    }
}

impl HistoricalModelFootprint676 {
    fn from_delta(delta: &DurableModelDelta) -> Self {
        let mut touched_entities = BTreeSet::new();
        let mut lifecycle_barriers = BTreeSet::new();
        let mut fields = BTreeSet::new();
        let mut carriers = BTreeMap::new();
        let mut ownership = BTreeMap::new();
        for patch in &delta.carriers {
            let carrier =
                carriers
                    .entry(patch.carrier)
                    .or_insert_with(|| HistoricalCarrierMembers677 {
                        members: BTreeSet::new(),
                        container_absence: false,
                    });
            carrier.record(&patch.inserted, &patch.removed, patch.target_present);
            touched_entities.extend(patch.inserted.iter().copied());
            touched_entities.extend(patch.removed.iter().copied());
        }
        for patch in &delta.fields {
            touched_entities.insert(patch.owner);
            fields.insert((patch.field, patch.owner));
        }
        lifecycle_barriers.extend(delta.lifecycle_entities_inserted.iter().copied());
        lifecycle_barriers.extend(delta.lifecycle_entities_removed.iter().copied());
        lifecycle_barriers.extend(delta.lifecycle_roots_inserted.iter().copied());
        lifecycle_barriers.extend(delta.lifecycle_roots_removed.iter().copied());
        touched_entities.extend(lifecycle_barriers.iter().copied());
        for patch in &delta.lifecycle_keeps_alive {
            touched_entities.insert(patch.parent);
            touched_entities.extend(patch.inserted.iter().copied());
            touched_entities.extend(patch.removed.iter().copied());
            let parent =
                ownership
                    .entry(patch.parent)
                    .or_insert_with(|| HistoricalCarrierMembers677 {
                        members: BTreeSet::new(),
                        container_absence: false,
                    });
            parent.record(&patch.inserted, &patch.removed, patch.target_present);
        }
        Self {
            touched_entities,
            lifecycle_barriers,
            fields,
            carriers,
            ownership,
        }
    }

    fn exclude_returning_ownership679(
        &mut self,
        returning: &BTreeMap<(kernel_types::EntityId, kernel_types::EntityId), (bool, bool)>,
    ) {
        for (parent, members) in &mut self.ownership {
            members
                .members
                .retain(|child| !returning.contains_key(&(*parent, *child)));
        }
    }

    fn overlaps(&self, other: &Self) -> bool {
        let owned_children = self
            .ownership
            .values()
            .flat_map(|patch| patch.members.iter().copied())
            .collect::<BTreeSet<_>>();
        let other_children = other
            .ownership
            .values()
            .flat_map(|patch| patch.members.iter().copied())
            .collect::<BTreeSet<_>>();
        if !owned_children.is_disjoint(&other_children) {
            return true;
        }
        !self.lifecycle_barriers.is_disjoint(&other.touched_entities)
            || !other.lifecycle_barriers.is_disjoint(&self.touched_entities)
            || !self.fields.is_disjoint(&other.fields)
            || self.carriers.iter().any(|(id, members)| {
                other
                    .carriers
                    .get(id)
                    .is_some_and(|other_members| members.conflicts(other_members))
            })
            || self.ownership.iter().any(|(id, members)| {
                other
                    .ownership
                    .get(id)
                    .is_some_and(|other_members| members.conflicts(other_members))
            })
    }
}

/// Track an overlapping scalar coordinate through authenticated forward and
/// inverse WAL deltas. Endpoint equality alone is insufficient: every step's
/// stored predecessor must equal the prior certified target.
fn historical_returning_fields678(
    forward: &DurableModelDelta,
    reverse: &DurableModelDelta,
) -> Option<
    BTreeMap<
        (SemanticId, kernel_types::EntityId),
        (Option<kernel_model::Value>, Option<kernel_model::Value>),
    >,
> {
    let mut reversed = BTreeMap::new();
    for patch in &reverse.fields {
        if reversed
            .insert((patch.field, patch.owner), &patch.value)
            .is_some()
        {
            return None;
        }
    }
    let mut returning = BTreeMap::new();
    for patch in &forward.fields {
        let key = (patch.field, patch.owner);
        let predecessor = reversed.remove(&key)?;
        if predecessor == &patch.value
            || returning
                .insert(key, (patch.value.clone(), patch.value.clone()))
                .is_some()
        {
            return None;
        }
    }
    if !reversed.is_empty() {
        return None;
    }
    Some(returning)
}

fn historical_advance_returning_fields678(
    states: &mut BTreeMap<
        (SemanticId, kernel_types::EntityId),
        (Option<kernel_model::Value>, Option<kernel_model::Value>),
    >,
    forward: &DurableModelDelta,
    reverse: Option<&DurableModelDelta>,
) -> bool {
    let mut complements = BTreeMap::new();
    if let Some(reverse) = reverse {
        for patch in &reverse.fields {
            let key = (patch.field, patch.owner);
            if states.contains_key(&key) && complements.insert(key, &patch.value).is_some() {
                return false;
            }
        }
    }
    let mut seen = BTreeSet::new();
    for patch in &forward.fields {
        let key = (patch.field, patch.owner);
        let Some((_, expected)) = states.get_mut(&key) else {
            continue;
        };
        if !seen.insert(key)
            || complements.remove(&key) != Some(&expected)
            || patch.value == *expected
        {
            return false;
        }
        *expected = patch.value.clone();
    }
    complements.is_empty()
}

/// Source-issued returning ownership requires a still-existing parent container,
/// exact child coordinates, and WAL-recorded inverse membership at each step.
/// A parent container birth/death is never a returning edge transition.
fn historical_returning_ownership679(
    forward: &DurableModelDelta,
    reverse: &DurableModelDelta,
) -> Option<BTreeMap<(kernel_types::EntityId, kernel_types::EntityId), (bool, bool)>> {
    let mut reverse_by_parent = BTreeMap::new();
    for patch in &reverse.lifecycle_keeps_alive {
        if reverse_by_parent.insert(patch.parent, patch).is_some() {
            return None;
        }
    }
    let mut returning = BTreeMap::new();
    for patch in &forward.lifecycle_keeps_alive {
        let complement = reverse_by_parent.remove(&patch.parent)?;
        if patch.inserted != complement.removed || patch.removed != complement.inserted {
            return None;
        }
        if !patch.target_present || !complement.target_present {
            continue;
        }
        for child in &patch.inserted {
            if returning
                .insert((patch.parent, *child), (true, true))
                .is_some()
            {
                return None;
            }
        }
        for child in &patch.removed {
            if returning
                .insert((patch.parent, *child), (false, false))
                .is_some()
            {
                return None;
            }
        }
    }
    if !reverse_by_parent.is_empty() {
        return None;
    }
    Some(returning)
}

fn historical_advance_returning_ownership679(
    states: &mut BTreeMap<(kernel_types::EntityId, kernel_types::EntityId), (bool, bool)>,
    forward: &DurableModelDelta,
    reverse: Option<&DurableModelDelta>,
) -> bool {
    let mut reverse_by_parent = BTreeMap::new();
    if let Some(reverse) = reverse {
        for patch in &reverse.lifecycle_keeps_alive {
            if reverse_by_parent.insert(patch.parent, patch).is_some() {
                return false;
            }
        }
    }
    let mut seen = BTreeSet::new();
    for patch in &forward.lifecycle_keeps_alive {
        let mut changed = Vec::new();
        for child in &patch.inserted {
            changed.push((*child, true));
        }
        for child in &patch.removed {
            changed.push((*child, false));
        }
        let touches_returning = changed
            .iter()
            .any(|(child, _)| states.contains_key(&(patch.parent, *child)));
        if !touches_returning {
            continue;
        }
        let Some(complement) = reverse_by_parent.get(&patch.parent) else {
            return false;
        };
        if !patch.target_present
            || !complement.target_present
            || patch.inserted != complement.removed
            || patch.removed != complement.inserted
        {
            return false;
        }
        for (child, next) in changed {
            let key = (patch.parent, child);
            if let Some((_, current)) = states.get_mut(&key) {
                if !seen.insert(key) || *current == next {
                    return false;
                }
                *current = next;
            }
        }
    }
    if let Some(reverse) = reverse {
        for patch in &reverse.lifecycle_keeps_alive {
            for child in patch.inserted.iter().chain(patch.removed.iter()) {
                let key = (patch.parent, *child);
                if states.contains_key(&key) && !seen.contains(&key) {
                    return false;
                }
            }
        }
    }
    true
}

/// A derived inverse obligation retains the exact current occurrence and the
/// original preimage. Merged rows are not represented as fabricated Carriers.
pub enum HistoricalMixedObligation1222 {
    Retire {
        current: Arc<Carrier>,
    },
    Reinstate {
        previous: Arc<Carrier>,
    },
    Replace {
        current: Arc<Carrier>,
        previous: Arc<Carrier>,
        restored: Vec<Value>,
    },
}

/// Shared by the source issuer and independent durable causal verification.
/// Records are in oldest-first order; the caller authenticates the endpoints.
pub fn certify_historical_mixed1222<'a>(
    semantic: SemanticRevision,
    requirements: &[HistoryRequirement676],
    forward: &DurableModelDelta,
    reverse: &DurableModelDelta,
    records: impl Iterator<Item = &'a DurableRevisionEffectRecord>,
) -> Option<Vec<HistoricalMixedObligation1222>> {
    let _phase = cfmd_allocator::AllocationPhase::start("historical1222_mixed_certify");
    let original_footprint = HistoricalModelFootprint676::from_delta(forward);
    let reverse_footprint = HistoricalModelFootprint676::from_delta(reverse);
    let mut returning_fields = historical_returning_fields678(forward, reverse)?;
    let mut returning_ownership = historical_returning_ownership679(forward, reverse)?;
    let mut returning = BTreeMap::new();
    let mut reinstated = BTreeSet::new();
    let mut retired_preimages = Vec::new();
    for requirement in requirements {
        match requirement {
            HistoryRequirement676::Retire { current }
            | HistoryRequirement676::Replace { current, .. } => {
                if returning
                    .insert(
                        (current.owner(), current.occurrence()),
                        (Arc::clone(current), Arc::clone(current)),
                    )
                    .is_some()
                {
                    return None;
                }
            }
            HistoryRequirement676::Reinstate { previous } => {
                if !reinstated.insert((previous.owner(), previous.occurrence())) {
                    return None;
                }
                retired_preimages.push((previous.owner(), previous.relation_row()?.clone()));
            }
        }
    }
    for record in records {
        if record.validate_identity().is_err()
            || record.source_revision.raw().checked_add(1) != Some(record.target_revision.raw())
        {
            return None;
        }
        let (world, carrier, delta) = match &record.change {
            DurableRevisionChange::RelationData {
                semantic_revision,
                carrier_effect: Some(carrier),
                ..
            } => (*semantic_revision, Some(carrier), None),
            DurableRevisionChange::MixedRevision {
                semantic_revision,
                carrier_effect,
                model_delta,
                model_complement,
                relation_mutations,
                ..
            } if (carrier_effect.is_some() || relation_mutations.is_empty())
                && (model_delta.is_empty() || model_complement.is_some()) =>
            {
                (
                    *semantic_revision,
                    carrier_effect.as_ref(),
                    Some(model_delta),
                )
            }
            _ => return None,
        };
        if world != semantic {
            return None;
        }
        if let Some(delta) = delta {
            let complement = match &record.change {
                DurableRevisionChange::MixedRevision {
                    model_complement, ..
                } => model_complement.as_deref(),
                _ => None,
            };
            if !historical_advance_returning_fields678(&mut returning_fields, delta, complement) {
                return None;
            }
            if !historical_advance_returning_ownership679(
                &mut returning_ownership,
                delta,
                complement,
            ) {
                return None;
            }
            let mut other = HistoricalModelFootprint676::from_delta(delta);
            other.exclude_returning_ownership679(&returning_ownership);
            other
                .fields
                .retain(|key| !returning_fields.contains_key(key));
            if original_footprint.overlaps(&other) || reverse_footprint.overlaps(&other) {
                return None;
            }
            if let Some(complement) = complement {
                let mut previous = HistoricalModelFootprint676::from_delta(complement);
                previous.exclude_returning_ownership679(&returning_ownership);
                previous
                    .fields
                    .retain(|key| !returning_fields.contains_key(key));
                if original_footprint.overlaps(&previous) || reverse_footprint.overlaps(&previous) {
                    return None;
                }
            }
        }
        let Some(carrier) = carrier else {
            continue;
        };
        if carrier.source_revision() != record.source_revision
            || carrier.target_revision() != record.target_revision
        {
            return None;
        }
        for mutation in carrier.mutations() {
            let introduced = match mutation {
                HistoryMutation676::Create { new } | HistoryMutation676::Update { new, .. } => {
                    Some(new)
                }
                HistoryMutation676::Delete { .. } => None,
            };
            if introduced.is_some_and(|new| {
                retired_preimages
                    .iter()
                    .any(|(owner, row)| *owner == new.owner() && new.relation_row() == Some(row))
            }) && record.intent.client_guard_digest()
                != Some(crate::native_finite_ordinary_guard851(
                    record.source_revision,
                    record.target_revision,
                ))
            {
                return None;
            }
            let identity = match mutation {
                HistoryMutation676::Create { new } => (new.owner(), new.occurrence()),
                HistoryMutation676::Update { source, .. }
                | HistoryMutation676::Delete { source, .. } => (source.owner, source.occurrence),
            };
            if reinstated.contains(&identity) {
                return None;
            }
            let Some((_, expected)) = returning.get_mut(&identity) else {
                continue;
            };
            let HistoryMutation676::Update { source, old, new } = mutation else {
                return None;
            };
            if source.revision != record.source_revision
                || source.owner != identity.0
                || source.occurrence != identity.1
                || old.owner() != identity.0
                || old.occurrence() != identity.1
                || new.owner() != identity.0
                || new.occurrence() != identity.1
                || new.source_revision() != record.target_revision
                || old.source_revision() > record.source_revision
                || old.relation_row() != expected.relation_row()
                || old.semantic_coordinates() != expected.semantic_coordinates()
            {
                return None;
            }
            *expected = Arc::clone(new);
        }
    }
    if returning_ownership
        .values()
        .any(|(original, current)| original != current)
    {
        return None;
    }
    if returning_fields
        .values()
        .any(|(original, current)| original != current)
    {
        return None;
    }
    let mut obligations = Vec::with_capacity(requirements.len());
    for requirement in requirements {
        let obligation = match requirement {
            HistoryRequirement676::Retire { current } => {
                let (_, head) = returning.get(&(current.owner(), current.occurrence()))?;
                if head.relation_row() != current.relation_row()
                    || head.semantic_coordinates() != current.semantic_coordinates()
                {
                    return None;
                }
                HistoricalMixedObligation1222::Retire {
                    current: Arc::clone(head),
                }
            }
            HistoryRequirement676::Reinstate { previous } => {
                HistoricalMixedObligation1222::Reinstate {
                    previous: Arc::clone(previous),
                }
            }
            HistoryRequirement676::Replace { current, previous } => {
                if current.owner() != previous.owner()
                    || current.occurrence() != previous.occurrence()
                {
                    return None;
                }
                let (_, head) = returning.get(&(current.owner(), current.occurrence()))?;
                let (pre, post, latest) = (
                    previous.relation_row()?,
                    current.relation_row()?,
                    head.relation_row()?,
                );
                if pre.len() != post.len() || post.len() != latest.len() {
                    return None;
                }
                let mut restored = latest.clone();
                for (i, (a, b)) in pre.iter().zip(post.iter()).enumerate() {
                    if a != b {
                        if &latest[i] != b {
                            return None;
                        }
                        restored[i] = a.clone();
                    }
                }
                HistoricalMixedObligation1222::Replace {
                    current: Arc::clone(head),
                    previous: Arc::clone(previous),
                    restored,
                }
            }
        };
        let owner = match &obligation {
            HistoricalMixedObligation1222::Retire { current }
            | HistoricalMixedObligation1222::Replace { current, .. } => current.owner(),
            HistoricalMixedObligation1222::Reinstate { previous } => previous.owner(),
        };
        if !matches!(owner, CarrierOwner::Relation(_)) {
            return None;
        }
        obligations.push(obligation);
    }
    Some(obligations)
}

impl HistoricalMixedObligation1222 {
    /// A merged row's typed coordinates are independently reissued by the B1
    /// replay producer. When the restored row is the original preimage, also
    /// require the exact original semantic coordinates here.
    fn matches(
        &self,
        mutation: &HistoryMutation676,
        source_revision: RevisionId,
        target_revision: RevisionId,
    ) -> bool {
        use HistoricalMixedObligation1222 as Obligation;
        let same = |a: &Carrier, b: &Carrier| {
            a.owner() == b.owner()
                && a.occurrence() == b.occurrence()
                && a.relation_row() == b.relation_row()
                && a.semantic_coordinates() == b.semantic_coordinates()
        };
        match (self, mutation) {
            (Obligation::Retire { current }, HistoryMutation676::Delete { source, old }) => {
                source.revision == source_revision
                    && source.owner == current.owner()
                    && source.occurrence == current.occurrence()
                    && same(current, old)
            }
            (Obligation::Reinstate { previous }, HistoryMutation676::Create { new }) => {
                new.owner() == previous.owner()
                    && new.relation_row() == previous.relation_row()
                    && new.semantic_coordinates() == previous.semantic_coordinates()
                    && new.source_revision() == target_revision
                    && new.occurrence() != previous.occurrence()
                    && new.occurrence().slot > previous.occurrence().slot
            }
            (
                Obligation::Replace {
                    current,
                    previous,
                    restored,
                },
                HistoryMutation676::Update { source, old, new },
            ) => {
                source.revision == source_revision
                    && source.owner == current.owner()
                    && source.occurrence == current.occurrence()
                    && same(current, old)
                    && new.owner() == current.owner()
                    && new.occurrence() == current.occurrence()
                    && new.source_revision() == target_revision
                    && new.relation_row() == Some(restored)
                    && (previous.relation_row() != Some(restored)
                        || new.semantic_coordinates() == previous.semantic_coordinates())
            }
            _ => false,
        }
    }
}

pub(crate) fn matches_historical_mixed1222(
    obligations: &[HistoricalMixedObligation1222],
    effect: &CarrierCommitEffect,
    source: RevisionId,
    target: RevisionId,
) -> bool {
    if effect.source_revision() != source
        || effect.target_revision() != target
        || effect.mutations().len() != obligations.len()
    {
        return false;
    }
    let mut matched = vec![false; obligations.len()];
    for mutation in effect.mutations() {
        let Some((index, _)) = obligations
            .iter()
            .enumerate()
            .find(|(i, obligation)| !matched[*i] && obligation.matches(mutation, source, target))
        else {
            return false;
        };
        matched[index] = true;
    }
    matched.into_iter().all(|value| value)
}

/// Independently recompute the affected target-epoch scalar deltas from the
/// original WAL complement and migration program; no caller-issued target
/// patch is trusted. The source migration itself was verified on publication.
pub(crate) fn replay_sparse_epoch_inverse867(
    original_forward: &crate::domain::DurableModelDelta,
    original_reverse: &crate::domain::DurableModelDelta,
    program: &kernel_transport::SchemaMigrationProgram,
) -> Option<(
    crate::domain::DurableModelDelta,
    crate::domain::DurableModelDelta,
)> {
    if original_forward.fields.is_empty()
        || original_forward.fields.len() != original_reverse.fields.len()
        || !original_forward.carriers.is_empty()
        || !original_reverse.carriers.is_empty()
        || !original_forward.lifecycle_entities_inserted.is_empty()
        || !original_reverse.lifecycle_entities_inserted.is_empty()
        || !original_forward.lifecycle_entities_removed.is_empty()
        || !original_reverse.lifecycle_entities_removed.is_empty()
        || !original_forward.lifecycle_roots_inserted.is_empty()
        || !original_reverse.lifecycle_roots_inserted.is_empty()
        || !original_forward.lifecycle_roots_removed.is_empty()
        || !original_reverse.lifecycle_roots_removed.is_empty()
        || !original_forward.lifecycle_keeps_alive.is_empty()
        || !original_reverse.lifecycle_keeps_alive.is_empty()
    {
        return None;
    }
    let mut targets = BTreeMap::new();
    let mut sources = BTreeSet::new();
    for (after, before) in original_forward.fields.iter().zip(&original_reverse.fields) {
        if after.field != before.field
            || after.owner != before.owner
            || after.value == before.value
            || !sources.insert((after.field, after.owner))
        {
            return None;
        }
        let mut found = None;
        for rewrite in program.field_rewrites() {
            if !rewrite.source_fields.contains(&after.field) {
                continue;
            }
            if found.is_some() || rewrite.source_fields.as_slice() != [after.field] {
                return None;
            }
            let evaluate = |value: &Option<kernel_model::Value>| -> Option<kernel_model::Value> {
                let mut inputs = BTreeMap::new();
                inputs.insert(after.field, value.as_ref()?.clone());
                rewrite
                    .transform
                    .evaluate(&kernel_model::Value::Product(inputs.into()))
                    .ok()
            };
            found = Some((
                rewrite.target_field,
                Some(evaluate(&before.value)?),
                Some(evaluate(&after.value)?),
            ));
        }
        let passthrough = program.target().schema.field(after.field).is_some()
            && !program
                .field_rewrites()
                .iter()
                .any(|rewrite| rewrite.target_field == after.field);
        let (field, pre, post) = match found {
            Some(values) if !passthrough => values,
            None if passthrough => (after.field, before.value.clone(), after.value.clone()),
            _ => return None,
        };
        if pre == post || targets.insert((field, after.owner), (pre, post)).is_some() {
            return None;
        }
    }
    let mut forward = crate::domain::DurableModelDelta::default();
    let mut inverse = crate::domain::DurableModelDelta::default();
    for ((field, owner), (pre, post)) in targets {
        forward.fields.push(crate::domain::DurableFieldPatch {
            field,
            owner,
            value: post,
        });
        inverse.fields.push(crate::domain::DurableFieldPatch {
            field,
            owner,
            value: pre,
        });
    }
    Some((forward, inverse))
}
