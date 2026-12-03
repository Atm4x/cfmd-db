use super::{
    BTreeSet, GroundedAtomId, GroundedCertificate, GroundedProgram, GroundedRule, GroundedRuleId,
    GroundedWitness, PersistentVec,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroundedIncidenceIndex {
    pub(super) dependents: PersistentVec<Vec<GroundedRuleId>>,
    pub(super) by_head: PersistentVec<Vec<GroundedRuleId>>,
}

impl GroundedIncidenceIndex {
    #[must_use]
    pub fn compile(program: &GroundedProgram) -> Self {
        let mut dependents_degree = vec![0_usize; program.atom_count];
        let mut heads_degree = vec![0_usize; program.atom_count];
        for rule in program.rules.iter() {
            heads_degree[rule.head.index()] += 1;
            for atom in &rule.body {
                dependents_degree[atom.index()] += 1;
            }
        }
        let mut dependents = dependents_degree
            .into_iter()
            .map(Vec::with_capacity)
            .collect::<Vec<Vec<GroundedRuleId>>>();
        let mut by_head = heads_degree
            .into_iter()
            .map(Vec::with_capacity)
            .collect::<Vec<Vec<GroundedRuleId>>>();
        for (index, rule) in program.rules.iter().enumerate() {
            let rule_id = GroundedRuleId::new(index);
            by_head[rule.head.index()].push(rule_id);
            for atom in &rule.body {
                dependents[atom.index()].push(rule_id);
            }
        }
        let dependents = PersistentVec::from_vec(dependents);
        let by_head = PersistentVec::from_vec(by_head);
        Self {
            dependents,
            by_head,
        }
    }

    pub(super) fn resize_atoms(&mut self, atom_count: usize) {
        self.dependents.resize_with(atom_count, Vec::new);
        self.by_head.resize_with(atom_count, Vec::new);
    }

    pub(super) fn append_rule(&mut self, rule_id: GroundedRuleId, rule: &GroundedRule) {
        self.by_head[rule.head.index()].push(rule_id);
        for &atom in &rule.body {
            self.dependents[atom.index()].push(rule_id);
        }
    }
}

/// COW-friendly selected-witness reverse set: common fanouts live in the
/// persistent leaf itself, while larger fanouts use a logarithmic tree.
/// Iteration is always in increasing atom-id order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) enum WitnessChildren {
    #[default]
    Empty,
    One(GroundedAtomId),
    Two([GroundedAtomId; 2]),
    Many(BTreeSet<GroundedAtomId>),
}

impl WitnessChildren {
    fn insert(&mut self, atom: GroundedAtomId) -> bool {
        match self {
            Self::Empty => *self = Self::One(atom),
            Self::One(first) => {
                if *first == atom {
                    return false;
                }
                *self = Self::Two([(*first).min(atom), (*first).max(atom)]);
            }
            Self::Two([first, second]) => {
                if *first == atom || *second == atom {
                    return false;
                }
                *self = Self::Many(BTreeSet::from([*first, *second, atom]));
            }
            Self::Many(values) => return values.insert(atom),
        }
        true
    }

    fn remove(&mut self, atom: &GroundedAtomId) -> bool {
        match self {
            Self::Empty => return false,
            Self::One(first) => {
                if first != atom { return false; }
                *self = Self::Empty;
            }
            Self::Two([first, second]) => {
                let survivor = if first == atom { *second } else if second == atom {
                    *first
                } else { return false; };
                *self = Self::One(survivor);
            }
            Self::Many(values) => {
                if !values.remove(atom) { return false; }
                if values.len() == 2 {
                    let mut it = values.iter().copied();
                    *self = Self::Two([it.next().expect("two children"), it.next().expect("two children")]);
                }
            }
        }
        true
    }

    pub(super) fn iter(&self) -> impl Iterator<Item = &GroundedAtomId> {
        let inline: &[GroundedAtomId] = match self {
            Self::Empty | Self::Many(_) => &[],
            Self::One(atom) => std::slice::from_ref(atom),
            Self::Two(atoms) => atoms,
        };
        inline.iter().chain(self.many().into_iter().flatten())
    }

    fn many(&self) -> Option<&BTreeSet<GroundedAtomId>> {
        match self {
            Self::Many(values) => Some(values),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct GroundedWitnessIndex {
    pub(super) children: PersistentVec<WitnessChildren>,
}

impl GroundedWitnessIndex {
    pub(super) fn compile(program: &GroundedProgram, certificate: &GroundedCertificate) -> Self {
        let mut children = vec![WitnessChildren::default(); program.atom_count];
        for atom in certificate.live_atoms() {
            let Some(GroundedWitness::Rule(rule_id)) = certificate.witness(atom) else {
                continue;
            };
            for &premise in &program.rules[rule_id.index()].body {
                children[premise.index()].insert(atom);
            }
        }
        Self { children: PersistentVec::from_vec(children) }
    }

    pub(super) fn resize_atoms(&mut self, atom_count: usize) {
        self.children.resize_with(atom_count, WitnessChildren::default);
    }

    pub(super) fn install_from_certificate(
        &mut self,
        program: &GroundedProgram,
        certificate: &GroundedCertificate,
        atom: GroundedAtomId,
    ) {
        let Some(GroundedWitness::Rule(rule_id)) = certificate.witness(atom) else {
            return;
        };
        for &premise in &program.rules[rule_id.index()].body {
            self.children[premise.index()].insert(atom);
        }
    }

    pub(super) fn remove_from_certificate(
        &mut self,
        program: &GroundedProgram,
        certificate: &GroundedCertificate,
        atom: GroundedAtomId,
    ) {
        let Some(GroundedWitness::Rule(rule_id)) = certificate.witness(atom) else {
            return;
        };
        for &premise in &program.rules[rule_id.index()].body {
            self.children[premise.index()].remove(&atom);
        }
    }
}

/// Compact incidence graph for immutable full-closure calculation.
/// Incremental maintenance deliberately retains `GroundedIncidenceIndex`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackedGroundedIncidenceIndex {
    offsets: Vec<usize>,
    edges: Vec<GroundedRuleId>,
}

impl PackedGroundedIncidenceIndex {
    #[must_use]
    pub fn compile(program: &GroundedProgram) -> Self {
        let mut offsets = vec![0_usize; program.atom_count + 1];
        for rule in program.rules.iter() {
            for atom in &rule.body {
                offsets[atom.index() + 1] += 1;
            }
        }
        for index in 1..offsets.len() {
            offsets[index] += offsets[index - 1];
        }
        let mut cursor = offsets[..program.atom_count].to_vec();
        let mut edges = vec![GroundedRuleId::new(0); offsets[program.atom_count]];
        for (index, rule) in program.rules.iter().enumerate() {
            let rule_id = GroundedRuleId::new(index);
            for atom in &rule.body {
                let slot = &mut cursor[atom.index()];
                edges[*slot] = rule_id;
                *slot += 1;
            }
        }
        Self { offsets, edges }
    }

    #[must_use]
    pub fn dependents(&self, atom: GroundedAtomId) -> &[GroundedRuleId] {
        &self.edges[self.offsets[atom.index()]..self.offsets[atom.index() + 1]]
    }
}

#[cfg(test)]
mod witness_children_stage18_tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn insert_remove_matches_sorted_set_across_inline_and_spill() {
        let atom = GroundedAtomId::new;
        let mut actual = WitnessChildren::default();
        let mut reference = BTreeSet::new();
        for i in [9, 1, 3, 2, 7, 1, 9, 8, 11, 0, 5] {
            assert_eq!(actual.insert(atom(i)), reference.insert(atom(i)));
            assert_eq!(actual.iter().copied().collect::<Vec<_>>(), reference.iter().copied().collect::<Vec<_>>());
        }
        for i in [9, 7, 2, 3, 11, 8, 1, 0, 0, 999, 5] {
            assert_eq!(actual.remove(&atom(i)), reference.remove(&atom(i)));
            assert_eq!(actual.iter().copied().collect::<Vec<_>>(), reference.iter().copied().collect::<Vec<_>>());
        }
        assert_eq!(actual, WitnessChildren::Empty);
    }

    #[test]
    fn cloned_pages_preserve_old_fanout_during_spill_and_collapse() {
        let atom = GroundedAtomId::new;
        let mut index = GroundedWitnessIndex { children: PersistentVec::from_vec(vec![WitnessChildren::default(); 513]) };
        for i in [2, 4, 6, 8] { index.children[512].insert(atom(i)); }
        let before = index.clone();
        index.children[512].remove(&atom(2));
        index.children[512].remove(&atom(8));
        index.children[512].insert(atom(1));
        assert_eq!(before.children[512].iter().copied().collect::<Vec<_>>(), [2,4,6,8].map(atom));
        assert_eq!(index.children[512].iter().copied().collect::<Vec<_>>(), [1,4,6].map(atom));
    }
}
