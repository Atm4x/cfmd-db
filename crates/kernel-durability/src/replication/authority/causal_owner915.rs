use std::collections::{BTreeMap, BTreeSet, VecDeque};

use kernel_change::RevisionEffectId;
use kernel_types::RevisionId;

use super::ReplicationAuthorityJournal;
use crate::replication::{
    ReplicaId, ReplicatedSourceKey831, ReplicationBranchId, ReplicationCausalOwnerFrontier915,
};

struct EffectGraph915 {
    successors: BTreeMap<RevisionEffectId, BTreeSet<RevisionEffectId>>,
    missing: BTreeMap<RevisionEffectId, BTreeSet<RevisionEffectId>>,
}

impl EffectGraph915 {
    fn new(
        parents: &BTreeMap<RevisionEffectId, BTreeSet<RevisionEffectId>>,
        branches: &BTreeMap<RevisionEffectId, (ReplicationBranchId, RevisionId, RevisionId)>,
    ) -> Self {
        let mut successors = parents
            .keys()
            .map(|id| (*id, BTreeSet::new()))
            .collect::<BTreeMap<_, _>>();
        let mut missing = BTreeMap::<_, BTreeSet<_>>::new();
        let mut by_target = BTreeMap::<(ReplicationBranchId, RevisionId), RevisionEffectId>::new();
        for (&id, &(branch, _, target)) in branches {
            by_target.insert((branch, target), id);
        }
        for (&effect, dependencies) in parents {
            let mut predecessors = dependencies.clone();
            if let Some(&(branch, source, _)) = branches.get(&effect)
                && let Some(parent) = by_target.get(&(branch, source))
            {
                predecessors.insert(*parent);
            }
            for predecessor in predecessors {
                if let Some(children) = successors.get_mut(&predecessor) {
                    children.insert(effect);
                } else {
                    missing.entry(effect).or_default().insert(predecessor);
                }
            }
        }
        Self {
            successors,
            missing,
        }
    }

    fn traverse(
        &self,
        sources: BTreeSet<RevisionEffectId>,
    ) -> (
        BTreeSet<RevisionEffectId>,
        BTreeSet<RevisionEffectId>,
        BTreeSet<(RevisionEffectId, RevisionEffectId)>,
        bool,
    ) {
        let mut queue: VecDeque<_> = sources.iter().copied().collect();
        let mut closure = BTreeSet::new();
        while let Some(effect) = queue.pop_front() {
            if !closure.insert(effect) {
                continue;
            }
            if let Some(children) = self.successors.get(&effect) {
                queue.extend(children.iter().copied());
            }
        }
        let terminals = closure
            .iter()
            .filter(|id| self.successors.get(id).is_none_or(BTreeSet::is_empty))
            .copied()
            .collect();
        let absent = closure
            .iter()
            .flat_map(|id| {
                self.missing.get(id).into_iter().flat_map(move |missing| {
                    missing.iter().map(move |predecessor| (*id, *predecessor))
                })
            })
            .collect();
        let mut in_degree = BTreeMap::new();
        for effect in &closure {
            in_degree.insert(*effect, 0_usize);
        }
        for effect in &closure {
            if let Some(children) = self.successors.get(effect) {
                for child in children {
                    if let Some(degree) = in_degree.get_mut(child) {
                        *degree += 1;
                    }
                }
            }
        }
        let mut pending: VecDeque<_> = in_degree
            .iter()
            .filter_map(|(id, d)| (*d == 0).then_some(*id))
            .collect();
        let mut consumed = 0;
        while let Some(id) = pending.pop_front() {
            consumed += 1;
            if let Some(children) = self.successors.get(&id) {
                for child in children {
                    if let Some(degree) = in_degree.get_mut(child) {
                        *degree -= 1;
                        if *degree == 0 {
                            pending.push_back(*child);
                        }
                    }
                }
            }
        }
        let cyclic = consumed != closure.len();
        (closure, terminals, absent, cyclic)
    }
}

/// The local REIC graph uses the same explicit-prerequisite traversal as the
/// replicated graph, but never synthesizes cross-store or cross-branch edges.
pub(crate) fn project_local_effects916(
    effects: &BTreeMap<RevisionEffectId, BTreeSet<RevisionEffectId>>,
    roots: BTreeSet<RevisionEffectId>,
) -> (
    BTreeSet<RevisionEffectId>,
    BTreeSet<RevisionEffectId>,
    BTreeSet<(RevisionEffectId, RevisionEffectId)>,
    bool,
) {
    let graph = EffectGraph915::new(effects, &BTreeMap::new());
    graph.traverse(roots)
}

impl ReplicationAuthorityJournal {
    /// Computes causal successors from the original REIC records. A later
    /// effect suppresses an earlier antichain tip only when an actual directed
    /// causal path exists; equal values, revision numbers, or peer claims never
    /// generate edges. The historical inverse obligation is deliberately retained.
    pub(crate) fn causal_owner_frontier915(
        &self,
        source: ReplicatedSourceKey831,
    ) -> ReplicationCausalOwnerFrontier915 {
        let mut frontier = ReplicationCausalOwnerFrontier915::new(source);
        let mut parents = BTreeMap::new();
        let mut branches = BTreeMap::new();
        for (&id, envelope) in &self.effects {
            parents.insert(id, envelope.effect.prerequisites.clone());
            branches.insert(
                id,
                (
                    envelope.branch,
                    envelope.effect.source_revision,
                    envelope.effect.target_revision,
                ),
            );
            if envelope.origin == source.origin
                && envelope.branch == source.branch
                && envelope.source_binding.is_some_and(|binding| {
                    binding.membership_epoch == source.membership_epoch
                        && binding.material.source_generation == source.source_generation
                })
            {
                frontier.direct_owners.insert(id);
            }
        }
        let graph = EffectGraph915::new(&parents, &branches);
        let (closure, tips, missing, cyclic) = graph.traverse(frontier.direct_owners.clone());
        frontier.maximal_causal_owners = tips;
        frontier.missing_prerequisites = missing;
        frontier.causal_cycle = cyclic;
        frontier.unattributed_consumers = closure
            .into_iter()
            .filter(|id| {
                self.effects
                    .get(id)
                    .is_some_and(|effect| effect.source_binding.is_none())
            })
            .collect();
        frontier.composite_readers = super::composite_closure896::composite_views896(self)
            .into_iter()
            .filter_map(|(reader, dependencies)| {
                dependencies.sources.contains(&source).then_some(reader)
            })
            .collect();
        frontier.original_source_issued = self.source_issues.contains_key(&(
            source.membership_epoch,
            source.origin,
            source.branch,
            source.source_generation,
        )) || self.native_source_births859.contains_key(&(
            source.membership_epoch,
            source.origin,
            source.branch,
            source.source_generation,
        ));
        frontier.installer_claimants = self
            .source_installations
            .keys()
            .filter_map(|&(epoch, origin, branch, generation, installer)| {
                (epoch == source.membership_epoch
                    && origin == source.origin
                    && branch == source.branch
                    && generation == source.source_generation)
                    .then_some(installer)
            })
            .collect::<BTreeSet<ReplicaId>>();
        frontier
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(number: u128) -> RevisionEffectId {
        RevisionEffectId(number)
    }

    #[test]
    fn cont915_fork_merge_frontier_preserves_incomparable_owners() {
        let source = id(1);
        let left = id(2);
        let right = id(3);
        let joined = id(4);
        let mut parents = BTreeMap::from([
            (source, BTreeSet::new()),
            (left, BTreeSet::from([source])),
            (right, BTreeSet::from([source])),
            (joined, BTreeSet::from([left, right])),
        ]);
        let graph = EffectGraph915::new(&parents, &BTreeMap::new());
        let (closure, tips, missing, cycle) = graph.traverse(BTreeSet::from([source]));
        assert_eq!(closure.len(), 4);
        assert_eq!(tips, BTreeSet::from([joined]));
        assert!(missing.is_empty() && !cycle);
        parents.remove(&joined);
        let graph = EffectGraph915::new(&parents, &BTreeMap::new());
        let (_, tips, _, cycle) = graph.traverse(BTreeSet::from([source]));
        assert_eq!(tips, BTreeSet::from([left, right]));
        assert!(!cycle);
    }

    #[test]
    fn cont915_missing_causality_and_cycles_fail_closed() {
        let graph = EffectGraph915::new(
            &BTreeMap::from([
                (id(1), BTreeSet::from([id(99)])),
                (id(2), BTreeSet::from([id(1)])),
                (id(3), BTreeSet::from([id(2)])),
            ]),
            &BTreeMap::new(),
        );
        let (_, tips, missing, cycle) = graph.traverse(BTreeSet::from([id(1)]));
        assert_eq!(tips, BTreeSet::from([id(3)]));
        assert_eq!(missing, BTreeSet::from([(id(1), id(99))]));
        assert!(!cycle);
        let cycle_graph = EffectGraph915::new(
            &BTreeMap::from([
                (id(1), BTreeSet::from([id(2)])),
                (id(2), BTreeSet::from([id(1)])),
            ]),
            &BTreeMap::new(),
        );
        let (_, tips, _, cycle) = cycle_graph.traverse(BTreeSet::from([id(1)]));
        assert!(tips.is_empty());
        assert!(cycle);
    }
}
