use cfmd_allocator::{HistoryAllocation, HistoryScratchAllocation};
use kernel_model::{CarrierOwner, Value};
use kernel_semantics::{CarrierCommitEffect, CarrierMutation};
use kernel_types::{RevisionId, SemanticId, StableRowHandle};
use std::borrow::Cow;
use std::sync::Arc;

use super::SourceOccurrenceValueWitness713;

type Row = Vec<Value>;
type Scratch<T> = Vec<T, HistoryScratchAllocation>;

struct Event<'a> {
    handle: StableRowHandle,
    edge: usize,
    mutation: &'a CarrierMutation,
}

/// Sparse historical endpoint edits. Raw changed values borrow the immutable
/// Carrier records; unchanged head rows are not materialized by this owner.
/// The source issuer must separately certify its head and authenticate the chain.
pub struct SourceCarrierOverlay1053<'a> {
    changes: Scratch<(StableRowHandle, Option<&'a Arc<kernel_model::Carrier>>)>,
    len: usize,
}

impl<'a> SourceCarrierOverlay1053<'a> {
    pub fn reverse_from_committed_chain(
        relation: SemanticId,
        head_revision: RevisionId,
        head_len: usize,
        head_order: impl Iterator<Item = StableRowHandle>,
        read_head: impl FnMut(StableRowHandle) -> Option<Option<Cow<'a, [Value]>>>,
        oldest: RevisionId,
        newest_first: &'a [CarrierCommitEffect],
    ) -> Option<Self> {
        Self::reverse_with_order_proof1056(
            relation,
            head_revision,
            head_len,
            read_head,
            oldest,
            newest_first,
            |changes, min_creation| {
                let mut prev = None;
                let mut count = 0usize;
                let mut edits = changes.iter().peekable();
                for h in head_order {
                    if h.generation != 0 || prev.is_some_and(|p| p >= h) {
                        return None;
                    }
                    prev = Some(h);
                    count = count.checked_add(1)?;
                    while edits.peek().is_some_and(|(key, _)| *key < h) {
                        edits.next();
                    }
                    let removed = edits
                        .peek()
                        .is_some_and(|(key, row)| *key == h && row.is_none());
                    if !removed && min_creation.is_some_and(|min| h.slot >= min) {
                        return None;
                    }
                }
                (count == head_len).then_some(())
            },
        )
    }

    /// The source issuer has already established exact generation-zero monotone
    /// B1 order, live cardinality and physical identity. The authenticated net
    /// edits must remove the entire suffix at or above the earliest later birth.
    /// The existing ordered root can prove this by visiting only that suffix.
    pub fn reverse_from_admitted_chain1056(
        head: &crate::RelationBaseWitness,
        read_head: impl FnMut(StableRowHandle) -> Option<Option<Cow<'a, [Value]>>>,
        oldest: RevisionId,
        newest_first: &'a [CarrierCommitEffect],
    ) -> Option<Self> {
        Self::reverse_with_order_proof1056(
            head.relation(),
            head.revision(),
            head.occurrence_count(),
            read_head,
            oldest,
            newest_first,
            |changes, min_creation| {
                if let Some(min) = min_creation {
                    for handle in head.iter_occurrence_handles_in_logical_order().rev() {
                        if handle.slot < min {
                            break;
                        }
                        let index = changes.binary_search_by_key(&handle, |(h, _)| *h).ok()?;
                        if changes[index].1.is_some() {
                            return None;
                        }
                    }
                }
                Some(())
            },
        )
    }

    fn reverse_with_order_proof1056(
        relation: SemanticId,
        head_revision: RevisionId,
        head_len: usize,
        mut read_head: impl FnMut(StableRowHandle) -> Option<Option<Cow<'a, [Value]>>>,
        oldest: RevisionId,
        newest_first: &'a [CarrierCommitEffect],
        prove_order: impl FnOnce(
            &[(StableRowHandle, Option<&'a Arc<kernel_model::Carrier>>)],
            Option<usize>,
        ) -> Option<()>,
    ) -> Option<Self> {
        if oldest > head_revision {
            return None;
        }
        let owner = CarrierOwner::Relation(relation);
        let mut events = Scratch::new_in(HistoryScratchAllocation);
        let mut current = head_revision;
        let mut min_future_creation: Option<usize> = None;
        for (edge, effect) in newest_first.iter().enumerate() {
            if effect.target_revision() != current
                || effect.source_revision() >= current
                || effect.source_revision() < oldest
            {
                return None;
            }
            let mut edge_min_creation: Option<usize> = None;
            for mutation in effect.mutations().iter().filter(|m| m.owner() == owner) {
                let handle = match mutation {
                    CarrierMutation::Create { new } => {
                        if new.source_revision() != current
                            || new.owner() != owner
                            || new.relation_row().is_none()
                        {
                            return None;
                        }
                        let h = new.occurrence();
                        edge_min_creation =
                            Some(edge_min_creation.map_or(h.slot, |x| x.min(h.slot)));
                        h
                    }
                    CarrierMutation::Delete { source, old } => {
                        if source.revision != effect.source_revision()
                            || source.owner != owner
                            || old.owner() != owner
                            || old.occurrence() != source.occurrence
                            || old.source_revision() > effect.source_revision()
                            || old.relation_row().is_none()
                        {
                            return None;
                        }
                        source.occurrence
                    }
                    CarrierMutation::Update { source, old, new } => {
                        if source.revision != effect.source_revision()
                            || source.owner != owner
                            || old.owner() != owner
                            || new.owner() != owner
                            || old.occurrence() != source.occurrence
                            || new.occurrence() != source.occurrence
                            || old.source_revision() > effect.source_revision()
                            || new.source_revision() != current
                            || old.relation_row().is_none()
                            || new.relation_row().is_none()
                        {
                            return None;
                        }
                        source.occurrence
                    }
                };
                // Any occurrence touched by this edge exists at one of its two
                // endpoints, both older than every strictly later creation.
                if handle.generation != 0 || min_future_creation.is_some_and(|m| handle.slot >= m) {
                    return None;
                }
                events.push(Event {
                    handle,
                    edge,
                    mutation,
                });
            }
            if let Some(m) = edge_min_creation {
                min_future_creation = Some(m);
            }
            current = effect.source_revision();
        }
        if current != oldest {
            return None;
        }
        events.sort_unstable_by_key(|event| (event.handle, event.edge));
        let mut changes = Scratch::new_in(HistoryScratchAllocation);
        let mut len = head_len;
        for group in events.chunk_by(|a, b| a.handle == b.handle) {
            let handle = group[0].handle;
            let initial = read_head(handle)?;
            let mut row = initial.as_deref();
            // Only a row obtained from Carrier may escape this loop. An
            // unchanged value borrows HEAD on demand instead of being retained.
            let mut preimage: Option<&'a Arc<kernel_model::Carrier>> = None;
            let mut previous_edge = None;
            for event in group {
                if previous_edge == Some(event.edge) {
                    return None;
                }
                previous_edge = Some(event.edge);
                preimage = match event.mutation {
                    CarrierMutation::Create { new }
                        if row == new.relation_row().map(Vec::as_slice) =>
                    {
                        None
                    }
                    CarrierMutation::Delete { old, .. } if row.is_none() => Some(old),
                    CarrierMutation::Update { old, new, .. }
                        if row == new.relation_row().map(Vec::as_slice) =>
                    {
                        Some(old)
                    }
                    _ => return None,
                };
                row = preimage
                    .and_then(|carrier| carrier.relation_row())
                    .map(Vec::as_slice);
            }
            match (initial.is_some(), row.is_some()) {
                (true, false) => len = len.checked_sub(1)?,
                (false, true) => len = len.checked_add(1)?,
                _ => {}
            }
            if initial.as_deref() != row {
                changes.push((handle, preimage));
            }
        }
        drop(events);
        prove_order(&changes, min_future_creation)?;
        if changes
            .iter()
            .any(|(h, r)| r.is_some() && min_future_creation.is_some_and(|min| h.slot >= min))
        {
            return None;
        }
        Some(Self { changes, len })
    }

    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    pub fn changes(&self) -> impl Iterator<Item = (StableRowHandle, Option<&'a Row>)> + '_ {
        self.changes
            .iter()
            .map(|(handle, carrier)| (*handle, carrier.and_then(|c| c.relation_row())))
    }

    /// Retain only coordinates and the original immutable Carrier payloads.
    /// The backing vector belongs to the historical read lease, not scratch.
    pub fn into_shared1054(self) -> Vec<(StableRowHandle, Option<Arc<Row>>), HistoryAllocation> {
        let mut shared = Vec::with_capacity_in(self.changes.len(), HistoryAllocation);
        shared.extend(self.changes.into_iter().map(|(handle, carrier)| {
            (
                handle,
                carrier.map(|c| c.relation_row_arc().expect("validated relation Carrier")),
            )
        }));
        shared
    }
}

/// Sparse restoration order over an immutable HEAD. Every restored identity
/// belongs to exactly one predecessor forest. Existing rows retain their B1
/// order; no historical rank catalog, physical root, or row copy is built.
#[derive(Debug)]
pub struct SourceHistoricalOrder1110 {
    groups: Vec<(Option<StableRowHandle>, StableRowHandle), HistoryAllocation>,
}

impl SourceHistoricalOrder1110 {
    /// Every new source deletion carries a B1 predecessor. The explicit marker
    /// is essential when a cold HEAD contains only a monotone subsequence of
    /// an originally nonmonotone epoch. Missing authority fails closed.
    pub fn required1110(
        head: &crate::RelationBaseWitness,
        newest_first: &[CarrierCommitEffect],
    ) -> Option<bool> {
        let mut explicit = head.has_explicit_occurrence_order1106();
        for effect in newest_first {
            for mutation in effect.mutations() {
                if let CarrierMutation::Delete { source, .. } = mutation
                    && source.owner == CarrierOwner::Relation(head.relation())
                {
                    explicit |= effect.delete_order_for1110(*source)?.explicit;
                }
            }
        }
        Some(explicit)
    }

    pub fn certify1110(
        head: &crate::RelationBaseWitness,
        endpoint: &SourceCarrierOverlay1053<'_>,
        newest_first: &[CarrierCommitEffect],
    ) -> Option<Self> {
        let _phase = cfmd_allocator::AllocationPhase::start("cont1110_sparse_restore_order");
        let mut restored = Scratch::new_in(HistoryScratchAllocation);
        restored.extend(endpoint.changes().filter_map(|(h, row)| {
            (row.is_some() && !head.contains_occurrence_handle1056(h)).then_some(h)
        }));
        let mut seen = Scratch::new_in(HistoryScratchAllocation);
        seen.resize(restored.len(), false);
        let mut edges = Scratch::new_in(HistoryScratchAllocation);
        for (edge, effect) in newest_first.iter().enumerate() {
            for mutation in effect.mutations() {
                let CarrierMutation::Delete { source, .. } = mutation else {
                    continue;
                };
                if source.owner != CarrierOwner::Relation(head.relation()) {
                    continue;
                }
                let Ok(index) = restored.binary_search(&source.occurrence) else {
                    continue;
                };
                let proof = effect.delete_order_for1110(*source)?;
                if std::mem::replace(&mut seen[index], true) {
                    return None;
                }
                edges.push((
                    proof.predecessor,
                    std::cmp::Reverse(edge),
                    source.occurrence,
                ));
            }
        }
        if seen.iter().any(|&present| !present) {
            return None;
        }
        // Undoing a deletion inserts immediately after its then-live predecessor.
        // Siblings deleted earlier in forward time precede later deletions.
        edges.sort_unstable();
        if edges
            .windows(2)
            .any(|pair| pair[0].0 == pair[1].0 && pair[0].1 == pair[1].1)
        {
            return None;
        }
        let children = |anchor| {
            let lo = edges.partition_point(|entry| entry.0 < anchor);
            let hi = edges.partition_point(|entry| entry.0 <= anchor);
            &edges[lo..hi]
        };
        let mut groups = Vec::with_capacity_in(restored.len(), HistoryAllocation);
        let mut stack = Scratch::new_in(HistoryScratchAllocation);
        for siblings in edges.chunk_by(|a, b| a.0 == b.0) {
            let anchor = siblings[0].0;
            if let Some(handle) = anchor {
                if restored.binary_search(&handle).is_ok() {
                    continue;
                }
                if !head.contains_occurrence_handle1056(handle)
                    || endpoint
                        .changes
                        .binary_search_by_key(&handle, |(h, _)| *h)
                        .ok()
                        .is_some_and(|i| endpoint.changes[i].1.is_none())
                {
                    return None;
                }
            }
            stack.extend(siblings.iter().rev().map(|entry| entry.2));
            while let Some(handle) = stack.pop() {
                groups.push((anchor, handle));
                stack.extend(children(Some(handle)).iter().rev().map(|entry| entry.2));
            }
        }
        // Each child has exactly one parent. A cycle cannot be reached from a
        // valid root and is therefore rejected by exact coverage.
        if groups.len() != restored.len() {
            return None;
        }
        Some(Self { groups })
    }

    pub fn after1110(
        &self,
        anchor: Option<StableRowHandle>,
    ) -> impl Iterator<Item = StableRowHandle> + '_ {
        let lo = self.groups.partition_point(|entry| entry.0 < anchor);
        let hi = self.groups.partition_point(|entry| entry.0 <= anchor);
        self.groups[lo..hi].iter().map(|entry| entry.1)
    }

    pub fn placements1110(
        &self,
    ) -> impl Iterator<Item = (Option<StableRowHandle>, StableRowHandle, usize)> + '_ {
        self.groups
            .iter()
            .enumerate()
            .map(|(i, &(anchor, child))| (anchor, child, i + 1))
    }
}

/// The same sparse replay over a fully bound witness, for callers that already
/// own one. The historical runtime uses the overlay with its direct B1 reader.
pub struct SourceCarrierEndpoint1053<'a> {
    head: &'a SourceOccurrenceValueWitness713,
    overlay: SourceCarrierOverlay1053<'a>,
}

impl<'a> SourceCarrierEndpoint1053<'a> {
    pub fn reverse_from_committed_chain(
        head: &'a SourceOccurrenceValueWitness713,
        oldest: RevisionId,
        newest_first: &'a [CarrierCommitEffect],
    ) -> Option<Self> {
        if !head
            .logical_order()
            .iter()
            .copied()
            .eq(head.rows().keys().copied())
        {
            return None;
        }
        let overlay = SourceCarrierOverlay1053::reverse_from_committed_chain(
            head.relation(),
            head.revision(),
            head.rows().len(),
            head.logical_order().iter().copied(),
            |h| Some(head.rows().get(&h).map(|r| Cow::Borrowed(r.as_slice()))),
            oldest,
            newest_first,
        )?;
        Some(Self { head, overlay })
    }
    pub fn len(&self) -> usize {
        self.overlay.len()
    }
    pub fn is_empty(&self) -> bool {
        self.overlay.is_empty()
    }

    /// Ordered merge with borrowed HEAD, without an intermediate row catalog.
    pub fn rows(&self) -> impl Iterator<Item = (StableRowHandle, &'a Row)> + '_ {
        let mut head = self.head.rows().iter().peekable();
        let mut changed = self.overlay.changes().peekable();
        std::iter::from_fn(move || {
            loop {
                match (head.peek(), changed.peek()) {
                    (Some((h, _)), Some((c, _))) if **h < *c => {
                        return head.next().map(|(h, row)| (*h, row));
                    }
                    (Some((h, _)), Some((c, _))) if **h == *c => {
                        head.next();
                    }
                    (Some(_), None) => return head.next().map(|(h, row)| (*h, row)),
                    (None, None) => return None,
                    _ => {}
                }
                if let Some((h, Some(row))) = changed.next() {
                    return Some((h, row));
                }
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        RelExpr, RelationBaseWitness, SourceCarrierLineage714, SourceCarrierOrder715,
        SourceGammaSupportImage662,
    };
    use kernel_model::Carrier;
    use kernel_schema::{
        RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment,
        TypeExpr,
    };
    use kernel_semantics::{EquivalenceModule, SemanticRegistry, SourceOccurrenceHandle};
    use kernel_types::{SchemaRevisionId, SemanticEnvId, SemanticId};
    use std::sync::Arc;

    fn fixture() -> (SemanticId, SemanticContext, SemanticRegistry) {
        let relation = SemanticId::new(1053001);
        let eq = SemanticId::new(1053002);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1053));
        environment.pin_module(eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(1053));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::Text)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![eq],
                },
            })
            .unwrap();
        (
            relation,
            SemanticContext {
                schema,
                environment,
            },
            registry,
        )
    }
    fn handle(slot: usize) -> StableRowHandle {
        StableRowHandle {
            slot,
            generation: 0,
        }
    }
    fn row(slot: usize, rev: usize) -> Row {
        vec![Value::Text(
            if (slot + rev) % 2 == 0 {
                "Alpha"
            } else {
                "alpha"
            }
            .into(),
        )]
    }
    fn witness(
        relation: SemanticId,
        ctx: &SemanticContext,
        reg: &SemanticRegistry,
        rev: usize,
        mask: usize,
    ) -> SourceOccurrenceValueWitness713 {
        let slots = (0..3).filter(|s| mask & (1 << s) != 0).collect::<Vec<_>>();
        let handles = slots.iter().copied().map(handle).collect::<Vec<_>>();
        let rows = slots.iter().map(|s| row(*s, rev)).collect::<Vec<_>>();
        let base = RelationBaseWitness::build_with_occurrence_handles(
            RevisionId::new(rev as u64),
            relation,
            &rows,
            &handles,
            RelExpr::Scan(relation).typecheck(ctx, reg).unwrap(),
            ctx,
            reg,
        )
        .unwrap();
        let support = SourceGammaSupportImage662::issue(&base.support_witness()).unwrap();
        SourceOccurrenceValueWitness713::bind_source(&support, &handles, ctx, reg, |h| {
            Some(row(h.slot, rev))
        })
        .unwrap()
    }
    fn edge(relation: SemanticId, rev: usize, from: usize, to: usize) -> CarrierCommitEffect {
        let r0 = RevisionId::new(rev as u64);
        let r1 = RevisionId::new(rev as u64 + 1);
        let owner = CarrierOwner::Relation(relation);
        let c = |slot, rev: usize| {
            Arc::new(Carrier::new_relation_occurrence(
                relation,
                Arc::new(row(slot, rev)),
                RevisionId::new(rev as u64),
                handle(slot),
                Arc::from([]),
            ))
        };
        let mut mutations = Vec::new();
        for slot in (0..3).rev() {
            let source = SourceOccurrenceHandle::new(r0, owner, handle(slot));
            match (from & (1 << slot) != 0, to & (1 << slot) != 0) {
                (false, true) => mutations.push(CarrierMutation::Create {
                    new: c(slot, rev + 1),
                }),
                (true, false) => mutations.push(CarrierMutation::Delete {
                    source,
                    old: c(slot, rev),
                }),
                (true, true) => mutations.push(CarrierMutation::Update {
                    source,
                    old: c(slot, rev),
                    new: c(slot, rev + 1),
                }),
                _ => {}
            }
        }
        CarrierCommitEffect::new(r0, r1, mutations)
    }
    #[test]
    fn cont1053_sparse_endpoint_exhaustive_order_and_raw_collision_parity() {
        let (relation, ctx, reg) = fixture();
        let heads = (0..8)
            .map(|mask| witness(relation, &ctx, &reg, 4, mask))
            .collect::<Vec<_>>();
        let mut accepted = 0;
        let mut rejected = 0;
        for a in 0..8 {
            for b in 0..8 {
                for c in 0..8 {
                    for d in 0..8 {
                        let head = &heads[d];
                        let chain = [
                            edge(relation, 3, c, d),
                            edge(relation, 2, b, c),
                            edge(relation, 1, a, b),
                        ];
                        let old = SourceCarrierLineage714::reverse_from_committed_chain(
                            head,
                            RevisionId::new(1),
                            &chain,
                        )
                        .and_then(|lineage| SourceCarrierOrder715::certify(head, lineage));
                        let new = SourceCarrierEndpoint1053::reverse_from_committed_chain(
                            head,
                            RevisionId::new(1),
                            &chain,
                        );
                        let rows = head.rows().values().cloned().collect::<Vec<_>>();
                        let handles = head.logical_order();
                        let b1 = RelationBaseWitness::build_with_occurrence_handles(
                            head.revision(),
                            relation,
                            &rows,
                            handles,
                            RelExpr::Scan(relation).typecheck(&ctx, &reg).unwrap(),
                            &ctx,
                            &reg,
                        )
                        .unwrap();
                        let admitted = SourceCarrierOverlay1053::reverse_from_admitted_chain1056(
                            &b1,
                            |h| Some(head.rows().get(&h).map(|r| Cow::Borrowed(r.as_slice()))),
                            RevisionId::new(1),
                            &chain,
                        );
                        assert_eq!(
                            new.is_some(),
                            admitted.is_some(),
                            "admitted {a:b}->{b:b}->{c:b}->{d:b}"
                        );
                        if let (Some(new), Some(admitted)) = (&new, admitted) {
                            assert_eq!(new.len(), admitted.len());
                            assert!(new.overlay.changes().eq(admitted.changes()));
                        }
                        assert_eq!(old.is_some(), new.is_some(), "{a:b}->{b:b}->{c:b}->{d:b}");
                        if let (Some(old), Some(new)) = (old, new) {
                            accepted += 1;
                            let expected = &old.lineage().states()[&RevisionId::new(1)];
                            assert_eq!(new.len(), expected.len());
                            assert!(new.rows().eq(expected.iter().map(|(h, r)| (*h, r))));
                        } else {
                            rejected += 1;
                        }
                    }
                }
            }
        }
        assert_eq!(accepted + rejected, 4096);
        assert!(accepted > 0 && rejected > 0);
        println!("endpoint exhaustive accepted={accepted} rejected={rejected}");
    }
    #[test]
    fn cont1053_rejects_bad_payload_duplicate_gap_and_forged_birth() {
        let (relation, ctx, reg) = fixture();
        let head = witness(relation, &ctx, &reg, 4, 3);
        let good = edge(relation, 3, 1, 3);
        let target = RevisionId::new(3);
        assert!(
            SourceCarrierEndpoint1053::reverse_from_committed_chain(
                &head,
                target,
                std::slice::from_ref(&good)
            )
            .is_some()
        );
        assert!(
            SourceCarrierEndpoint1053::reverse_from_committed_chain(
                &head,
                RevisionId::new(2),
                std::slice::from_ref(&good)
            )
            .is_none()
        );
        let mut dup = good.mutations().to_vec();
        dup.push(dup[0].clone());
        let dup = CarrierCommitEffect::new(target, head.revision(), dup);
        assert!(
            SourceCarrierEndpoint1053::reverse_from_committed_chain(&head, target, &[dup])
                .is_none()
        );
        let wrong = Arc::new(Carrier::new_relation_occurrence(
            relation,
            Arc::new(vec![Value::Text("different".into())]),
            head.revision(),
            handle(1),
            Arc::from([]),
        ));
        let wrong = CarrierCommitEffect::new(
            target,
            head.revision(),
            vec![CarrierMutation::Create { new: wrong }],
        );
        assert!(
            SourceCarrierEndpoint1053::reverse_from_committed_chain(&head, target, &[wrong])
                .is_none()
        );
        // A lower creation slot cannot precede an untouched high slot.
        let high = witness(relation, &ctx, &reg, 4, 5);
        let forged = edge(relation, 3, 4, 5);
        assert!(
            SourceCarrierEndpoint1053::reverse_from_committed_chain(&high, target, &[forged])
                .is_none()
        );
    }

    #[test]
    fn cont1110_sparse_predecessor_forest_matches_exact_vector_oracle() {
        use kernel_semantics::CarrierDeleteOrder1110;
        let (relation, ctx, reg) = fixture();
        let ty = RelExpr::Scan(relation).typecheck(&ctx, &reg).unwrap();
        let mut seed = 0xb48f_f2ae_a50b_c239_u64;
        let mut random = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        let payload =
            |slot: usize, rev: usize| vec![Value::Text(format!("row-{slot}-{rev}").into())];
        let mut checked = 0;
        let mut collapsed = 0;
        for case in 0..512 {
            let mut slots = (0..12).collect::<Vec<_>>();
            for i in (1..slots.len()).rev() {
                slots.swap(i, random() as usize % (i + 1));
            }
            let mut live = slots
                .into_iter()
                .map(|slot| (handle(slot), payload(slot, 0)))
                .collect::<Vec<_>>();
            let mut frontier = 12;
            let mut states = vec![live.clone()];
            let mut effects = Vec::new();
            for revision in 1..=7 {
                let r0 = RevisionId::new(revision as u64);
                let r1 = RevisionId::new(revision as u64 + 1);
                let mut mutations = Vec::new();
                let mut order = Vec::new_in(cfmd_allocator::MetadataAllocation);
                let mut next = Vec::new();
                let explicit = live.windows(2).any(|pair| pair[0].0 > pair[1].0);
                for (i, (h, row)) in live.iter().enumerate() {
                    let old = || {
                        Arc::new(Carrier::new_relation_occurrence(
                            relation,
                            Arc::new(row.clone()),
                            r0,
                            *h,
                            Arc::from([]),
                        ))
                    };
                    let source =
                        SourceOccurrenceHandle::new(r0, CarrierOwner::Relation(relation), *h);
                    match random() % 5 {
                        0 | 1 => {
                            mutations.push(CarrierMutation::Delete { source, old: old() });
                            order.push(CarrierDeleteOrder1110 {
                                source,
                                predecessor: i.checked_sub(1).map(|p| live[p].0),
                                explicit,
                            });
                        }
                        2 => {
                            let value = payload(h.slot, revision);
                            mutations.push(CarrierMutation::Update {
                                source,
                                old: old(),
                                new: Arc::new(Carrier::new_relation_occurrence(
                                    relation,
                                    Arc::new(value.clone()),
                                    r1,
                                    *h,
                                    Arc::from([]),
                                )),
                            });
                            next.push((*h, value));
                        }
                        _ => next.push((*h, row.clone())),
                    }
                }
                for _ in 0..(random() % 4) {
                    let h = handle(frontier);
                    frontier += 1;
                    let value = payload(h.slot, revision);
                    mutations.push(CarrierMutation::Create {
                        new: Arc::new(Carrier::new_relation_occurrence(
                            relation,
                            Arc::new(value.clone()),
                            r1,
                            h,
                            Arc::from([]),
                        )),
                    });
                    next.push((h, value));
                }
                // The mutation vector is not a logical order proof.
                for i in (1..mutations.len()).rev() {
                    mutations.swap(i, random() as usize % (i + 1));
                }
                effects.push(
                    CarrierCommitEffect::new(r0, r1, mutations)
                        .with_delete_order1110(order)
                        .unwrap(),
                );
                live = next;
                states.push(live.clone());
            }
            let handles = live.iter().map(|(h, _)| *h).collect::<Vec<_>>();
            let rows = live.iter().map(|(_, r)| r.clone()).collect::<Vec<_>>();
            let head = RelationBaseWitness::build_with_occurrence_frontier719(
                RevisionId::new(8),
                relation,
                &rows,
                &handles,
                frontier,
                ty.clone(),
                &ctx,
                &reg,
                None,
            )
            .unwrap();
            let by_id = live
                .iter()
                .map(|(h, row)| (*h, row))
                .collect::<std::collections::BTreeMap<_, _>>();
            for target in 0..7 {
                let chain = effects[target..].iter().rev().cloned().collect::<Vec<_>>();
                let endpoint = SourceCarrierOverlay1053::reverse_from_admitted_chain1056(
                    &head,
                    |h| Some(by_id.get(&h).map(|r| Cow::Borrowed(r.as_slice()))),
                    RevisionId::new(target as u64 + 1),
                    &chain,
                )
                .unwrap();
                let required = SourceHistoricalOrder1110::required1110(&head, &chain).unwrap();
                if required && !head.has_explicit_occurrence_order1106() {
                    collapsed += 1;
                }
                let order =
                    SourceHistoricalOrder1110::certify1110(&head, &endpoint, &chain).unwrap();
                let edits = endpoint
                    .changes()
                    .collect::<std::collections::BTreeMap<_, _>>();
                let mut actual = Vec::new();
                let emit_restored = |anchor, actual: &mut Vec<(StableRowHandle, Row)>| {
                    for h in order.after1110(anchor) {
                        actual.push((h, edits[&h].unwrap().clone()));
                    }
                };
                emit_restored(None, &mut actual);
                for (h, row) in &live {
                    match edits.get(h) {
                        Some(Some(r)) => actual.push((*h, (*r).clone())),
                        Some(None) => {}
                        None => actual.push((*h, row.clone())),
                    }
                    emit_restored(Some(*h), &mut actual);
                }
                assert_eq!(actual, states[target], "case {case} target {target}");
                assert_eq!(actual.len(), endpoint.len());
                checked += 1;
            }
        }
        assert!(collapsed > 0);
        println!("CONT1110_ORDER_ORACLE,checked={checked},cold_collapsed={collapsed},PASS");
    }
}
