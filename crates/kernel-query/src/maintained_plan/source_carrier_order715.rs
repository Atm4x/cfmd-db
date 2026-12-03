use std::collections::{BTreeMap, BTreeSet};

use kernel_types::{RevisionId, StableRowHandle};

use super::{SourceCarrierLineage714, SourceOccurrenceValueWitness713};

/// Exact historical B1 occurrence order for one retained Carrier interval.
///
/// The B1 owner orders generation-zero occurrences by strictly increasing
/// creation slot. A valid transition retains survivor order and appends new
/// occurrences. This certificate does not cross a rebind, schema migration,
/// or an unretained Carrier edge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceCarrierOrder715 {
    lineage: SourceCarrierLineage714,
    orders: BTreeMap<RevisionId, Vec<StableRowHandle>>,
}

impl SourceCarrierOrder715 {
    pub fn certify(
        head: &SourceOccurrenceValueWitness713,
        lineage: SourceCarrierLineage714,
    ) -> Option<Self> {
        if lineage.relation() != head.relation() {
            return None;
        }
        let states = lineage.states();
        let (&last_revision, last_rows) = states.last_key_value()?;
        if last_revision != head.revision() || last_rows != head.rows() {
            return None;
        }
        let head_order: Vec<_> = last_rows.keys().copied().collect();
        if head.logical_order() != head_order || head_order.iter().any(|h| h.generation != 0) {
            return None;
        }

        let mut orders = BTreeMap::new();
        let mut previous: Option<Vec<StableRowHandle>> = None;
        let mut seen = BTreeSet::<usize>::new();
        let mut max_issued = None::<usize>;
        for (&revision, rows) in states {
            let current: Vec<_> = rows.keys().copied().collect();
            if current.iter().any(|h| h.generation != 0) {
                return None;
            }
            if let Some(old) = &previous {
                let old_set: BTreeSet<_> = old.iter().copied().collect();
                let retained: Vec<_> = old
                    .iter()
                    .copied()
                    .filter(|h| rows.contains_key(h))
                    .collect();
                let created: Vec<_> = current
                    .iter()
                    .copied()
                    .filter(|h| !old_set.contains(h))
                    .collect();
                if created
                    .iter()
                    .any(|h| seen.contains(&h.slot) || max_issued.is_some_and(|max| h.slot <= max))
                {
                    return None;
                }
                let mut expected = retained;
                expected.extend(created.iter().copied());
                if expected != current {
                    return None;
                }
                for handle in created {
                    seen.insert(handle.slot);
                    max_issued = Some(max_issued.map_or(handle.slot, |max| max.max(handle.slot)));
                }
            } else {
                for handle in &current {
                    seen.insert(handle.slot);
                    max_issued = Some(max_issued.map_or(handle.slot, |max| max.max(handle.slot)));
                }
            }
            orders.insert(revision, current.clone());
            previous = Some(current);
        }
        Some(Self { lineage, orders })
    }

    pub fn orders(&self) -> &BTreeMap<RevisionId, Vec<StableRowHandle>> {
        &self.orders
    }

    pub fn lineage(&self) -> &SourceCarrierLineage714 {
        &self.lineage
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{RelExpr, RelationBaseWitness, SourceGammaSupportImage662};
    use kernel_model::{Carrier, CarrierOwner, Value};
    use kernel_schema::{
        RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment,
        TypeExpr,
    };
    use kernel_semantics::{
        CarrierCommitEffect, CarrierMutation, EquivalenceModule, SemanticRegistry,
        SourceOccurrenceHandle,
    };
    use kernel_types::{RevisionId, SchemaRevisionId, SemanticEnvId, SemanticId};
    use std::sync::Arc;

    #[test]
    fn cont715_recovers_exact_order_and_refuses_slot_reuse_or_forged_head_order() {
        let relation = SemanticId::new(715001);
        let eq = SemanticId::new(715002);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(715));
        environment.pin_module(eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(715));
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
        let revisions = [7150, 7151, 7152].map(RevisionId::new);
        let handles = (0..5)
            .map(|slot| StableRowHandle {
                slot,
                generation: 0,
            })
            .collect::<Vec<_>>();
        let values = ["AlPhA", "Beta", "alpha", "Delta", "Echo"]
            .map(|text| vec![Value::Text(text.to_owned().into())]);
        let scan_type = RelExpr::Scan(relation)
            .typecheck(&context, &registry)
            .unwrap();
        let head_handles = [handles[1], handles[3], handles[4]];
        let head_values = [values[1].clone(), values[3].clone(), values[4].clone()];
        let base = RelationBaseWitness::build_with_occurrence_handles(
            revisions[2],
            relation,
            &head_values,
            &head_handles,
            scan_type,
            &context,
            &registry,
        )
        .unwrap();
        let image = SourceGammaSupportImage662::issue(&base.support_witness()).unwrap();
        let bind = |order: &[StableRowHandle]| {
            SourceOccurrenceValueWitness713::bind_source(
                &image,
                order,
                &context,
                &registry,
                |handle| {
                    head_handles
                        .iter()
                        .position(|candidate| *candidate == handle)
                        .map(|index| head_values[index].clone())
                },
            )
            .unwrap()
        };
        let head = bind(&head_handles);
        let carrier = |i: usize, revision: RevisionId| {
            Arc::new(Carrier::new_relation_occurrence(
                relation,
                Arc::new(values[i].clone()),
                revision,
                handles[i],
                Arc::from([]),
            ))
        };
        let removed = CarrierCommitEffect::new(
            revisions[0],
            revisions[1],
            vec![
                CarrierMutation::Delete {
                    source: SourceOccurrenceHandle::new(
                        revisions[0],
                        CarrierOwner::Relation(relation),
                        handles[0],
                    ),
                    old: carrier(0, revisions[0]),
                },
                CarrierMutation::Delete {
                    source: SourceOccurrenceHandle::new(
                        revisions[0],
                        CarrierOwner::Relation(relation),
                        handles[2],
                    ),
                    old: carrier(2, revisions[0]),
                },
            ],
        );
        let inserted = CarrierCommitEffect::new(
            revisions[1],
            revisions[2],
            vec![
                CarrierMutation::Create {
                    new: carrier(3, revisions[2]),
                },
                CarrierMutation::Create {
                    new: carrier(4, revisions[2]),
                },
            ],
        );
        let lineage = SourceCarrierLineage714::reverse_from_committed_chain(
            &head,
            revisions[0],
            &[inserted, removed],
        )
        .unwrap();
        let ordered = SourceCarrierOrder715::certify(&head, lineage.clone()).unwrap();
        assert_eq!(ordered.orders()[&revisions[0]], handles[..3]);
        assert_eq!(ordered.orders()[&revisions[1]], [handles[1]]);
        assert_eq!(ordered.orders()[&revisions[2]], head_handles);
        let atomic_mixed = CarrierCommitEffect::new(
            revisions[0],
            revisions[2],
            vec![
                CarrierMutation::Delete {
                    source: SourceOccurrenceHandle::new(
                        revisions[0],
                        CarrierOwner::Relation(relation),
                        handles[0],
                    ),
                    old: carrier(0, revisions[0]),
                },
                CarrierMutation::Delete {
                    source: SourceOccurrenceHandle::new(
                        revisions[0],
                        CarrierOwner::Relation(relation),
                        handles[2],
                    ),
                    old: carrier(2, revisions[0]),
                },
                CarrierMutation::Create {
                    new: carrier(3, revisions[2]),
                },
                CarrierMutation::Create {
                    new: carrier(4, revisions[2]),
                },
            ],
        );
        let atomic_lineage = SourceCarrierLineage714::reverse_from_committed_chain(
            &head,
            revisions[0],
            &[atomic_mixed],
        )
        .unwrap();
        let atomic_order = SourceCarrierOrder715::certify(&head, atomic_lineage).unwrap();
        assert_eq!(atomic_order.orders()[&revisions[0]], handles[..3]);
        assert_eq!(atomic_order.orders()[&revisions[2]], head_handles);

        assert!(
            SourceCarrierOrder715::certify(
                &bind(&[handles[4], handles[3], handles[1]]),
                lineage.clone(),
            )
            .is_none()
        );
        let replacement_handle = handles[0];
        let reused_value = vec![Value::Text("Reused".into())];
        let reused_handles = [handles[0], handles[1], handles[4]];
        let reused_rows = [reused_value.clone(), values[1].clone(), values[4].clone()];
        let reused_type = RelExpr::Scan(relation)
            .typecheck(&context, &registry)
            .unwrap();
        let reused_base = RelationBaseWitness::build_with_occurrence_handles(
            revisions[2],
            relation,
            &reused_rows,
            &reused_handles,
            reused_type,
            &context,
            &registry,
        )
        .unwrap();
        let reused_image =
            SourceGammaSupportImage662::issue(&reused_base.support_witness()).unwrap();
        let reused_head = SourceOccurrenceValueWitness713::bind_source(
            &reused_image,
            &reused_handles,
            &context,
            &registry,
            |handle| {
                reused_handles
                    .iter()
                    .position(|h| *h == handle)
                    .map(|i| reused_rows[i].clone())
            },
        )
        .unwrap();
        let reused = CarrierCommitEffect::new(
            revisions[1],
            revisions[2],
            vec![
                CarrierMutation::Create {
                    new: Arc::new(Carrier::new_relation_occurrence(
                        relation,
                        Arc::new(reused_value),
                        revisions[2],
                        replacement_handle,
                        Arc::from([]),
                    )),
                },
                CarrierMutation::Create {
                    new: carrier(4, revisions[2]),
                },
            ],
        );
        let removed = CarrierCommitEffect::new(
            revisions[0],
            revisions[1],
            vec![
                CarrierMutation::Delete {
                    source: SourceOccurrenceHandle::new(
                        revisions[0],
                        CarrierOwner::Relation(relation),
                        handles[0],
                    ),
                    old: carrier(0, revisions[0]),
                },
                CarrierMutation::Delete {
                    source: SourceOccurrenceHandle::new(
                        revisions[0],
                        CarrierOwner::Relation(relation),
                        handles[2],
                    ),
                    old: carrier(2, revisions[0]),
                },
            ],
        );
        let invalid = SourceCarrierLineage714::reverse_from_committed_chain(
            &reused_head,
            revisions[0],
            &[reused, removed],
        )
        .unwrap();
        assert!(SourceCarrierOrder715::certify(&reused_head, invalid).is_none());

        let zero_relation_delta =
            CarrierCommitEffect::new(revisions[1], revisions[2], Vec::<CarrierMutation>::new());
        let identity = SourceCarrierLineage714::reverse_from_committed_chain(
            &head,
            revisions[1],
            &[zero_relation_delta],
        )
        .unwrap();
        let identity_order = SourceCarrierOrder715::certify(&head, identity).unwrap();
        assert_eq!(identity_order.orders()[&revisions[1]], head_handles);

        let old_beta = Arc::new(Carrier::new_relation_occurrence(
            relation,
            Arc::new(vec![Value::Text("BETA".to_owned().into())]),
            revisions[1],
            handles[1],
            Arc::from([]),
        ));
        let new_beta = Arc::new(Carrier::new_relation_occurrence(
            relation,
            Arc::new(values[1].clone()),
            revisions[2],
            handles[1],
            Arc::from([]),
        ));
        let update = CarrierCommitEffect::new(
            revisions[1],
            revisions[2],
            vec![CarrierMutation::Update {
                source: SourceOccurrenceHandle::new(
                    revisions[1],
                    CarrierOwner::Relation(relation),
                    handles[1],
                ),
                old: old_beta,
                new: new_beta,
            }],
        );
        let updated =
            SourceCarrierLineage714::reverse_from_committed_chain(&head, revisions[1], &[update])
                .unwrap();
        let updated_order = SourceCarrierOrder715::certify(&head, updated).unwrap();
        assert_eq!(updated_order.orders()[&revisions[1]], head_handles);

        let generation_handles = [
            handles[1],
            handles[3],
            StableRowHandle {
                slot: 4,
                generation: 1,
            },
        ];
        let generation_base = RelationBaseWitness::build_with_occurrence_handles(
            revisions[2],
            relation,
            &head_values,
            &generation_handles,
            RelExpr::Scan(relation)
                .typecheck(&context, &registry)
                .unwrap(),
            &context,
            &registry,
        )
        .unwrap();
        let generation_image =
            SourceGammaSupportImage662::issue(&generation_base.support_witness()).unwrap();
        let generation_head = SourceOccurrenceValueWitness713::bind_source(
            &generation_image,
            &generation_handles,
            &context,
            &registry,
            |handle| {
                generation_handles
                    .iter()
                    .position(|h| *h == handle)
                    .map(|i| head_values[i].clone())
            },
        )
        .unwrap();
        let generation_lineage = SourceCarrierLineage714::reverse_from_committed_chain(
            &generation_head,
            revisions[2],
            &[],
        )
        .unwrap();
        assert!(SourceCarrierOrder715::certify(&generation_head, generation_lineage,).is_none());
    }
}
