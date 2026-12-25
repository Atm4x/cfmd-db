use std::collections::{BTreeMap, HashMap};

use crate::{
    DetachedReadContext468, Error, ErrorKind, ExactRelationMutation, Query, RelationId,
    RelationResult, Result, RevisionId, SourceManyEdgePatch474, SourceOwnedClosure476,
    SourceOwnedEdgePatch475, SourceReferencePatch474, SourceScalarPatchBatch473,
};

/// Read-only, pinned candidate of one already-certified scalar object batch.
/// The source remains Physical/B1; this structure only retains exact row deltas.
#[derive(Debug, Clone)]
pub struct SourceScalarCandidate478 {
    core: ExactCandidateCore478,
    batch: SourceScalarPatchBatch473,
}

/// The same exact Physical/B1 overlay for a validated ownership cascade.
/// It holds only the source-issued edge/object delta and no full semantic world.
#[derive(Debug, Clone)]
pub struct SourceOwnedCandidate478 {
    core: ExactCandidateCore478,
    closure: SourceOwnedClosure476,
}

#[derive(Debug, Clone)]
pub(crate) struct ExactCandidateCore478 {
    reader: DetachedReadContext468,
    changes: BTreeMap<kernel_types::SemanticId, ExactChange478>,
}

#[derive(Debug, Clone)]
struct ExactChange478 {
    inserted: Vec<kernel_query::Row>,
    removed: Vec<kernel_query::Row>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourceEffectPreview478 {
    pub source_revision: RevisionId,
    pub target_revision: RevisionId,
    pub touched_relations: usize,
    pub inserted_occurrences: usize,
    pub removed_occurrences: usize,
}

pub type SourceScalarPreview478 = SourceEffectPreview478;

/// Only existing typed, source-certified graph patch constructors may enter
/// this exact-effect candidate. Raw relation mutations have no constructor.
#[derive(Debug, Clone)]
pub enum SourceGraphPatch478 {
    Reference(SourceReferencePatch474),
    Many(SourceManyEdgePatch474),
    Owned(SourceOwnedEdgePatch475),
}

impl From<SourceReferencePatch474> for SourceGraphPatch478 {
    fn from(value: SourceReferencePatch474) -> Self {
        Self::Reference(value)
    }
}
impl From<SourceManyEdgePatch474> for SourceGraphPatch478 {
    fn from(value: SourceManyEdgePatch474) -> Self {
        Self::Many(value)
    }
}
impl From<SourceOwnedEdgePatch475> for SourceGraphPatch478 {
    fn from(value: SourceOwnedEdgePatch475) -> Self {
        Self::Owned(value)
    }
}

#[derive(Debug, Clone)]
pub struct SourceGraphCandidate478 {
    core: ExactCandidateCore478,
    patch: SourceGraphPatch478,
}

struct ExactPhysicalOverlay478<'a> {
    source: kernel_plan::PinnedDirectRelationRead<'a>,
    changes: &'a BTreeMap<kernel_types::SemanticId, ExactChange478>,
}

fn counts478(rows: &[kernel_query::Row]) -> HashMap<kernel_query::Row, usize> {
    let mut counts = HashMap::new();
    for row in rows {
        *counts.entry(row.clone()).or_insert(0) += 1;
    }
    counts
}

impl kernel_query::RelationReadSource for ExactPhysicalOverlay478<'_> {
    fn row_count(
        &self,
        relation: kernel_types::SemanticId,
    ) -> std::result::Result<usize, kernel_query::RelQueryError> {
        let source_count = self.source.row_count(relation)?;
        let Some(change) = self.changes.get(&relation) else {
            return Ok(source_count);
        };
        source_count
            .checked_sub(change.removed.len())
            .and_then(|count| count.checked_add(change.inserted.len()))
            .ok_or(kernel_query::RelQueryError::InvalidRevisionTransition)
    }

    fn filter_equal(
        &self,
        relation: kernel_types::SemanticId,
        column: usize,
        value: &kernel_model::Value,
        equivalence: kernel_types::SemanticId,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> std::result::Result<Vec<kernel_query::Row>, kernel_query::RelQueryError> {
        use kernel_query::RelQueryError;
        let mut rows =
            self.source
                .filter_equal(relation, column, value, equivalence, context, registry)?;
        let Some(change) = self.changes.get(&relation) else {
            return Ok(rows);
        };
        let matches = |row: &kernel_query::Row| -> std::result::Result<bool, RelQueryError> {
            Ok(registry.equivalent(
                context,
                equivalence,
                row.get(column).ok_or(RelQueryError::ColumnOutOfBounds)?,
                value,
            )?)
        };
        let mut remaining = HashMap::new();
        for row in &change.removed {
            if matches(row)? {
                *remaining.entry(row).or_insert(0usize) += 1;
            }
        }
        rows.retain(|row| {
            if let Some(count) = remaining.get_mut(row)
                && *count > 0
            {
                *count -= 1;
                false
            } else {
                true
            }
        });
        if remaining.values().any(|count| *count != 0) {
            return Err(RelQueryError::InvalidRevisionTransition);
        }
        for row in &change.inserted {
            if matches(row)? {
                rows.push(row.clone());
            }
        }
        Ok(rows)
    }

    fn visit_rows(
        &self,
        relation: kernel_types::SemanticId,
        visitor: &mut dyn FnMut(
            &[kernel_model::Value],
        ) -> std::result::Result<(), kernel_query::RelQueryError>,
    ) -> std::result::Result<(), kernel_query::RelQueryError> {
        let Some(change) = self.changes.get(&relation) else {
            return self.source.visit_rows(relation, visitor);
        };
        let mut remaining = counts478(&change.removed);
        self.source.visit_rows(relation, &mut |row| {
            if let Some(count) = remaining.get_mut(row) {
                if *count > 0 {
                    *count -= 1;
                    return Ok(());
                }
            }
            visitor(row)
        })?;
        if remaining.values().any(|count| *count != 0) {
            return Err(kernel_query::RelQueryError::InvalidRevisionTransition);
        }
        for row in &change.inserted {
            visitor(row)?;
        }
        Ok(())
    }
}

impl ExactCandidateCore478 {
    pub(crate) fn issue(
        reader: DetachedReadContext468,
        mutations: &[ExactRelationMutation],
    ) -> Result<Self> {
        Self::issue_with_model480(reader, mutations, false)
    }

    /// The same query evaluator for a source-issued nonrelation-only candidate.
    /// No empty client relation intent is admitted by the regular issuer.
    pub(crate) fn issue_with_model480(
        reader: DetachedReadContext468,
        mutations: &[ExactRelationMutation],
        has_model: bool,
    ) -> Result<Self> {
        if mutations.is_empty() && !has_model {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "exact candidate has no effects",
            ));
        }
        let mut changes = BTreeMap::new();
        for mutation in mutations {
            if mutation.inserted.is_empty() && mutation.removed.is_empty() {
                return Err(Error::new(
                    ErrorKind::InvalidPlan,
                    "candidate contains an empty effect",
                ));
            }
            let semantic = kernel_types::SemanticId::from(mutation.relation);
            Self::certify_candidate_read1702(&reader, semantic)?;
            if changes
                .insert(semantic, Self::materialize_change1702(mutation))
                .is_some()
            {
                return Err(Error::new(
                    ErrorKind::InvalidPlan,
                    "candidate duplicates one relation delta",
                ));
            }
        }
        for (relation, change) in &changes {
            Self::certify_exact_removals503(&reader, *relation, &change.removed)?;
        }
        Ok(Self { reader, changes })
    }

    pub(crate) fn certify_candidate_read1702(
        reader: &DetachedReadContext468,
        relation: kernel_types::SemanticId,
    ) -> Result<()> {
        let footprint = kernel_query::RelExpr::Scan(relation)
            .prepare(reader.source.source_semantic_context460(), &reader.registry)
            .map_err(|error| {
                Error::new(
                    ErrorKind::InvalidPlan,
                    format!("candidate relation preparation failed: {error:?}"),
                )
            })?
            .read_footprint()
            .map_err(|error| {
                Error::new(
                    ErrorKind::InvalidPlan,
                    format!("candidate footprint failed: {error:?}"),
                )
            })?;
        reader.authority.require_read_footprint(&footprint)
    }

    fn materialize_change1702(mutation: &ExactRelationMutation) -> ExactChange478 {
        ExactChange478 {
            removed: mutation
                .removed
                .iter()
                .cloned()
                .map(|row| row.into_iter().map(Into::into).collect())
                .collect(),
            inserted: mutation
                .inserted
                .iter()
                .cloned()
                .map(|row| row.into_iter().map(Into::into).collect())
                .collect(),
        }
    }

    /// The caller holds the immutable, already admitted source plan. The
    /// read overlay is a derived coordinate view, not a second issuer.
    pub(crate) fn materialize_admitted1702(
        reader: DetachedReadContext468,
        mutations: &[ExactRelationMutation],
    ) -> Self {
        Self {
            reader,
            changes: mutations
                .iter()
                .map(|mutation| {
                    (
                        mutation.relation.into(),
                        Self::materialize_change1702(mutation),
                    )
                })
                .collect(),
        }
    }

    pub(crate) fn certify_exact_removals503(
        reader: &DetachedReadContext468,
        relation: kernel_types::SemanticId,
        removed: &[kernel_query::Row],
    ) -> Result<()> {
        let source = reader.source.pinned_relation_reader().map_err(|error| {
            Error::new(
                ErrorKind::InvariantViolation,
                format!("pinned candidate source unavailable: {error:?}"),
            )
        })?;
        use kernel_query::RelationReadSource;
        let physical_count = source.row_count(relation).map_err(|error| {
            Error::new(
                ErrorKind::InvariantViolation,
                format!("pinned candidate cardinality unavailable: {error:?}"),
            )
        })?;
        let witness = reader.source.source_relation_b1_witness475(relation);
        let Some(witness) = witness else {
            if physical_count == 0 && removed.is_empty() {
                return Ok(());
            }
            return Err(Error::new(
                ErrorKind::InvariantViolation,
                "nonempty Physical candidate relation has no matching B1 witness",
            ));
        };
        if witness.occurrence_count() != physical_count {
            return Err(Error::new(
                ErrorKind::InvariantViolation,
                "candidate B1 occurrence cardinality differs from pinned Physical",
            ));
        }
        let mut obligations = counts478(removed);
        for (expected, needed) in &mut obligations {
            let mut available = 0_usize;
            let handles = witness
                .live_gamma_class_handles(expected)
                .map_err(|error| {
                    Error::new(
                        ErrorKind::InvalidPlan,
                        format!("candidate removed row has invalid semantic class: {error:?}"),
                    )
                })?;
            for handle in handles {
                let rank = witness.logical_position_of_handle(handle).ok_or_else(|| {
                    Error::new(
                        ErrorKind::InvariantViolation,
                        "candidate B1 class handle has no source rank",
                    )
                })?;
                let actual = reader
                    .source
                    .source_row_by_b1_rank459(relation, rank)
                    .ok_or_else(|| {
                        Error::new(
                            ErrorKind::InvariantViolation,
                            "candidate B1 rank has no Physical occurrence",
                        )
                    })?;
                if !witness
                    .certifies_physical_row_for_handle(handle, &actual)
                    .map_err(|error| {
                        Error::new(
                            ErrorKind::InvariantViolation,
                            format!("candidate Physical/B1 class mismatch: {error:?}"),
                        )
                    })?
                {
                    return Err(Error::new(
                        ErrorKind::InvariantViolation,
                        "candidate Physical row differs from pinned B1 class",
                    ));
                }
                if actual == *expected {
                    available += 1;
                    if available == *needed {
                        break;
                    }
                }
            }
            if available < *needed {
                return Err(Error::new(
                    ErrorKind::InvalidPlan,
                    "candidate exact FIFO removal exceeds pinned source occurrences",
                ));
            }
        }
        Ok(())
    }

    pub(crate) fn preview(&self) -> SourceEffectPreview478 {
        SourceEffectPreview478 {
            source_revision: self.reader.revision(),
            target_revision: RevisionId::new(self.reader.revision().raw() + 1),
            touched_relations: self.changes.len(),
            inserted_occurrences: self
                .changes
                .values()
                .map(|change| change.inserted.len())
                .sum(),
            removed_occurrences: self
                .changes
                .values()
                .map(|change| change.removed.len())
                .sum(),
        }
    }

    pub(crate) fn execute(&self, query: &Query) -> Result<RelationResult> {
        self.with_certified_overlay1709(query, |prepared, overlay, context| {
            prepared
                .evaluate(overlay, context, &self.reader.registry)
                .map(Into::into)
        })
    }

    pub(crate) fn count_source_scan1709(&self, query: &Query) -> Result<usize> {
        self.with_certified_overlay1709(query, |prepared, overlay, context| {
            prepared.scan_cardinality1709(overlay, context)
        })
    }

    fn with_certified_overlay1709<T>(
        &self,
        query: &Query,
        evaluate: impl FnOnce(
            &kernel_query::PreparedRelExpr,
            &ExactPhysicalOverlay478<'_>,
            &kernel_schema::SemanticContext,
        ) -> std::result::Result<T, kernel_query::RelQueryError>,
    ) -> Result<T> {
        let context = self.reader.source.source_semantic_context460();
        let prepared = query
            .inner
            .prepare(context, &self.reader.registry)
            .map_err(|error| crate::query::query_error_at(query, &error))?;
        let footprint = prepared
            .read_footprint()
            .map_err(|error| crate::query::query_error_at(query, &error))?;
        self.reader.authority.require_read_footprint(&footprint)?;
        let source = self
            .reader
            .source
            .bind_source_epoch(prepared.scan_relations())
            .map_err(|error| {
                Error::new(
                    ErrorKind::InvariantViolation,
                    format!("candidate pinned source admission failed: {error:?}"),
                )
            })?;
        let overlay = ExactPhysicalOverlay478 {
            source: *source.reader(),
            changes: &self.changes,
        };
        evaluate(&prepared, &overlay, context)
            .map_err(|error| crate::query::query_error_at(query, &error))
    }
    /// Capture a durable relational read from exactly the same pinned Physical
    /// overlay that serves speculative query results. The temporary maintained
    /// query state is a causal proof, not a retained base relation catalog.
    pub(crate) fn execute_observed489(
        &self,
        query: &Query,
    ) -> Result<(RelationResult, kernel_query::RelCausalCapsule)> {
        let context = self.reader.source.source_semantic_context460();
        let registry = &self.reader.registry;
        let prepared = query
            .inner
            .prepare(context, registry)
            .map_err(|error| crate::query::query_error_at(query, &error))?;
        let footprint = prepared
            .read_footprint()
            .map_err(|error| crate::query::query_error_at(query, &error))?;
        self.reader.authority.require_read_footprint(&footprint)?;
        let source = self
            .reader
            .source
            .bind_source_epoch(prepared.scan_relations())
            .map_err(|error| {
                Error::new(
                    ErrorKind::InvariantViolation,
                    format!("observed pinned source admission failed: {error:?}"),
                )
            })?;
        let overlay = ExactPhysicalOverlay478 {
            source: *source.reader(),
            changes: &self.changes,
        };
        let mut state = kernel_query::MaterializedRelPlanState::build_with_source_and_scan_seeds_and_schema_binding(
            &query.inner, &overlay, source.schema_binding(), registry,
            &std::collections::BTreeMap::new(),
        ).map_err(|error| crate::query::query_error_at(query, &error))?;
        state
            .bind_revision(kernel_types::RevisionId::new(self.reader.revision().raw()))
            .map_err(|error| crate::query::query_error_at(query, &error))?;
        let result = state
            .output_value(context, registry)
            .map_err(|error| crate::query::query_error_at(query, &error))?;
        let capsule = kernel_query::RelCausalCapsule::capture(&state)
            .map_err(|error| crate::query::query_error_at(query, &error))?;
        Ok((result.into(), capsule))
    }

    pub(crate) fn formation_observation_reader489(reader: DetachedReadContext468) -> Self {
        Self {
            reader,
            changes: BTreeMap::new(),
        }
    }

    pub(crate) fn touched_relations(&self) -> Vec<RelationId> {
        self.changes
            .keys()
            .map(|relation| RelationId::new(relation.raw()))
            .collect()
    }
}

impl SourceScalarCandidate478 {
    pub(crate) fn issue(
        reader: DetachedReadContext468,
        batch: SourceScalarPatchBatch473,
    ) -> Result<Self> {
        if reader.database_identity != batch.database_identity
            || reader.revision() != batch.epoch.source_revision
            || reader.source.source_semantic_context460() != &batch.epoch.source_context
        {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "scalar candidate has a foreign or stale epoch",
            ));
        }
        let core = ExactCandidateCore478::issue(
            reader,
            &batch.mutations.values().cloned().collect::<Vec<_>>(),
        )?;
        Ok(Self { core, batch })
    }
    #[must_use]
    pub fn preview(&self) -> SourceEffectPreview478 {
        self.core.preview()
    }
    pub fn execute(&self, query: &Query) -> Result<RelationResult> {
        self.core.execute(query)
    }
    pub fn into_batch(self) -> SourceScalarPatchBatch473 {
        self.batch
    }
    #[must_use]
    pub fn touched_relations(&self) -> Vec<RelationId> {
        self.core.touched_relations()
    }
}

impl SourceOwnedCandidate478 {
    pub(crate) fn issue(
        reader: DetachedReadContext468,
        closure: SourceOwnedClosure476,
    ) -> Result<Self> {
        closure.validate_journal_formation477(reader.database_identity, &reader)?;
        let core = ExactCandidateCore478::issue(reader, closure.exact_mutations478())?;
        Ok(Self { core, closure })
    }
    #[must_use]
    pub fn preview(&self) -> SourceEffectPreview478 {
        self.core.preview()
    }
    pub fn execute(&self, query: &Query) -> Result<RelationResult> {
        self.core.execute(query)
    }
    pub fn into_closure(self) -> SourceOwnedClosure476 {
        self.closure
    }
    #[must_use]
    pub fn touched_relations(&self) -> Vec<RelationId> {
        self.core.touched_relations()
    }
}

impl SourceGraphCandidate478 {
    pub(crate) fn issue(
        reader: DetachedReadContext468,
        patch: SourceGraphPatch478,
    ) -> Result<Self> {
        let underlying = match &patch {
            SourceGraphPatch478::Reference(p) => &p.patch,
            SourceGraphPatch478::Many(p) => &p.patch,
            SourceGraphPatch478::Owned(p) => &p.patch,
        };
        underlying.validate_formation473(reader.database_identity, &reader)?;
        let core =
            ExactCandidateCore478::issue(reader, std::slice::from_ref(&underlying.mutation))?;
        Ok(Self { core, patch })
    }
    #[must_use]
    pub fn preview(&self) -> SourceEffectPreview478 {
        self.core.preview()
    }
    pub fn execute(&self, query: &Query) -> Result<RelationResult> {
        self.core.execute(query)
    }
    pub fn into_patch(self) -> SourceGraphPatch478 {
        self.patch
    }
    #[must_use]
    pub fn touched_relations(&self) -> Vec<RelationId> {
        self.core.touched_relations()
    }
}

#[cfg(test)]
mod cont503_b1_admission_tests {
    use super::*;
    use crate::{
        Database, EquivalenceId, PrimitiveEquivalence, RelationId, RelationSchema, Schema, Storage,
        TransactionId, Type, Value,
    };

    #[test]
    fn cont503_exact_bag_removal_and_cardinality_match_physical_fifo() {
        let relation = RelationId::new(503_001);
        let equivalence = EquivalenceId::new(503_002);
        let schema = Schema::builder()
            .equivalence(equivalence, PrimitiveEquivalence::I64Exact)
            .relation(RelationSchema::bag(relation, [Type::i64()], [equivalence]))
            .build()
            .unwrap();
        let path = std::env::temp_dir().join(format!("cfmd-cont503-bag-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        let db = Database::builder(&path)
            .storage(Storage::Directory)
            .schema(schema)
            .create()
            .unwrap();
        let epoch = db.source_epoch466().unwrap();
        db.commit_exact_source_native466(
            TransactionId::new(503_003),
            &epoch,
            &[ExactRelationMutation {
                relation,
                inserted: (0..256_i64).map(|i| vec![Value::I64(i % 7)]).collect(),
                removed: Vec::new(),
            }],
        )
        .unwrap();
        db.checkpoint_source_native466().unwrap();
        let reader = db.snapshot().unwrap().detach_source_native468().unwrap();
        let mut effect = ExactRelationMutation {
            relation,
            inserted: vec![vec![Value::I64(10)], vec![Value::I64(10)]],
            removed: vec![vec![Value::I64(3)], vec![Value::I64(3)]],
        };
        let candidate = ExactCandidateCore478::issue(reader.clone(), &[effect.clone()]).unwrap();
        let semantic = kernel_types::SemanticId::new(relation.raw());
        let overlay = ExactPhysicalOverlay478 {
            source: reader.source.pinned_relation_reader().unwrap(),
            changes: &candidate.changes,
        };
        use kernel_query::RelationReadSource;
        assert_eq!(overlay.row_count(semantic).unwrap(), 256);
        let mut rows = Vec::new();
        overlay
            .visit_rows(semantic, &mut |row| {
                rows.push(row.to_vec());
                Ok(())
            })
            .unwrap();
        assert_eq!(rows.len(), overlay.row_count(semantic).unwrap());
        assert_eq!(
            rows.iter()
                .filter(|row| row == &&vec![kernel_model::Value::I64(3)])
                .count(),
            35
        );
        assert_eq!(
            rows.iter()
                .filter(|row| row == &&vec![kernel_model::Value::I64(10)])
                .count(),
            2
        );
        let unchanged = ExactCandidateCore478::formation_observation_reader489(reader.clone());
        let unchanged_overlay = ExactPhysicalOverlay478 {
            source: reader.source.pinned_relation_reader().unwrap(),
            changes: &unchanged.changes,
        };
        assert_eq!(unchanged_overlay.row_count(semantic).unwrap(), 256);
        effect.removed = vec![vec![Value::I64(3)]; 38];
        assert_eq!(
            ExactCandidateCore478::issue(reader.clone(), &[effect])
                .unwrap_err()
                .kind(),
            ErrorKind::InvalidPlan
        );
        let nonexistent = ExactRelationMutation {
            relation,
            inserted: vec![vec![Value::I64(10)]],
            removed: vec![vec![Value::I64(503)]],
        };
        assert_eq!(
            ExactCandidateCore478::issue(reader, &[nonexistent])
                .unwrap_err()
                .kind(),
            ErrorKind::InvalidPlan
        );
        drop(db);
        std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn cont503_canonical_equivalence_does_not_replace_exact_physical_equality() {
        let relation = RelationId::new(503_021);
        let equivalence = EquivalenceId::new(503_022);
        let schema = Schema::builder()
            .equivalence(equivalence, PrimitiveEquivalence::TextAsciiCaseInsensitive)
            .relation(RelationSchema::bag(relation, [Type::text()], [equivalence]))
            .build()
            .unwrap();
        let path = std::env::temp_dir().join(format!("cfmd-cont503-text-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        let db = Database::builder(&path)
            .storage(Storage::Directory)
            .schema(schema)
            .create()
            .unwrap();
        let epoch = db.source_epoch466().unwrap();
        db.commit_exact_source_native466(
            TransactionId::new(503_023),
            &epoch,
            &[ExactRelationMutation {
                relation,
                inserted: ["AbC", "abc", "OTHER"]
                    .into_iter()
                    .map(|value| vec![Value::Text(value.into())])
                    .collect(),
                removed: Vec::new(),
            }],
        )
        .unwrap();
        db.checkpoint_source_native466().unwrap();
        let reader = db.snapshot().unwrap().detach_source_native468().unwrap();
        let absent_exact = ExactRelationMutation {
            relation,
            inserted: vec![],
            removed: vec![vec![Value::Text("ABC".into())]],
        };
        assert_eq!(
            ExactCandidateCore478::issue(reader.clone(), &[absent_exact])
                .unwrap_err()
                .kind(),
            ErrorKind::InvalidPlan
        );
        let valid = ExactRelationMutation {
            relation,
            inserted: vec![vec![Value::Text("ABC".into())]],
            removed: vec![vec![Value::Text("AbC".into())]],
        };
        let candidate = ExactCandidateCore478::issue(reader.clone(), &[valid]).unwrap();
        let overlay = ExactPhysicalOverlay478 {
            source: reader.source.pinned_relation_reader().unwrap(),
            changes: &candidate.changes,
        };
        use kernel_query::RelationReadSource;
        let mut rows = Vec::new();
        let semantic = kernel_types::SemanticId::new(relation.raw());
        overlay
            .visit_rows(semantic, &mut |row| {
                rows.push(row.to_vec());
                Ok(())
            })
            .unwrap();
        assert_eq!(overlay.row_count(semantic).unwrap(), rows.len());
        assert_eq!(
            rows,
            vec![
                vec![kernel_model::Value::Text("abc".into())],
                vec![kernel_model::Value::Text("OTHER".into())],
                vec![kernel_model::Value::Text("ABC".into())],
            ]
        );
        drop(db);
        std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn cont503_empty_source_and_set_obey_same_indexed_admission() {
        let relation = RelationId::new(503_011);
        let equivalence = EquivalenceId::new(503_012);
        let schema = Schema::builder()
            .equivalence(equivalence, PrimitiveEquivalence::I64Exact)
            .relation(RelationSchema::set(relation, [Type::i64()], [equivalence]))
            .build()
            .unwrap();
        let path = std::env::temp_dir().join(format!("cfmd-cont503-set-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        let db = Database::builder(&path)
            .storage(Storage::Directory)
            .schema(schema)
            .create()
            .unwrap();
        db.checkpoint_source_native466().unwrap();
        let source = db.snapshot().unwrap().detach_source_native468().unwrap();
        let insert_only = ExactRelationMutation {
            relation,
            inserted: vec![vec![Value::I64(1)]],
            removed: vec![],
        };
        let candidate = ExactCandidateCore478::issue(source.clone(), &[insert_only]).unwrap();
        let semantic = kernel_types::SemanticId::new(relation.raw());
        let overlay = ExactPhysicalOverlay478 {
            source: source.source.pinned_relation_reader().unwrap(),
            changes: &candidate.changes,
        };
        use kernel_query::RelationReadSource;
        assert_eq!(overlay.row_count(semantic).unwrap(), 1);
        let mut rows = Vec::new();
        overlay
            .visit_rows(semantic, &mut |row| {
                rows.push(row.to_vec());
                Ok(())
            })
            .unwrap();
        assert_eq!(rows, vec![vec![kernel_model::Value::I64(1)]]);
        let remove_absent = ExactRelationMutation {
            relation,
            inserted: vec![],
            removed: vec![vec![Value::I64(1)]],
        };
        assert_eq!(
            ExactCandidateCore478::issue(source, &[remove_absent])
                .unwrap_err()
                .kind(),
            ErrorKind::InvalidPlan
        );
        drop(db);
        std::fs::remove_dir_all(path).unwrap();
    }
}
