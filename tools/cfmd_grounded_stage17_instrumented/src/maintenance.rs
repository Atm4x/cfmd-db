use super::{
    BTreeMap, BTreeSet, GroundedAtomId, GroundedCertificate, GroundedClosureError, GroundedProgram,
    GroundedRule, GroundedRuleId, GroundedWitness, GroundedWorkStats, VecDeque, check,
    solve_indexed,
};
use crate::index::{GroundedIncidenceIndex, GroundedWitnessIndex};
use std::collections::HashSet;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GroundedUpdate {
    pub add_seeds: Vec<GroundedAtomId>,
    pub remove_seeds: Vec<GroundedAtomId>,
    pub enable_rules: Vec<GroundedRuleId>,
    pub disable_rules: Vec<GroundedRuleId>,
}

/// Append-oriented structural mutation of a grounded program.
///
/// Existing atom and rule ids remain stable. New atoms occupy the next
/// contiguous ids and appended rules occupy the next rule ids. Existing rules
/// may be disabled/enabled, which lets clients version a changed rule as
/// `disable old + append replacement` without rebuilding the whole program.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GroundedStructuralPatch {
    pub append_atoms: usize,
    pub append_rules: Vec<GroundedRule>,
    pub add_seeds: Vec<GroundedAtomId>,
    pub remove_seeds: Vec<GroundedAtomId>,
    pub enable_rules: Vec<GroundedRuleId>,
    pub disable_rules: Vec<GroundedRuleId>,
}

/// First-class incremental state for the grounded least-fixpoint calculus.
///
/// The incidence graph and selected-witness reverse index are maintained across
/// updates. Deletions therefore repair only the selected witness cone instead
/// of reconstructing dependency state from the whole finite universe.
#[derive(Debug)]
pub struct GroundedMaintenance {
    program: GroundedProgram,
    index: GroundedIncidenceIndex,
    certificate: GroundedCertificate,
    witness_index: GroundedWitnessIndex,
    scratch: GroundedRecomputeScratch,
}

impl Clone for GroundedMaintenance {
    fn clone(&self) -> Self {
        Self {
            program: self.program.clone(),
            index: self.index.clone(),
            certificate: self.certificate.clone(),
            witness_index: self.witness_index.clone(),
            scratch: GroundedRecomputeScratch::default(),
        }
    }
}

/// A prepared structural change that holds exclusive access to its destination.
/// Dropping this value aborts the change without publishing any of its effects.
/// Preparation is not an OOM-safe allocation contract: the underlying persistent
/// collections still use the ordinary process allocator.
#[must_use = "a prepared change has no effect until commit() is called"]
pub struct GroundedStructuralTransaction<'a> {
    target: &'a mut GroundedMaintenance,
    staged: GroundedMaintenance,
    stats: GroundedWorkStats,
    appended_rule_ids: Vec<GroundedRuleId>,
}

impl GroundedStructuralTransaction<'_> {
    #[must_use]
    pub const fn program(&self) -> &GroundedProgram {
        &self.staged.program
    }

    #[must_use]
    pub const fn certificate(&self) -> &GroundedCertificate {
        &self.staged.certificate
    }

    #[must_use]
    pub const fn stats(&self) -> &GroundedWorkStats {
        &self.stats
    }

    #[must_use]
    pub fn appended_rule_ids(&self) -> &[GroundedRuleId] {
        &self.appended_rule_ids
    }

    /// Publish the fully prepared state with an ownership move and no new
    /// allocations. The exclusive borrow prevents intervening updates.
    pub fn commit(self) -> (GroundedWorkStats, Vec<GroundedRuleId>) {
        let Self {
            target,
            staged,
            stats,
            appended_rule_ids,
        } = self;
        *target = staged;
        (stats, appended_rule_ids)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GroundedPreparationCheckpoint {
    AfterSnapshot,
    AfterPatch,
    AfterCertificateCheck,
}

impl GroundedMaintenance {
    pub fn new(program: GroundedProgram) -> Result<Self, GroundedClosureError> {
        program.validate()?;
        let index = GroundedIncidenceIndex::compile(&program);
        let (certificate, _) = solve_indexed(&program, &index);
        let witness_index = GroundedWitnessIndex::compile(&program, &certificate);
        Ok(Self {
            program,
            index,
            certificate,
            witness_index,
            scratch: GroundedRecomputeScratch::default(),
        })
    }

    #[must_use]
    pub const fn program(&self) -> &GroundedProgram {
        &self.program
    }

    #[must_use]
    pub const fn certificate(&self) -> &GroundedCertificate {
        &self.certificate
    }

    /// Release all reusable recomputation buffers without changing the program,
    /// certificate or witness index. Useful after one unusually large update.
    pub fn release_recompute_cache(&mut self) {
        self.scratch = GroundedRecomputeScratch::default();
    }

    pub fn apply_update(
        &mut self,
        update: &GroundedUpdate,
    ) -> Result<GroundedWorkStats, GroundedClosureError> {
        validate_update(&self.program, update)?;
        Ok(apply_update_maintained_with_scratch(
            &mut self.program,
            &self.index,
            &mut self.certificate,
            &mut self.witness_index,
            update,
            &mut self.scratch,
        ))
    }

    /// Prepare a structural patch against an independent persistent snapshot.
    ///
    /// If preparation returns an error, or the resulting transaction is dropped,
    /// the current program, indices, certificate and scratch are unchanged.
    /// Commit only moves the prepared state into place; it never allocates.
    ///
    /// This is an explicit strong publication boundary, not a promise that
    /// allocations in the preparation phase can recover from process OOM.
    pub fn prepare_structural_patch(
        &mut self,
        patch: GroundedStructuralPatch,
    ) -> Result<GroundedStructuralTransaction<'_>, GroundedClosureError> {
        self.prepare_structural_patch_with_checkpoint(patch, |_| {})
    }

    fn prepare_structural_patch_with_checkpoint(
        &mut self,
        patch: GroundedStructuralPatch,
        mut checkpoint: impl FnMut(GroundedPreparationCheckpoint),
    ) -> Result<GroundedStructuralTransaction<'_>, GroundedClosureError> {
        let mut staged = self.clone();
        checkpoint(GroundedPreparationCheckpoint::AfterSnapshot);
        let (stats, appended_rule_ids) = staged.apply_structural_patch(patch)?;
        checkpoint(GroundedPreparationCheckpoint::AfterPatch);
        check(&staged.program, &staged.certificate)?;
        checkpoint(GroundedPreparationCheckpoint::AfterCertificateCheck);
        Ok(GroundedStructuralTransaction {
            target: self,
            staged,
            stats,
            appended_rule_ids,
        })
    }

    pub fn apply_structural_patch(
        &mut self,
        patch: GroundedStructuralPatch,
    ) -> Result<(GroundedWorkStats, Vec<GroundedRuleId>), GroundedClosureError> {
        apply_structural_patch_maintained_with_scratch(
            &mut self.program,
            &mut self.index,
            &mut self.certificate,
            &mut self.witness_index,
            patch,
            &mut self.scratch,
        )
    }
}

pub fn apply_update(
    program: &mut GroundedProgram,
    old: &GroundedCertificate,
    update: &GroundedUpdate,
) -> Result<(GroundedCertificate, GroundedWorkStats), GroundedClosureError> {
    validate_update(program, update)?;
    check(program, old)?;
    let index = GroundedIncidenceIndex::compile(program);
    apply_update_indexed(program, &index, old, update)
}

pub fn apply_update_indexed(
    program: &mut GroundedProgram,
    index: &GroundedIncidenceIndex,
    old: &GroundedCertificate,
    update: &GroundedUpdate,
) -> Result<(GroundedCertificate, GroundedWorkStats), GroundedClosureError> {
    validate_update(program, update)?;
    check(program, old)?;
    let result = apply_update_indexed_validated(program, index, old, update);
    check(program, &result.0)?;
    Ok(result)
}

fn apply_update_indexed_validated(
    program: &mut GroundedProgram,
    index: &GroundedIncidenceIndex,
    old: &GroundedCertificate,
    update: &GroundedUpdate,
) -> (GroundedCertificate, GroundedWorkStats) {
    let mut certificate = old.clone();
    let mut witness_index = GroundedWitnessIndex::compile(program, old);
    let stats = apply_update_maintained_validated(
        program,
        index,
        &mut certificate,
        &mut witness_index,
        update,
    );
    (certificate, stats)
}

/// Apply an append-oriented structural patch while preserving existing ids and
/// extending the already-compiled incidence index only for the new structure.
///
/// The returned rule ids correspond one-for-one to `patch.append_rules`.
pub fn apply_structural_patch_indexed(
    program: &mut GroundedProgram,
    index: &mut GroundedIncidenceIndex,
    old: &GroundedCertificate,
    patch: GroundedStructuralPatch,
) -> Result<(GroundedCertificate, GroundedWorkStats, Vec<GroundedRuleId>), GroundedClosureError> {
    apply_structural_patch_indexed_impl(program, index, old, patch, true)
}

fn apply_structural_patch_indexed_impl(
    program: &mut GroundedProgram,
    index: &mut GroundedIncidenceIndex,
    old: &GroundedCertificate,
    patch: GroundedStructuralPatch,
    verify_full_certificate: bool,
) -> Result<(GroundedCertificate, GroundedWorkStats, Vec<GroundedRuleId>), GroundedClosureError> {
    if verify_full_certificate {
        check(program, old)?;
    }

    let old_rule_count = program.rules.len();
    let new_atom_count = program
        .atom_count
        .checked_add(patch.append_atoms)
        .ok_or(GroundedClosureError::StructuralUniverseOverflow)?;

    let validate_future_atom = |atom: GroundedAtomId| {
        if atom.index() < new_atom_count {
            Ok(())
        } else {
            Err(GroundedClosureError::AtomOutsideUniverse(atom))
        }
    };
    for &atom in patch.add_seeds.iter().chain(&patch.remove_seeds) {
        validate_future_atom(atom)?;
    }
    for rule in &patch.append_rules {
        validate_future_atom(rule.head)?;
        for &atom in &rule.body {
            validate_future_atom(atom)?;
        }
    }
    for &rule in patch.enable_rules.iter().chain(&patch.disable_rules) {
        if rule.index() >= old_rule_count {
            return Err(GroundedClosureError::RuleOutsideProgram(rule));
        }
    }

    program.atom_count = new_atom_count;
    program.seeds.resize_atoms(new_atom_count);
    index.resize_atoms(new_atom_count);

    let mut certificate = old.clone();
    certificate.live.resize(new_atom_count, false);
    certificate.rank.resize(new_atom_count, None);
    certificate.witness.resize(new_atom_count, None);

    let mut appended_rule_ids = Vec::with_capacity(patch.append_rules.len());
    let mut appended_enabled = Vec::new();
    for (offset, mut rule) in patch.append_rules.into_iter().enumerate() {
        let desired_enabled = rule.enabled;
        rule.enabled = false;
        let rule_id = GroundedRuleId::new(old_rule_count + offset);
        index.append_rule(rule_id, &rule);
        program.rules.push(rule);
        appended_rule_ids.push(rule_id);
        if desired_enabled {
            appended_enabled.push(rule_id);
        }
    }

    let mut enable_rules = patch.enable_rules;
    enable_rules.extend(appended_enabled);
    let update = GroundedUpdate {
        add_seeds: patch.add_seeds,
        remove_seeds: patch.remove_seeds,
        enable_rules,
        disable_rules: patch.disable_rules,
    };
    validate_update(program, &update)?;
    let (certificate, stats) =
        apply_update_indexed_validated(program, index, &certificate, &update);
    if verify_full_certificate {
        check(program, &certificate)?;
    }
    Ok((certificate, stats, appended_rule_ids))
}

pub(super) fn apply_structural_patch_maintained(
    program: &mut GroundedProgram,
    index: &mut GroundedIncidenceIndex,
    certificate: &mut GroundedCertificate,
    witness_index: &mut GroundedWitnessIndex,
    patch: GroundedStructuralPatch,
) -> Result<(GroundedWorkStats, Vec<GroundedRuleId>), GroundedClosureError> {
    apply_structural_patch_maintained_with_scratch(
        program,
        index,
        certificate,
        witness_index,
        patch,
        &mut GroundedRecomputeScratch::default(),
    )
}

fn apply_structural_patch_maintained_with_scratch(
    program: &mut GroundedProgram,
    index: &mut GroundedIncidenceIndex,
    certificate: &mut GroundedCertificate,
    witness_index: &mut GroundedWitnessIndex,
    patch: GroundedStructuralPatch,
    scratch: &mut GroundedRecomputeScratch,
) -> Result<(GroundedWorkStats, Vec<GroundedRuleId>), GroundedClosureError> {
    let old_rule_count = program.rules.len();
    let new_atom_count = program
        .atom_count
        .checked_add(patch.append_atoms)
        .ok_or(GroundedClosureError::StructuralUniverseOverflow)?;

    let validate_future_atom = |atom: GroundedAtomId| {
        if atom.index() < new_atom_count {
            Ok(())
        } else {
            Err(GroundedClosureError::AtomOutsideUniverse(atom))
        }
    };
    for &atom in patch.add_seeds.iter().chain(&patch.remove_seeds) {
        validate_future_atom(atom)?;
    }
    for rule in &patch.append_rules {
        validate_future_atom(rule.head)?;
        for &atom in &rule.body {
            validate_future_atom(atom)?;
        }
    }
    for &rule in patch.enable_rules.iter().chain(&patch.disable_rules) {
        if rule.index() >= old_rule_count {
            return Err(GroundedClosureError::RuleOutsideProgram(rule));
        }
    }

    program.atom_count = new_atom_count;
    program.seeds.resize_atoms(new_atom_count);
    index.resize_atoms(new_atom_count);
    witness_index.resize_atoms(new_atom_count);
    certificate.live.resize(new_atom_count, false);
    certificate.rank.resize(new_atom_count, None);
    certificate.witness.resize(new_atom_count, None);

    let mut appended_rule_ids = Vec::with_capacity(patch.append_rules.len());
    let mut appended_enabled = Vec::new();
    for (offset, mut rule) in patch.append_rules.into_iter().enumerate() {
        let desired_enabled = rule.enabled;
        rule.enabled = false;
        let rule_id = GroundedRuleId::new(old_rule_count + offset);
        index.append_rule(rule_id, &rule);
        program.rules.push(rule);
        appended_rule_ids.push(rule_id);
        if desired_enabled {
            appended_enabled.push(rule_id);
        }
    }

    let mut enable_rules = patch.enable_rules;
    enable_rules.extend(appended_enabled);
    let update = GroundedUpdate {
        add_seeds: patch.add_seeds,
        remove_seeds: patch.remove_seeds,
        enable_rules,
        disable_rules: patch.disable_rules,
    };
    validate_update(program, &update)?;

    let stats = apply_update_maintained_with_scratch(
        program,
        index,
        certificate,
        witness_index,
        &update,
        scratch,
    );
    Ok((stats, appended_rule_ids))
}

fn apply_update_maintained_validated(
    program: &mut GroundedProgram,
    index: &GroundedIncidenceIndex,
    certificate: &mut GroundedCertificate,
    witness_index: &mut GroundedWitnessIndex,
    update: &GroundedUpdate,
) -> GroundedWorkStats {
    apply_update_maintained_with_scratch(
        program,
        index,
        certificate,
        witness_index,
        update,
        &mut GroundedRecomputeScratch::default(),
    )
}

fn apply_update_maintained_with_scratch(
    program: &mut GroundedProgram,
    index: &GroundedIncidenceIndex,
    certificate: &mut GroundedCertificate,
    witness_index: &mut GroundedWitnessIndex,
    update: &GroundedUpdate,
    scratch: &mut GroundedRecomputeScratch,
) -> GroundedWorkStats {
    let mut direct = std::mem::take(&mut scratch.direct);
    invalidate_update_sources(program, certificate, update, &mut direct);
    let mut stats = if direct.is_empty() {
        GroundedWorkStats::default()
    } else {
        local_recompute_after_deletion_sparse_indexed(
            program,
            index,
            certificate,
            witness_index,
            direct.iter().copied(),
            scratch,
        )
    };
    scratch.direct = direct;
    for &seed in &update.add_seeds {
        program.seeds.insert(seed);
    }
    for &rule_id in &update.enable_rules {
        program.rules[rule_id.index()].enabled = true;
    }
    incremental_insertions_with_witness_index(
        program,
        index,
        certificate,
        witness_index,
        update,
        &mut stats,
    );
    stats
}

fn invalidate_update_sources(
    program: &mut GroundedProgram,
    certificate: &GroundedCertificate,
    update: &GroundedUpdate,
    direct: &mut Vec<GroundedAtomId>,
) {
    direct.clear();
    for &seed in &update.remove_seeds {
        if certificate.is_live(seed) && certificate.witness(seed) == Some(GroundedWitness::Seed) {
            direct.push(seed);
        }
        program.seeds.remove(seed);
    }
    for &rule_id in &update.disable_rules {
        let rule = &program.rules[rule_id.index()];
        if rule.enabled
            && certificate.is_live(rule.head)
            && certificate.witness(rule.head) == Some(GroundedWitness::Rule(rule_id))
        {
            direct.push(rule.head);
        }
        program.rules[rule_id.index()].enabled = false;
    }
    direct.sort_unstable();
    direct.dedup();
}

/// Reconcile an exact grounded certificate after a structural program change.
///
/// Unlike [`GroundedUpdate`], this path permits an append-only atom universe,
/// rule insertion/removal/reordering and rule-body replacement. Exact old
/// witnesses whose rule survives semantically are remapped to their new rule
/// id. Only atoms whose selected proof disappeared are invalidated, after
/// which the ordinary witness cone is recomputed. New seeds and new/changed
/// enabled rules then drive the forward closure.
pub fn reconcile_structural_change(
    old_program: &GroundedProgram,
    new_program: &GroundedProgram,
    old: &GroundedCertificate,
) -> Result<(GroundedCertificate, GroundedWorkStats), GroundedClosureError> {
    old_program.validate()?;
    new_program.validate()?;
    check(old_program, old)?;
    if new_program.atom_count < old_program.atom_count {
        return Err(GroundedClosureError::StructuralUniverseShrank {
            old_atom_count: old_program.atom_count,
            new_atom_count: new_program.atom_count,
        });
    }

    let (old_to_new_rule, matched_new_rule) = correlate_rules(old_program, new_program);

    let mut remapped = old.clone();
    remapped.live.resize(new_program.atom_count, false);
    remapped.rank.resize(new_program.atom_count, None);
    remapped.witness.resize(new_program.atom_count, None);
    let mut direct = BTreeSet::new();
    for atom_index in 0..old_program.atom_count {
        let atom = GroundedAtomId::new(atom_index);
        if !old.is_live(atom) {
            continue;
        }
        match old.witness(atom) {
            Some(GroundedWitness::Seed) => {
                if !new_program.seeds.contains(atom) {
                    direct.insert(atom);
                    remapped.witness[atom_index] = None;
                }
            }
            Some(GroundedWitness::Rule(old_rule)) => {
                if let Some(new_rule) = old_to_new_rule[old_rule.index()] {
                    remapped.witness[atom_index] = Some(GroundedWitness::Rule(new_rule));
                } else {
                    direct.insert(atom);
                    remapped.witness[atom_index] = None;
                }
            }
            None => return Err(GroundedClosureError::LiveAtomMissingWitness(atom)),
        }
    }

    let index = GroundedIncidenceIndex::compile(new_program);
    let mut certificate = remapped;
    let mut witness_index = GroundedWitnessIndex::compile(new_program, &certificate);
    let mut stats = if direct.is_empty() {
        GroundedWorkStats::default()
    } else {
        local_recompute_after_deletion_sparse_indexed(
            new_program,
            &index,
            &mut certificate,
            &mut witness_index,
            direct.iter().copied(),
            &mut GroundedRecomputeScratch::default(),
        )
    };

    let update = GroundedUpdate {
        add_seeds: new_program.seeds.difference(&old_program.seeds).collect(),
        enable_rules: new_program
            .rules
            .iter()
            .enumerate()
            .filter_map(|(index, rule)| {
                (rule.enabled && !matched_new_rule[index]).then_some(GroundedRuleId::new(index))
            })
            .collect(),
        ..GroundedUpdate::default()
    };
    incremental_insertions_with_witness_index(
        new_program,
        &index,
        &mut certificate,
        &mut witness_index,
        &update,
        &mut stats,
    );
    check(new_program, &certificate)?;
    Ok((certificate, stats))
}

fn correlate_rules(
    old_program: &GroundedProgram,
    new_program: &GroundedProgram,
) -> (Vec<Option<GroundedRuleId>>, Vec<bool>) {
    let mut old_to_new_rule = vec![None; old_program.rules.len()];
    let mut matched_new_rule = vec![false; new_program.rules.len()];

    // Rule correspondence is extensional equality plus occurrence order.
    // Stable slots are consumed first as an allocation-free positional fast path;
    // the residual correspondence uses borrowed rule values, so reordered rules
    // never clone bodies merely to establish identity.
    for index in 0..old_program.rules.len().min(new_program.rules.len()) {
        if old_program.rules[index] == new_program.rules[index] {
            let rule = GroundedRuleId::new(index);
            old_to_new_rule[index] = Some(rule);
            matched_new_rule[index] = true;
        }
    }

    let mut new_by_rule = BTreeMap::<&GroundedRule, VecDeque<GroundedRuleId>>::new();
    for (index, rule) in new_program.rules.iter().enumerate() {
        if !matched_new_rule[index] {
            new_by_rule
                .entry(rule)
                .or_default()
                .push_back(GroundedRuleId::new(index));
        }
    }
    for (index, rule) in old_program.rules.iter().enumerate() {
        if old_to_new_rule[index].is_some() {
            continue;
        }
        let Some(new_id) = new_by_rule.get_mut(rule).and_then(VecDeque::pop_front) else {
            continue;
        };
        old_to_new_rule[index] = Some(new_id);
        matched_new_rule[new_id.index()] = true;
    }
    (old_to_new_rule, matched_new_rule)
}

fn validate_update(
    program: &GroundedProgram,
    update: &GroundedUpdate,
) -> Result<(), GroundedClosureError> {
    for &atom in update.add_seeds.iter().chain(&update.remove_seeds) {
        program.validate_atom(atom)?;
    }
    for &rule in update.enable_rules.iter().chain(&update.disable_rules) {
        program.validate_rule(rule)?;
    }
    Ok(())
}

fn incremental_insertions_with_witness_index(
    program: &GroundedProgram,
    index: &GroundedIncidenceIndex,
    certificate: &mut GroundedCertificate,
    witness_index: &mut GroundedWitnessIndex,
    update: &GroundedUpdate,
    stats: &mut GroundedWorkStats,
) {
    let mut queue = VecDeque::new();
    for &seed in &update.add_seeds {
        if !certificate.is_live(seed) {
            certificate.live[seed.index()] = true;
            certificate.rank[seed.index()] = Some(0);
            certificate.witness[seed.index()] = Some(GroundedWitness::Seed);
            queue.push_back(seed);
        }
    }

    for &rule_id in &update.enable_rules {
        let rule = &program.rules[rule_id.index()];
        if !rule.enabled || certificate.is_live(rule.head) {
            continue;
        }
        if rule.body.iter().all(|atom| certificate.is_live(*atom)) {
            stats.rule_fires = stats.rule_fires.saturating_add(1);
            derive_from_rule_with_witness_index(
                certificate,
                witness_index,
                program,
                rule_id,
                &mut queue,
            );
        }
    }

    while let Some(atom) = queue.pop_front() {
        for &rule_id in &index.dependents[atom.index()] {
            let rule = &program.rules[rule_id.index()];
            if !rule.enabled || certificate.is_live(rule.head) {
                continue;
            }
            stats.incidence_updates = stats.incidence_updates.saturating_add(1);
            if rule
                .body
                .iter()
                .all(|premise| certificate.is_live(*premise))
            {
                stats.rule_fires = stats.rule_fires.saturating_add(1);
                derive_from_rule_with_witness_index(
                    certificate,
                    witness_index,
                    program,
                    rule_id,
                    &mut queue,
                );
            }
        }
    }
}

fn derive_from_rule_with_witness_index(
    certificate: &mut GroundedCertificate,
    witness_index: &mut GroundedWitnessIndex,
    program: &GroundedProgram,
    rule_id: GroundedRuleId,
    queue: &mut VecDeque<GroundedAtomId>,
) {
    let rule = &program.rules[rule_id.index()];
    if certificate.is_live(rule.head) {
        return;
    }
    let max_rank = rule
        .body
        .iter()
        .filter_map(|atom| certificate.rank(*atom))
        .max();
    certificate.live[rule.head.index()] = true;
    certificate.rank[rule.head.index()] = Some(max_rank.map_or(0, |rank| rank.saturating_add(1)));
    certificate.witness[rule.head.index()] = Some(GroundedWitness::Rule(rule_id));
    witness_index.install_from_certificate(program, certificate, rule.head);
    queue.push_back(rule.head);
}

#[derive(Debug, Default)]
struct GroundedRecomputeScratch {
    generation: u32,
    seen_epoch: Vec<u32>,
    fired_epoch: Vec<u32>,
    remaining: Vec<usize>,
    candidate_rules: Vec<GroundedRuleId>,
    dependent_epoch: Vec<u32>,
    local_dependents: Vec<Vec<GroundedRuleId>>,
    queue: VecDeque<GroundedAtomId>,
    local: LocalRecomputeScratch,
    cone_affected: Vec<GroundedAtomId>,
    cone_seen: HashSet<GroundedAtomId>,
    direct: Vec<GroundedAtomId>,
    tiny_cones_after_peak: u8,
}

/// Per-recompute compact slot space. Candidate rules retain head traversal order,
/// while the initial firing pass uses a separately sorted permutation.
/// Each dependency appears once per occurrence in the original rule body.
#[derive(Default, Debug)]
struct LocalRecomputeScratch {
    candidate_rules: Vec<GroundedRuleId>,
    remaining: Vec<usize>,
    fired: Vec<bool>,
    sorted_slots: Vec<usize>,
    offsets: Vec<usize>,
    write_offsets: Vec<usize>,
    edges: Vec<usize>,
    affected: Vec<GroundedAtomId>,
    queue: VecDeque<GroundedAtomId>,
}

impl LocalRecomputeScratch {
    fn begin(&mut self, affected: &[GroundedAtomId]) {
        self.affected.clear();
        self.affected.extend_from_slice(affected);
        self.candidate_rules.clear();
        self.remaining.clear();
        self.fired.clear();
        self.sorted_slots.clear();
        self.offsets.clear();
        self.offsets.resize(self.affected.len() + 1, 0);
        self.write_offsets.clear();
        self.edges.clear();
        self.queue.clear();
    }
}

fn recompute_local_after_invalidation(
    program: &GroundedProgram,
    index: &GroundedIncidenceIndex,
    certificate: &mut GroundedCertificate,
    witness_index: &mut GroundedWitnessIndex,
    affected: &[GroundedAtomId],
    scratch: &mut LocalRecomputeScratch,
    stats: &mut GroundedWorkStats,
) {
    scratch.begin(affected);

    for &head in &scratch.affected {
        for &rule_id in &index.by_head[head.index()] {
            let rule = &program.rules[rule_id.index()];
            if !rule.enabled {
                continue;
            }
            scratch.candidate_rules.push(rule_id);
            scratch.remaining.push(
                rule.body.iter().filter(|atom| !certificate.is_live(**atom)).count(),
            );
            scratch.fired.push(false);
            for &premise in &rule.body {
                if let Ok(slot) = scratch.affected.binary_search(&premise) {
                    scratch.offsets[slot + 1] += 1;
                }
            }
        }
    }

    for i in 1..scratch.offsets.len() {
        scratch.offsets[i] += scratch.offsets[i - 1];
    }
    scratch.write_offsets.extend_from_slice(&scratch.offsets[..scratch.affected.len()]);
    scratch.edges.resize(*scratch.offsets.last().unwrap_or(&0), 0);
    for (rule_slot, &rule_id) in scratch.candidate_rules.iter().enumerate() {
        for &premise in &program.rules[rule_id.index()].body {
            if let Ok(atom_slot) = scratch.affected.binary_search(&premise) {
                let position = &mut scratch.write_offsets[atom_slot];
                scratch.edges[*position] = rule_slot;
                *position += 1;
            }
        }
    }

    scratch.sorted_slots.extend(0..scratch.candidate_rules.len());
    scratch.sorted_slots.sort_unstable_by_key(|&slot| scratch.candidate_rules[slot]);
    for &slot in &scratch.sorted_slots {
        if scratch.remaining[slot] == 0 {
            scratch.fired[slot] = true;
            stats.rule_fires = stats.rule_fires.saturating_add(1);
            let rule_id = scratch.candidate_rules[slot];
            if !certificate.is_live(program.rules[rule_id.index()].head) {
                derive_from_rule_with_witness_index(
                    certificate,
                    witness_index,
                    program,
                    rule_id,
                    &mut scratch.queue,
                );
            }
        }
    }

    while let Some(atom) = scratch.queue.pop_front() {
        let Ok(atom_slot) = scratch.affected.binary_search(&atom) else {
            continue;
        };
        for position in scratch.offsets[atom_slot]..scratch.offsets[atom_slot + 1] {
            let slot = scratch.edges[position];
            if scratch.fired[slot] || scratch.remaining[slot] == 0 {
                continue;
            }
            stats.incidence_updates = stats.incidence_updates.saturating_add(1);
            scratch.remaining[slot] -= 1;
            if scratch.remaining[slot] == 0 {
                scratch.fired[slot] = true;
                stats.rule_fires = stats.rule_fires.saturating_add(1);
                let rule_id = scratch.candidate_rules[slot];
                if !certificate.is_live(program.rules[rule_id.index()].head) {
                    derive_from_rule_with_witness_index(
                        certificate,
                        witness_index,
                        program,
                        rule_id,
                        &mut scratch.queue,
                    );
                }
            }
        }
    }
}

impl GroundedRecomputeScratch {
    fn trim_oversized_cone_cache(&mut self) {
        let capacity = self.cone_seen.capacity();
        if capacity > 4096
            && self.cone_affected.len().saturating_mul(16) < capacity
            && self.cone_affected.len() <= 512
        {
            self.tiny_cones_after_peak = self.tiny_cones_after_peak.saturating_add(1);
            if self.tiny_cones_after_peak >= 4 {
                self.cone_seen = HashSet::new();
                self.cone_affected = Vec::new();
                self.tiny_cones_after_peak = 0;
            }
        } else {
            self.tiny_cones_after_peak = 0;
        }
    }

    fn begin(&mut self, rule_count: usize, atom_count: usize) {
        if self.generation == u32::MAX {
            self.seen_epoch.fill(0);
            self.fired_epoch.fill(0);
            self.dependent_epoch.fill(0);
            self.generation = 0;
        }
        self.generation += 1;
        self.seen_epoch.resize(rule_count, 0);
        self.fired_epoch.resize(rule_count, 0);
        self.remaining.resize(rule_count, 0);
        self.dependent_epoch.resize(atom_count, 0);
        self.local_dependents.resize_with(atom_count, Vec::new);
        self.candidate_rules.clear();
        self.queue.clear();
    }
}

fn local_recompute_after_deletion_sparse_indexed(
    program: &GroundedProgram,
    index: &GroundedIncidenceIndex,
    certificate: &mut GroundedCertificate,
    witness_index: &mut GroundedWitnessIndex,
    direct: impl IntoIterator<Item = GroundedAtomId>,
    scratch: &mut GroundedRecomputeScratch,
) -> GroundedWorkStats {
    let mut stats = GroundedWorkStats::default();
    let mut affected = std::mem::take(&mut scratch.cone_affected);
    collect_sparse_witness_cone(
        certificate,
        witness_index,
        direct,
        &mut stats,
        &mut affected,
        &mut scratch.cone_seen,
    );
    stats.affected_atoms = affected.len();

    for &atom in &affected {
        witness_index.remove_from_certificate(program, certificate, atom);
    }
    for &atom in &affected {
        certificate.live[atom.index()] = false;
        certificate.rank[atom.index()] = None;
        certificate.witness[atom.index()] = None;
    }
    for seed in program.seeds.iter() {
        if affected.binary_search(&seed).is_ok() {
            certificate.live[seed.index()] = true;
            certificate.rank[seed.index()] = Some(0);
            certificate.witness[seed.index()] = Some(GroundedWitness::Seed);
        }
    }

    // The choice is based on the affected cone and candidate rule density,
    // not on a failure of allocation or an alternative certificate semantics.
    let candidate_count = affected.iter().fold(0usize, |sum, atom| {
        sum.saturating_add(index.by_head[atom.index()].len())
    });
    if program.atom_count >= 16384
        && affected.len().saturating_mul(32) <= program.atom_count
        && candidate_count.saturating_mul(32) <= program.rules.len()
    {
        recompute_local_after_invalidation(
            program,
            index,
            certificate,
            witness_index,
            &affected,
            &mut scratch.local,
            &mut stats,
        );
        scratch.cone_affected = affected;
        scratch.trim_oversized_cone_cache();
        return stats;
    }

    scratch.begin(program.rules.len(), program.atom_count);
    let generation = scratch.generation;
    for &head in &affected {
        for &rule_id in &index.by_head[head.index()] {
            let slot = rule_id.index();
            if scratch.seen_epoch[slot] == generation {
                continue;
            }
            let rule = &program.rules[slot];
            if !rule.enabled {
                continue;
            }
            scratch.seen_epoch[slot] = generation;
            scratch.remaining[slot] = rule
                .body
                .iter()
                .filter(|atom| !certificate.is_live(**atom))
                .count();
            scratch.candidate_rules.push(rule_id);
            for &premise in &rule.body {
                if affected.binary_search(&premise).is_ok() {
                    let slot = premise.index();
                    if scratch.dependent_epoch[slot] != generation {
                        scratch.dependent_epoch[slot] = generation;
                        scratch.local_dependents[slot].clear();
                    }
                    scratch.local_dependents[slot].push(rule_id);
                }
            }
        }
    }

    scratch.candidate_rules.sort_unstable();
    for &rule_id in &scratch.candidate_rules {
        if scratch.remaining[rule_id.index()] == 0 {
            scratch.fired_epoch[rule_id.index()] = generation;
            stats.rule_fires = stats.rule_fires.saturating_add(1);
            if !certificate.is_live(program.rules[rule_id.index()].head) {
                derive_from_rule_with_witness_index(
                    certificate,
                    witness_index,
                    program,
                    rule_id,
                    &mut scratch.queue,
                );
            }
        }
    }

    while let Some(atom) = scratch.queue.pop_front() {
        if scratch.dependent_epoch[atom.index()] != generation {
            continue;
        }
        for &rule_id in &scratch.local_dependents[atom.index()] {
            let slot = rule_id.index();
            if scratch.fired_epoch[slot] == generation {
                continue;
            }
            let left = &mut scratch.remaining[slot];
            if *left == 0 {
                continue;
            }
            stats.incidence_updates = stats.incidence_updates.saturating_add(1);
            *left -= 1;
            if *left == 0 {
                scratch.fired_epoch[slot] = generation;
                stats.rule_fires = stats.rule_fires.saturating_add(1);
                let head = program.rules[slot].head;
                if !certificate.is_live(head) {
                    derive_from_rule_with_witness_index(
                        certificate,
                        witness_index,
                        program,
                        rule_id,
                        &mut scratch.queue,
                    );
                }
            }
        }
    }
    scratch.cone_affected = affected;
    scratch.trim_oversized_cone_cache();
    stats
}

fn collect_sparse_witness_cone(
    certificate: &GroundedCertificate,
    witness_index: &GroundedWitnessIndex,
    direct: impl IntoIterator<Item = GroundedAtomId>,
    stats: &mut GroundedWorkStats,
    affected: &mut Vec<GroundedAtomId>,
    seen: &mut HashSet<GroundedAtomId>,
) {
    affected.clear();
    seen.clear();
    for atom in direct {
        if certificate.is_live(atom) && seen.insert(atom) {
            affected.push(atom);
        }
    }
    let mut cursor = 0;
    while cursor < affected.len() {
        let atom = affected[cursor];
        cursor += 1;
        for &child in witness_index.children[atom.index()].iter() {
            stats.dependency_walks = stats.dependency_walks.saturating_add(1);
            if certificate.is_live(child) && seen.insert(child) {
                affected.push(child);
            }
        }
    }
    affected.sort_unstable();
}

#[must_use]
pub fn local_recompute_after_deletion(
    program: &GroundedProgram,
    old: &GroundedCertificate,
    direct: &BTreeSet<GroundedAtomId>,
) -> (GroundedCertificate, GroundedWorkStats) {
    let index = GroundedIncidenceIndex::compile(program);
    local_recompute_after_deletion_indexed(program, &index, old, direct)
}

#[must_use]
pub fn local_recompute_after_deletion_indexed(
    program: &GroundedProgram,
    index: &GroundedIncidenceIndex,
    old: &GroundedCertificate,
    direct: &BTreeSet<GroundedAtomId>,
) -> (GroundedCertificate, GroundedWorkStats) {
    let mut certificate = old.clone();
    let mut witness_index = GroundedWitnessIndex::compile(program, old);
    let stats = local_recompute_after_deletion_sparse_indexed(
        program,
        index,
        &mut certificate,
        &mut witness_index,
        direct.iter().copied(),
        &mut GroundedRecomputeScratch::default(),
    );
    (certificate, stats)
}

#[cfg(test)]
mod initial_rule_readiness_tests {
    use super::*;

    #[test]
    fn scratch_generation_rollover_clears_all_stamps() {
        let mut scratch = GroundedRecomputeScratch::default();
        scratch.generation = u32::MAX;
        scratch.seen_epoch = vec![u32::MAX];
        scratch.fired_epoch = vec![u32::MAX];
        scratch.dependent_epoch = vec![u32::MAX];
        scratch.begin(3, 4);
        assert_eq!(scratch.generation, 1);
        assert_eq!(scratch.seen_epoch, [0, 0, 0]);
        assert_eq!(scratch.fired_epoch, [0, 0, 0]);
        assert_eq!(scratch.dependent_epoch, [0, 0, 0, 0]);
    }

    #[test]
    fn clone_does_not_retain_transient_memory() {
        let atom = GroundedAtomId::new;
        let program = GroundedProgram::new(
            16,
            [atom(0)],
            (1..16)
                .map(|i| GroundedRule::new([atom(i - 1)], atom(i)))
                .collect(),
        )
        .unwrap();
        let mut original = GroundedMaintenance::new(program).unwrap();
        original
            .apply_update(&GroundedUpdate {
                disable_rules: vec![GroundedRuleId::new(0)],
                ..Default::default()
            })
            .unwrap();
        assert!(!original.scratch.seen_epoch.is_empty());
        let copy = original.clone();
        assert!(copy.scratch.seen_epoch.is_empty());
        assert_eq!(original.certificate, copy.certificate);
        assert_eq!(original.program, copy.program);
        assert_eq!(check(copy.program(), copy.certificate()), Ok(()));
    }

    #[test]
    fn local_sparse_universe_preserves_exact_certificate_and_retained_memory() {
        let atom = GroundedAtomId::new;
        let n = 16384;
        let mut rules: Vec<_> = (0..n)
            .map(|i| GroundedRule::new([atom(i)], atom(i)))
            .collect();
        for i in 1..8 {
            rules.push(GroundedRule::new([atom(i - 1)], atom(i)));
        }
        let program = GroundedProgram::new(n, [atom(0)], rules).unwrap();
        let mut maintenance = GroundedMaintenance::new(program).unwrap();
        for step in 0..10 {
            let update = if step % 2 == 0 {
                GroundedUpdate {
                    remove_seeds: vec![atom(0)],
                    ..Default::default()
                }
            } else {
                GroundedUpdate {
                    add_seeds: vec![atom(0)],
                    ..Default::default()
                }
            };
            maintenance.apply_update(&update).unwrap();
            let (full, _) = super::super::solve(maintenance.program());
            assert_eq!(maintenance.certificate().live, full.live);
            assert_eq!(
                check(maintenance.program(), maintenance.certificate()),
                Ok(())
            );
        }
        assert!(maintenance.scratch.seen_epoch.is_empty());
        assert!(maintenance.scratch.local.affected.len() <= 8);
        assert!(maintenance.scratch.local.candidate_rules.len() <= 15);
        let snapshot = maintenance.clone();
        assert!(snapshot.scratch.local.affected.is_empty());
        assert_eq!(snapshot.certificate(), maintenance.certificate());
    }

    #[test]
    fn stage14_invalid_update_is_atomic_with_local_slots() {
        let atom = GroundedAtomId::new;
        let n = 16384;
        let rules = (0..n)
            .map(|i| GroundedRule::new([atom(i)], atom(i)))
            .collect();
        let program = GroundedProgram::new(n, [atom(0)], rules).unwrap();
        let mut maintenance = GroundedMaintenance::new(program).unwrap();
        let before = maintenance.clone();
        let update = GroundedUpdate {
            add_seeds: vec![atom(n)],
            ..Default::default()
        };
        assert!(maintenance.apply_update(&update).is_err());
        assert_eq!(maintenance.program(), before.program());
        assert_eq!(maintenance.certificate(), before.certificate());
        assert_eq!(check(maintenance.program(), maintenance.certificate()), Ok(()));
    }

    #[test]
    fn stage14_local_slot_space_is_cleared_and_sorted() {
        let atom = GroundedAtomId::new;
        let mut scratch = LocalRecomputeScratch::default();
        scratch.begin(&[atom(5), atom(28), atom(999_999)]);
        assert_eq!(scratch.affected, [atom(5), atom(28), atom(999_999)]);
        scratch.candidate_rules.push(GroundedRuleId::new(75_000));
        scratch.remaining.push(9);
        scratch.fired.push(true);
        scratch.sorted_slots.push(0);
        scratch.edges.push(0);
        scratch.write_offsets.push(1);
        scratch.offsets[1] = 2;
        scratch.queue.push_back(atom(5));
        let old_capacity = scratch.candidate_rules.capacity();
        scratch.begin(&[atom(100)]);
        assert_eq!(scratch.affected, [atom(100)]);
        assert_eq!(scratch.offsets, [0, 0]);
        assert!(scratch.candidate_rules.is_empty());
        assert!(scratch.remaining.is_empty());
        assert!(scratch.fired.is_empty());
        assert!(scratch.sorted_slots.is_empty());
        assert!(scratch.edges.is_empty());
        assert!(scratch.write_offsets.is_empty());
        assert!(scratch.queue.is_empty());
        assert_eq!(scratch.candidate_rules.capacity(), old_capacity);
    }

    #[test]
    fn stage15_witness_cone_reuses_sorted_bfs_storage_without_stale_ids() {
        let atom = GroundedAtomId::new;
        let rules = vec![
            GroundedRule::new([atom(0)], atom(1)),
            GroundedRule::new([atom(0)], atom(2)),
            GroundedRule::new([atom(1)], atom(3)),
            GroundedRule::new([atom(2)], atom(3)),
            GroundedRule::new([atom(3)], atom(4)),
            GroundedRule::new([atom(6)], atom(7)),
        ];
        let program = GroundedProgram::new(8, [atom(0), atom(6)], rules).unwrap();
        let maintained = GroundedMaintenance::new(program).unwrap();
        let mut scratch = GroundedRecomputeScratch::default();
        let mut stats = GroundedWorkStats::default();
        let first = vec![atom(0)];
        collect_sparse_witness_cone(
            &maintained.certificate,
            &maintained.witness_index,
            first.iter().copied(),
            &mut stats,
            &mut scratch.cone_affected,
            &mut scratch.cone_seen,
        );
        assert_eq!(scratch.cone_affected, [atom(0), atom(1), atom(2), atom(3), atom(4)]);
        let capacity = scratch.cone_affected.capacity();
        let second = vec![atom(6)];
        collect_sparse_witness_cone(
            &maintained.certificate,
            &maintained.witness_index,
            second.iter().copied(),
            &mut stats,
            &mut scratch.cone_affected,
            &mut scratch.cone_seen,
        );
        assert_eq!(scratch.cone_affected, [atom(6), atom(7)]);
        assert!(scratch.cone_affected.capacity() >= capacity);
        let none = vec![atom(5)];
        collect_sparse_witness_cone(
            &maintained.certificate,
            &maintained.witness_index,
            none.iter().copied(),
            &mut stats,
            &mut scratch.cone_affected,
            &mut scratch.cone_seen,
        );
        assert!(scratch.cone_affected.is_empty());
    }

    #[test]
    fn stage16_direct_sources_reuse_storage_and_deduplicate() {
        let atom = GroundedAtomId::new;
        let rule = GroundedRuleId::new;
        let program = GroundedProgram::new(
            3,
            [atom(0)],
            vec![GroundedRule::new([atom(0)], atom(1))],
        ).unwrap();
        let mut maintenance = GroundedMaintenance::new(program).unwrap();
        let update = GroundedUpdate {
            remove_seeds: vec![atom(0), atom(0)],
            disable_rules: vec![rule(0), rule(0)],
            ..Default::default()
        };
        maintenance.apply_update(&update).unwrap();
        assert_eq!(maintenance.scratch.direct, [atom(0), atom(1)]);
        let capacity = maintenance.scratch.direct.capacity();
        maintenance.apply_update(&update).unwrap();
        assert!(maintenance.scratch.direct.is_empty());
        assert_eq!(maintenance.scratch.direct.capacity(), capacity);
        assert_eq!(check(maintenance.program(), maintenance.certificate()), Ok(()));
    }

    #[test]
    fn stage16_cone_retention_releases_single_peak_after_four_small_cones() {
        let atom = GroundedAtomId::new;
        let mut scratch = GroundedRecomputeScratch::default();
        for i in 0..8192 {
            scratch.cone_seen.insert(atom(i));
            scratch.cone_affected.push(atom(i));
        }
        let peak_capacity = scratch.cone_seen.capacity();
        assert!(peak_capacity > 4096);
        scratch.trim_oversized_cone_cache();
        assert_eq!(scratch.tiny_cones_after_peak, 0);
        for turn in 0..4 {
            scratch.cone_seen.clear();
            scratch.cone_seen.insert(atom(1));
            scratch.cone_affected.clear();
            scratch.cone_affected.push(atom(1));
            scratch.trim_oversized_cone_cache();
            if turn < 3 {
                assert_eq!(scratch.cone_seen.capacity(), peak_capacity);
            }
        }
        assert_eq!(scratch.cone_seen.capacity(), 0);
        assert_eq!(scratch.cone_affected.capacity(), 0);
        assert_eq!(scratch.tiny_cones_after_peak, 0);
        scratch.cone_seen.insert(atom(23));
        assert!(scratch.cone_seen.contains(&atom(23)));
    }

    #[test]
    fn stage14_release_recompute_cache_preserves_certificate_and_future_updates() {
        let atom = GroundedAtomId::new;
        let n = 16384;
        let mut rules = (0..n).map(|i| GroundedRule::new([atom(i)], atom(i))).collect::<Vec<_>>();
        for i in 1..16 {
            rules.push(GroundedRule::new([atom(i - 1)], atom(i)));
        }
        let program = GroundedProgram::new(n, [atom(0)], rules).unwrap();
        let mut maintained = GroundedMaintenance::new(program).unwrap();
        maintained.apply_update(&GroundedUpdate {
            remove_seeds: vec![atom(0)], ..Default::default()
        }).unwrap();
        assert!(!maintained.scratch.local.affected.is_empty());
        let old = maintained.certificate().clone();
        maintained.release_recompute_cache();
        assert!(maintained.scratch.local.affected.capacity() == 0);
        assert!(maintained.scratch.seen_epoch.capacity() == 0);
        assert_eq!(&old, maintained.certificate());
        maintained.apply_update(&GroundedUpdate {
            add_seeds: vec![atom(0)], ..Default::default()
        }).unwrap();
        assert_eq!(check(maintained.program(), maintained.certificate()), Ok(()));
        let full = crate::solve(maintained.program()).0;
        assert_eq!(maintained.certificate.live, full.live);
    }

    #[test]
    fn stage14_local_slot_respects_normalized_rule_premises() {
        let atom = GroundedAtomId::new;
        let rule = GroundedRuleId::new;
        let n = 32768;
        let mut rules = (0..n)
            .map(|i| GroundedRule::new([atom(i)], atom(i)))
            .collect::<Vec<_>>();
        rules.push(GroundedRule::new([atom(0), atom(0)], atom(20000)));
        rules.push(GroundedRule::new([atom(20000)], atom(25000)));
        let program = GroundedProgram::new(n, [atom(0)], rules).unwrap();
        let mut maintenance = GroundedMaintenance::new(program).unwrap();
        for round in 0..8 {
            let update = if round % 2 == 0 {
                GroundedUpdate { remove_seeds: vec![atom(0)], ..Default::default() }
            } else {
                GroundedUpdate { add_seeds: vec![atom(0)], ..Default::default() }
            };
            maintenance.apply_update(&update).unwrap();
            let full = crate::solve(maintenance.program()).0;
            assert_eq!(maintenance.certificate.live, full.live);
            assert_eq!(check(maintenance.program(), maintenance.certificate()), Ok(()));
        }
        assert!(maintenance.scratch.seen_epoch.is_empty());
        let local = &maintenance.scratch.local;
        let rule_slot = local.candidate_rules.iter().position(|&id| id == rule(n)).unwrap();
        let atom_slot = local.affected.binary_search(&atom(0)).unwrap();
        let occurrences = local.edges[local.offsets[atom_slot]..local.offsets[atom_slot + 1]]
            .iter().filter(|&&slot| slot == rule_slot).count();
        assert_eq!(occurrences, 1);
    }

    #[test]
    fn stage17_prepared_commit_matches_direct_structural_patch() {
        let atom = GroundedAtomId::new;
        let base = GroundedProgram::new(5, [atom(0)], vec![GroundedRule::new([atom(0)], atom(1))])
            .unwrap();
        let mut direct = GroundedMaintenance::new(base.clone()).unwrap();
        let mut guarded = GroundedMaintenance::new(base).unwrap();
        let snapshot = guarded.clone();
        let patch = GroundedStructuralPatch {
            append_atoms: 2,
            append_rules: vec![
                GroundedRule::new([atom(1)], atom(5)),
                GroundedRule::new([atom(5)], atom(6)),
            ],
            add_seeds: vec![atom(3)],
            ..Default::default()
        };
        let expected = direct.apply_structural_patch(patch.clone()).unwrap();
        let pending = guarded.prepare_structural_patch(patch).unwrap();
        assert_eq!(pending.program(), direct.program());
        assert_eq!(pending.certificate(), direct.certificate());
        assert_eq!(pending.stats(), &expected.0);
        assert_eq!(pending.appended_rule_ids(), expected.1.as_slice());
        assert_eq!(snapshot.program().atom_count(), 5);
        assert_eq!(snapshot.program().rules().len(), 1);
        let actual = pending.commit();
        assert_eq!(actual, expected);
        assert_eq!(guarded.program(), direct.program());
        assert_eq!(guarded.certificate(), direct.certificate());
        assert_eq!(check(guarded.program(), guarded.certificate()), Ok(()));
        assert_eq!(check(snapshot.program(), snapshot.certificate()), Ok(()));
    }

    #[test]
    fn stage17_prepared_drop_and_invalid_patch_leave_all_state_unchanged() {
        let atom = GroundedAtomId::new;
        let mut maintained = GroundedMaintenance::new(
            GroundedProgram::new(5, [atom(0)], vec![GroundedRule::new([atom(0)], atom(1))])
                .unwrap(),
        )
        .unwrap();
        let original = maintained.clone();
        let patch = GroundedStructuralPatch {
            append_atoms: 1,
            append_rules: vec![GroundedRule::new([atom(1)], atom(5))],
            ..Default::default()
        };
        let pending = maintained.prepare_structural_patch(patch).unwrap();
        assert!(pending.certificate().is_live(atom(5)));
        drop(pending);
        assert_eq!(maintained.program(), original.program());
        assert_eq!(maintained.certificate(), original.certificate());
        assert_eq!(maintained.index, original.index);
        assert_eq!(maintained.witness_index, original.witness_index);
        assert!(
            maintained
                .prepare_structural_patch(GroundedStructuralPatch {
                    add_seeds: vec![atom(999)],
                    ..Default::default()
                })
                .is_err()
        );
        assert_eq!(maintained.program(), original.program());
        assert_eq!(maintained.certificate(), original.certificate());
        assert_eq!(maintained.index, original.index);
        assert_eq!(maintained.witness_index, original.witness_index);
    }

    #[test]
    fn stage17_injected_preparation_panics_never_publish_partial_state() {
        use std::panic::{AssertUnwindSafe, catch_unwind};
        let atom = GroundedAtomId::new;
        let original = GroundedMaintenance::new(
            GroundedProgram::new(4, [atom(0)], vec![GroundedRule::new([atom(0)], atom(1))])
                .unwrap(),
        )
        .unwrap();
        for fail_at in [
            GroundedPreparationCheckpoint::AfterSnapshot,
            GroundedPreparationCheckpoint::AfterPatch,
            GroundedPreparationCheckpoint::AfterCertificateCheck,
        ] {
            let mut target = original.clone();
            let patch = GroundedStructuralPatch {
                append_atoms: 1,
                append_rules: vec![GroundedRule::new([atom(1)], atom(4))],
                ..Default::default()
            };
            let result = catch_unwind(AssertUnwindSafe(|| {
                let pending = target.prepare_structural_patch_with_checkpoint(patch, |phase| {
                    assert_ne!(phase, fail_at, "injected failure: {phase:?}");
                });
                drop(pending);
            }));
            assert!(result.is_err(), "checkpoint {fail_at:?}");
            assert_eq!(target.program(), original.program());
            assert_eq!(target.certificate(), original.certificate());
            assert_eq!(target.index, original.index);
            assert_eq!(target.witness_index, original.witness_index);
            assert_eq!(check(target.program(), target.certificate()), Ok(()));
        }
    }

    #[test]
    fn deletion_must_not_double_count_newly_derived_premises() {
        let atom = GroundedAtomId::new;
        let rule = GroundedRuleId::new;
        let program = GroundedProgram::new(
            5,
            [atom(0)],
            vec![
                GroundedRule::new([atom(0)], atom(1)),
                GroundedRule::new([atom(0)], atom(1)),
                GroundedRule::new([atom(1)], atom(3)),
                GroundedRule::new([atom(1), atom(4)], atom(3)),
            ],
        )
        .unwrap();
        let maintained = GroundedMaintenance::new(program);
        assert!(maintained.is_ok());
        let mut maintained = maintained.unwrap();
        assert!(maintained.certificate().is_live(atom(3)));
        let update = GroundedUpdate {
            disable_rules: vec![rule(0), rule(2)],
            ..GroundedUpdate::default()
        };
        maintained.apply_update(&update).unwrap();
        assert!(maintained.certificate().is_live(atom(1)));
        assert!(!maintained.certificate().is_live(atom(3)));
        assert_eq!(
            check(maintained.program(), maintained.certificate()),
            Ok(())
        );
        let (full, _) = super::super::solve(maintained.program());
        assert_eq!(full.live, maintained.certificate().live);
    }
}

#[cfg(test)]
mod stage17_allocation_trace {
    use super::*;
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::cell::Cell;

    struct CountingAllocator;
    thread_local! {
        static COUNTING: Cell<bool> = const { Cell::new(false) };
        static ALLOCATION_CALLS: Cell<usize> = const { Cell::new(0) };
        static REQUESTED_BYTES: Cell<usize> = const { Cell::new(0) };
    }
    #[global_allocator]
    static ALLOCATOR: CountingAllocator = CountingAllocator;

    unsafe impl GlobalAlloc for CountingAllocator {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            if COUNTING.try_with(Cell::get).unwrap_or(false) {
                ALLOCATION_CALLS.with(|value| value.set(value.get() + 1));
                REQUESTED_BYTES.with(|value| value.set(value.get() + layout.size()));
            }
            unsafe { System.alloc(layout) }
        }
        unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
            unsafe { System.dealloc(ptr, layout) }
        }
        unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
            if COUNTING.try_with(Cell::get).unwrap_or(false) {
                ALLOCATION_CALLS.with(|value| value.set(value.get() + 1));
                REQUESTED_BYTES.with(|value| value.set(value.get() + new_size));
            }
            unsafe { System.realloc(ptr, layout, new_size) }
        }
    }

    fn begin() {
        ALLOCATION_CALLS.with(|value| value.set(0));
        REQUESTED_BYTES.with(|value| value.set(0));
        COUNTING.with(|value| value.set(true));
    }
    fn snapshot() -> (usize, usize) {
        (
            ALLOCATION_CALLS.with(Cell::get),
            REQUESTED_BYTES.with(Cell::get),
        )
    }
    fn stop() {
        COUNTING.with(|value| value.set(false));
    }

    fn make_chain(n: usize) -> GroundedMaintenance {
        let atom = GroundedAtomId::new;
        let rules = (1..n).map(|index| GroundedRule::new([atom(index - 1)], atom(index))).collect();
        let program = GroundedProgram::new(n, [atom(0)], rules).unwrap();
        GroundedMaintenance::new(program).unwrap()
    }

    #[test]
    fn stage17_structural_preparation_allocation_phases() {
        for n in [128, 512, 2048] {
            let mut maintained = make_chain(n);
            let atom = GroundedAtomId::new;
            let patch = GroundedStructuralPatch {
                append_atoms: 2,
                append_rules: vec![
                    GroundedRule::new([atom(n - 1)], atom(n)),
                    GroundedRule::new([atom(n)], atom(n + 1)),
                ],
                ..Default::default()
            };
            let mut checkpoints = Vec::with_capacity(3);
            begin();
            let staged = maintained.prepare_structural_patch_with_checkpoint(patch, |point| {
                checkpoints.push((point, snapshot()));
            }).unwrap();
            stop();
            assert_eq!(check(staged.program(), staged.certificate()), Ok(()));
            assert_eq!(checkpoints.len(), 3);
            let mut prev = (0, 0);
            for (phase, current) in &checkpoints {
                println!(
                    "STAGE17_PREP_PHASE,n={n},phase={phase:?},alloc_calls={},requested_bytes={}",
                    current.0 - prev.0,
                    current.1 - prev.1,
                );
                prev = *current;
            }
            let (stats, appended) = staged.commit();
            assert_eq!(appended.len(), 2);
            assert!(stats.rule_fires > 0);
            assert_eq!(check(maintained.program(), maintained.certificate()), Ok(()));
        }
    }

    #[test]
    fn stage17_deletion_allocation_phase_trace_cow_and_unique() {
        for n in [128, 512, 2048] {
            for held in [false, true] {
                let mut maintained = make_chain(n);
                let snapshot_guard = held.then(|| maintained.clone());
                let update = GroundedUpdate {
                    remove_seeds: vec![GroundedAtomId::new(0)],
                    ..Default::default()
                };
                let mut direct = std::mem::take(&mut maintained.scratch.direct);
                begin();
                invalidate_update_sources(
                    &mut maintained.program,
                    &maintained.certificate,
                    &update,
                    &mut direct,
                );
                let source = snapshot();
                let mut stats = local_recompute_after_deletion_sparse_indexed(
                    &maintained.program,
                    &maintained.index,
                    &mut maintained.certificate,
                    &mut maintained.witness_index,
                    direct.iter().copied(),
                    &mut maintained.scratch,
                );
                let local = snapshot();
                incremental_insertions_with_witness_index(
                    &maintained.program,
                    &maintained.index,
                    &mut maintained.certificate,
                    &mut maintained.witness_index,
                    &update,
                    &mut stats,
                );
                let propagate = snapshot();
                stop();
                maintained.scratch.direct = direct;
                assert_eq!(check(maintained.program(), maintained.certificate()), Ok(()));
                if let Some(original) = snapshot_guard {
                    assert_eq!(check(original.program(), original.certificate()), Ok(()));
                }
                println!(
                    "STAGE17_UPDATE_PHASE,n={n},snapshot_held={held},phase=source_invalidation,alloc_calls={},requested_bytes={}",
                    source.0,source.1,
                );
                println!(
                    "STAGE17_UPDATE_PHASE,n={n},snapshot_held={held},phase=cone_and_cow_recompute,alloc_calls={},requested_bytes={}",
                    local.0 - source.0,local.1 - source.1,
                );
                println!(
                    "STAGE17_UPDATE_PHASE,n={n},snapshot_held={held},phase=forward_insertions,alloc_calls={},requested_bytes={}",
                    propagate.0 - local.0,propagate.1 - local.1,
                );
            }
        }
    }
}
