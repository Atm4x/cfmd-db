use std::collections::VecDeque;

use super::{
    GroundedAtomId, GroundedCertificate, GroundedClosureError, GroundedProgram, GroundedRuleId,
    GroundedWitness, GroundedWorkStats, PersistentVec, GroundedProof,
};
use crate::index::{GroundedIncidenceIndex, PackedGroundedIncidenceIndex};

struct SolverState {
    live: Vec<bool>,
    rank: Vec<Option<usize>>,
    witness: Vec<Option<GroundedWitness>>,
    fired: Vec<bool>,
    queue: VecDeque<GroundedAtomId>,
    stats: GroundedWorkStats,
}

impl SolverState {
    fn fire_rule(&mut self, program: &GroundedProgram, rule_id: GroundedRuleId) {
        if self.fired[rule_id.index()] {
            return;
        }
        self.fired[rule_id.index()] = true;
        self.stats.rule_fires = self.stats.rule_fires.saturating_add(1);
        let rule = &program.rules[rule_id.index()];
        if self.live[rule.head.index()] {
            return;
        }
        let max_rank = rule
            .body
            .iter()
            .filter_map(|atom| self.rank[atom.index()])
            .max();
        let rank = max_rank.map_or(0, |value| value.saturating_add(1));
        self.live[rule.head.index()] = true;
        self.rank[rule.head.index()] = Some(rank);
        self.witness[rule.head.index()] = Some(GroundedWitness::Rule(rule_id));
        self.queue.push_back(rule.head);
    }
}

#[must_use]
pub fn solve(program: &GroundedProgram) -> (GroundedCertificate, GroundedWorkStats) {
    let index = PackedGroundedIncidenceIndex::compile(program);
    solve_packed_indexed(program, &index)
}

#[must_use]
pub fn solve_indexed(
    program: &GroundedProgram,
    index: &GroundedIncidenceIndex,
) -> (GroundedCertificate, GroundedWorkStats) {
    solve_by_dependents(program, |atom| &index.dependents[atom.index()])
}

#[must_use]
pub fn solve_packed_indexed(
    program: &GroundedProgram,
    index: &PackedGroundedIncidenceIndex,
) -> (GroundedCertificate, GroundedWorkStats) {
    solve_by_dependents(program, |atom| index.dependents(atom))
}

fn solve_by_dependents<'a>(
    program: &GroundedProgram,
    dependents: impl Fn(GroundedAtomId) -> &'a [GroundedRuleId],
) -> (GroundedCertificate, GroundedWorkStats) {
    let mut remaining = vec![0_usize; program.rules.len()];
    let mut state = SolverState {
        live: vec![false; program.atom_count],
        rank: vec![None; program.atom_count],
        witness: vec![None; program.atom_count],
        fired: vec![false; program.rules.len()],
        queue: VecDeque::new(),
        stats: GroundedWorkStats::default(),
    };

    for seed in program.seeds.iter() {
        if !state.live[seed.index()] {
            state.live[seed.index()] = true;
            state.rank[seed.index()] = Some(0);
            state.witness[seed.index()] = Some(GroundedWitness::Seed);
            state.queue.push_back(seed);
        }
    }
    for (index, rule) in program.rules.iter().enumerate() {
        if rule.enabled {
            remaining[index] = rule.body.len();
        }
    }
    for (index, &left) in remaining.iter().enumerate() {
        if program.rules[index].enabled && left == 0 {
            state.fire_rule(program, GroundedRuleId::new(index));
        }
    }
    while let Some(atom) = state.queue.pop_front() {
        for &rule_id in dependents(atom) {
            if state.fired[rule_id.index()] || remaining[rule_id.index()] == 0 {
                continue;
            }
            state.stats.incidence_updates = state.stats.incidence_updates.saturating_add(1);
            remaining[rule_id.index()] -= 1;
            if remaining[rule_id.index()] == 0 {
                state.fire_rule(program, rule_id);
            }
        }
    }

    (
        GroundedCertificate {
            proof: PersistentVec::from_vec(
                state.live.into_iter().zip(state.rank).zip(state.witness)
                    .map(|((live, rank), witness)| match (live, rank, witness) {
                        (false, _, _) => GroundedProof::Dead,
                        (true, Some(rank), Some(GroundedWitness::Seed)) => GroundedProof::Seed { rank },
                        (true, Some(rank), Some(GroundedWitness::Rule(rule_id))) => GroundedProof::Rule { rule_id, rank },
                        (true, Some(rank), None) => GroundedProof::Orphan { rank },
                        _ => unreachable!("solver only creates complete live proofs"),
                    })
                    .collect(),
            ),
        },
        state.stats,
    )
}

pub fn check(
    program: &GroundedProgram,
    certificate: &GroundedCertificate,
) -> Result<(), GroundedClosureError> {
    if certificate.proof.len() != program.atom_count
    {
        return Err(GroundedClosureError::CertificateShapeMismatch);
    }

    for index in 0..program.atom_count {
        let atom = GroundedAtomId::new(index);
        if !certificate.proof[index].is_live() {
            if certificate.proof[index].rank().is_some() || certificate.proof[index].witness().is_some() {
                return Err(GroundedClosureError::DeadAtomHasProofState(atom));
            }
            continue;
        }
        let rank =
            certificate.proof[index].rank().ok_or(GroundedClosureError::LiveAtomMissingRank(atom))?;
        let witness =
            certificate.proof[index].witness().ok_or(GroundedClosureError::LiveAtomMissingWitness(atom))?;
        match witness {
            GroundedWitness::Seed => {
                if !program.seeds.contains(atom) {
                    return Err(GroundedClosureError::SeedWitnessForNonSeed(atom));
                }
                if rank != 0 {
                    return Err(GroundedClosureError::SeedHasNonZeroRank(atom));
                }
            }
            GroundedWitness::Rule(rule_id) => {
                let rule = program
                    .rules
                    .get(rule_id.index())
                    .ok_or(GroundedClosureError::RuleOutsideProgram(rule_id))?;
                if !rule.enabled {
                    return Err(GroundedClosureError::WitnessRuleDisabled(rule_id));
                }
                if rule.head != atom {
                    return Err(GroundedClosureError::WitnessRuleHeadMismatch {
                        atom,
                        rule: rule_id,
                    });
                }
                for &premise in &rule.body {
                    if !certificate.proof[premise.index()].is_live() {
                        return Err(GroundedClosureError::WitnessPremiseDead { atom, premise });
                    }
                    let premise_rank = certificate.proof[premise.index()].rank()
                        .ok_or(GroundedClosureError::LiveAtomMissingRank(premise))?;
                    if premise_rank >= rank {
                        return Err(GroundedClosureError::WitnessRankNotStrictlySmaller {
                            atom,
                            premise,
                        });
                    }
                }
            }
        }
    }

    for seed in program.seeds.iter() {
        if !certificate.proof[seed.index()].is_live() {
            return Err(GroundedClosureError::MissingSeed(seed));
        }
    }
    for (index, rule) in program.rules.iter().enumerate() {
        if rule.enabled
            && rule.body.iter().all(|atom| certificate.proof[atom.index()].is_live())
            && !certificate.proof[rule.head.index()].is_live()
        {
            return Err(GroundedClosureError::NotClosedUnderRule(
                GroundedRuleId::new(index),
            ));
        }
    }
    Ok(())
}

/// Immutable-program closure execution with a single reusable packed incidence graph.
/// Borrowing the program prevents structural mutation while this index remains live.
pub struct PreparedGroundedClosure<'a> {
    program: &'a GroundedProgram,
    index: PackedGroundedIncidenceIndex,
}

impl<'a> PreparedGroundedClosure<'a> {
    #[must_use]
    pub fn new(program: &'a GroundedProgram) -> Self {
        Self {
            program,
            index: PackedGroundedIncidenceIndex::compile(program),
        }
    }

    #[must_use]
    pub fn solve(&self) -> (GroundedCertificate, GroundedWorkStats) {
        solve_packed_indexed(self.program, &self.index)
    }

    pub fn check(&self, certificate: &GroundedCertificate) -> Result<(), GroundedClosureError> {
        check(self.program, certificate)
    }
}

#[cfg(test)]
mod prepared_tests {
    use super::*;
    #[test]
    fn empty_universe_matches_default_solver() {
        let program = GroundedProgram::new(0, [], vec![]).unwrap();
        let packed = PackedGroundedIncidenceIndex::compile(&program);
        let (actual, _) = solve_packed_indexed(&program, &packed);
        let (reference, _) = solve_indexed(&program, &GroundedIncidenceIndex::compile(&program));
        assert_eq!(actual, reference);
        assert_eq!(check(&program, &actual), Ok(()));
    }

    #[test]
    fn alternate_valid_witness_is_accepted() {
        let atom = GroundedAtomId::new;
        let program = GroundedProgram::new(
            3,
            [atom(0), atom(1)],
            vec![
                super::super::GroundedRule::new([atom(0)], atom(2)),
                super::super::GroundedRule::new([atom(1)], atom(2)),
            ],
        )
        .unwrap();
        let prepared = PreparedGroundedClosure::new(&program);
        let (mut certificate, _) = prepared.solve();
        assert_eq!(prepared.check(&certificate), Ok(()));
        certificate.proof[2] = GroundedProof::Rule { rule_id: GroundedRuleId::new(1), rank: certificate.rank(GroundedAtomId::new(2)).unwrap() };
        assert_eq!(prepared.check(&certificate), Ok(()));
        assert_eq!(check(&program, &certificate), Ok(()));
        certificate.proof[2] = GroundedProof::Rule { rule_id: GroundedRuleId::new(1), rank: 0 };
        assert!(matches!(
            prepared.check(&certificate),
            Err(GroundedClosureError::WitnessRankNotStrictlySmaller { .. })
        ));
    }
}
