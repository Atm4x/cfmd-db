use std::collections::{BTreeMap, BTreeSet};

use kernel_model::{CarrierOwner, Value};
use kernel_semantics::{CarrierCommitEffect, CarrierMutation};
use kernel_types::{RevisionId, SemanticId, StableRowHandle};

use super::SourceOccurrenceValueWitness713;

/// Lossless, handle-addressed *bag* history derived from a pinned physical head
/// and a complete source-issued Carrier chain. Historical logical order is not
/// derivable from Carrier mutations and is deliberately not certified here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceCarrierLineage714 {
    relation: SemanticId,
    states: BTreeMap<RevisionId, BTreeMap<StableRowHandle, Vec<Value>>>,
}

impl SourceCarrierLineage714 {
    pub fn relation(&self) -> SemanticId {
        self.relation
    }

    pub fn states(&self) -> &BTreeMap<RevisionId, BTreeMap<StableRowHandle, Vec<Value>>> {
        &self.states
    }

    /// The effects must be the exact committed primary chain, newest first.
    /// This method verifies their source-relative handle/value consistency,
    /// but cannot independently authenticate caller-provided effects.
    pub fn reverse_from_committed_chain(
        head: &SourceOccurrenceValueWitness713,
        oldest: RevisionId,
        newest_first: &[CarrierCommitEffect],
    ) -> Option<Self> {
        let relation = head.relation();
        let owner = CarrierOwner::Relation(relation);
        let mut current = head.revision();
        if oldest > current {
            return None;
        }
        let mut rows = head.rows().clone();
        let mut states = BTreeMap::from([(current, rows.clone())]);
        for effect in newest_first {
            if effect.target_revision() != current
                || effect.source_revision() >= current
                || effect.source_revision() < oldest
            {
                return None;
            }
            let mut consumed = BTreeSet::new();
            for mutation in effect.mutations() {
                if mutation.owner() != owner {
                    continue;
                }
                let handle = match mutation {
                    CarrierMutation::Create { new } => {
                        if new.source_revision() != current || new.owner() != owner {
                            return None;
                        }
                        let h = new.occurrence();
                        if rows.get(&h) != new.relation_row() {
                            return None;
                        }
                        h
                    }
                    CarrierMutation::Delete { source, old } => {
                        if source.revision != effect.source_revision()
                            || source.owner != owner
                            || old.owner() != owner
                            || old.occurrence() != source.occurrence
                            || old.source_revision() > effect.source_revision()
                            || old.relation_row().is_none()
                            || rows.contains_key(&source.occurrence)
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
                            || rows.get(&source.occurrence) != new.relation_row()
                        {
                            return None;
                        }
                        source.occurrence
                    }
                };
                if !consumed.insert(handle) {
                    return None;
                }
            }
            for mutation in effect.mutations().iter().rev() {
                if mutation.owner() != owner {
                    continue;
                }
                match mutation {
                    CarrierMutation::Create { new } => {
                        rows.remove(&new.occurrence())?;
                    }
                    CarrierMutation::Delete { source, old } => {
                        if rows
                            .insert(source.occurrence, old.relation_row()?.clone())
                            .is_some()
                        {
                            return None;
                        }
                    }
                    CarrierMutation::Update { source, old, .. } => {
                        rows.insert(source.occurrence, old.relation_row()?.clone())?;
                    }
                }
            }
            current = effect.source_revision();
            if states.insert(current, rows.clone()).is_some() {
                return None;
            }
        }
        (current == oldest).then_some(Self { relation, states })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{RelExpr, RelationBaseWitness, SourceGammaSupportImage662};
    use kernel_model::Carrier;
    use kernel_schema::{
        RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment,
        TypeExpr,
    };
    use kernel_semantics::{EquivalenceModule, SemanticRegistry, SourceOccurrenceHandle};
    use kernel_types::{SchemaRevisionId, SemanticEnvId};
    use std::sync::Arc;

    #[test]
    fn cont714_reverse_lineage_preserves_raw_collisions_and_rejects_aba_missing_edges() {
        let relation = SemanticId::new(714001);
        let eq = SemanticId::new(714002);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(714));
        environment.pin_module(eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(714));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::Text)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let r0 = RevisionId::new(7140);
        let r1 = RevisionId::new(7141);
        let r2 = RevisionId::new(7142);
        let old_handle = StableRowHandle {
            slot: 1,
            generation: 1,
        };
        let new_handle = StableRowHandle {
            slot: 1,
            generation: 2,
        };
        let alpha = vec![Value::Text("AlPhA".into())];
        let lower = vec![Value::Text("alpha".into())];
        let newest = RelationBaseWitness::build_with_occurrence_handles(
            r2,
            relation,
            &[lower.clone()],
            &[new_handle],
            RelExpr::Scan(relation)
                .typecheck(&context, &registry)
                .unwrap(),
            &context,
            &registry,
        )
        .unwrap();
        let image = SourceGammaSupportImage662::issue(&newest.support_witness()).unwrap();
        let head = SourceOccurrenceValueWitness713::bind_source(
            &image,
            &[new_handle],
            &context,
            &registry,
            |h| (h == new_handle).then(|| lower.clone()),
        )
        .unwrap();
        let old = Arc::new(Carrier::new_relation_occurrence(
            relation,
            Arc::new(alpha.clone()),
            r0,
            old_handle,
            Arc::from([]),
        ));
        let new = Arc::new(Carrier::new_relation_occurrence(
            relation,
            Arc::new(lower.clone()),
            r2,
            new_handle,
            Arc::from([]),
        ));
        let delete = CarrierCommitEffect::new(
            r0,
            r1,
            vec![CarrierMutation::Delete {
                source: SourceOccurrenceHandle::new(
                    r0,
                    CarrierOwner::Relation(relation),
                    old_handle,
                ),
                old: old.clone(),
            }],
        );
        let create =
            CarrierCommitEffect::new(r1, r2, vec![CarrierMutation::Create { new: new.clone() }]);
        let history = SourceCarrierLineage714::reverse_from_committed_chain(
            &head,
            r0,
            &[create.clone(), delete.clone()],
        )
        .unwrap();
        assert_eq!(history.states()[&r0][&old_handle], alpha);
        assert_eq!(history.states()[&r1].len(), 0);
        assert_eq!(history.states()[&r2][&new_handle], lower);
        assert!(
            SourceCarrierLineage714::reverse_from_committed_chain(&head, r0, &[create.clone()])
                .is_none()
        );
        assert!(
            SourceCarrierLineage714::reverse_from_committed_chain(
                &head,
                r0,
                &[delete.clone(), create.clone()]
            )
            .is_none()
        );
        let forged = CarrierCommitEffect::new(
            r0,
            r1,
            vec![CarrierMutation::Delete {
                source: SourceOccurrenceHandle::new(
                    r0,
                    CarrierOwner::Relation(relation),
                    new_handle,
                ),
                old,
            }],
        );
        assert!(
            SourceCarrierLineage714::reverse_from_committed_chain(&head, r0, &[create, forged])
                .is_none()
        );
        let prior_same_handle = Arc::new(Carrier::new_relation_occurrence(
            relation,
            Arc::new(alpha.clone()),
            r0,
            new_handle,
            Arc::from([]),
        ));
        let update = CarrierMutation::Update {
            source: SourceOccurrenceHandle::new(r0, CarrierOwner::Relation(relation), new_handle),
            old: prior_same_handle.clone(),
            new: new.clone(),
        };
        let update_effect = CarrierCommitEffect::new(r0, r2, vec![update.clone()]);
        let updated =
            SourceCarrierLineage714::reverse_from_committed_chain(&head, r0, &[update_effect])
                .unwrap();
        assert_eq!(updated.states()[&r0][&new_handle], alpha);
        let duplicate = CarrierCommitEffect::new(r0, r2, vec![update.clone(), update]);
        assert!(
            SourceCarrierLineage714::reverse_from_committed_chain(&head, r0, &[duplicate])
                .is_none()
        );
        let no_relation_change = CarrierCommitEffect::new(r0, r2, Vec::<CarrierMutation>::new());
        let same =
            SourceCarrierLineage714::reverse_from_committed_chain(&head, r0, &[no_relation_change])
                .unwrap();
        assert_eq!(same.states()[&r0], same.states()[&r2]);
        let wrong_new = Arc::new(Carrier::new_relation_occurrence(
            relation,
            Arc::new(vec![Value::Text("ALPHA!".into())]),
            r2,
            new_handle,
            Arc::from([]),
        ));
        let forged_value = CarrierCommitEffect::new(
            r0,
            r2,
            vec![CarrierMutation::Update {
                source: SourceOccurrenceHandle::new(
                    r0,
                    CarrierOwner::Relation(relation),
                    new_handle,
                ),
                old: prior_same_handle,
                new: wrong_new,
            }],
        );
        assert!(
            SourceCarrierLineage714::reverse_from_committed_chain(&head, r0, &[forged_value])
                .is_none()
        );
    }
}
