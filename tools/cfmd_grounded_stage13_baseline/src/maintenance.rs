use super::{
    BTreeMap, BTreeSet, GroundedAtomId, GroundedCertificate, GroundedClosureError, GroundedProgram,
    GroundedRule, GroundedRuleId, GroundedWitness, GroundedWorkStats, VecDeque, check,
    solve_indexed,
};
use crate::index::{GroundedIncidenceIndex, GroundedWitnessIndex};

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
    let direct = invalidate_update_sources(program, certificate, update);
    let mut stats = if direct.is_empty() {
        GroundedWorkStats::default()
    } else {
        local_recompute_after_deletion_sparse_indexed(
            program,
            index,
            certificate,
            witness_index,
            &direct,
            scratch,
        )
    };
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
) -> BTreeSet<GroundedAtomId> {
    let mut direct = BTreeSet::new();
    for &seed in &update.remove_seeds {
        if certificate.is_live(seed) && certificate.witness(seed) == Some(GroundedWitness::Seed) {
            direct.insert(seed);
        }
        program.seeds.remove(seed);
    }
    for &rule_id in &update.disable_rules {
        let rule = &program.rules[rule_id.index()];
        if rule.enabled
            && certificate.is_live(rule.head)
            && certificate.witness(rule.head) == Some(GroundedWitness::Rule(rule_id))
        {
            direct.insert(rule.head);
        }
        program.rules[rule_id.index()].enabled = false;
    }
    direct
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
            &direct,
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
    paged: PagedRecomputeScratch,
}

const SCRATCH_PAGE_SIZE: usize = 32;

#[derive(Clone, Copy, Default, Debug)]
struct RuleScratchCell {
    seen_epoch: u32,
    fired_epoch: u32,
    remaining: usize,
}

#[derive(Default, Debug)]
struct AtomScratchCell {
    dependent_epoch: u32,
    local_dependents: Vec<GroundedRuleId>,
}

#[derive(Debug)]
struct RuleScratchPage {
    last_used_epoch: u32,
    cells: [RuleScratchCell; SCRATCH_PAGE_SIZE],
}

impl Default for RuleScratchPage {
    fn default() -> Self {
        Self {
            last_used_epoch: 0,
            cells: [RuleScratchCell::default(); SCRATCH_PAGE_SIZE],
        }
    }
}

#[derive(Debug)]
struct AtomScratchPage {
    last_used_epoch: u32,
    cells: [AtomScratchCell; SCRATCH_PAGE_SIZE],
}

impl Default for AtomScratchPage {
    fn default() -> Self {
        Self {
            last_used_epoch: 0,
            cells: std::array::from_fn(|_| AtomScratchCell::default()),
        }
    }
}

#[derive(Debug)]
struct SortedPageSlots<T> {
    pages: Vec<(usize, Box<T>)>,
}

impl<T> Default for SortedPageSlots<T> {
    fn default() -> Self {
        Self { pages: Vec::new() }
    }
}

impl<T: Default> SortedPageSlots<T> {
    fn get_or_insert(&mut self, page_id: usize) -> &mut T {
        let slot = match self.pages.binary_search_by_key(&page_id, |(id, _)| *id) {
            Ok(slot) => slot,
            Err(slot) => {
                self.pages.insert(slot, (page_id, Box::new(T::default())));
                slot
            }
        };
        &mut self.pages[slot].1
    }
}

impl<T> SortedPageSlots<T> {
    fn get(&self, page_id: usize) -> Option<&T> {
        self.pages
            .binary_search_by_key(&page_id, |(id, _)| *id)
            .ok()
            .map(|slot| self.pages[slot].1.as_ref())
    }

    fn get_mut(&mut self, page_id: usize) -> Option<&mut T> {
        self.pages
            .binary_search_by_key(&page_id, |(id, _)| *id)
            .ok()
            .map(|slot| self.pages[slot].1.as_mut())
    }

    fn retain(&mut self, mut predicate: impl FnMut(usize, &T) -> bool) {
        self.pages.retain(|(id, page)| predicate(*id, page));
    }

    fn clear(&mut self) {
        self.pages.clear();
    }

    fn len(&self) -> usize {
        self.pages.len()
    }

    #[cfg(test)]
    fn is_empty(&self) -> bool {
        self.pages.is_empty()
    }

    #[cfg(test)]
    fn contains_key(&self, key: &usize) -> bool {
        self.pages.binary_search_by_key(key, |(id, _)| *id).is_ok()
    }
}

#[derive(Default, Debug)]
struct PagedRecomputeScratch {
    generation: u32,
    rules: SortedPageSlots<RuleScratchPage>,
    atoms: SortedPageSlots<AtomScratchPage>,
    candidate_rules: Vec<GroundedRuleId>,
    queue: VecDeque<GroundedAtomId>,
}

impl PagedRecomputeScratch {
    fn begin(&mut self) {
        if self.generation == u32::MAX {
            self.rules.clear();
            self.atoms.clear();
            self.generation = 0;
        }
        self.generation += 1;
        self.candidate_rules.clear();
        self.queue.clear();
    }

    fn rule_mut(&mut self, id: GroundedRuleId) -> &mut RuleScratchCell {
        let i = id.index();
        let page = self.rules.get_or_insert(i / SCRATCH_PAGE_SIZE);
        page.last_used_epoch = self.generation;
        &mut page.cells[i % SCRATCH_PAGE_SIZE]
    }

    fn atom_mut(&mut self, id: GroundedAtomId) -> &mut AtomScratchCell {
        let i = id.index();
        let page = self.atoms.get_or_insert(i / SCRATCH_PAGE_SIZE);
        page.last_used_epoch = self.generation;
        &mut page.cells[i % SCRATCH_PAGE_SIZE]
    }

    fn prune(&mut self) {
        let generation = self.generation;
        if self.rules.len() > 64 {
            self.rules.retain(|_, page| page.last_used_epoch == generation);
        }
        if self.atoms.len() > 64 {
            self.atoms.retain(|_, page| page.last_used_epoch == generation);
        }
    }
}

impl GroundedRecomputeScratch {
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
    direct: &BTreeSet<GroundedAtomId>,
    scratch: &mut GroundedRecomputeScratch,
) -> GroundedWorkStats {
    let mut stats = GroundedWorkStats::default();
    let affected = collect_sparse_witness_cone(certificate, witness_index, direct, &mut stats);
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
        if affected.contains(&seed) {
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
        recompute_paged_after_invalidation(
            program,
            index,
            certificate,
            witness_index,
            &affected,
            &mut scratch.paged,
            &mut stats,
        );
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
                if affected.contains(&premise) {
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
    stats
}

fn recompute_paged_after_invalidation(
    program: &GroundedProgram,
    index: &GroundedIncidenceIndex,
    certificate: &mut GroundedCertificate,
    witness_index: &mut GroundedWitnessIndex,
    affected: &BTreeSet<GroundedAtomId>,
    scratch: &mut PagedRecomputeScratch,
    stats: &mut GroundedWorkStats,
) {
    scratch.begin();
    let generation = scratch.generation;
    for &head in affected {
        for &rule_id in &index.by_head[head.index()] {
            let rule = &program.rules[rule_id.index()];
            if !rule.enabled {
                continue;
            }
            if scratch.rule_mut(rule_id).seen_epoch == generation {
                continue;
            }
            let remaining = rule
                .body
                .iter()
                .filter(|atom| !certificate.is_live(**atom))
                .count();
            let record = scratch.rule_mut(rule_id);
            record.seen_epoch = generation;
            record.remaining = remaining;
            scratch.candidate_rules.push(rule_id);
            for &premise in &rule.body {
                if affected.contains(&premise) {
                    let record = scratch.atom_mut(premise);
                    if record.dependent_epoch != generation {
                        record.dependent_epoch = generation;
                        record.local_dependents.clear();
                    }
                    record.local_dependents.push(rule_id);
                }
            }
        }
    }

    scratch.candidate_rules.sort_unstable();
    for i in 0..scratch.candidate_rules.len() {
        let rule_id = scratch.candidate_rules[i];
        let record = scratch.rule_mut(rule_id);
        if record.remaining == 0 {
            record.fired_epoch = generation;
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
        let id = atom.index();
        let Some(page) = scratch.atoms.get(id / SCRATCH_PAGE_SIZE) else {
            continue;
        };
        let atom_record = &page.cells[id % SCRATCH_PAGE_SIZE];
        if atom_record.dependent_epoch != generation {
            continue;
        }
        for &rule_id in &atom_record.local_dependents {
            let slot = rule_id.index();
            let Some(page) = scratch.rules.get_mut(slot / SCRATCH_PAGE_SIZE) else {
                unreachable!("dependent rule must have a scratch cell");
            };
            let record = &mut page.cells[slot % SCRATCH_PAGE_SIZE];
            if record.fired_epoch == generation || record.remaining == 0 {
                continue;
            }
            stats.incidence_updates = stats.incidence_updates.saturating_add(1);
            record.remaining -= 1;
            if record.remaining == 0 {
                record.fired_epoch = generation;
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
    scratch.prune();
}

fn collect_sparse_witness_cone(
    certificate: &GroundedCertificate,
    witness_index: &GroundedWitnessIndex,
    direct: &BTreeSet<GroundedAtomId>,
    stats: &mut GroundedWorkStats,
) -> BTreeSet<GroundedAtomId> {
    let mut affected = BTreeSet::new();
    let mut queue = VecDeque::new();
    for &atom in direct {
        if certificate.is_live(atom) && affected.insert(atom) {
            queue.push_back(atom);
        }
    }
    while let Some(atom) = queue.pop_front() {
        for &child in witness_index.children[atom.index()].iter() {
            stats.dependency_walks = stats.dependency_walks.saturating_add(1);
            if certificate.is_live(child) && affected.insert(child) {
                queue.push_back(child);
            }
        }
    }
    affected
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
        direct,
        &mut GroundedRecomputeScratch::default(),
    );
    (certificate, stats)
}

#[cfg(test)]
mod initial_rule_readiness_tests {
    use super::*;

    #[test]
    fn sorted_page_slots_preserve_values_when_inserted_out_of_order() {
        let mut slots = SortedPageSlots::<RuleScratchPage>::default();
        for id in [99, 0, 65, 1, 2048, 5, 99, 63, 31] {
            slots.get_or_insert(id).last_used_epoch = id as u32 + 1;
        }
        assert_eq!(slots.len(), 8);
        for id in [0, 1, 5, 31, 63, 65, 99, 2048] {
            assert_eq!(slots.get(id).unwrap().last_used_epoch, id as u32 + 1);
        }
        assert_eq!(slots.pages.iter().map(|(id, _)| *id).collect::<Vec<_>>(), [0, 1, 5, 31, 63, 65, 99, 2048]);
        let original_ptr = slots.get(99).unwrap() as *const _;
        slots.get_or_insert(7).last_used_epoch = 8;
        assert_eq!(original_ptr, slots.get(99).unwrap() as *const _);
        slots.retain(|id, _| id % 2 == 1);
        assert!(slots.get(99).is_some());
        assert!(slots.get(0).is_none());
        assert!(slots.get(2048).is_none());
        slots.clear();
        assert!(slots.is_empty());
    }

    #[test]
    fn sorted_page_slots_epoch_pruning_uses_order_independent_membership() {
        let mut scratch = PagedRecomputeScratch::default();
        scratch.begin();
        for page in (0..90).rev() {
            scratch.rule_mut(GroundedRuleId::new(page * SCRATCH_PAGE_SIZE)).remaining = page;
            scratch.atom_mut(GroundedAtomId::new(page * SCRATCH_PAGE_SIZE)).dependent_epoch = scratch.generation;
        }
        scratch.begin();
        for page in [1, 22, 56, 89] {
            assert_eq!(scratch.rule_mut(GroundedRuleId::new(page * SCRATCH_PAGE_SIZE)).remaining, page);
            scratch.atom_mut(GroundedAtomId::new(page * SCRATCH_PAGE_SIZE));
        }
        scratch.prune();
        assert_eq!(scratch.rules.len(), 4);
        assert_eq!(scratch.atoms.len(), 4);
        for page in [1, 22, 56, 89] {
            assert!(scratch.rules.contains_key(&page));
            assert!(scratch.atoms.contains_key(&page));
        }
        scratch.begin();
        assert_eq!(scratch.rule_mut(GroundedRuleId::new(0)).remaining, 0);
    }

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
    fn paged_sparse_universe_preserves_exact_certificate_and_retained_memory() {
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
        assert!(maintenance.scratch.paged.rules.len() <= 2);
        assert!(maintenance.scratch.paged.atoms.len() <= 2);
        let snapshot = maintenance.clone();
        assert!(snapshot.scratch.paged.rules.is_empty());
        assert_eq!(snapshot.certificate(), maintenance.certificate());
    }

    #[test]
    fn paged_generation_wrap_clears_stale_pages() {
        let mut scratch = PagedRecomputeScratch::default();
        scratch.generation = u32::MAX - 1;
        scratch.begin();
        let id = GroundedRuleId::new(512);
        scratch.rule_mut(id).seen_epoch = u32::MAX;
        scratch.begin();
        assert_eq!(scratch.generation, 1);
        assert!(scratch.rules.is_empty());
    }

    #[test]
    fn stage12_page_epoch_prunes_stale_pages_and_reuses_live_pages() {
        let mut scratch = PagedRecomputeScratch::default();
        scratch.begin();
        for page in 0..90 {
            let rule = GroundedRuleId::new(page * SCRATCH_PAGE_SIZE);
            let atom = GroundedAtomId::new(page * SCRATCH_PAGE_SIZE);
            scratch.rule_mut(rule).seen_epoch = scratch.generation;
            scratch.atom_mut(atom).dependent_epoch = scratch.generation;
        }
        scratch.prune();
        assert_eq!(scratch.rules.len(), 90);
        assert_eq!(scratch.atoms.len(), 90);
        scratch.begin();
        let generation = scratch.generation;
        for page in [3usize, 17, 89] {
            let rule = GroundedRuleId::new(page * SCRATCH_PAGE_SIZE);
            let atom = GroundedAtomId::new(page * SCRATCH_PAGE_SIZE);
            assert_ne!(scratch.rule_mut(rule).seen_epoch, generation);
            assert_ne!(scratch.atom_mut(atom).dependent_epoch, generation);
        }
        scratch.prune();
        assert_eq!(scratch.rules.len(), 3);
        assert_eq!(scratch.atoms.len(), 3);
        for page in [3usize, 17, 89] {
            assert!(scratch.rules.contains_key(&page));
            assert!(scratch.atoms.contains_key(&page));
        }
    }

    #[test]
    fn stage12_reclaimed_page_is_zeroed_on_reallocation() {
        let mut scratch = PagedRecomputeScratch::default();
        scratch.begin();
        for page in 0..65 {
            let rule = GroundedRuleId::new(page * SCRATCH_PAGE_SIZE);
            scratch.rule_mut(rule).remaining = usize::MAX;
        }
        scratch.begin();
        scratch.rule_mut(GroundedRuleId::new(0)).remaining = 7;
        scratch.prune();
        assert_eq!(scratch.rules.len(), 1);
        let recovered = scratch.rule_mut(GroundedRuleId::new(64 * SCRATCH_PAGE_SIZE));
        assert_eq!(recovered.remaining, 0);
        assert_eq!(recovered.seen_epoch, 0);
    }

    #[test]
    fn stage12_invalid_update_is_atomic_with_paged_cache() {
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
