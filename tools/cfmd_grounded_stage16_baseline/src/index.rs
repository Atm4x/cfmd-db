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

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct GroundedWitnessIndex {
    pub(super) children: PersistentVec<BTreeSet<GroundedAtomId>>,
}

impl GroundedWitnessIndex {
    pub(super) fn compile(program: &GroundedProgram, certificate: &GroundedCertificate) -> Self {
        let mut children = vec![BTreeSet::new(); program.atom_count];
        for atom in certificate.live_atoms() {
            let Some(GroundedWitness::Rule(rule_id)) = certificate.witness(atom) else {
                continue;
            };
            for &premise in &program.rules[rule_id.index()].body {
                children[premise.index()].insert(atom);
            }
        }
        let index = Self {
            children: PersistentVec::from_vec(children),
        };
        index
    }

    pub(super) fn resize_atoms(&mut self, atom_count: usize) {
        self.children.resize_with(atom_count, BTreeSet::new);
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
