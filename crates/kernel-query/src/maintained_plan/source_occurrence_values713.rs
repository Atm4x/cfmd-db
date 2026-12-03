use std::collections::{BTreeMap, BTreeSet, HashMap};

use kernel_model::Value;
use kernel_types::{RevisionId, SemanticId, StableRowHandle};

use crate::{
    RelExpr, RelQueryError, RelationDelta, SourceGammaSupportImage662, SourceGammaSupportKind662,
};

/// Exact ephemeral binding of source B1 occurrence identities to physical raw
/// values. The source issuer must provide rows from its pinned physical root;
/// caller-supplied images or rows are not themselves durable authority.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceOccurrenceValueWitness713 {
    revision: RevisionId,
    relation: SemanticId,
    source: SourceGammaSupportImage662,
    rows: BTreeMap<StableRowHandle, Vec<Value>>,
    logical_order: Vec<StableRowHandle>,
}

impl SourceOccurrenceValueWitness713 {
    pub fn revision(&self) -> RevisionId {
        self.revision
    }
    pub fn relation(&self) -> SemanticId {
        self.relation
    }
    pub fn rows(&self) -> &BTreeMap<StableRowHandle, Vec<Value>> {
        &self.rows
    }
    pub fn support(&self) -> &SourceGammaSupportImage662 {
        &self.source
    }
    pub fn logical_order(&self) -> &[StableRowHandle] {
        &self.logical_order
    }

    /// One-pass source binding. Every B1 handle is resolved exactly once, and
    /// every physical row is checked against its *own* canonical class.
    /// Historical mass-only supports are intentionally not accepted.
    pub fn bind_source(
        source: &SourceGammaSupportImage662,
        logical_order: &[StableRowHandle],
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        mut resolve: impl FnMut(StableRowHandle) -> Option<Vec<Value>>,
    ) -> Result<Self, RelQueryError> {
        let invalid = || RelQueryError::InconsistentIncrementalDelta;
        if source.schema_revision != context.revision().schema
            || source.environment_revision != context.revision().environment
            || source.encode().is_err()
        {
            return Err(invalid());
        }
        let ty = RelExpr::Scan(source.relation).typecheck(context, registry)?;
        let equivalences = super::relation_column_equivalences(&ty);
        let SourceGammaSupportKind662::Current { classes, .. } = &source.support else {
            return Err(invalid());
        };
        let mut rows = BTreeMap::new();
        for (class, handles) in classes {
            for &handle in handles {
                let row = resolve(handle).ok_or_else(invalid)?;
                if row.len() != ty.columns.len() {
                    return Err(invalid());
                }
                let actual = crate::canonical_row_key(&row, equivalences, context, registry)?;
                let encoded = kernel_semantics::encode_canonical_eq_key_tuple(&actual);
                if &encoded != class || rows.insert(handle, row).is_some() {
                    return Err(invalid());
                }
            }
        }
        if logical_order.len() != rows.len()
            || logical_order.iter().copied().collect::<BTreeSet<_>>().len() != rows.len()
            || logical_order
                .iter()
                .any(|handle| !rows.contains_key(handle))
        {
            return Err(invalid());
        }
        Ok(Self {
            revision: source.revision,
            relation: source.relation,
            source: source.clone(),
            rows,
            logical_order: logical_order.to_vec(),
        })
    }

    /// Verifies the raw-value multiset transition *and* each stable-handle
    /// identity change. A same-class representative swap is not invisible:
    /// unless the WAL delta explicitly accounts for both original raw rows,
    /// it cannot be certified as a no-op. This requires two physical source
    /// snapshots; a historical class-mass index alone cannot supply them.
    pub fn certifies_raw_transition(
        &self,
        successor: &Self,
        delta: &RelationDelta,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> bool {
        if self.relation != successor.relation
            || successor.revision <= self.revision
            || self.source.schema_revision != successor.source.schema_revision
            || self.source.environment_revision != successor.source.environment_revision
            || self.source.schema_revision != context.revision().schema
            || self.source.environment_revision != context.revision().environment
            || RelExpr::Scan(self.relation)
                .typecheck(context, registry)
                .ok()
                .as_ref()
                != Some(&delta.result_type)
        {
            return false;
        }
        let mut removed = Vec::new();
        let mut inserted = Vec::new();
        for (handle, old) in &self.rows {
            match successor.rows.get(handle) {
                Some(new) if old == new => {}
                Some(new) => {
                    removed.push(old.clone());
                    inserted.push(new.clone());
                }
                None => removed.push(old.clone()),
            }
        }
        for (handle, new) in &successor.rows {
            if !self.rows.contains_key(handle) {
                inserted.push(new.clone());
            }
        }
        fn counts(rows: &[Vec<Value>]) -> Option<HashMap<&Vec<Value>, u64>> {
            let mut out = HashMap::new();
            for row in rows {
                let count = out.entry(row).or_insert(0_u64);
                *count = count.checked_add(1)?;
            }
            Some(out)
        }
        counts(&removed) == counts(&delta.removed) && counts(&inserted) == counts(&delta.inserted)
    }

    /// A witness is checked again against a separate physical root, not merely
    /// against a matching quotient multiset or replayed row count.
    pub fn certifies_source(
        &self,
        source: &SourceGammaSupportImage662,
        logical_order: &[StableRowHandle],
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        resolve: impl FnMut(StableRowHandle) -> Option<Vec<Value>>,
    ) -> bool {
        Self::bind_source(source, logical_order, context, registry, resolve)
            .is_ok_and(|recovered| recovered == *self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RelationBaseWitness;
    use kernel_schema::{
        RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment,
        TypeExpr,
    };
    use kernel_semantics::{EquivalenceModule, SemanticRegistry};
    use kernel_types::{SchemaRevisionId, SemanticEnvId};

    #[test]
    fn cont713_physical_values_disambiguate_same_quotient_and_reject_false_identity() {
        let relation = SemanticId::new(713_001);
        let eq = SemanticId::new(713_002);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(713));
        environment.pin_module(eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(713));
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
        let original = vec![
            vec![Value::Text("AlPhA".into())],
            vec![Value::Text("alpha".into())],
        ];
        let handles = [
            StableRowHandle {
                slot: 4,
                generation: 2,
            },
            StableRowHandle {
                slot: 9,
                generation: 3,
            },
        ];
        let result_type = RelExpr::Scan(relation)
            .typecheck(&context, &registry)
            .unwrap();
        let base = RelationBaseWitness::build_with_occurrence_handles(
            RevisionId::new(713),
            relation,
            &original,
            &handles,
            result_type,
            &context,
            &registry,
        )
        .unwrap();
        let source = SourceGammaSupportImage662::issue(&base.support_witness()).unwrap();
        let values = handles
            .into_iter()
            .zip(original.clone())
            .collect::<BTreeMap<_, _>>();
        let witness = SourceOccurrenceValueWitness713::bind_source(
            &source,
            &handles,
            &context,
            &registry,
            |handle| values.get(&handle).cloned(),
        )
        .unwrap();
        assert_eq!(witness.rows(), &values);
        assert_eq!(witness.logical_order(), &handles);
        assert!(!witness.certifies_source(
            &source,
            &[handles[1], handles[0]],
            &context,
            &registry,
            |handle| values.get(&handle).cloned(),
        ));
        assert!(
            SourceOccurrenceValueWitness713::bind_source(
                &source,
                &[handles[0], handles[0]],
                &context,
                &registry,
                |handle| values.get(&handle).cloned(),
            )
            .is_err()
        );
        assert!(
            witness.certifies_source(&source, &handles, &context, &registry, |handle| values
                .get(&handle)
                .cloned())
        );

        let mut swapped = values.clone();
        swapped.insert(handles[0], original[1].clone());
        swapped.insert(handles[1], original[0].clone());
        assert!(
            !witness.certifies_source(&source, &handles, &context, &registry, |handle| swapped
                .get(&handle)
                .cloned())
        );
        assert!(
            SourceOccurrenceValueWitness713::bind_source(
                &source,
                &handles,
                &context,
                &registry,
                |handle| { swapped.get(&handle).cloned() },
            )
            .is_ok(),
            "same classes do not imply same raw occurrence values"
        );
        let mut next_image = source.clone();
        next_image.revision = RevisionId::new(714);
        let swapped_next = SourceOccurrenceValueWitness713::bind_source(
            &next_image,
            &handles,
            &context,
            &registry,
            |handle| swapped.get(&handle).cloned(),
        )
        .unwrap();
        let empty_delta = RelationDelta {
            removed: vec![],
            inserted: vec![],
            result_type: RelExpr::Scan(relation)
                .typecheck(&context, &registry)
                .unwrap(),
        };
        assert!(!witness.certifies_raw_transition(
            &swapped_next,
            &empty_delta,
            &context,
            &registry
        ));
        let exact_swap = RelationDelta {
            removed: original.clone(),
            inserted: original.clone(),
            result_type: empty_delta.result_type.clone(),
        };
        assert!(witness.certifies_raw_transition(&swapped_next, &exact_swap, &context, &registry));

        let mut missing = values.clone();
        missing.remove(&handles[1]);
        assert!(
            SourceOccurrenceValueWitness713::bind_source(
                &source,
                &handles,
                &context,
                &registry,
                |handle| { missing.get(&handle).cloned() },
            )
            .is_err()
        );
        let mut stale = source.clone();
        if let SourceGammaSupportKind662::Current { classes, .. } = &mut stale.support {
            classes[0].1[0].generation += 1;
        }
        assert!(
            !witness.certifies_source(&stale, &handles, &context, &registry, |handle| values
                .get(&handle)
                .cloned())
        );
        let mut wrong_class = values.clone();
        wrong_class.insert(handles[0], vec![Value::Text("other".into())]);
        assert!(
            SourceOccurrenceValueWitness713::bind_source(
                &source,
                &handles,
                &context,
                &registry,
                |handle| { wrong_class.get(&handle).cloned() },
            )
            .is_err()
        );
        let mut wrong_epoch = source.clone();
        wrong_epoch.environment_revision = SemanticEnvId::new(714);
        assert!(
            SourceOccurrenceValueWitness713::bind_source(
                &wrong_epoch,
                &handles,
                &context,
                &registry,
                |handle| values.get(&handle).cloned(),
            )
            .is_err()
        );
        let historical = SourceGammaSupportImage662 {
            support: SourceGammaSupportKind662::Historical {
                classes: vec![(
                    match &source.support {
                        SourceGammaSupportKind662::Current { classes, .. } => classes[0].0.clone(),
                        _ => unreachable!(),
                    },
                    2,
                )],
            },
            ..source
        };
        assert!(
            SourceOccurrenceValueWitness713::bind_source(
                &historical,
                &handles,
                &context,
                &registry,
                |handle| values.get(&handle).cloned(),
            )
            .is_err()
        );
    }
}
