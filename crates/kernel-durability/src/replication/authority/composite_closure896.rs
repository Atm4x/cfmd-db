use std::collections::{BTreeMap, BTreeSet};

use kernel_change::RevisionEffectId;
use kernel_types::RevisionId;

use super::ReplicationAuthorityJournal;
use crate::replication::{
    ReplicatedSourceKey831, ReplicationBranchId, ReplicationCompositeReader838 as Reader,
    ReplicationCompositeSources838 as Sources,
};

struct IndexedSourceGraph896 {
    index: BTreeMap<RevisionEffectId, usize>,
    ids: Vec<RevisionEffectId>,
    edges: Vec<Vec<usize>>,
    absent_edges: Vec<Vec<RevisionEffectId>>,
    source_keys: Vec<Option<ReplicatedSourceKey831>>,
}

impl IndexedSourceGraph896 {
    fn from_edges(
        source: &BTreeMap<
            RevisionEffectId,
            (Option<ReplicatedSourceKey831>, Vec<RevisionEffectId>),
        >,
    ) -> Self {
        let index: BTreeMap<_, _> = source
            .keys()
            .copied()
            .enumerate()
            .map(|(ordinal, id)| (id, ordinal))
            .collect();
        let ids = source.keys().copied().collect::<Vec<_>>();
        let mut edges = vec![Vec::new(); index.len()];
        let mut absent_edges = vec![Vec::new(); index.len()];
        let mut source_keys = vec![None; index.len()];
        for (&id, (key, successors)) in source {
            let ordinal = index[&id];
            source_keys[ordinal] = *key;
            for &next in successors {
                if let Some(&next_ordinal) = index.get(&next) {
                    edges[ordinal].push(next_ordinal);
                } else {
                    absent_edges[ordinal].push(next);
                }
            }
        }
        Self {
            index,
            ids,
            edges,
            absent_edges,
            source_keys,
        }
    }

    fn expand<I: IntoIterator<Item = RevisionEffectId>>(
        &self,
        roots: I,
        seen: &mut [u64],
        stamp: u64,
    ) -> Sources {
        let mut view = Sources {
            historical_preimage_unproven: true,
            ..Default::default()
        };
        let mut pending = Vec::new();
        for root in roots {
            if let Some(&ordinal) = self.index.get(&root) {
                pending.push(ordinal);
            } else {
                view.unresolved_effects.insert(root);
            }
        }
        while let Some(ordinal) = pending.pop() {
            if seen[ordinal] == stamp {
                continue;
            }
            seen[ordinal] = stamp;
            if let Some(source) = self.source_keys[ordinal] {
                view.sources.insert(source);
            } else {
                // This is the first-created effect identity, not its revision.
                let effect = self.ids[ordinal];
                view.unresolved_effects.insert(effect);
            }
            view.unresolved_effects
                .extend(self.absent_edges[ordinal].iter().copied());
            pending.extend(self.edges[ordinal].iter().copied());
        }
        view
    }
}

pub(super) fn composite_views896(
    journal: &ReplicationAuthorityJournal,
) -> BTreeMap<Reader, Sources> {
    let mut branch_events = BTreeMap::<ReplicationBranchId, BTreeSet<RevisionEffectId>>::new();
    let mut branch_predecessors =
        BTreeMap::<(ReplicationBranchId, RevisionId), Vec<RevisionEffectId>>::new();
    for (&id, envelope) in &journal.effects {
        branch_events.entry(envelope.branch).or_default().insert(id);
        branch_predecessors
            .entry((envelope.branch, envelope.effect.target_revision))
            .or_default()
            .push(id);
    }
    let source_graph = journal
        .effects
        .iter()
        .map(|(&id, envelope)| {
            let mut predecessors = envelope
                .effect
                .prerequisites
                .iter()
                .copied()
                .collect::<Vec<_>>();
            if let Some(native) =
                branch_predecessors.get(&(envelope.branch, envelope.effect.source_revision))
            {
                predecessors.extend(native.iter().copied());
            }
            let source = envelope
                .source_binding
                .map(|binding| ReplicatedSourceKey831 {
                    origin: envelope.origin,
                    branch: envelope.branch,
                    membership_epoch: binding.membership_epoch,
                    source_generation: binding.material.source_generation,
                });
            (id, (source, predecessors))
        })
        .collect();
    let graph = IndexedSourceGraph896::from_edges(&source_graph);
    let mut seen = vec![0u64; graph.index.len()];
    let mut stamp = 0u64;
    let mut expand = |roots: Vec<RevisionEffectId>| {
        if stamp == u64::MAX {
            seen.fill(0);
            stamp = 0;
        }
        stamp += 1;
        graph.expand(roots, &mut seen, stamp)
    };
    let mut readers = BTreeMap::new();
    for (&branch, head) in &journal.branches {
        let roots = branch_events
            .get(&branch)
            .into_iter()
            .flat_map(|ids| ids.iter().copied())
            .chain(std::iter::once(head.head_effect))
            .collect();
        readers.insert(Reader::BranchHead(branch), expand(roots));
    }
    for (&revision, effects) in &journal.revision_frontiers {
        readers.insert(
            Reader::RevisionFrontier(revision),
            expand(effects.iter().copied().collect()),
        );
    }
    for (&branch, head) in &journal.published_branches {
        let roots = journal
            .published_effects
            .iter()
            .filter_map(|id| {
                journal
                    .effects
                    .get(id)
                    .is_some_and(|effect| effect.branch == branch)
                    .then_some(*id)
            })
            .chain(std::iter::once(head.head_effect))
            .collect();
        readers.insert(Reader::PublishedBranch(branch), expand(roots));
    }
    readers
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(n: u64) -> RevisionEffectId {
        RevisionEffectId(n as u128)
    }

    #[test]
    fn cont896_indexed_dependency_closure_matches_independent_reachability() {
        let mut adjacency = BTreeMap::new();
        for n in 1..=400u64 {
            let edges = if n % 17 == 0 {
                vec![id(n - 1), id(n + 1)]
            } else if n > 1 {
                vec![id(n - 1), id(1)]
            } else {
                vec![]
            };
            adjacency.insert(id(n), (None, edges));
        }
        adjacency.get_mut(&id(400)).unwrap().1.push(id(999));
        adjacency.get_mut(&id(3)).unwrap().1.push(id(4));
        adjacency.get_mut(&id(4)).unwrap().1.push(id(3));
        let graph = IndexedSourceGraph896::from_edges(&adjacency);
        let mut seen = vec![0u64; adjacency.len()];
        for (iteration, &root) in adjacency.keys().enumerate() {
            let actual = graph.expand([root], &mut seen, iteration as u64 + 1);
            let mut expected = Sources {
                historical_preimage_unproven: true,
                ..Default::default()
            };
            let mut pending = vec![root];
            let mut visited = BTreeSet::new();
            while let Some(effect) = pending.pop() {
                if !visited.insert(effect) {
                    continue;
                }
                expected.unresolved_effects.insert(effect);
                if let Some((_, deps)) = adjacency.get(&effect) {
                    pending.extend(deps.iter().copied());
                }
            }
            assert_eq!(actual, expected, "root {root:?}");
        }
    }

    #[test]
    fn cont896_long_chain_keeps_linear_scratch_and_cyclic_closure() {
        let count = 16_384u64;
        let adjacency: BTreeMap<_, _> = (1..=count)
            .map(|n| {
                let deps = if n > 1 { vec![id(n - 1)] } else { vec![] };
                (id(n), (None, deps))
            })
            .collect();
        let graph = IndexedSourceGraph896::from_edges(&adjacency);
        let mut seen = vec![0u64; graph.index.len()];
        let actual = graph.expand([id(count)], &mut seen, 1);
        assert_eq!(actual.unresolved_effects.len(), count as usize);
        assert_eq!(actual.sources.len(), 0);
        assert!(actual.historical_preimage_unproven);
        assert_eq!(
            graph.edges.iter().map(Vec::len).sum::<usize>(),
            count as usize - 1
        );
    }

    #[test]
    #[ignore]
    fn cont896_benchmark_shared_original_authority_dependencies() {
        use std::hint::black_box;
        use std::time::Instant;

        let n = 8_192u64;
        let source: BTreeMap<_, _> = (1..=n)
            .map(|x| {
                let neighbors = if x > 2 {
                    vec![id(x - 1), id(x / 2)]
                } else if x == 2 {
                    vec![id(1)]
                } else {
                    vec![]
                };
                let key = (x % 37 == 0).then_some(ReplicatedSourceKey831 {
                    origin: crate::replication::ReplicaId::new(1),
                    branch: ReplicationBranchId::new((x % 16 + 1) as u128),
                    membership_epoch: 2,
                    source_generation: x / 37,
                });
                (id(x), (key, neighbors))
            })
            .collect();
        let graph = IndexedSourceGraph896::from_edges(&source);
        let roots = (0..64).map(|j| id(n - j * 3)).collect::<Vec<_>>();
        let mode = std::env::var("CONT896_BENCH_MODE").unwrap_or_default();
        let rounds = 4;
        let mut seen = vec![0u64; graph.index.len()];
        let mut sink = 0usize;
        let started = Instant::now();
        for repetition in 0..rounds {
            for &root in &roots {
                let output = if mode == "legacy" {
                    let mut output = Sources {
                        historical_preimage_unproven: true,
                        ..Default::default()
                    };
                    let mut visited = BTreeSet::new();
                    let mut stack = vec![root];
                    while let Some(effect) = stack.pop() {
                        if !visited.insert(effect) {
                            continue;
                        }
                        if let Some((source_key, parents)) = source.get(&effect) {
                            if let Some(key) = source_key {
                                output.sources.insert(*key);
                            } else {
                                output.unresolved_effects.insert(effect);
                            }
                            stack.extend(parents.iter().copied());
                        } else {
                            output.unresolved_effects.insert(effect);
                        }
                    }
                    output
                } else {
                    graph.expand(
                        [root],
                        &mut seen,
                        (repetition * roots.len()
                            + roots.iter().position(|x| x == &root).unwrap()
                            + 1) as u64,
                    )
                };
                sink = sink
                    .wrapping_add(output.sources.len())
                    .wrapping_add(output.unresolved_effects.len());
                black_box(&output);
            }
        }
        println!(
            "mode={mode} elapsed_us={} sink={sink}",
            started.elapsed().as_micros()
        );
    }
}
