use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    sync::Arc,
};

use kernel_identity::{DenseEntityIds, DenseEntitySet, DenseIdentityError, LocalEntityId};
use kernel_persistent::{PersistentOrdMap, PersistentOrdSet};
use kernel_types::EntityId;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum LifecycleFact {
    Root(EntityId),
    KeepsAlive { parent: EntityId, child: EntityId },
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LifecycleIntent {
    edits: BTreeMap<LifecycleFact, bool>,
}

impl LifecycleIntent {
    pub fn set(&mut self, fact: LifecycleFact, present: bool) {
        self.edits.insert(fact, present);
    }

    #[must_use]
    pub fn edits(&self) -> &BTreeMap<LifecycleFact, bool> {
        &self.edits
    }

    #[must_use]
    pub fn then(&self, next: &Self) -> Self {
        let mut composed = self.clone();
        composed.edits.extend(next.edits.clone());
        composed
    }

    pub fn merge(left: &Self, right: &Self) -> Result<Self, LifecycleConflict> {
        let mut merged = left.clone();
        for (fact, &present) in &right.edits {
            if let Some(&existing) = merged.edits.get(fact)
                && existing != present
            {
                return Err(LifecycleConflict { fact: fact.clone() });
            }
            merged.edits.insert(fact.clone(), present);
        }
        Ok(merged)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LifecycleConflict {
    pub fact: LifecycleFact,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LifecycleGraph {
    pub entities: PersistentOrdSet<EntityId>,
    pub roots: PersistentOrdSet<EntityId>,
    pub keeps_alive: PersistentOrdMap<EntityId, PersistentOrdSet<EntityId>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DenseLifecycleProjection {
    ids: Arc<DenseEntityIds>,
    roots: DenseEntitySet,
    keeps_alive: PersistentOrdMap<LocalEntityId, PersistentOrdSet<LocalEntityId>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaintainedDenseLifecycle {
    ids: DenseEntityIds,
    roots: DenseEntitySet,
    keeps_alive: Vec<Vec<LocalEntityId>>,
    kept_by: Vec<Vec<LocalEntityId>>,
    live: DenseEntitySet,
}

impl MaintainedDenseLifecycle {
    pub fn compile(graph: &LifecycleGraph) -> Result<Self, DenseIdentityError> {
        let projection = DenseLifecycleProjection::compile(graph)?;
        Ok(Self::from_projection(projection))
    }

    #[must_use]
    pub fn compile_with_ids(graph: &LifecycleGraph, ids: &DenseEntityIds) -> Self {
        Self::from_projection(DenseLifecycleProjection::compile_with_ids(graph, ids))
    }

    fn from_projection(projection: DenseLifecycleProjection) -> Self {
        let mut kept_by = vec![Vec::new(); projection.ids.len()];
        let mut keeps_alive = vec![Vec::new(); projection.ids.len()];
        for (&parent, children) in &projection.keeps_alive {
            keeps_alive[parent.index()].extend(children.iter().copied());
            for &child in children {
                kept_by[child.index()].push(parent);
            }
        }
        for parents in &mut kept_by {
            parents.sort_unstable();
            parents.dedup();
        }
        let live = projection.live_set();
        Self {
            ids: (*projection.ids).clone(),
            roots: projection.roots,
            keeps_alive,
            kept_by,
            live,
        }
    }

    #[must_use]
    pub fn live_count(&self) -> usize {
        self.live.len()
    }

    #[must_use]
    pub fn live_entities(&self) -> BTreeSet<EntityId> {
        self.live
            .iter()
            .filter_map(|local| self.ids.external(local))
            .collect()
    }

    pub fn apply_intent(&mut self, intent: &LifecycleIntent) {
        let mut decrease_starts = Vec::new();
        let mut additions = Vec::new();

        for (fact, &present) in intent.edits() {
            match (fact, present) {
                (LifecycleFact::Root(entity), false) => {
                    if let Some(local) = self.ids.local(*entity)
                        && self.roots.remove(local)
                    {
                        decrease_starts.push(local);
                    }
                }
                (LifecycleFact::KeepsAlive { parent, child }, false) => {
                    let (Some(parent), Some(child)) =
                        (self.ids.local(*parent), self.ids.local(*child))
                    else {
                        continue;
                    };
                    if remove_sorted(&mut self.keeps_alive[parent.index()], child) {
                        remove_sorted(&mut self.kept_by[child.index()], parent);
                        decrease_starts.push(child);
                    }
                }
                (_, true) => additions.push(fact.clone()),
            }
        }

        if !decrease_starts.is_empty() {
            self.recompute_decrease_region(&decrease_starts);
        }

        let mut increase_starts = Vec::new();
        for fact in additions {
            match fact {
                LifecycleFact::Root(entity) => {
                    if let Some(local) = self.ids.local(entity) {
                        self.roots.insert(local);
                        increase_starts.push(local);
                    }
                }
                LifecycleFact::KeepsAlive { parent, child } => {
                    let (Some(parent), Some(child)) =
                        (self.ids.local(parent), self.ids.local(child))
                    else {
                        continue;
                    };
                    insert_sorted_unique(&mut self.keeps_alive[parent.index()], child);
                    insert_sorted_unique(&mut self.kept_by[child.index()], parent);
                    if self.live.contains(parent) {
                        increase_starts.push(child);
                    }
                }
            }
        }
        self.activate_from(&increase_starts);
    }

    fn recompute_decrease_region(&mut self, starts: &[LocalEntityId]) {
        let mut candidate = DenseEntitySet::with_capacity(self.ids.len());
        let mut queue = VecDeque::from(starts.to_vec());
        while let Some(entity) = queue.pop_front() {
            if candidate.contains(entity) {
                continue;
            }
            candidate.insert(entity);
            queue.extend(self.keeps_alive[entity.index()].iter().copied());
        }

        let mut surviving = DenseEntitySet::with_capacity(self.ids.len());
        let mut queue = VecDeque::new();
        for entity in candidate.iter() {
            let externally_supported = self.roots.contains(entity)
                || self.kept_by[entity.index()]
                    .iter()
                    .any(|&parent| self.live.contains(parent) && !candidate.contains(parent));
            if externally_supported {
                surviving.insert(entity);
                queue.push_back(entity);
            }
        }
        while let Some(parent) = queue.pop_front() {
            for &child in &self.keeps_alive[parent.index()] {
                if candidate.contains(child) && !surviving.contains(child) {
                    surviving.insert(child);
                    queue.push_back(child);
                }
            }
        }
        for entity in candidate.iter() {
            self.live.remove(entity);
        }
        for entity in surviving.iter() {
            self.live.insert(entity);
        }
    }

    fn activate_from(&mut self, starts: &[LocalEntityId]) {
        let mut queue = VecDeque::from(starts.to_vec());
        while let Some(entity) = queue.pop_front() {
            if self.live.contains(entity) {
                continue;
            }
            self.live.insert(entity);
            queue.extend(self.keeps_alive[entity.index()].iter().copied());
        }
    }
}

fn insert_sorted_unique(values: &mut Vec<LocalEntityId>, value: LocalEntityId) -> bool {
    match values.binary_search(&value) {
        Ok(_) => false,
        Err(index) => {
            values.insert(index, value);
            true
        }
    }
}

fn remove_sorted(values: &mut Vec<LocalEntityId>, value: LocalEntityId) -> bool {
    let Ok(index) = values.binary_search(&value) else {
        return false;
    };
    values.remove(index);
    true
}

impl DenseLifecycleProjection {
    pub fn compile(graph: &LifecycleGraph) -> Result<Self, DenseIdentityError> {
        let ids = DenseEntityIds::compile_ordered(graph.entities.iter())?;
        Ok(Self::compile_with_ids(graph, &ids))
    }

    #[must_use]
    pub fn compile_with_ids(graph: &LifecycleGraph, ids: &DenseEntityIds) -> Self {
        let mut roots = DenseEntitySet::with_capacity(ids.len());
        for root in graph.roots.iter().filter_map(|entity| ids.local(*entity)) {
            roots.insert(root);
        }
        let mut keeps_alive = PersistentOrdMap::default();
        for (parent, children) in &graph.keeps_alive {
            let Some(parent) = ids.local(*parent) else {
                continue;
            };
            let mapped = children
                .iter()
                .filter_map(|child| ids.local(*child))
                .collect::<PersistentOrdSet<_>>();
            if !mapped.is_empty() {
                keeps_alive.insert(parent, mapped);
            }
        }
        Self {
            ids: Arc::new(ids.clone()),
            roots,
            keeps_alive,
        }
    }

    #[must_use]
    pub fn compile_with_shared_ids(graph: &LifecycleGraph, ids: Arc<DenseEntityIds>) -> Self {
        let mut projection = Self::compile_with_ids(graph, ids.as_ref());
        projection.ids = ids;
        projection
    }

    /// Advances an immutable dense lifecycle without rebuilding existing roots or edges.
    /// The source graph is already validated; all existing identities and edges must survive.
    #[must_use]
    pub fn extend_monotone(
        &self,
        source: &LifecycleGraph,
        target: &LifecycleGraph,
        ids: Arc<DenseEntityIds>,
    ) -> Option<Self> {
        if !target.keeps_alive.shares_root_with(&source.keeps_alive) {
            return None;
        }
        let mut valid = true;
        let mut roots = self.roots.clone();
        target
            .roots
            .visit_exact_changes(&source.roots, |entity, present, existed| {
                if existed && !present {
                    valid = false;
                } else if present && !existed {
                    if let Some(local) = ids.local(*entity) {
                        roots.insert(local);
                    } else {
                        valid = false;
                    }
                }
            });
        target
            .entities
            .visit_exact_changes(&source.entities, |entity, present, existed| {
                if existed && !present || present && !existed && ids.local(*entity).is_none() {
                    valid = false;
                }
            });
        valid.then_some(Self {
            ids,
            roots,
            keeps_alive: self.keeps_alive.clone(),
        })
    }

    /// Exact flat-root derivative: the caller has certified that the source
    /// and target have no keeps-alive edges and root changes equal live changes.
    pub fn with_flat_root_changes1058<A: std::alloc::Allocator>(
        &self,
        ids: Arc<DenseEntityIds>,
        changes: impl IntoIterator<Item = (EntityId, bool)>,
        allocator: A,
    ) -> Option<Self> {
        if !self.keeps_alive.is_empty() {
            return None;
        }
        let mut result = self.clone();
        result.ids = ids;
        let mut local_changes = Vec::new_in(allocator);
        for (entity, present) in changes {
            let local = result.ids.local(entity)?;
            if result.roots.contains(local) == present {
                return None;
            }
            local_changes.push((local, present));
        }
        result
            .roots
            .apply_distinct_changes1058(&mut local_changes)?;
        Some(result)
    }

    /// Exact derivative of an already admitted canonical external graph.
    /// Dense IDs retain their source slots; changed parent sets share untouched
    /// persistent pages instead of copying all children of a touched parent.
    pub fn with_admitted_graph_changes1119<A: std::alloc::Allocator>(
        &self,
        source: &LifecycleGraph,
        target: &LifecycleGraph,
        ids: Arc<DenseEntityIds>,
        allocator: A,
    ) -> Option<Self> {
        let mut result = self.clone();
        result.ids = ids;
        let mut valid = true;
        let mut roots = Vec::new_in(allocator);
        target
            .roots
            .visit_exact_changes(&source.roots, |entity, present, old| {
                let Some(local) = result.ids.local(*entity) else {
                    valid = false;
                    return;
                };
                if result.roots.contains(local) != old
                    || (present && !target.entities.contains(entity))
                {
                    valid = false;
                    return;
                }
                roots.push((local, present));
            });
        result.roots.apply_distinct_changes1058(&mut roots)?;
        target
            .keeps_alive
            .visit_exact_changes(&source.keeps_alive, |parent, after, before| {
                let Some(local) = result.ids.local(*parent) else {
                    valid = false;
                    return;
                };
                if after.is_some() && !target.entities.contains(parent) {
                    valid = false;
                    return;
                }
                let empty = PersistentOrdSet::default();
                let mut children = result.keeps_alive.get(&local).cloned().unwrap_or_default();
                if children.len() != before.map_or(0, PersistentOrdSet::len) {
                    valid = false;
                    return;
                }
                after.unwrap_or(&empty).visit_exact_changes(
                    before.unwrap_or(&empty),
                    |child, present, old| {
                        let Some(child_local) = result.ids.local(*child) else {
                            valid = false;
                            return;
                        };
                        if children.contains(&child_local) != old
                            || (present && !target.entities.contains(child))
                        {
                            valid = false;
                            return;
                        }
                        if present {
                            children.insert(child_local);
                        } else {
                            children.remove(&child_local);
                        }
                    },
                );
                if children.len() != after.map_or(0, PersistentOrdSet::len) {
                    valid = false;
                    return;
                }
                if children.is_empty() {
                    result.keeps_alive.remove(&local);
                } else {
                    result.keeps_alive.insert(local, children);
                }
            });
        valid.then_some(result)
    }

    pub fn remove_root(&mut self, entity: EntityId) -> bool {
        self.ids
            .local(entity)
            .is_some_and(|local| self.roots.remove(local))
    }

    fn live_set(&self) -> DenseEntitySet {
        let mut live = DenseEntitySet::with_capacity(self.ids.len());
        let mut queue = VecDeque::new();
        for root in self.roots.iter() {
            if !live.contains(root) {
                live.insert(root);
                queue.push_back(root);
            }
        }
        while let Some(parent) = queue.pop_front() {
            for &child in self.keeps_alive.get(&parent).into_iter().flatten() {
                if !live.contains(child) {
                    live.insert(child);
                    queue.push_back(child);
                }
            }
        }
        live
    }

    #[must_use]
    pub fn live_count(&self) -> usize {
        self.live_set().len()
    }

    #[must_use]
    pub fn live_entities(&self) -> BTreeSet<EntityId> {
        self.live_set()
            .iter()
            .filter_map(|local| self.ids.external(local))
            .collect()
    }
}

impl LifecycleGraph {
    pub fn insert_keeps_alive(&mut self, parent: EntityId, child: EntityId) -> bool {
        if let Some(children) = self.keeps_alive.get_mut(&parent) {
            return children.insert(child);
        }
        let mut children = PersistentOrdSet::default();
        children.insert(child);
        self.keeps_alive.insert(parent, children);
        true
    }

    pub fn remove_keeps_alive(&mut self, parent: EntityId, child: EntityId) -> bool {
        let Some(children) = self.keeps_alive.get_mut(&parent) else {
            return false;
        };
        if !children.remove(&child) {
            return false;
        }
        if children.is_empty() {
            self.keeps_alive.remove(&parent);
        }
        true
    }

    pub fn apply_intent(&mut self, intent: &LifecycleIntent) {
        for (fact, present) in intent.edits() {
            match fact {
                LifecycleFact::Root(entity) => {
                    if *present {
                        self.roots.insert(*entity);
                    } else {
                        self.roots.remove(entity);
                    }
                }
                LifecycleFact::KeepsAlive { parent, child } => {
                    if *present {
                        self.insert_keeps_alive(*parent, *child);
                    } else {
                        self.remove_keeps_alive(*parent, *child);
                    }
                }
            }
        }
    }

    #[must_use]
    pub fn live_entities(&self) -> BTreeSet<EntityId> {
        let mut live = BTreeSet::new();
        let mut queue = VecDeque::new();

        for &root in &self.roots {
            if self.entities.contains(&root) && live.insert(root) {
                queue.push_back(root);
            }
        }

        while let Some(parent) = queue.pop_front() {
            if let Some(children) = self.keeps_alive.get(&parent) {
                for &child in children {
                    if self.entities.contains(&child) && live.insert(child) {
                        queue.push_back(child);
                    }
                }
            }
        }

        live
    }

    #[must_use]
    pub fn normalize(&self) -> Self {
        let live = self.live_entities();
        let roots = self
            .roots
            .iter()
            .filter(|entity| live.contains(entity))
            .copied()
            .collect();
        let mut keeps_alive = PersistentOrdMap::default();

        for (&parent, children) in &self.keeps_alive {
            if !live.contains(&parent) {
                continue;
            }
            let live_children: PersistentOrdSet<_> = children
                .iter()
                .filter(|child| live.contains(child))
                .copied()
                .collect();
            if !live_children.is_empty() {
                keeps_alive.insert(parent, live_children);
            }
        }

        Self {
            entities: live.into_iter().collect(),
            roots,
            keeps_alive,
        }
    }

    pub fn merge_from_lca(
        lca: &Self,
        left: &LifecycleIntent,
        right: &LifecycleIntent,
    ) -> Result<Self, LifecycleConflict> {
        let intent = LifecycleIntent::merge(left, right)?;
        let mut candidate = lca.clone();
        candidate.apply_intent(&intent);
        Ok(candidate.normalize())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(raw: u128) -> EntityId {
        EntityId::new(raw)
    }

    fn grounded_live_entities(graph: &LifecycleGraph) -> BTreeSet<EntityId> {
        use kernel_grounded_closure::{GroundedAtomId, GroundedProgram, GroundedRule, solve};

        let entity_by_atom = graph.entities.iter().copied().collect::<Vec<_>>();
        let atom_by_entity = entity_by_atom
            .iter()
            .enumerate()
            .map(|(index, &entity)| (entity, GroundedAtomId::new(index)))
            .collect::<BTreeMap<_, _>>();
        let seeds = graph
            .roots
            .iter()
            .filter_map(|root| atom_by_entity.get(root).copied())
            .collect::<Vec<_>>();
        let mut rules = Vec::new();
        for (parent, children) in &graph.keeps_alive {
            let Some(&parent_atom) = atom_by_entity.get(parent) else {
                continue;
            };
            for child in children {
                let Some(&child_atom) = atom_by_entity.get(child) else {
                    continue;
                };
                rules.push(GroundedRule::new([parent_atom], child_atom));
            }
        }
        let program = GroundedProgram::new(entity_by_atom.len(), seeds, rules).unwrap();
        solve(&program)
            .0
            .live_atoms()
            .map(|atom| entity_by_atom[atom.index()])
            .collect()
    }

    #[test]
    fn dense_local_id_projection_matches_reference_reachability_including_dead_cycle() {
        let mut graph = LifecycleGraph::default();
        graph.entities.extend((1..=8).map(id));
        graph.roots.extend([id(1), id(5)]);
        graph
            .keeps_alive
            .insert(id(1), [id(2)].into_iter().collect());
        graph
            .keeps_alive
            .insert(id(2), [id(3)].into_iter().collect());
        graph
            .keeps_alive
            .insert(id(3), [id(2)].into_iter().collect());
        graph
            .keeps_alive
            .insert(id(5), [id(6)].into_iter().collect());
        graph
            .keeps_alive
            .insert(id(7), [id(8)].into_iter().collect());
        graph
            .keeps_alive
            .insert(id(8), [id(7)].into_iter().collect());

        let dense = DenseLifecycleProjection::compile(&graph).unwrap();
        assert_eq!(dense.live_entities(), graph.live_entities());
        assert_eq!(dense.live_count(), 5);
    }

    #[test]
    fn dense_local_id_projection_matches_reference_on_all_three_node_graphs() {
        let nodes = [id(1), id(2), id(3)];
        let directed_edges = [
            (nodes[0], nodes[1]),
            (nodes[0], nodes[2]),
            (nodes[1], nodes[0]),
            (nodes[1], nodes[2]),
            (nodes[2], nodes[0]),
            (nodes[2], nodes[1]),
        ];

        for root_mask in 0_u8..8 {
            for edge_mask in 0_u8..64 {
                let mut graph = LifecycleGraph::default();
                graph.entities.extend(nodes);
                for (index, node) in nodes.iter().enumerate() {
                    if root_mask & (1 << index) != 0 {
                        graph.roots.insert(*node);
                    }
                }
                for (index, (parent, child)) in directed_edges.iter().enumerate() {
                    if edge_mask & (1 << index) != 0 {
                        graph.insert_keeps_alive(*parent, *child);
                    }
                }

                let dense = DenseLifecycleProjection::compile(&graph).unwrap();
                let expected = graph.live_entities();
                assert_eq!(
                    dense.live_entities(),
                    expected,
                    "root_mask={root_mask}, edge_mask={edge_mask}"
                );
                assert_eq!(dense.live_count(), expected.len());
            }
        }
    }

    #[test]
    fn lifecycle_reference_is_unary_grounded_closure_on_all_three_node_graphs() {
        let nodes = [id(1), id(2), id(3)];
        let directed_edges = [
            (nodes[0], nodes[1]),
            (nodes[0], nodes[2]),
            (nodes[1], nodes[0]),
            (nodes[1], nodes[2]),
            (nodes[2], nodes[0]),
            (nodes[2], nodes[1]),
        ];

        for root_mask in 0_u8..8 {
            for edge_mask in 0_u8..64 {
                let mut graph = LifecycleGraph::default();
                graph.entities.extend(nodes);
                for (index, node) in nodes.iter().enumerate() {
                    if root_mask & (1 << index) != 0 {
                        graph.roots.insert(*node);
                    }
                }
                for (index, (parent, child)) in directed_edges.iter().enumerate() {
                    if edge_mask & (1 << index) != 0 {
                        graph.insert_keeps_alive(*parent, *child);
                    }
                }
                assert_eq!(
                    grounded_live_entities(&graph),
                    graph.live_entities(),
                    "root_mask={root_mask}, edge_mask={edge_mask}"
                );
            }
        }
    }

    #[test]
    fn maintained_dense_lifecycle_matches_exact_lfp_through_cycle_death_and_resurrection() {
        let mut graph = LifecycleGraph::default();
        graph.entities.extend((1..=6).map(id));
        graph.roots.insert(id(1));
        graph
            .keeps_alive
            .insert(id(1), [id(2)].into_iter().collect());
        graph
            .keeps_alive
            .insert(id(2), [id(3)].into_iter().collect());
        graph
            .keeps_alive
            .insert(id(3), [id(2), id(4)].into_iter().collect());
        graph
            .keeps_alive
            .insert(id(5), [id(6)].into_iter().collect());
        graph
            .keeps_alive
            .insert(id(6), [id(5)].into_iter().collect());

        let mut maintained = MaintainedDenseLifecycle::compile(&graph).unwrap();
        assert_eq!(maintained.live_entities(), graph.live_entities());

        let mut cut = LifecycleIntent::default();
        cut.set(
            LifecycleFact::KeepsAlive {
                parent: id(1),
                child: id(2),
            },
            false,
        );
        graph.apply_intent(&cut);
        maintained.apply_intent(&cut);
        assert_eq!(maintained.live_entities(), graph.live_entities());
        assert_eq!(maintained.live_entities(), BTreeSet::from([id(1)]));

        let mut root_cycle = LifecycleIntent::default();
        root_cycle.set(LifecycleFact::Root(id(3)), true);
        graph.apply_intent(&root_cycle);
        maintained.apply_intent(&root_cycle);
        assert_eq!(maintained.live_entities(), graph.live_entities());
        assert_eq!(maintained.live_count(), 4);

        let mut bridge = LifecycleIntent::default();
        bridge.set(
            LifecycleFact::KeepsAlive {
                parent: id(4),
                child: id(5),
            },
            true,
        );
        graph.apply_intent(&bridge);
        maintained.apply_intent(&bridge);
        assert_eq!(maintained.live_entities(), graph.live_entities());
        assert_eq!(maintained.live_count(), 6);

        let mut remove_root = LifecycleIntent::default();
        remove_root.set(LifecycleFact::Root(id(3)), false);
        graph.apply_intent(&remove_root);
        maintained.apply_intent(&remove_root);
        assert_eq!(maintained.live_entities(), graph.live_entities());
        assert_eq!(maintained.live_entities(), BTreeSet::from([id(1)]));
    }

    #[test]
    fn maintained_dense_lifecycle_matches_reference_for_all_single_fact_toggles_on_three_nodes() {
        let nodes = [id(1), id(2), id(3)];
        let directed_edges = [
            (nodes[0], nodes[1]),
            (nodes[0], nodes[2]),
            (nodes[1], nodes[0]),
            (nodes[1], nodes[2]),
            (nodes[2], nodes[0]),
            (nodes[2], nodes[1]),
        ];

        for root_mask in 0_u8..8 {
            for edge_mask in 0_u8..64 {
                let mut base = LifecycleGraph::default();
                base.entities.extend(nodes);
                for (index, node) in nodes.iter().enumerate() {
                    if root_mask & (1 << index) != 0 {
                        base.roots.insert(*node);
                    }
                }
                for (index, (parent, child)) in directed_edges.iter().enumerate() {
                    if edge_mask & (1 << index) != 0 {
                        base.insert_keeps_alive(*parent, *child);
                    }
                }

                let facts = nodes.iter().copied().map(LifecycleFact::Root).chain(
                    directed_edges
                        .iter()
                        .copied()
                        .map(|(parent, child)| LifecycleFact::KeepsAlive { parent, child }),
                );
                for fact in facts {
                    let currently_present = match &fact {
                        LifecycleFact::Root(entity) => base.roots.contains(entity),
                        LifecycleFact::KeepsAlive { parent, child } => base
                            .keeps_alive
                            .get(parent)
                            .is_some_and(|children| children.contains(child)),
                    };
                    let mut intent = LifecycleIntent::default();
                    intent.set(fact, !currently_present);

                    let mut reference = base.clone();
                    reference.apply_intent(&intent);
                    let mut maintained = MaintainedDenseLifecycle::compile(&base).unwrap();
                    maintained.apply_intent(&intent);
                    assert_eq!(
                        maintained.live_entities(),
                        reference.live_entities(),
                        "root_mask={root_mask}, edge_mask={edge_mask}"
                    );
                }
            }
        }
    }

    #[test]
    #[ignore = "diagnostic release benchmark"]
    fn benchmark_maintained_dense_lifecycle_local_cut_against_full_tree_recompute() {
        use std::hint::black_box;
        use std::time::Instant;

        let n = 50_000_u128;
        let cut_parent = 49_000_u128;
        let mut graph = LifecycleGraph::default();
        graph.entities.extend((1..=n).map(id));
        graph.roots.insert(id(1));
        for raw in 1..n {
            graph.insert_keeps_alive(id(raw), id(raw + 1));
        }
        let mut maintained = MaintainedDenseLifecycle::compile(&graph).unwrap();

        let mut remove = LifecycleIntent::default();
        remove.set(
            LifecycleFact::KeepsAlive {
                parent: id(cut_parent),
                child: id(cut_parent + 1),
            },
            false,
        );
        let mut add = LifecycleIntent::default();
        add.set(
            LifecycleFact::KeepsAlive {
                parent: id(cut_parent),
                child: id(cut_parent + 1),
            },
            true,
        );

        let start = Instant::now();
        for _ in 0..20 {
            graph.apply_intent(&remove);
            black_box(graph.live_entities());
            graph.apply_intent(&add);
            black_box(graph.live_entities());
        }
        let tree_ns = start.elapsed().as_nanos();

        let start = Instant::now();
        for _ in 0..20 {
            maintained.apply_intent(&remove);
            black_box(maintained.live_count());
            maintained.apply_intent(&add);
            black_box(maintained.live_count());
        }
        let maintained_ns = start.elapsed().as_nanos();
        assert_eq!(maintained.live_entities(), graph.live_entities());
        let ratio_milli = tree_ns.saturating_mul(1_000) / maintained_ns.max(1);
        println!("tree_ns={tree_ns} maintained_ns={maintained_ns} ratio_milli={ratio_milli}");
    }

    #[test]
    #[ignore = "diagnostic release benchmark"]
    fn benchmark_dense_local_id_lifecycle_against_entity_tree_walk() {
        use std::hint::black_box;
        use std::time::Instant;

        let n = 50_000_u128;
        let mut graph = LifecycleGraph::default();
        graph.entities.extend((1..=n).map(id));
        graph.roots.insert(id(1));
        for raw in 1..n {
            graph.insert_keeps_alive(id(raw), id(raw + 1));
        }
        let dense = DenseLifecycleProjection::compile(&graph).unwrap();
        assert_eq!(dense.live_count(), n as usize);

        let start = Instant::now();
        for _ in 0..10 {
            black_box(graph.live_entities());
        }
        let tree_ns = start.elapsed().as_nanos();
        let start = Instant::now();
        for _ in 0..10 {
            black_box(dense.live_count());
        }
        let dense_ns = start.elapsed().as_nanos();
        let ratio_milli = tree_ns.saturating_mul(1_000) / dense_ns.max(1);
        println!("tree_ns={tree_ns} dense_ns={dense_ns} ratio_milli={ratio_milli}");
    }

    #[test]
    fn normalization_is_idempotent() {
        let mut graph = LifecycleGraph::default();
        graph.entities.extend([id(1), id(2), id(3), id(4)]);
        graph.roots.insert(id(1));
        graph
            .keeps_alive
            .insert(id(1), [id(2)].into_iter().collect());
        graph
            .keeps_alive
            .insert(id(3), [id(4)].into_iter().collect());
        graph
            .keeps_alive
            .insert(id(4), [id(3)].into_iter().collect());

        let once = graph.normalize();
        assert_eq!(once.normalize(), once);
        assert_eq!(
            once.entities.iter().copied().collect::<BTreeSet<_>>(),
            BTreeSet::from([id(1), id(2)])
        );
    }

    #[test]
    fn merge_composes_intents_before_gc() {
        let mut lca = LifecycleGraph::default();
        lca.entities.extend([id(1), id(2), id(3)]);
        lca.roots.insert(id(1));
        lca.keeps_alive.insert(id(1), [id(2)].into_iter().collect());

        let mut left = LifecycleIntent::default();
        left.set(
            LifecycleFact::KeepsAlive {
                parent: id(1),
                child: id(2),
            },
            false,
        );

        let mut right = LifecycleIntent::default();
        right.set(LifecycleFact::Root(id(3)), true);
        right.set(
            LifecycleFact::KeepsAlive {
                parent: id(3),
                child: id(2),
            },
            true,
        );

        let merged = LifecycleGraph::merge_from_lca(&lca, &left, &right).unwrap();
        assert!(merged.entities.contains(&id(2)));
    }

    #[test]
    fn exhaustive_small_graphs_normalize_idempotently() {
        let nodes = [id(1), id(2), id(3)];
        let directed_edges = [
            (nodes[0], nodes[1]),
            (nodes[0], nodes[2]),
            (nodes[1], nodes[0]),
            (nodes[1], nodes[2]),
            (nodes[2], nodes[0]),
            (nodes[2], nodes[1]),
        ];

        for root_mask in 0_u8..8 {
            for edge_mask in 0_u8..64 {
                let mut graph = LifecycleGraph::default();
                graph.entities.extend(nodes);
                for (index, node) in nodes.iter().enumerate() {
                    if root_mask & (1 << index) != 0 {
                        graph.roots.insert(*node);
                    }
                }
                for (index, (parent, child)) in directed_edges.iter().enumerate() {
                    if edge_mask & (1 << index) != 0 {
                        graph.insert_keeps_alive(*parent, *child);
                    }
                }

                let once = graph.normalize();
                let twice = once.normalize();
                assert_eq!(once, twice, "root_mask={root_mask}, edge_mask={edge_mask}");
            }
        }
    }

    #[test]
    fn non_conflicting_intent_merge_is_commutative() {
        let mut lca = LifecycleGraph::default();
        lca.entities.extend([id(1), id(2), id(3)]);
        lca.roots.insert(id(1));

        let mut left = LifecycleIntent::default();
        left.set(
            LifecycleFact::KeepsAlive {
                parent: id(1),
                child: id(2),
            },
            true,
        );
        let mut right = LifecycleIntent::default();
        right.set(
            LifecycleFact::KeepsAlive {
                parent: id(1),
                child: id(3),
            },
            true,
        );

        let lr = LifecycleGraph::merge_from_lca(&lca, &left, &right).unwrap();
        let rl = LifecycleGraph::merge_from_lca(&lca, &right, &left).unwrap();
        assert_eq!(lr, rl);
    }

    #[test]
    fn source_relative_lifecycle_preserves_sparse_edges_and_ordinal_identity() {
        let mut source = LifecycleGraph::default();
        source.entities.extend([id(100), id(200)]);
        source.roots.insert(id(200));
        source.insert_keeps_alive(id(200), id(100));
        let source_ids = DenseEntityIds::compile_ordered(source.entities.iter()).unwrap();
        let source_dense = DenseLifecycleProjection::compile_with_ids(&source, &source_ids);

        let mut next = source.clone();
        next.entities.insert(id(50));
        next.roots.insert(id(50));
        let ids = Arc::new(
            source_ids
                .extend_monotone(&source.entities, &next.entities)
                .unwrap(),
        );
        let incremental = source_dense
            .extend_monotone(&source, &next, Arc::clone(&ids))
            .unwrap();
        let rebuilt = DenseLifecycleProjection::compile_with_ids(&next, &ids);
        assert_eq!(incremental.live_entities(), rebuilt.live_entities());
        assert_eq!(incremental.live_count(), rebuilt.live_count());
        assert_eq!(incremental, rebuilt);
        assert_eq!(
            source_dense.live_entities(),
            BTreeSet::from([id(100), id(200)])
        );

        let mut deleted = next.clone();
        deleted.roots.remove(&id(50));
        assert!(
            incremental
                .extend_monotone(&next, &deleted, Arc::clone(&ids))
                .is_none()
        );
        let mut changed_edges = next.clone();
        changed_edges.insert_keeps_alive(id(50), id(100));
        assert!(
            incremental
                .extend_monotone(&next, &changed_edges, ids)
                .is_none()
        );
    }

    #[test]
    fn cont1119_admitted_graph_derivative_matches_full_projection_at_high_degree() {
        let mut source = LifecycleGraph::default();
        source.entities.extend((1..=4097).map(id));
        source.roots.insert(id(1));
        for child in 2..=4097 {
            assert!(source.insert_keeps_alive(id(1), id(child)));
        }
        let ids = Arc::new(DenseEntityIds::compile_ordered(source.entities.iter()).unwrap());
        let initial = DenseLifecycleProjection::compile_with_shared_ids(&source, Arc::clone(&ids));
        let mut next = source.clone();
        assert!(next.remove_keeps_alive(id(1), id(2)));
        assert!(next.roots.insert(id(2)));
        assert!(next.insert_keeps_alive(id(2), id(3)));
        let advanced = initial
            .with_admitted_graph_changes1119(&source, &next, Arc::clone(&ids), std::alloc::Global)
            .unwrap();
        assert_eq!(
            advanced,
            DenseLifecycleProjection::compile_with_shared_ids(&next, Arc::clone(&ids))
        );
        assert_eq!(advanced.live_entities(), next.live_entities());
        let restored = advanced
            .with_admitted_graph_changes1119(&next, &source, Arc::clone(&ids), std::alloc::Global)
            .unwrap();
        assert_eq!(restored, initial);
        assert_eq!(
            initial,
            DenseLifecycleProjection::compile_with_shared_ids(&source, ids)
        );
    }

    #[test]
    fn contradictory_fact_edits_are_typed_conflicts() {
        let mut left = LifecycleIntent::default();
        let mut right = LifecycleIntent::default();
        let fact = LifecycleFact::Root(id(7));
        left.set(fact.clone(), true);
        right.set(fact.clone(), false);
        assert_eq!(
            LifecycleIntent::merge(&left, &right),
            Err(LifecycleConflict { fact })
        );
    }
}
