//! Historical Γ support, deliberately independent of
//! ordered occurrence roots, historical entity buckets and StableRowHandle.
//! The retained formation-world validator consumes only canonical class masses.
use super::{CanonicalRowKey, RelQueryError, RelationBaseWitness, RelationDelta};
use crate::RelType;
use cfmd_allocator::PayloadBox;
use kernel_persistent::PersistentOrdMap;
use kernel_schema::{RelationSemantics, SemanticContext};
use kernel_semantics::{CompiledEquivalence, SchemaBinding, SemanticRegistry};
use kernel_types::{RevisionId, SemanticId};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompactHistoricalGammaSupport {
    revision: RevisionId,
    relation: SemanticId,
    contract: PayloadBox<HistoricalGammaContract1114>,
    masses: PersistentOrdMap<CanonicalRowKey, usize>,
}

#[derive(Debug, PartialEq, Eq)]
struct HistoricalGammaContract1114 {
    result_type: RelType,
    semantic_context: SchemaBinding,
    canonicalizers: Vec<CompiledEquivalence>,
}

impl CompactHistoricalGammaSupport {
    pub(super) const fn source_revision662(&self) -> RevisionId {
        self.revision
    }

    pub(super) fn source_masses662(&self) -> impl Iterator<Item = (&CanonicalRowKey, usize)> {
        self.masses.iter().map(|(key, mass)| (key, *mass))
    }

    pub(super) const fn relation(&self) -> SemanticId {
        self.relation
    }

    pub(super) fn result_type(&self) -> &RelType {
        &self.contract.result_type
    }

    pub(super) fn semantic_context(&self) -> &SemanticContext {
        self.contract.semantic_context.context()
    }

    fn source_contract1114(
        source: &RelationBaseWitness,
    ) -> PayloadBox<HistoricalGammaContract1114> {
        PayloadBox::new(HistoricalGammaContract1114 {
            result_type: source.result_type.clone(),
            semantic_context: source.semantic_context.clone(),
            canonicalizers: source.canonicalizers.clone(),
        })
    }

    pub(super) fn empty_from(source: &RelationBaseWitness, revision: RevisionId) -> Self {
        Self {
            revision,
            relation: source.relation,
            contract: Self::source_contract1114(source),
            masses: PersistentOrdMap::default(),
        }
    }

    pub(super) fn project(source: &RelationBaseWitness) -> Self {
        let entries = source
            .occurrences
            .iter()
            .map(|(key, bucket)| (key.clone(), bucket.len()))
            .collect::<Vec<_>>();
        let masses = PersistentOrdMap::from_sorted_unique_owned(entries)
            .expect("source occurrence classes are sorted and unique");
        Self {
            revision: source.revision,
            relation: source.relation,
            contract: Self::source_contract1114(source),
            masses,
        }
    }

    fn key(&self, row: &crate::Row) -> Result<CanonicalRowKey, RelQueryError> {
        if row.len() != self.contract.canonicalizers.len() {
            return Err(RelQueryError::EquivalenceArityMismatch);
        }
        row.iter()
            .zip(&self.contract.canonicalizers)
            .map(|(value, eq)| eq.canonical_key(value).map_err(Into::into))
            .collect()
    }

    pub(super) fn gamma_class_mass1154(&self, row: &crate::Row) -> Result<usize, RelQueryError> {
        Ok(self.masses.get(&self.key(row)?).copied().unwrap_or(0))
    }

    pub(super) fn validate_exact_delta(&self, delta: &RelationDelta) -> Result<(), RelQueryError> {
        self.transition(self.revision, delta).map(|_| ())
    }

    pub(super) fn transition(
        &self,
        target: RevisionId,
        delta: &RelationDelta,
    ) -> Result<Self, RelQueryError> {
        self.transition_rows(target, &delta.removed, &delta.inserted, &delta.result_type)
    }

    pub(super) fn transition_rows(
        &self,
        target: RevisionId,
        removed_rows: &[crate::Row],
        inserted_rows: &[crate::Row],
        result_type: &RelType,
    ) -> Result<Self, RelQueryError> {
        if result_type != self.result_type() {
            return Err(RelQueryError::TypeMismatch);
        }
        let mut counts = std::collections::BTreeMap::<CanonicalRowKey, (usize, usize)>::new();
        for row in removed_rows {
            let key = self.key(row)?;
            let pair = counts.entry(key).or_default();
            pair.0 = pair
                .0
                .checked_add(1)
                .ok_or(RelQueryError::DerivedIdentityExhausted)?;
        }
        for row in inserted_rows {
            let key = self.key(row)?;
            let pair = counts.entry(key).or_default();
            pair.1 = pair
                .1
                .checked_add(1)
                .ok_or(RelQueryError::DerivedIdentityExhausted)?;
        }
        let changes = counts.into_iter().collect::<Vec<_>>();
        let mut next = self.clone();
        let valid =
            next.masses
                .try_patch_sorted_by(&changes, |_, previous, &(removed, inserted)| {
                    let after_removal = previous
                        .copied()
                        .unwrap_or(0)
                        .checked_sub(removed)
                        .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                    let after = after_removal
                        .checked_add(inserted)
                        .ok_or(RelQueryError::DerivedIdentityExhausted)?;
                    if matches!(self.result_type().semantics, RelationSemantics::Set { .. })
                        && after > 1
                    {
                        return Err(RelQueryError::InconsistentIncrementalDelta);
                    }
                    Ok((after != 0).then_some(after))
                })?;
        if !valid {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        next.revision = target;
        Ok(next)
    }

    pub(super) fn rewind_exact(
        &self,
        target: RevisionId,
        forward: &RelationDelta,
    ) -> Result<Self, RelQueryError> {
        self.rewind_exact_rows(
            target,
            &forward.inserted,
            &forward.removed,
            &forward.result_type,
        )
    }

    pub(super) fn rewind_exact_rows(
        &self,
        target: RevisionId,
        forward_inserted: &[crate::Row],
        forward_removed: &[crate::Row],
        result_type: &RelType,
    ) -> Result<Self, RelQueryError> {
        self.transition_rows(target, forward_inserted, forward_removed, result_type)
    }

    pub(super) fn total_mass(&self) -> usize {
        self.masses.values().copied().sum()
    }

    pub(super) fn matches_gamma(&self, witness: &RelationBaseWitness) -> bool {
        self.relation == witness.relation
            && self.result_type() == &witness.result_type
            && self.semantic_context() == witness.semantic_context.context()
            && self.source_masses662().eq(witness
                .occurrences
                .iter()
                .map(|(key, bucket)| (key, bucket.len())))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{RelExpr, Value};
    use kernel_schema::{RelationDef, ScalarType, Schema, SemanticEnvironment, TypeExpr};
    use kernel_semantics::EquivalenceModule;
    use kernel_types::{SchemaRevisionId, SemanticEnvId};

    fn base(set: bool, classes: usize) -> (RelationBaseWitness, SemanticRegistry) {
        let eq = SemanticId::new(8540);
        let relation = SemanticId::new(8541);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(8540));
        environment.pin_module(eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(8540));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: if set {
                    RelationSemantics::Set {
                        column_equivalences: vec![eq],
                    }
                } else {
                    RelationSemantics::Bag {
                        column_equivalences: vec![eq],
                    }
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let rows = (0..if set { classes } else { 4096 })
            .map(|i| vec![Value::I64((i % classes) as i64)])
            .collect::<Vec<_>>();
        let ty = RelExpr::Scan(relation)
            .typecheck(&context, &registry)
            .unwrap();
        (
            RelationBaseWitness::build(
                RevisionId::new(0),
                relation,
                &rows,
                ty,
                &context,
                &registry,
            )
            .unwrap(),
            registry,
        )
    }

    #[test]
    fn cont1114_historical_contract_shared_across_transitions() {
        let (base, _) = base(false, 16);
        let original = CompactHistoricalGammaSupport::project(&base);
        let mut current = original.clone();
        for step in 1..=256 {
            let next = current
                .transition_rows(
                    RevisionId::new(step),
                    &[vec![Value::I64(0)]],
                    &[vec![Value::I64(1)]],
                    base.result_type(),
                )
                .unwrap();
            assert!(original.contract.ptr_eq(&next.contract));
            assert!(
                next.contract
                    .semantic_context
                    .same_authority(&base.semantic_context)
            );
            current = next;
        }
        assert_eq!(original.total_mass(), current.total_mass());
        assert!(original.matches_gamma(&base));
        assert!(!current.matches_gamma(&base));
        let restored = current
            .transition_rows(
                RevisionId::new(257),
                &vec![vec![Value::I64(1)]; 256],
                &vec![vec![Value::I64(0)]; 256],
                base.result_type(),
            )
            .unwrap();
        assert!(restored.matches_gamma(&base));
        assert!(restored.contract.ptr_eq(&original.contract));
    }

    #[test]
    fn historical_full_inverse_uses_mass_only_and_rejects_corruption() {
        use crate::RelationSupportWitness;
        for set in [false, true] {
            for classes in [1, 16, 4096] {
                let (base, registry) = base(set, classes);
                let count = if set { classes } else { 4096 };
                let rows = (0..count)
                    .map(|i| vec![Value::I64((i % classes) as i64)])
                    .collect::<Vec<_>>();
                let forward = RelationDelta {
                    inserted: rows.clone(),
                    removed: Vec::new(),
                    result_type: base.result_type().clone(),
                };
                let support = base.support_witness();
                let empty = support
                    .rewind_exact(RevisionId::new(0), &forward, &registry)
                    .unwrap();
                assert!(matches!(empty, RelationSupportWitness::Historical(_)));
                assert!(empty.validate_exact_delta(&forward, &registry).is_ok());
                assert_eq!(empty.result_type(), support.result_type());
                let mut incorrect = forward.clone();
                incorrect.inserted[0] = vec![Value::I64(1000000)];
                assert!(
                    support
                        .rewind_exact(RevisionId::new(0), &incorrect, &registry)
                        .is_err()
                );
                assert!(
                    empty
                        .validate_exact_delta(
                            &RelationDelta {
                                inserted: Vec::new(),
                                removed: vec![vec![Value::I64(0)]],
                                result_type: base.result_type().clone(),
                            },
                            &registry
                        )
                        .is_err()
                );
                let next = empty
                    .advance_exact(RevisionId::new(1), &forward, &registry)
                    .unwrap();
                match next {
                    RelationSupportWitness::Historical(ref got) => {
                        assert!(got.matches_gamma(&base));
                    }
                    _ => panic!("historical support must remain mass-only"),
                }
            }
        }
    }

    #[test]
    fn mixed_historical_rewind_matches_full_gamma_across_many_revisions() {
        for set in [false, true] {
            let (mut full, registry) = base(set, 32);
            let mut slots = (0_i64..32).collect::<Vec<_>>();
            let mut revisions = vec![full.clone()];
            let mut deltas = Vec::new();
            for step in 0..96_usize {
                let slot = step % slots.len();
                let removed = slots[slot];
                let inserted = 1000_i64 + step as i64;
                let delta = RelationDelta {
                    removed: vec![vec![Value::I64(removed)]],
                    inserted: vec![vec![Value::I64(inserted)]],
                    result_type: full.result_type.clone(),
                };
                full = full
                    .advance(RevisionId::new(step as u64 + 1), &delta, &registry)
                    .unwrap();
                slots[slot] = inserted;
                deltas.push(delta);
                revisions.push(full.clone());
            }
            let mut support = full.support_witness();
            for i in (0..deltas.len()).rev() {
                support = support
                    .rewind_exact(revisions[i].revision, &deltas[i], &registry)
                    .unwrap();
                let crate::RelationSupportWitness::Historical(ref compact) = support else {
                    panic!("historical rewind must not recreate physical handle authority");
                };
                assert!(compact.matches_gamma(&revisions[i]));
                assert!(support.validate_exact_delta(&deltas[i], &registry).is_ok());
            }
        }
    }

    #[test]
    fn compact_support_parity_and_inverse_on_bag_and_set() {
        for set in [false, true] {
            for classes in [1, 16, 4096] {
                let (mut full, registry) = base(set, classes);
                let mut compact = CompactHistoricalGammaSupport::project(&full);
                for step in 0..96 {
                    let key = (step % classes) as i64;
                    let delta = RelationDelta {
                        removed: vec![vec![Value::I64(key)]],
                        inserted: vec![vec![Value::I64(key)]],
                        result_type: full.result_type.clone(),
                    };
                    let target = RevisionId::new(step as u64 + 1);
                    let full_new = full.advance(target, &delta, &registry).unwrap();
                    let compact_new = compact.transition(target, &delta).unwrap();
                    assert!(
                        compact_new.matches_gamma(&full_new),
                        "set={set} classes={classes} step={step}"
                    );
                    assert_eq!(compact_new.total_mass(), full_new.occurrence_count());
                    let compact_prev = compact_new.rewind_exact(full.revision, &delta).unwrap();
                    assert_eq!(compact_prev.masses, compact.masses);
                    assert_eq!(
                        compact.validate_exact_delta(&delta).is_ok(),
                        full.support_witness()
                            .validate_exact_delta(&delta, &registry)
                            .is_ok()
                    );
                    full = full_new;
                    compact = compact_new;
                }
                let invalid = RelationDelta {
                    removed: vec![vec![Value::I64((classes + 99) as i64)]],
                    inserted: vec![],
                    result_type: full.result_type.clone(),
                };
                assert!(compact.validate_exact_delta(&invalid).is_err());
                assert!(
                    full.support_witness()
                        .validate_exact_delta(&invalid, &registry)
                        .is_err()
                );
            }
        }
    }
    #[test]
    fn borrowed_inverse_matches_independent_owned_transition_oracle() {
        for set in [false, true] {
            for classes in [1, 17, 257] {
                let (base, _registry) = base(set, classes);
                let full = CompactHistoricalGammaSupport::project(&base);
                for step in 0..60 {
                    let v = (step % classes) as i64;
                    let inserted = vec![vec![Value::I64(v)]];
                    let removed = if step % 4 == 0 {
                        Vec::new()
                    } else {
                        vec![vec![Value::I64(v)]]
                    };
                    let forward = RelationDelta {
                        inserted,
                        removed,
                        result_type: base.result_type.clone(),
                    };
                    let inverse = RelationDelta {
                        inserted: forward.removed.clone(),
                        removed: forward.inserted.clone(),
                        result_type: forward.result_type.clone(),
                    };
                    let target = RevisionId::new(step as u64);
                    let owned = full.transition(target, &inverse);
                    let borrowed = full.rewind_exact_rows(
                        target,
                        &forward.inserted,
                        &forward.removed,
                        &forward.result_type,
                    );
                    assert_eq!(
                        owned.is_ok(),
                        borrowed.is_ok(),
                        "set={set} classes={classes} step={step}"
                    );
                    if let (Ok(lhs), Ok(rhs)) = (owned, borrowed) {
                        assert_eq!(lhs, rhs, "set={set} classes={classes} step={step}");
                    }
                }
                let wrong_arity = vec![vec![Value::I64(7), Value::I64(9)]];
                let owned = full.transition(
                    RevisionId::new(0),
                    &RelationDelta {
                        removed: wrong_arity.clone(),
                        inserted: vec![],
                        result_type: base.result_type.clone(),
                    },
                );
                let borrowed = full.rewind_exact_rows(
                    RevisionId::new(0),
                    &wrong_arity,
                    &[],
                    &base.result_type,
                );
                assert_eq!(owned.is_ok(), borrowed.is_ok());
            }
        }
    }
}
