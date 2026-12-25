use super::*;
use std::collections::VecDeque;

type Node = (kernel_types::SemanticId, kernel_types::EntityId);

#[derive(Debug, Clone)]
pub struct SourceOwnedClosure476 {
    database_identity: u64,
    epoch: SourceNativeEpoch466,
    mutations: Vec<ExactRelationMutation>,
    deleted_objects: usize,
    deleted_relations: BTreeSet<RelationId>,
    authority: RuntimeAuthority,
    model_delta484: kernel_durability::DurableModelDelta,
}

impl SourceOwnedClosure476 {
    pub(crate) fn exact_mutations478(&self) -> &[ExactRelationMutation] {
        &self.mutations
    }
    /// Ensure that the closure and this journal were issued by the identical
    /// pinned source and session authority, not merely an equal revision id.
    pub(crate) fn validate_journal_formation477(
        &self,
        database_identity: u64,
        reader: &DetachedReadContext468,
    ) -> Result<()> {
        if self.database_identity != database_identity
            || self.database_identity != reader.database_identity
            || self.epoch.source_revision != reader.revision()
            || self.epoch.source_context != *reader.source.source_semantic_context460()
            || self.authority != reader.authority
        {
            return Err(invalid(
                "ownership closure is not issued by the journal's pinned source and authority",
            ));
        }
        Ok(())
    }

    pub(crate) fn exact_model_delta951(&self) -> kernel_durability::DurableModelDelta {
        self.model_delta484.clone()
    }

    pub(crate) fn verify_live_authority951(&self) -> Result<()> {
        for effect in &self.mutations {
            self.authority
                .require(Permission::ReadRelation(effect.relation))?;
            self.authority
                .require(Permission::WriteRelation(effect.relation))?;
            if self.deleted_relations.contains(&effect.relation) {
                self.authority
                    .require(Permission::DeleteObject(effect.relation))?;
            }
        }
        Ok(())
    }

    #[must_use]
    pub const fn deleted_objects(&self) -> usize {
        self.deleted_objects
    }
    #[must_use]
    pub fn changed_relations(&self) -> usize {
        self.mutations.len()
    }
}

fn invalid(msg: &'static str) -> Error {
    Error::new(ErrorKind::InvalidPlan, msg)
}
fn broken(msg: &'static str) -> Error {
    Error::new(ErrorKind::InvariantViolation, msg)
}

#[derive(Clone, Copy)]
struct Edge {
    relation: kernel_types::SemanticId,
    target_type: kernel_types::SemanticId,
    orphan_policy: Option<kernel_schema::OrphanPolicyDef>,
}

struct Closure<'a> {
    reader: &'a DetachedReadContext468,
    owned_incoming: BTreeMap<kernel_types::SemanticId, Vec<Edge>>,
    incident: BTreeMap<kernel_types::SemanticId, Vec<(Edge, usize)>>,
    references:
        BTreeMap<kernel_types::SemanticId, Vec<(kernel_types::SemanticId, usize, bool, bool)>>,
    objects: BTreeMap<kernel_types::SemanticId, (kernel_types::SemanticId, usize)>,
    effects: BTreeMap<RelationId, ExactRelationMutation>,
    removed: BTreeSet<(kernel_types::SemanticId, usize)>,
    deleted: BTreeSet<Node>,
    frontier: VecDeque<Node>,
}

impl DetachedReadContext468 {
    fn pinned_occurrences476(
        &self,
        relation: kernel_types::SemanticId,
        column: usize,
        kind: kernel_types::SemanticId,
        entity: kernel_types::EntityId,
    ) -> Result<Vec<(usize, Row)>> {
        self.authority
            .require(Permission::ReadRelation(RelationId::new(relation.raw())))?;
        let witness = self
            .source
            .source_relation_b1_witness475(relation)
            .ok_or_else(|| broken("missing pinned B1 relation witness"))?;
        let binding = self
            .source
            .bind_source_epoch([relation])
            .map_err(|_| broken("cannot bind pinned Physical epoch"))?;
        let mut positions = witness.typed_entity_positions(column, kind, entity);
        positions.sort_unstable();
        if positions.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(broken("duplicate B1 occurrence position"));
        }
        positions
            .into_iter()
            .map(|position| {
                let handle = witness
                    .occurrence_handle_at_position(position)
                    .ok_or_else(|| broken("B1 position lacks stable handle"))?;
                let row = kernel_revision::RelationMutationSource::row_at_handle(
                    binding.reader(),
                    relation,
                    handle,
                )
                .ok_or_else(|| broken("Physical source lacks indexed occurrence"))?;
                if !witness
                    .certifies_physical_row_for_handle(handle, &row)
                    .map_err(|_| broken("Physical/B1 certification failed"))?
                {
                    return Err(broken("Physical/B1 occurrence equivalence mismatch"));
                }
                Ok((position, row.into_iter().map(Into::into).collect::<Row>()))
            })
            .collect()
    }
}

impl<'a> Closure<'a> {
    fn new(reader: &'a DetachedReadContext468) -> Result<Self> {
        let schema = &reader.source.source_semantic_context460().schema;
        let mut objects = BTreeMap::new();
        for object in schema.objects() {
            let columns = schema
                .relation_column_ids(object.relation)
                .ok_or_else(|| broken("object semantic columns missing"))?;
            let identity = columns
                .iter()
                .position(|column| *column == object.identity_column)
                .ok_or_else(|| broken("object identity semantic column missing"))?;
            if objects
                .insert(object.entity_type, (object.relation, identity))
                .is_some()
            {
                return Err(broken("duplicate authoritative entity type"));
            }
        }
        let mut owned_incoming: BTreeMap<_, Vec<Edge>> = BTreeMap::new();
        let mut incident: BTreeMap<_, Vec<(Edge, usize)>> = BTreeMap::new();
        let mut references: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for def in schema.relations() {
            if let Some([(.., source_type), (.., target_type)]) =
                crate::lifecycle::object_edge_columns(def)
            {
                let edge = Edge {
                    relation: def.id,
                    target_type,
                    orphan_policy: schema
                        .owned_relationship(def.id)
                        .map(|owned| owned.orphan_policy),
                };
                incident.entry(source_type).or_default().push((edge, 0));
                incident.entry(target_type).or_default().push((edge, 1));
                if edge.orphan_policy.is_some() {
                    owned_incoming.entry(target_type).or_default().push(edge);
                }
            }
            for (column, ty) in def.columns.iter().enumerate() {
                for &kind in objects.keys() {
                    let (historical, live) = reference_kinds(ty, kind);
                    if historical || live {
                        references
                            .entry(kind)
                            .or_default()
                            .push((def.id, column, historical, live));
                    }
                }
            }
        }
        Ok(Self {
            reader,
            owned_incoming,
            incident,
            references,
            objects,
            effects: BTreeMap::new(),
            removed: BTreeSet::new(),
            deleted: BTreeSet::new(),
            frontier: VecDeque::new(),
        })
    }

    fn remove(
        &mut self,
        rel: kernel_types::SemanticId,
        pos: usize,
        row: Row,
        object: bool,
    ) -> Result<bool> {
        if self.removed.contains(&(rel, pos)) {
            return Ok(false);
        }
        let id = RelationId::new(rel.raw());
        if object {
            self.reader
                .authority
                .require(Permission::DeleteObject(id))?;
        } else {
            self.reader
                .authority
                .require(Permission::WriteRelation(id))?;
        }
        self.removed.insert((rel, pos));
        self.effects
            .entry(id)
            .or_insert_with(|| ExactRelationMutation {
                relation: id,
                inserted: Vec::new(),
                removed: Vec::new(),
            })
            .removed
            .push(row);
        Ok(true)
    }

    fn incoming(&self, node: Node) -> Result<usize> {
        let mut count = 0usize;
        let mut original = 0usize;
        for edge in self.owned_incoming.get(&node.0).into_iter().flatten() {
            let rows = self
                .reader
                .pinned_occurrences476(edge.relation, 1, node.0, node.1)?;
            original = original
                .checked_add(rows.len())
                .ok_or_else(|| broken("original ownership count overflow"))?;
            let live = rows
                .into_iter()
                .filter(|(pos, _)| !self.removed.contains(&(edge.relation, *pos)))
                .count();
            count = count
                .checked_add(live)
                .ok_or_else(|| broken("ownership count overflow"))?;
        }
        if original > 1 {
            return Err(Error::new(
                ErrorKind::Cardinality,
                "source ownership graph already violates exclusive incoming ownership",
            ));
        }
        Ok(count)
    }

    fn delete(&mut self, node: Node) -> Result<()> {
        if self.deleted.contains(&node) {
            return Ok(());
        }
        if self.incoming(node)? != 0 {
            return Err(invalid("orphan is still owned by an external entity"));
        }
        let (rel, col) = *self
            .objects
            .get(&node.0)
            .ok_or_else(|| broken("owned entity type has no object relation"))?;
        let rows = self
            .reader
            .pinned_occurrences476(rel, col, node.0, node.1)?;
        if rows.len() != 1 {
            return Err(Error::new(
                ErrorKind::Cardinality,
                "orphan identity does not identify exactly one Physical object",
            ));
        }
        for (pos, row) in rows {
            self.remove(rel, pos, row, true)?;
        }
        self.deleted.insert(node);
        self.frontier.push_back(node);
        Ok(())
    }

    fn normalize_edges(&mut self, node: Node) -> Result<()> {
        for (edge, column) in self.incident.get(&node.0).cloned().unwrap_or_default() {
            for (pos, row) in
                self.reader
                    .pinned_occurrences476(edge.relation, column, node.0, node.1)?
            {
                if !self.remove(edge.relation, pos, row.clone(), false)? {
                    continue;
                }
                if column != 0
                    || edge.orphan_policy != Some(kernel_schema::OrphanPolicyDef::DeleteIfUnowned)
                {
                    continue;
                }
                let child = match row.get(1) {
                    Some(crate::Value::HistoricalEntityRef(value))
                        if kernel_types::SemanticId::new(value.entity_type.raw())
                            == edge.target_type =>
                    {
                        (edge.target_type, kernel_types::EntityId::new(value.id))
                    }
                    _ => return Err(broken("owned descendant edge has invalid typed identity")),
                };
                if self.incoming(child)? == 0 {
                    self.delete(child)?;
                }
            }
        }
        Ok(())
    }

    /// A single least-fixed-point evaluator for both detached-owned-orphan
    /// seeds and explicit object-death seeds. The seed is a source-certified
    /// typed identity; no relation payload is rebuilt or retained.
    fn finish484(mut self, database_identity: u64) -> Result<SourceOwnedClosure476> {
        while let Some(node) = self.frontier.pop_front() {
            self.normalize_edges(node)?;
        }
        self.check_dangling()?;
        // The same fixed point must retire *both* physical occurrences and
        // their independent lifecycle/carrier/field coordinates. Otherwise a
        // deleted identity remains a zombie in the non-relation authority.
        let source = self
            .reader
            .source
            .source_non_relation_view462()
            .ok_or_else(|| broken("closure lifecycle epoch differs from Physical/B1"))?;
        let mut removed_by_type: BTreeMap<kernel_types::SemanticId, Vec<kernel_types::EntityId>> =
            BTreeMap::new();
        let mut deleted_live = BTreeSet::new();
        let mut removed_roots = Vec::new();
        for &(kind, historical) in &self.deleted {
            let live = lifecycle_entity_id(crate::TypeId::new(kind.raw()), historical.raw());
            if !source.lifecycle.entities.contains(&live)
                || !source
                    .carriers
                    .get(&kind)
                    .is_some_and(|carrier| carrier.contains(&live))
            {
                return Err(broken(
                    "removed Physical object has no source lifecycle/carrier member",
                ));
            }
            if source.lifecycle.roots.contains(&live) {
                removed_roots.push(live);
            }
            removed_by_type.entry(kind).or_default().push(live);
            deleted_live.insert(live);
        }
        removed_roots.sort_unstable();
        // Canonical delta order is by lifecycle EntityId, which is a stable
        // typed hash, not by source historical ID or object-relation order.
        // Never assume the graph fixed-point traversal preserves that order.
        for members in removed_by_type.values_mut() {
            members.sort_unstable();
        }
        let fields = source
            .fields
            .iter()
            .filter_map(|(&(field, owner), _)| {
                deleted_live
                    .contains(&owner)
                    .then_some(kernel_durability::DurableFieldPatch {
                        field,
                        owner,
                        value: None,
                    })
            })
            .collect();
        let keeps_alive = source
            .lifecycle
            .keeps_alive
            .iter()
            .filter_map(|(parent, children)| {
                if deleted_live.contains(parent) {
                    return Some(kernel_durability::DurableKeepsAlivePatch {
                        parent: *parent,
                        target_present: false,
                        inserted: Vec::new(),
                        removed: Vec::new(),
                    });
                }
                let removed: Vec<_> = children
                    .iter()
                    .copied()
                    .filter(|child| deleted_live.contains(child))
                    .collect();
                (!removed.is_empty()).then_some(kernel_durability::DurableKeepsAlivePatch {
                    parent: *parent,
                    target_present: true,
                    inserted: Vec::new(),
                    removed,
                })
            })
            .collect();
        let model_delta484 = kernel_durability::DurableModelDelta::from_parts(
            kernel_durability::DurableModelDeltaFields {
                carriers: removed_by_type
                    .into_iter()
                    .map(
                        |(carrier, removed)| kernel_durability::DurableCarrierPatch {
                            carrier,
                            target_present: true,
                            inserted: (Vec::new()).into(),
                            removed: removed.into(),
                        },
                    )
                    .collect(),
                fields,
                lifecycle_entities_removed: deleted_live.into_iter().collect(),
                lifecycle_roots_removed: (removed_roots).into(),
                lifecycle_keeps_alive: keeps_alive,
                ..Default::default()
            },
        );
        let deleted_relations = self
            .deleted
            .iter()
            .map(|(kind, _)| {
                let (relation, _) = self.objects.get(kind).expect("certified object contract");
                RelationId::new(relation.raw())
            })
            .collect();
        Ok(SourceOwnedClosure476 {
            database_identity,
            epoch: SourceNativeEpoch466 {
                source_revision: self.reader.revision(),
                source_context: self.reader.source.source_semantic_context460().clone(),
                local_source_owner1042: None,
            },
            deleted_objects: self.deleted.len(),
            deleted_relations,
            authority: self.reader.authority.clone(),
            mutations: self.effects.into_values().collect(),
            model_delta484,
        })
    }

    fn check_dangling(&self) -> Result<()> {
        for &(kind, id) in &self.deleted {
            for &(relation, column, historical, live) in
                self.references.get(&kind).into_iter().flatten()
            {
                if historical {
                    for (pos, _) in self
                        .reader
                        .pinned_occurrences476(relation, column, kind, id)?
                    {
                        if !self.removed.contains(&(relation, pos)) {
                            return Err(invalid(
                                "orphan deletion would leave a dangling historical reference",
                            ));
                        }
                    }
                }
                if live {
                    let live_id = lifecycle_entity_id(crate::TypeId::new(kind.raw()), id.raw());
                    for (pos, _) in self
                        .reader
                        .pinned_occurrences476(relation, column, kind, live_id)?
                    {
                        if !self.removed.contains(&(relation, pos)) {
                            return Err(invalid(
                                "orphan deletion would leave a dangling live reference",
                            ));
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

fn reference_kinds(ty: &kernel_schema::TypeExpr, kind: kernel_types::SemanticId) -> (bool, bool) {
    use kernel_schema::{ScalarType, TypeExpr};
    match ty {
        TypeExpr::Scalar(ScalarType::HistoricalEntityId(id)) => (*id == kind, false),
        TypeExpr::Scalar(ScalarType::LiveEntityRef(id)) => (false, *id == kind),
        TypeExpr::Product(parts) | TypeExpr::Sum(parts) => {
            parts.values().fold((false, false), |acc, part| {
                join_kinds(acc, reference_kinds(part, kind))
            })
        }
        TypeExpr::Option(inner)
        | TypeExpr::Seq(inner)
        | TypeExpr::Mu { body: inner, .. }
        | TypeExpr::Set { element: inner, .. }
        | TypeExpr::Bag { element: inner, .. } => reference_kinds(inner, kind),
        TypeExpr::Map { key, value, .. } => {
            join_kinds(reference_kinds(key, kind), reference_kinds(value, kind))
        }
        _ => (false, false),
    }
}

fn join_kinds(a: (bool, bool), b: (bool, bool)) -> (bool, bool) {
    (a.0 || b.0, a.1 || b.1)
}

impl<E: crate::Object> SourceObjectSet469<E> {
    /// Delete one existing source-certified object and its entire incident edge
    /// closure in a single rowless WAL. Outgoing DeleteIfUnowned edges seed
    /// transitive deletion; Keep targets survive. An externally owned root or
    /// any dangling historical/live reference is rejected before WAL.
    ///
    /// The object and its relationships are explicit schema declarations;
    /// this method does not reinterpret Many/OwnedMany as virtual state.
    pub fn stage_delete_object_graph484(&self, id: crate::Id<E>) -> Result<SourceOwnedClosure476> {
        // Bind the object type against the *same* schema/Physical epoch as B1.
        let mut builder = Closure::new(&self.reader)?;
        let kind: kernel_types::SemanticId = E::type_id().into();
        let relation: kernel_types::SemanticId = E::relation_id().into();
        if builder.objects.get(&kind).map(|(declared, _)| *declared) != Some(relation) {
            return Err(invalid(
                "source graph death has no authoritative typed object contract",
            ));
        }
        // This checks exact unique object identity, all registered incoming
        // owners and DeleteObject authority before touching an effect.
        builder.delete((kind, kernel_types::EntityId::new(id.raw())))?;
        let closure = builder.finish484(self.reader.database_identity)?;
        // The entire fixed point has one exact Physical + model lifecycle
        // certificate; the kernel independently validates its canonical delta.
        Ok(closure)
    }

    /// Compute the least orphan fixed point using only pinned typed B1 postings.
    /// No full Revision, retained relation catalog, or independent WAL is created.
    pub fn stage_owned_orphan_closure476<T: crate::Object>(
        &self,
        field: &str,
        target: crate::Id<T>,
        owner: crate::Id<E>,
    ) -> Result<SourceOwnedClosure476> {
        let policy = E::many_fields()
            .into_iter()
            .find(|f| f.name() == field)
            .and_then(|f| f.orphan_policy())
            .ok_or_else(|| invalid("orphan deletion requires OwnedMany"))?;
        if policy != crate::OrphanPolicy::DeleteIfUnowned {
            return Err(invalid("orphan deletion requires DeleteIfUnowned policy"));
        }
        let initial =
            self.stage_owned_edge_checked475::<T>(field, target, Some(owner), None, true)?;
        let mutation = &initial.patch.mutation;
        if mutation.removed.len() != 1 || !mutation.inserted.is_empty() {
            return Err(broken(
                "orphan deletion must begin with exactly one edge removal",
            ));
        }
        let edge_relation: kernel_types::SemanticId = mutation.relation.into();
        let mut builder = Closure::new(&self.reader)?;
        let candidates = self.reader.pinned_occurrences476(
            edge_relation,
            1,
            T::type_id().into(),
            kernel_types::EntityId::new(target.raw()),
        )?;
        let seed = candidates
            .into_iter()
            .filter(|(_, row)| row == &mutation.removed[0])
            .collect::<Vec<_>>();
        if seed.len() != 1 {
            return Err(broken("orphan edge has no unique source occurrence"));
        }
        let (pos, row) = seed.into_iter().next().expect("exactly one");
        builder.remove(edge_relation, pos, row, false)?;
        builder.delete((
            T::type_id().into(),
            kernel_types::EntityId::new(target.raw()),
        ))?;
        let mut closure = builder.finish484(initial.patch.database_identity)?;
        Ok(closure)
    }
}

impl Database<kernel_revision::RowlessRevisionCandidate> {
    /// Publish the source-certified transitive deletion through the sole WAL.
    pub fn commit_source_owned_closure476(
        &self,
        transaction: TransactionId,
        closure: SourceOwnedClosure476,
    ) -> Result<CommitOutcome> {
        self.commit_source_owned_closure_borrowed477(transaction, &closure)
    }

    pub(crate) fn commit_source_owned_closure_borrowed477(
        &self,
        transaction: TransactionId,
        closure: &SourceOwnedClosure476,
    ) -> Result<CommitOutcome> {
        if closure.database_identity != self.identity {
            return Err(invalid("orphan closure belongs to another database"));
        }
        // Authorization is live again at publication, not only at formation:
        // a revoked source session cannot use an old closure certificate.
        closure.verify_live_authority951()?;
        self.commit_exact_source_native_mixed480(
            transaction,
            &closure.epoch,
            &closure.mutations,
            &closure.model_delta484,
        )
    }
}
