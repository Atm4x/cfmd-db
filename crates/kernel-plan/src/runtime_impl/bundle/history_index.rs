fn publish_history_actions1064(
    writes: &mut RuntimeHistoryWrites1703,
    exact_effects: &mut PersistentOrdMap<RevisionId, u128>,
    target_revision: RevisionId,
    effect_id: u128,
    actions: RuntimeHistoryActions1067,
) -> Result<(), PhysicalExecutionError> {
    let _phase = cfmd_allocator::AllocationPhase::start("history1060_timeline");
    if let Some(existing) = exact_effects.get(&target_revision) {
        if *existing != effect_id {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
    } else {
        exact_effects.insert(target_revision, effect_id);
    }
    type Staged1703<K>=Vec<(K,RewriteActionLaw),cfmd_allocator::HistoryScratchAllocation>;
    let mut relations=BTreeMap::<SemanticId,Staged1703<HistoryCanonicalKey1064>>::new();
    let mut fixed=BTreeMap::<HistoryFixedScope1703,Staged1703<u128>>::new();
    let mut edges=Vec::new_in(cfmd_allocator::HistoryScratchAllocation);
    for (coordinate,action) in actions{
        match HistoryLane1703::from(&coordinate){
            HistoryLane1703::Relation(r,k)=>relations.entry(r).or_insert_with(||Vec::new_in(cfmd_allocator::HistoryScratchAllocation)).push((k.clone(),action)),
            HistoryLane1703::Fixed(s,k)=>fixed.entry(s).or_insert_with(||Vec::new_in(cfmd_allocator::HistoryScratchAllocation)).push((k,action)),
            HistoryLane1703::DynamicEdge(p,c)=>edges.push(((p,c),action)),
        }
    }
    // Every local order is a subsequence of the original total order for
    // this fixed prefix. No digest collisions, duplicate merging, semantically
    // weaker authority, local re-sorting, or per-row scope ownership.
    for (r,edits) in relations{
        if let Some(lane)=writes.relations.get_mut(&r){
            *lane=apply_write_lane1703(std::mem::take(lane),target_revision,edits);
        }else{
            writes.relations.insert(r,apply_write_lane1703(Default::default(),target_revision,edits));
        }
    }
    apply_fixed_history_rosters1707(&mut writes.fixed, target_revision, fixed);
    if !edges.is_empty(){writes.edges=apply_write_lane1703(std::mem::take(&mut writes.edges),target_revision,edges);}
    Ok(())
}

type FixedHistoryLane1707 = PersistentOrdMap<u128, RuntimeIndexedHistoryTimeline>;
type FixedHistoryEdits1707 = Vec<(u128, RewriteActionLaw), cfmd_allocator::HistoryScratchAllocation>;

/// A fixed scope is still a distinct semantic coordinate. Only its
/// immutable backing can alias: F(P,X) is the same exact sorted update
/// when both pinned predecessor P and the complete ordered edit list X
/// coincide. Different predecessor owners are never compared by content.
/// Compare length first so a sort comparison cannot scan a long common
/// prefix across dissimilar roster sizes; no digest or probabilistic proof.
fn apply_fixed_history_rosters1707(
    fixed: &mut PersistentOrdMap<HistoryFixedScope1703, FixedHistoryLane1707>,
    target: RevisionId,
    rosters: BTreeMap<HistoryFixedScope1703, FixedHistoryEdits1707>,
) {
    if rosters.is_empty() { return; }
    if rosters.len() == 1 {
        let (scope, edits) = rosters.into_iter().next().expect("single roster");
        let prior = fixed.get_mut(&scope).map(std::mem::take).unwrap_or_default();
        fixed.insert(scope, apply_write_lane1703(prior,target,edits));
        return;
    }
    let mut ranked = Vec::with_capacity_in(rosters.len(), cfmd_allocator::HistoryScratchAllocation);
    ranked.extend(rosters.into_iter().map(|(scope,edits)| {
        let root = fixed.get(&scope).map_or(0, FixedHistoryLane1707::rooted_group_key1707);
        (root,scope,edits)
    }));
    ranked.sort_unstable_by(|(a,_,xs),(b,_,ys)| {
        a.cmp(b).then_with(|| xs.len().cmp(&ys.len())).then_with(|| {
            xs.iter().map(|(key,action)| (key,PackedHistoryAction1064::new(action.clone())))
                .cmp(ys.iter().map(|(key,action)| (key,PackedHistoryAction1064::new(action.clone()))))
        })
    });
    let mut ranked = ranked.into_iter().peekable();
    while let Some((root,scope,edits)) = ranked.next() {
        let prior = fixed.get_mut(&scope).map(std::mem::take).unwrap_or_default();
        let mut siblings = Vec::new_in(cfmd_allocator::HistoryScratchAllocation);
        // All predecessor roots were live while grouped. After removing a
        // group, no comparison is made to an address from a discarded root
        // in another group: exact edit rosters order each root's cohorts.
        while ranked.peek().is_some_and(|(next,_,other)| *next==root && edits==*other) {
            let (_,sibling,_) = ranked.next().expect("peeked equal roster");
            if let Some(owner)=fixed.get_mut(&sibling) {
                debug_assert!(owner.shares_root_with(&prior));
                *owner=Default::default();
            } else {
                debug_assert!(prior.is_empty());
            }
            siblings.push(sibling);
        }
        let next=apply_write_lane1703(prior,target,edits);
        for sibling in siblings { fixed.insert(sibling,next.clone()); }
        fixed.insert(scope,next);
    }
}

fn apply_write_lane1703<K:Ord+Clone>(
    mut writes:PersistentOrdMap<K,RuntimeIndexedHistoryTimeline>,
    target_revision:RevisionId,
    actions:Vec<(K,RewriteActionLaw),cfmd_allocator::HistoryScratchAllocation>,
)->PersistentOrdMap<K,RuntimeIndexedHistoryTimeline>{
    debug_assert!(actions.windows(2).all(|p|p[0].0<p[1].0));
    if actions.len()>32{
        let _phase=cfmd_allocator::AllocationPhase::start("history1064_dense_upsert");
        let (patched,exact)=writes.into_upsert_sorted_by1706(&actions,|_,prior,action|match prior{
            None=>RuntimeIndexedHistoryTimeline::one(target_revision,action.clone()),
            Some(timeline)=>{let mut next=timeline.clone();next.insert(target_revision,action.clone());next}
        });
        assert!(exact,"strictly ordered unique history actions");
        return patched;
    }else{
        let _phase=cfmd_allocator::AllocationPhase::start("history1064_sparse_upsert");
        for (coordinate,action) in actions{
            if let Some(timeline)=writes.get_mut(&coordinate){timeline.insert(target_revision,action);}
            else{writes=writes.into_insert1085(coordinate,RuntimeIndexedHistoryTimeline::one(target_revision,action)).0;}
        }
    }
    writes
}

type CausalObservationTimeline = PersistentOrdMap<RevisionId, RuntimeIndexedCausalObservation>;
type CausalObservationIndex = PersistentOrdMap<RuntimeHistoryCoordinate, CausalObservationTimeline>;

fn index_causal_groups_batched(
    observations: &mut CausalObservationIndex,
    joint_groups: &mut PersistentOrdMap<(u128, u32), RuntimeJointCausalObservationGroup>,
    target_revision: RevisionId,
    effect_id: u128,
    groups: impl IntoIterator<Item = RuntimeJointCausalObservationGroup>,
) {
    let mut coordinate_groups = BTreeMap::<RuntimeHistoryCoordinate, Vec<u32>>::new();
    let mut new_groups = BTreeMap::<(u128, u32), RuntimeJointCausalObservationGroup>::new();
    for group in groups {
        let key = (effect_id, group.group_id);
        if let Some(existing) = joint_groups.get(&key).or_else(|| new_groups.get(&key)) {
            debug_assert_eq!(existing, &group);
        } else {
            new_groups.insert(key, group.clone());
        }
        for field in group.observed_fields.keys() {
            for coordinate in [
                RuntimeHistoryCoordinate::Field {
                    field: *field,
                    owner: group.owner,
                },
                RuntimeHistoryCoordinate::ObjectField {
                    relation: group.relation,
                    owner: group.owner,
                    field: *field,
                },
            ] {
                let ids = coordinate_groups.entry(coordinate).or_default();
                if !ids.contains(&group.group_id) {
                    ids.push(group.group_id);
                }
            }
        }
    }
    if new_groups.len() == 1 {
        for (key, group) in new_groups {
            joint_groups.insert(key, group);
        }
    } else if !new_groups.is_empty() {
        let changes = new_groups
            .into_iter()
            .map(|(key, group)| (key, Some(group)))
            .collect::<Vec<_>>();
        assert!(
            joint_groups.patch_sorted_unique_owned(&changes),
            "causal group IDs must be unique and sorted"
        );
    }
    if coordinate_groups.len() == 1 {
        for (coordinate, ids) in coordinate_groups {
            let mut timeline = observations.get(&coordinate).cloned().unwrap_or_default();
            let mut indexed = timeline.get(&target_revision).cloned().unwrap_or(
                RuntimeIndexedCausalObservation {
                    effect_id,
                    exact_value: None,
                    preservation_rule: None,
                    joint_group_ids: Vec::new(),
                },
            );
            debug_assert_eq!(indexed.effect_id, effect_id);
            for id in ids {
                if !indexed.joint_group_ids.contains(&id) {
                    indexed.joint_group_ids.push(id);
                }
            }
            timeline.insert(target_revision, indexed);
            observations.insert(coordinate, timeline);
        }
        return;
    }
    let changes = coordinate_groups.into_iter().collect::<Vec<_>>();
    let accepted = observations
        .try_patch_sorted_by(&changes, |_, source_timeline, ids| {
            let mut timeline = source_timeline.cloned().unwrap_or_default();
            let mut indexed = timeline.get(&target_revision).cloned().unwrap_or(
                RuntimeIndexedCausalObservation {
                    effect_id,
                    exact_value: None,
                    preservation_rule: None,
                    joint_group_ids: Vec::new(),
                },
            );
            debug_assert_eq!(indexed.effect_id, effect_id);
            for &id in ids {
                if !indexed.joint_group_ids.contains(&id) {
                    indexed.joint_group_ids.push(id);
                }
            }
            timeline.insert(target_revision, indexed);
            Ok::<_, std::convert::Infallible>(Some(timeline))
        })
        .expect("infallible causal observation successor");
    assert!(accepted, "causal observation coordinates must be unique and sorted");
}

fn exact_relation_deltas_between511(
    timelines: &PersistentOrdMap<SemanticId, PersistentOrdMap<RevisionId, RuntimeIndexedRelationTransition>>,
    source_revision: RevisionId,
    boundary_revision: RevisionId,
    relations: &BTreeSet<SemanticId>,
) -> Option<BTreeMap<RevisionId, BTreeMap<SemanticId, RelationDelta>>> {
    if boundary_revision < source_revision {
        return None;
    }
    let mut out = BTreeMap::<RevisionId, BTreeMap<SemanticId, RelationDelta>>::new();
    for relation in relations {
        let Some(timeline) = timelines.get(relation) else {
            continue;
        };
        let mut rank = timeline.rank_before(&source_revision);
        if timeline.get(&source_revision).is_some() {
            rank += 1;
        }
        while rank < timeline.len() {
            let revision = *timeline.key_at_rank(rank)?;
            if revision > boundary_revision {
                break;
            }
            let delta = timeline.get(&revision)?.materialize_checked(*relation, revision)?;
            out.entry(revision).or_default().insert(*relation, delta);
            rank += 1;
        }
    }
    Some(out)
}

/// Interns a complete source-issued continuation, not merely its query.
/// Multiple issuance cohorts may share a query/revision without sharing their
/// Forest topology; the resulting references must remain distinguishable.
fn intern_source_relational_capsule731(
    keys: &mut PersistentOrdMap<(RevisionId, Vec<u8>), Vec<u32>>,
    capsules: &mut PersistentOrdMap<u32, RelCausalCapsule>,
    capsule: &RelCausalCapsule,
) -> Result<u32, PhysicalExecutionError> {
    let identity = kernel_durability::canonical_rel_expr_identity(capsule.query())
        .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
    let key = (capsule.revision(), identity);
    let mut references = keys.get(&key).cloned().unwrap_or_default();
    for reference in &references {
        let issued = capsules.get(reference)
            .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
        if issued == capsule || issued.certifies_exact_unshared_continuation684(capsule) {
            return Ok(*reference);
        }
    }
    let next = u32::try_from(capsules.len())
        .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
    references.push(next);
    keys.insert(key, references);
    capsules.insert(next, capsule.clone());
    Ok(next)
}

/// Unpublished old epoch. It deliberately has no effect id or authority to
/// serve historical queries until bound to the admitted WAL receipt.
struct PendingSchemaEpoch1090 {
    retained: PersistentOrdMap<RevisionId, Arc<RuntimeRetainedSchemaEpoch>>,
    index: RuntimeRetainedEpochIndex,
    source_revision: RevisionId,
    target_revision: RevisionId,
    source_context: Arc<kernel_schema::SemanticContext>,
    source_nonrelation: kernel_model::ModelNonRelationState,
    program: kernel_transport::SchemaMigrationProgram,
}

/// The expected id comes from the immutable staged projection, but the
/// prepared owner is not itself publication authority.
struct PreparedSchemaEpoch1283 {
    retained:PersistentOrdMap<RevisionId,Arc<RuntimeRetainedSchemaEpoch>>,
    authority:Arc<()>,
    target_revision:RevisionId,
    expected_effect:u128,
}

impl PendingSchemaEpoch1090 {
    fn prebind1283(mut self,effect_id:u128)->PreparedSchemaEpoch1283{
        self.retained.insert(self.source_revision,Arc::new(RuntimeRetainedSchemaEpoch {
            effect_id,source_revision:self.source_revision,target_revision:self.target_revision,
            source_context:self.source_context,source_nonrelation:self.source_nonrelation,
            program:self.program,index:self.index,
        }));
        PreparedSchemaEpoch1283{retained:self.retained,authority:Arc::new(()),
            target_revision:self.target_revision,expected_effect:effect_id}
    }
    fn bind(self,target:&mut RuntimeHistoricalDerivedIndex,effect_id:u128){
        self.prebind1283(effect_id).publish(target,effect_id);
    }
}
impl PreparedSchemaEpoch1283 {
    fn publish(self,target:&mut RuntimeHistoricalDerivedIndex,effect_id:u128){
        assert_eq!(effect_id,self.expected_effect,"published receipt must match exact staged binding");
        debug_assert_eq!(target.lineage_floor,Some(self.target_revision));
        debug_assert!(target.retained_schema_epochs.is_empty());
        target.retained_schema_epochs=self.retained;
        target.floor_opaque_effect=Some(effect_id);
        target.retained_epoch_authority=self.authority;
    }
}


#[cfg(test)]
pub(crate) struct TestSupportFloorProbe1570{
    epoch:Option<RevisionId>,
    items:PersistentOrdMap<SemanticId,RuntimeSupportTimeline1568>,
}
#[cfg(test)]
impl TestSupportFloorProbe1570{
    pub(crate) fn epoch(&self)->Option<RevisionId>{self.epoch}
    pub(crate) fn shares_exact_floor(&self,other:&Self,relation:SemanticId)->bool{
        self.items.get(&relation).and_then(|t|t.floor.as_ref()).zip(other.items.get(&relation).and_then(|t|t.floor.as_ref()))
            .is_some_and(|(a,b)|Arc::ptr_eq(a,b))
    }
}
#[cfg(test)]
impl<R> RuntimeRevisionBundle<R>{
    pub(crate) fn test_epoch_reuses_exact_source_context1668(&self,revision:RevisionId,source:&kernel_schema::SemanticContext)->bool{
        self.historical.retained_schema_epochs.get(&revision)
            .is_some_and(|epoch|std::ptr::eq(epoch.source_context.as_ref(),source))
    }
    pub(crate) fn test_support_floor_probe1570(&self)->TestSupportFloorProbe1570{
        TestSupportFloorProbe1570{epoch:self.historical.lineage_floor,items:self.historical.relation_supports.clone()}
    }
}
impl RuntimeHistoricalDerivedIndex {
    fn relation_deltas_between511(
        &self,
        source_revision: RevisionId,
        boundary_revision: RevisionId,
        relations: &BTreeSet<SemanticId>,
    ) -> Option<BTreeMap<RevisionId, BTreeMap<SemanticId, RelationDelta>>> {
        if self.lineage_floor.is_none_or(|floor| source_revision < floor)
            || !self.contains_revision(source_revision)
        {
            return None;
        }
        exact_relation_deltas_between511(
            &self.relation_deltas, source_revision, boundary_revision, relations,
        )
    }

    fn index_carrier_effect(
        &mut self,
        effect: kernel_semantics::CarrierCommitEffect,
    ) {
        self.carrier_effects.insert(effect.target_revision(), effect);
    }

    pub(crate) fn carrier_effect_at(
        &self,
        target_revision: RevisionId,
    ) -> Option<&kernel_semantics::CarrierCommitEffect> {
        self.carrier_effects.get(&target_revision)
    }

    fn from_current(
        revision: RevisionId,
        relation_authorities: &PersistentOrdMap<SemanticId, Arc<crate::DirectRelationRoot>>,
    ) -> Self {
        let mut out = Self {
            lineage_floor: Some(revision),support_floor_only1568:true,
            ..Self::default()
        };
        for (&relation, authority) in relation_authorities {
            out.insert_support(revision, relation, authority.occurrence().support_witness());
        }
        out
    }

    fn from_sparse_target_floor1568(prior:&Self,prior_physical:&crate::DirectRelationSetRoot,
        target:&crate::DirectRelationSetRoot)->Result<Self,PhysicalExecutionError>{
        if !prior.support_floor_only1568||prior.lineage_floor!=Some(prior_physical.revision())
            ||!target.admits_inherited_catalog1551(prior_physical)
            ||prior.relation_supports.len()!=target.relation_count(){
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let mut supports=prior.relation_supports.clone();
        let delta=prior_physical.try_compare_relation_owners1546(target,|relation|{
            use std::ops::ControlFlow;
            let Some(changed)=target.relation(relation)else{
                return ControlFlow::Break(PhysicalExecutionError::MissingRuntimeRelationBinding(relation));
            };
            if !supports.contains_key(&relation){
                return ControlFlow::Break(PhysicalExecutionError::MissingRuntimeRelationBinding(relation));
            }
            supports.insert(relation,RuntimeSupportTimeline1568::with_floor1568(changed.occurrence().support_witness()));
            ControlFlow::Continue(())
        });
        if let std::ops::ControlFlow::Break(error)=delta{return Err(error);}
        Ok(Self{lineage_floor:Some(target.revision()),support_floor_only1568:true,relation_supports:supports,..Self::default()})
    }

    fn insert_support(
        &mut self,
        revision: RevisionId,
        relation: SemanticId,
        support: RelationSupportWitness,
    ) {
        let mut timeline = self
            .relation_supports
            .get(&relation)
            .cloned()
            .unwrap_or_default();
        if Some(revision)!=self.lineage_floor{self.support_floor_only1568=false;}
        timeline.insert1568(revision,support,self.lineage_floor);
        self.relation_supports.insert(relation, timeline);
    }

    fn index_pinned_relation_delta(
        &mut self,
        receipt: Arc<DurableRevisionEffectRecord>,
        relation: SemanticId,
        result_type: kernel_query::RelType,
    ) -> Result<(), PhysicalExecutionError> {
        receipt.validate_identity().map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
        let mut timeline = self.relation_deltas.get(&relation).cloned().unwrap_or_default();
        let target = receipt.target_revision;
        timeline.insert(target, RuntimeIndexedRelationTransition::Pinned {
            relation,
            source_revision: receipt.source_revision,
            target_revision: target,
            receipt,
            result_type: cfmd_allocator::PayloadBox::new(result_type),
        });
        self.relation_deltas.insert(relation, timeline);
        Ok(())
    }

    fn support_at(
        &self,
        revision: RevisionId,
        relation: SemanticId,
    ) -> Option<&RelationSupportWitness> {
        self.relation_supports.get(&relation)?.at1568(revision,self.lineage_floor)
    }

    pub(crate) fn reset_at(
        &mut self,
        revision: RevisionId,
        opaque_effect: Option<u128>,
        relation_authorities: &PersistentOrdMap<SemanticId, Arc<crate::DirectRelationRoot>>,
    ) {
        let retained_schema_epochs = self.retained_schema_epochs.clone();
        let retained_epoch_authority = Arc::clone(&self.retained_epoch_authority);
        *self = Self::from_current(revision, relation_authorities);
        self.retained_schema_epochs = retained_schema_epochs;
        self.retained_epoch_authority = retained_epoch_authority;
        self.floor_opaque_effect = opaque_effect;
    }

    /// Pin the exact old epoch outside final publication. The target has
    /// already built its own current support index; no re-enumeration of
    /// target relations is needed to bind the real WAL effect id.
    fn prepare_schema_epoch1090(
        &self,
        source_revision: RevisionId,
        target_revision: RevisionId,
        source_context: Arc<kernel_schema::SemanticContext>,
        source_nonrelation: kernel_model::ModelNonRelationState,
        program: kernel_transport::SchemaMigrationProgram,
    ) -> PendingSchemaEpoch1090 {
        let index = RuntimeRetainedEpochIndex {
            lineage_floor: self.lineage_floor,
            relation_supports: self.relation_supports.clone(),
            relation_deltas: self.relation_deltas.clone(),
            writes: self.writes.clone(),
            observations: self.observations.clone(),
            joint_observation_groups: self.joint_observation_groups.clone(),
            relational_observations: self.relational_observations.clone(),
            relational_capsule_keys: self.relational_capsule_keys.clone(),
            relational_capsules: self.relational_capsules.clone(),
            relational_routes: self.relational_routes.clone(),
            exact_effects: self.exact_effects.clone(),
        };
        PendingSchemaEpoch1090 {
            retained: self.retained_schema_epochs.clone(), index, source_revision,
            target_revision, source_context, source_nonrelation, program,
        }
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "Keep explicit semantic and durability inputs at this boundary."
    )]
    pub(crate) fn seal_schema_epoch(
        &mut self,
        source_revision: RevisionId,
        target_revision: RevisionId,
        effect_id: u128,
        self_context: kernel_schema::SemanticContext,
        source_nonrelation: kernel_model::ModelNonRelationState,
        program: kernel_transport::SchemaMigrationProgram,
        relation_authorities: &PersistentOrdMap<SemanticId, Arc<crate::DirectRelationRoot>>,
    ) {
        let pending = self.prepare_schema_epoch1090(source_revision, target_revision,
            Arc::new(self_context), source_nonrelation, program);
        *self = Self::from_current(target_revision, relation_authorities);
        pending.bind(self, effect_id);
    }

    fn index_exact_effect(
        &mut self,
        target_revision: RevisionId,
        effect_id: u128,
        footprint: RuntimeHistoryFootprint,
    ) -> Result<(), PhysicalExecutionError> {
        let mut actions = Vec::with_capacity_in(footprint.writes.len(), cfmd_allocator::HistoryScratchAllocation);
        actions.extend(footprint.writes);
        self.index_exact_actions1060(target_revision, effect_id, actions)
    }

    fn index_exact_actions1060(
        &mut self, target_revision: RevisionId, effect_id: u128,
        actions: RuntimeHistoryActions1067,
    ) -> Result<(), PhysicalExecutionError> {
        publish_history_actions1064(&mut self.writes, &mut self.exact_effects,
            target_revision, effect_id, actions)
    }

    fn index_causal_observations(
        &mut self,
        target_revision: RevisionId,
        effect_id: u128,
        observations: impl IntoIterator<
            Item = (
                RuntimeHistoryCoordinate,
                Option<Value>,
                Option<kernel_schema::SemanticRuleExpr>,
            ),
        >,
    ) {
        let mut changes = BTreeMap::new();
        for (coordinate, exact_value, preservation_rule) in observations {
            changes.insert(
                coordinate,
                RuntimeIndexedCausalObservation {
                    effect_id,
                    exact_value,
                    preservation_rule,
                    joint_group_ids: Vec::new(),
                },
            );
        }
        if changes.len() == 1 {
            for (coordinate, indexed) in changes {
                let mut timeline = self.observations.get(&coordinate).cloned().unwrap_or_default();
                timeline.insert(target_revision, indexed);
                self.observations.insert(coordinate, timeline);
            }
            return;
        }
        let changes = changes.into_iter().collect::<Vec<_>>();
        let accepted = self
            .observations
            .try_patch_sorted_by(&changes, |_, source_timeline, indexed| {
                let mut timeline = source_timeline.cloned().unwrap_or_default();
                timeline.insert(target_revision, indexed.clone());
                Ok::<_, std::convert::Infallible>(Some(timeline))
            })
            .expect("infallible causal observation successor");
        assert!(accepted, "causal observations must be sorted and unique");
    }

    fn index_causal_observation_groups(
        &mut self,
        target_revision: RevisionId,
        effect_id: u128,
        groups: impl IntoIterator<Item = RuntimeJointCausalObservationGroup>,
    ) {
        index_causal_groups_batched(
            &mut self.observations,
            &mut self.joint_observation_groups,
            target_revision,
            effect_id,
            groups,
        );
    }

    fn index_relational_causal_capsule(
        &mut self,
        target_revision: RevisionId,
        effect_id: u128,
        observation_id: u32,
        capsule: &RelCausalCapsule,
    ) -> Result<(), PhysicalExecutionError> {
        let capsule_ref = intern_source_relational_capsule731(
            &mut self.relational_capsule_keys,
            &mut self.relational_capsules,
            capsule,
        )?;
        let observation_ref = RuntimeRelationalObservationRef {
            effect_id,
            observation_id,
        };
        let indexed = RuntimeIndexedRelationalCausalObservation { capsule_ref };
        if let Some(existing) = self.relational_observations.get(&observation_ref) {
            if existing != &indexed {
                return Err(PhysicalExecutionError::InvalidRevisionTransition);
            }
        } else {
            self.relational_observations
                .insert(observation_ref, indexed);
        }
        for relation in capsule.source_relations() {
            let mut timeline = self
                .relational_routes
                .get(&relation)
                .cloned()
                .unwrap_or_default();
            let mut refs = timeline.get(&target_revision).cloned().unwrap_or_default();
            refs.insert(observation_ref);
            timeline.insert(target_revision, refs);
            self.relational_routes.insert(relation, timeline);
        }
        Ok(())
    }

    fn relational_observations_after(
        &self,
        source_revision: RevisionId,
        relation: SemanticId,
    ) -> Vec<(RuntimeRelationalObservationRef, &RelCausalCapsule)> {
        let Some(timeline) = self.relational_routes.get(&relation) else {
            return Vec::new();
        };
        let mut rank = timeline.rank_before(&source_revision);
        if timeline.get(&source_revision).is_some() {
            rank += 1;
        }
        let mut seen = BTreeSet::new();
        let mut out = Vec::new();
        while rank < timeline.len() {
            let Some(revision) = timeline.key_at_rank(rank) else {
                break;
            };
            if let Some(refs) = timeline.get(revision) {
                for observation_ref in refs {
                    if !seen.insert(*observation_ref) {
                        continue;
                    }
                    let Some(indexed) = self.relational_observations.get(observation_ref) else {
                        continue;
                    };
                    if let Some(capsule) = self.relational_capsules.get(&indexed.capsule_ref) {
                        out.push((*observation_ref, capsule));
                    }
                }
            }
            rank += 1;
        }
        out
    }
    fn observations_after<'a>(
        &'a self,
        source_revision: RevisionId,
        coordinate: &RuntimeHistoryCoordinate,
    ) -> Vec<&'a RuntimeIndexedCausalObservation> {
        let Some(timeline) = self.observations.get(coordinate) else {
            return Vec::new();
        };
        let mut rank = timeline.rank_before(&source_revision);
        if timeline.get(&source_revision).is_some() {
            rank += 1;
        }
        let mut out = Vec::new();
        while rank < timeline.len() {
            let Some(key) = timeline.key_at_rank(rank) else {
                break;
            };
            if let Some(observation) = timeline.get(key) {
                out.push(observation);
            }
            rank += 1;
        }
        out
    }

    fn joint_observation_group(
        &self,
        effect_id: u128,
        group_id: u32,
    ) -> Option<&RuntimeJointCausalObservationGroup> {
        self.joint_observation_groups.get(&(effect_id, group_id))
    }

    fn actions_after<'a>(
        &'a self,
        source_revision: RevisionId,
        coordinate: &RuntimeHistoryCoordinate,
    ) -> Vec<RuntimeIndexedHistoryAction> {
        let Some(timeline) = self.writes.get(coordinate) else {
            return Vec::new();
        };
        let mut rank = timeline.rank_before(&source_revision);
        if timeline.get(&source_revision).is_some() {
            rank += 1;
        }
        let mut out = Vec::new();
        while rank < timeline.len() {
            let Some(key) = timeline.key_at_rank(rank) else {
                break;
            };
            if let Some(action) = timeline.get_indexed(key, &self.exact_effects) {
                out.push(action);
            }
            rank += 1;
        }
        out
    }

    fn contains_revision(&self, revision: RevisionId) -> bool {
        self.lineage_floor == Some(revision) || self.exact_effects.contains_key(&revision)
    }

    fn exact_effect_count_after(&self, source_revision: RevisionId) -> usize {
        let mut rank = self.exact_effects.rank_before(&source_revision);
        if self.exact_effects.get(&source_revision).is_some() {
            rank += 1;
        }
        self.exact_effects.len().saturating_sub(rank)
    }
}

impl RuntimeRetainedEpochIndex {
    fn index_pinned_relation_delta(
        &mut self,
        receipt: Arc<DurableRevisionEffectRecord>,
        relation: SemanticId,
        result_type: kernel_query::RelType,
    ) -> Result<(), PhysicalExecutionError> {
        receipt.validate_identity().map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
        let mut timeline = self.relation_deltas.get(&relation).cloned().unwrap_or_default();
        let target = receipt.target_revision;
        timeline.insert(target, RuntimeIndexedRelationTransition::Pinned {
            relation,
            source_revision: receipt.source_revision,
            target_revision: target,
            receipt,
            result_type: cfmd_allocator::PayloadBox::new(result_type),
        });
        self.relation_deltas.insert(relation, timeline);
        Ok(())
    }

    fn relation_deltas_between(
        &self,
        source_revision: RevisionId,
        boundary_revision: RevisionId,
        relations: &BTreeSet<SemanticId>,
    ) -> Option<BTreeMap<RevisionId, BTreeMap<SemanticId, RelationDelta>>> {
        if self.lineage_floor.is_none_or(|floor| source_revision < floor) {
            return None;
        }
        exact_relation_deltas_between511(
            &self.relation_deltas, source_revision, boundary_revision, relations,
        )
    }

    fn exact_effect_at(&self, target_revision: RevisionId) -> Option<u128> {
        self.exact_effects.get(&target_revision).copied()
    }

    fn index_causal_observation_groups(
        &mut self,
        target_revision: RevisionId,
        effect_id: u128,
        groups: impl IntoIterator<Item = RuntimeJointCausalObservationGroup>,
    ) {
        index_causal_groups_batched(
            &mut self.observations,
            &mut self.joint_observation_groups,
            target_revision,
            effect_id,
            groups,
        );
    }

    fn index_relational_causal_capsule(
        &mut self,
        target_revision: RevisionId,
        effect_id: u128,
        observation_id: u32,
        capsule: &RelCausalCapsule,
    ) -> Result<(), PhysicalExecutionError> {
        let capsule_ref = intern_source_relational_capsule731(
            &mut self.relational_capsule_keys,
            &mut self.relational_capsules,
            capsule,
        )?;
        let observation_ref = RuntimeRelationalObservationRef {
            effect_id,
            observation_id,
        };
        let indexed = RuntimeIndexedRelationalCausalObservation { capsule_ref };
        if let Some(existing) = self.relational_observations.get(&observation_ref) {
            if existing != &indexed {
                return Err(PhysicalExecutionError::InvalidRevisionTransition);
            }
        } else {
            self.relational_observations
                .insert(observation_ref, indexed);
        }
        for relation in capsule.source_relations() {
            let mut timeline = self
                .relational_routes
                .get(&relation)
                .cloned()
                .unwrap_or_default();
            let mut refs = timeline.get(&target_revision).cloned().unwrap_or_default();
            refs.insert(observation_ref);
            timeline.insert(target_revision, refs);
            self.relational_routes.insert(relation, timeline);
        }
        Ok(())
    }

    fn relational_observations_after(
        &self,
        source_revision: RevisionId,
        relation: SemanticId,
    ) -> Vec<(RuntimeRelationalObservationRef, &RelCausalCapsule)> {
        let Some(timeline) = self.relational_routes.get(&relation) else {
            return Vec::new();
        };
        let mut rank = timeline.rank_before(&source_revision);
        if timeline.get(&source_revision).is_some() {
            rank += 1;
        }
        let mut seen = BTreeSet::new();
        let mut out = Vec::new();
        while rank < timeline.len() {
            let Some(revision) = timeline.key_at_rank(rank) else {
                break;
            };
            if let Some(refs) = timeline.get(revision) {
                for observation_ref in refs {
                    if !seen.insert(*observation_ref) {
                        continue;
                    }
                    let Some(indexed) = self.relational_observations.get(observation_ref) else {
                        continue;
                    };
                    if let Some(capsule) = self.relational_capsules.get(&indexed.capsule_ref) {
                        out.push((*observation_ref, capsule));
                    }
                }
            }
            rank += 1;
        }
        out
    }

    fn support_at(
        &self,
        revision: RevisionId,
        relation: SemanticId,
    ) -> Option<&RelationSupportWitness> {
        self.relation_supports.get(&relation)?.at1568(revision,self.lineage_floor)
    }

    fn actions_after<'a>(
        &'a self,
        source_revision: RevisionId,
        coordinate: &RuntimeHistoryCoordinate,
    ) -> Vec<RuntimeIndexedHistoryAction> {
        let Some(timeline) = self.writes.get(coordinate) else {
            return Vec::new();
        };
        let mut rank = timeline.rank_before(&source_revision);
        if timeline.get(&source_revision).is_some() {
            rank += 1;
        }
        let mut out = Vec::new();
        while rank < timeline.len() {
            let Some(key) = timeline.key_at_rank(rank) else {
                break;
            };
            if let Some(action) = timeline.get_indexed(key, &self.exact_effects) {
                out.push(action);
            }
            rank += 1;
        }
        out
    }
    fn observations_after<'a>(
        &'a self,
        source_revision: RevisionId,
        coordinate: &RuntimeHistoryCoordinate,
    ) -> Vec<&'a RuntimeIndexedCausalObservation> {
        let Some(timeline) = self.observations.get(coordinate) else {
            return Vec::new();
        };
        let mut rank = timeline.rank_before(&source_revision);
        if timeline.get(&source_revision).is_some() {
            rank += 1;
        }
        let mut out = Vec::new();
        while rank < timeline.len() {
            let Some(key) = timeline.key_at_rank(rank) else {
                break;
            };
            if let Some(observation) = timeline.get(key) {
                out.push(observation);
            }
            rank += 1;
        }
        out
    }

    fn joint_observation_group(
        &self,
        effect_id: u128,
        group_id: u32,
    ) -> Option<&RuntimeJointCausalObservationGroup> {
        self.joint_observation_groups.get(&(effect_id, group_id))
    }

    #[allow(
        clippy::too_many_lines,
        reason = "Keep the complete operator or protocol case analysis together."
    )]
    fn rebuild_from_boundary(
        boundary_revision: RevisionId,
        boundary_model: &kernel_model::FiniteModel,
        relation_bases: &PersistentOrdMap<SemanticId, RelationBaseWitness>,
        effects_backwards: &[RuntimeHistoryEffect],
        receipts_backwards: &[Arc<DurableRevisionEffectRecord>],
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        native_capsules: RebuiltRelationalCapsules,
    ) -> Result<Self, PhysicalExecutionError> {
        let mut out = Self {
            lineage_floor: Some(boundary_revision),
            ..Self::default()
        };
        let mut supports = relation_bases
            .iter()
            .map(|(&relation, base)| (relation, base.support_witness()))
            .collect::<BTreeMap<_, _>>();
        for (&relation, support) in &supports {
            let mut timeline=RuntimeSupportTimeline1568::default();
            timeline.updates.insert(boundary_revision,support.clone());
            out.relation_supports.insert(relation,timeline);
        }
        let mut floor = boundary_revision;
        if effects_backwards.len() != receipts_backwards.len() {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        for (effect, receipt) in effects_backwards.iter().zip(receipts_backwards) {
            if effect.effect_id != receipt.id.0 || effect.source_revision != receipt.source_revision
                || effect.target_revision != receipt.target_revision || receipt.validate_identity().is_err() {
                return Err(PhysicalExecutionError::InvalidRevisionTransition);
            }
            let exact = effect.reversibility == RuntimeHistoryReversibility::ExactPlanInverse
                && effect.semantic_change.is_none()
                && matches!(
                    effect.kind,
                    RuntimeHistoryEffectKind::RelationData
                        | RuntimeHistoryEffectKind::RelationRewrite
                        | RuntimeHistoryEffectKind::RelationResolution
                        | RuntimeHistoryEffectKind::MixedRevision
                );
            if !exact {
                floor = effect.target_revision;
                break;
            }
            let mutations = effect.relation_mutations_view();
            let footprint = runtime_history_effect_footprint_borrowed(
                effect, &mutations, context, registry,
            )
            .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
            let mut actions = Vec::with_capacity_in(footprint.writes.len(), cfmd_allocator::HistoryScratchAllocation);
            actions.extend(footprint.writes);
            publish_history_actions1064(&mut out.writes, &mut out.exact_effects,
                effect.target_revision, effect.effect_id, actions)?;
            for coordinate in &effect.causal_observations {
                let mut timeline = out
                    .observations
                    .get(coordinate)
                    .cloned()
                    .unwrap_or_default();
                timeline.insert(
                    effect.target_revision,
                    RuntimeIndexedCausalObservation {
                        effect_id: effect.effect_id,
                        exact_value: effect.causal_observation_values.get(coordinate).cloned(),
                        preservation_rule: effect
                            .causal_observation_predicates
                            .get(coordinate)
                            .cloned(),
                        joint_group_ids: Vec::new(),
                    },
                );
                out.observations.insert(coordinate.clone(), timeline);
            }
            out.index_causal_observation_groups(
                effect.target_revision,
                effect.effect_id,
                effect.causal_observation_groups.iter().cloned(),
            );
            for mutation in mutations.iter() {
                let relation = mutation.relation;
                let support = supports.get(&relation).ok_or(
                    PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
                )?;
                let result_type = support.result_type().clone();
                let target_support = support.clone();
                let rewound = support
                    .rewind_exact_rows(
                        effect.source_revision, &mutation.inserted, &mutation.removed,
                        &result_type, registry,
                    )
                    .map_err(PhysicalExecutionError::from)?;
                out.index_pinned_relation_delta(Arc::clone(receipt), relation, result_type)?;
                supports.insert(relation, rewound.clone());
                let mut timeline = out
                    .relation_supports
                    .get(&relation)
                    .cloned()
                    .unwrap_or_default();
                if let Some(existing) = timeline.updates.get(&effect.target_revision) {
                    if existing != &target_support {
                        return Err(PhysicalExecutionError::InvalidRevisionTransition);
                    }
                }
                timeline.updates.insert(effect.target_revision,target_support);
                timeline.updates.insert(effect.source_revision,rewound);
                out.relation_supports.insert(relation, timeline);
            }
            floor = effect.source_revision;
        }
        for (relation, support) in supports {
            let mut timeline = out
                .relation_supports
                .get(&relation)
                .cloned()
                .unwrap_or_default();
            timeline.updates.insert(floor,support);
            out.relation_supports.insert(relation, timeline);
        }
        out.lineage_floor = Some(floor);
        let native_keys = effects_backwards.iter().flat_map(|effect| effect.relational_causal_observations.iter()
            .filter(|item| item.forest_cohort_receipt732.is_some_and(|receipt| receipt.native_source1160.is_some()))
            .map(|item| (effect.target_revision,effect.effect_id,item.observation_id)))
            .collect::<BTreeSet<_>>();
        if native_capsules.len() != native_keys.len()
            || native_capsules.iter().any(|(revision,_,_,capsule)| *revision <= floor || capsule.revision() < floor)
            || native_capsules.iter().map(|(r,e,o,_)| (*r,*e,*o)).collect::<BTreeSet<_>>() != native_keys {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let mut native_by_target = BTreeMap::<RevisionId,Vec<(u32,RelCausalCapsule)>>::new();
        for (target,_,observation,capsule) in &native_capsules {
            native_by_target.entry(*target).or_default().push((*observation,capsule.clone()));
        }
        for effect in effects_backwards {
            let Some(capsules) = native_by_target.remove(&effect.target_revision) else { continue; };
            let mut groups = BTreeMap::<RevisionId,Vec<(u32,RelCausalCapsule)>>::new();
            for (observation,capsule) in capsules {
                if capsule.revision() < effect.source_revision {
                    groups.entry(capsule.revision()).or_default().push((observation,capsule));
                }
            }
            for (formation,capsules) in groups {
                certify_native_cohort_suffix1162(&capsules,formation,effect.source_revision,context,registry,
                    |start,end,relations| out.relation_deltas_between(start,end,relations),
                    |revision| out.exact_effect_at(revision),None)
                    .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
            }
        }
        let mut ordinary = Vec::new();
        let effects = if native_keys.is_empty() { effects_backwards } else {
            ordinary.extend_from_slice(effects_backwards);
            for effect in &mut ordinary {
                effect.relational_causal_observations.retain(|item| !item.forest_cohort_receipt732.is_some_and(|receipt| receipt.native_source1160.is_some()));
            }
            ordinary.as_slice()
        };
        let mut capsules = reconstruct_relational_causal_capsules(boundary_revision,boundary_model,effects,context,registry)?;
        capsules.extend(native_capsules);
        for (route_revision, effect_id, observation_id, capsule) in capsules {
            out.index_relational_causal_capsule(route_revision,effect_id,observation_id,&capsule)?;
        }
        // The live index records supports only at the lineage floor and
        // actual relation transitions. Replaying a boundary snapshot also
        // materializes carried (unchanged) supports at the boundary; those
        // are not independent source transitions and must not change Γ.
        let mut replacements = Vec::new();
        for (&relation, timeline) in &out.relation_supports {
            let mut canonical = PersistentOrdMap::default();
            for (revision,witness) in timeline.iter1568(None){
                if revision == floor
                    || out.relation_deltas.get(&relation)
                        .is_some_and(|deltas| deltas.contains_key(&revision))
                {
                    canonical.insert(revision, witness.clone());
                }
            }
            if canonical.is_empty() {
                return Err(PhysicalExecutionError::InvalidRevisionTransition);
            }
            replacements.push((relation, canonical));
        }
        for (relation, canonical) in replacements {
            out.relation_supports.insert(relation,RuntimeSupportTimeline1568::from_explicit1568(canonical,Some(floor)));
        }
        out.lineage_floor = Some(floor);
        Ok(out)
    }

    fn first_action_after(
        &self,
        source_revision: RevisionId,
        coordinate: &RuntimeHistoryCoordinate,
    ) -> Option<RuntimeIndexedHistoryAction> {
        let timeline = self.writes.get(coordinate)?;
        let mut rank = timeline.rank_before(&source_revision);
        if timeline.get(&source_revision).is_some() {
            rank += 1;
        }
        let key = timeline.key_at_rank(rank)?;
        timeline.get_indexed(key, &self.exact_effects)
    }
}

fn relation_history_action_count1067(
    delta: &RelationDelta, field_count: usize,
    authorization: kernel_durability::DurableRelationAuthorization,
) -> usize {
    field_count + if field_count == 0 || authorization.relation_write {
        delta.removed.len() + delta.inserted.len()
    } else { 0 }
}

fn append_relation_action_footprint370(
    writes: &mut impl RuntimeHistoryActionSink1060,
    relation: SemanticId,
    delta: &RelationDelta,
    object_field_writes: &[kernel_durability::DurableObjectFieldWrite],
    authorization: kernel_durability::DurableRelationAuthorization,
    semantic_context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<(), PhysicalExecutionError> {
    if !object_field_writes.is_empty() {
        for write in object_field_writes {
            insert_runtime_history_action(
                writes,
                RuntimeHistoryCoordinate::ObjectField {
                    relation,
                    owner: write.owner,
                    field: write.field,
                },
                RewriteActionLaw::Opaque,
            );
        }
    }
    // Uncertified mixed field/relation writes must retain both independent
    // causal coordinates. A trusted field-only writer may use the field locus.
    if object_field_writes.is_empty() || authorization.relation_write {
        RelationDelta::for_each_rewrite_class_action_bytes1064(
            &delta.removed,
            &delta.inserted,
            &delta.result_type,
            semantic_context,
            registry,
            |canonical_key, action| {
                insert_runtime_history_action(
                    writes,
                    RuntimeHistoryCoordinate::RelationClass { relation, canonical_key: HistoryCanonicalKey1064::from_bytes(canonical_key) },
                    action,
                );
            },
        )?;
    }
    Ok(())
}

impl RuntimeRevisionBundle {
    fn bind_committed_history_effect(
        &mut self,
        effect_id: u128,
        descriptor: &RevisionCommitDescriptor,
        registry: &kernel_semantics::SemanticRegistry,
        receipt: Arc<DurableRevisionEffectRecord>,
    ) -> Result<(), PhysicalExecutionError> {
        if let Some(carrier_effect) = descriptor.carrier_effect() {
            self.historical
                .index_carrier_effect(carrier_effect.clone());
        }
        let target_revision = descriptor.target_revision();
        let Some(relation_deltas) = descriptor.relation_deltas() else {
            self.historical
                .reset_at(target_revision, Some(effect_id), &self.physical.relation_roots());
            return Ok(());
        };
        if receipt.id.0 != effect_id || receipt.source_revision != descriptor.source_revision()
            || receipt.target_revision != target_revision
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        // One source-bound immutable payload for all relation timelines.
        for (&relation, delta) in relation_deltas {
            self.historical.index_pinned_relation_delta(
                Arc::clone(&receipt), relation, delta.result_type.clone(),
            )?;
        }
        let phase1060 = cfmd_allocator::AllocationPhase::start("history1060_footprint");
        let capacity = relation_deltas.iter().map(|(&relation, delta)| {
            relation_history_action_count1067(delta,
                descriptor.object_field_writes.get(&relation).map_or(0, Vec::len),
                descriptor.relation_authorization(relation))
        }).sum::<usize>() + match descriptor.change() {
            RevisionCommitChange::MixedRevision { model_delta, .. } => model_history_action_count1067(model_delta),
            _ => 0,
        };
        let mut footprint = RuntimeHistoryActionBatch1060::with_capacity(capacity);
        for (&relation, delta) in relation_deltas {
            append_relation_action_footprint370(
                &mut footprint,
                relation,
                delta,
                descriptor.object_field_writes.get(&relation).map(Vec::as_slice).unwrap_or(&[]),
                descriptor.relation_authorization(relation),
                self.revision.semantic_context(),
                registry,
            )?;
        }
        if let RevisionCommitChange::MixedRevision {
            model_delta,
            model_complement,
            ..
        } = descriptor.change()
        {
            add_model_delta_footprint(&mut footprint, model_delta, Some(model_complement));
        }
        debug_assert_eq!(footprint.0.len(), capacity);
        let actions = footprint.finish();
        drop(phase1060);
        self.historical
            .index_exact_actions1060(target_revision, effect_id, actions)?;
        self.historical.index_causal_observations(
            target_revision,
            effect_id,
            descriptor
                .causal_observations()
                .iter()
                .cloned()
                .map(|coordinate| {
                    let exact_value = descriptor
                        .causal_observation_exact_value(&coordinate)
                        .cloned();
                    let preservation_rule = descriptor
                        .causal_observation_preservation_rule(&coordinate)
                        .cloned();
                    (coordinate, exact_value, preservation_rule)
                }),
        );
        self.historical.index_causal_observation_groups(
            descriptor.target_revision(),
            effect_id,
            descriptor.causal_observation_groups().iter().cloned(),
        );
        for observation in descriptor.relational_causal_observations() {
            self.historical.index_relational_causal_capsule(
                descriptor.target_revision(),
                effect_id,
                observation.observation_id,
                &observation.capsule,
            )?;
        }
        Ok(())
    }

    fn historical_support_at(
        &self,
        revision: RevisionId,
        relation: SemanticId,
    ) -> Option<&RelationSupportWitness> {
        if !self.historical.contains_revision(revision) {
            return None;
        }
        self.historical.support_at(revision, relation)
    }
}

impl PreparedRuntimeRevisionTransition {
    fn bind_committed_schema_migration_history_effect(
        mut self,
        effect_id: u128,
        program: &kernel_transport::SchemaMigrationProgram,
    ) -> Self {
        let source_revision = self.descriptor.source_revision();
        let target_revision = self.descriptor.target_revision();
        // A full-revision migration candidate is rebuilt from the target world and
        // therefore starts with an empty reconstructible historical index. The
        // schema boundary must seal the *source* persistent index, then reset that
        // authority to the target epoch. Otherwise pre-migration Γ/action roots are
        // silently lost exactly where formation-world transactions need them.
        let mut historical = self.source_historical.clone();
        historical.seal_schema_epoch(
            source_revision,
            target_revision,
            effect_id,
            self.source_context.clone(),
            self.source_nonrelation.clone(),
            program.clone(),
            &self.candidate.physical.relation_roots(),
        );
        self.candidate.historical = historical;
        self
    }

    fn bind_committed_history_effect(
        mut self,
        effect_id: u128,
        registry: &kernel_semantics::SemanticRegistry,
        receipt: Arc<DurableRevisionEffectRecord>,
    ) -> Result<Self, PhysicalExecutionError> {
        self.candidate
            .bind_committed_history_effect(effect_id, &self.descriptor, registry, receipt)?;
        Ok(self)
    }
}

impl RuntimeRevisionBundle {
    fn rebuild_historical_derived_index(
        &mut self,
        effects_backwards: &[RuntimeHistoryEffect],
        receipts_backwards: &[Arc<DurableRevisionEffectRecord>],
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        let rnd84_t0=std::time::Instant::now();
        let head_revision = self.revision.id();
        let mut index =
            RuntimeHistoricalDerivedIndex::from_current(head_revision, &self.physical.relation_roots());
        let mut supports = self
            .physical.relation_roots()
            .iter()
            .map(|(&relation, authority)| (relation, authority.occurrence().support_witness()))
            .collect::<BTreeMap<_, _>>();
        let mut floor = head_revision;

        if effects_backwards.len() != receipts_backwards.len() {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let rnd100_loop = std::time::Instant::now();
        let mut rnd100_footprint_ns=0u128;
        let mut rnd100_rewind_ns=0u128;
        let mut rnd100_index_ns=0u128;
        for (effect, receipt) in effects_backwards.iter().zip(receipts_backwards) {
            if effect.effect_id != receipt.id.0 || effect.source_revision != receipt.source_revision
                || effect.target_revision != receipt.target_revision || receipt.validate_identity().is_err() {
                return Err(PhysicalExecutionError::InvalidRevisionTransition);
            }
            let exact = effect.reversibility == RuntimeHistoryReversibility::ExactPlanInverse
                && effect.semantic_change.is_none()
                && matches!(
                    effect.kind,
                    RuntimeHistoryEffectKind::RelationData
                        | RuntimeHistoryEffectKind::RelationRewrite
                        | RuntimeHistoryEffectKind::RelationResolution
                        | RuntimeHistoryEffectKind::MixedRevision
                );
            if !exact {
                floor = effect.target_revision;
                index.floor_opaque_effect = Some(effect.effect_id);
                break;
            }

            let mutations = effect.relation_mutations_view();
            let rnd100_footprint = std::time::Instant::now();
            let footprint = runtime_history_effect_footprint_borrowed(
                effect, &mutations, self.revision.semantic_context(), registry,
            )
            .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
            rnd100_footprint_ns += rnd100_footprint.elapsed().as_nanos();
            let rnd100_index = std::time::Instant::now();
            index.index_exact_effect(effect.target_revision, effect.effect_id, footprint)?;
            if let Some(carrier_effect) = &effect.carrier_effect {
                index.index_carrier_effect(carrier_effect.clone());
            }
            index.index_causal_observations(
                effect.target_revision,
                effect.effect_id,
                effect
                    .causal_observations
                    .iter()
                    .cloned()
                    .map(|coordinate| {
                        let exact_value =
                            effect.causal_observation_values.get(&coordinate).cloned();
                        let preservation_rule = effect
                            .causal_observation_predicates
                            .get(&coordinate)
                            .cloned();
                        (coordinate, exact_value, preservation_rule)
                    }),
            );
            index.index_causal_observation_groups(
                effect.target_revision,
                effect.effect_id,
                effect.causal_observation_groups.iter().cloned(),
            );

            rnd100_index_ns += rnd100_index.elapsed().as_nanos();
            for mutation in mutations.iter() {
                let relation = mutation.relation;
                let support = supports.get(&relation).ok_or(
                    PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
                )?;
                let result_type = support.result_type().clone();
                let rnd100_rewind = std::time::Instant::now();
                let rewound = support
                    .rewind_exact_rows(
                        effect.source_revision, &mutation.inserted, &mutation.removed,
                        &result_type, registry,
                    )
                    .map_err(PhysicalExecutionError::from)?;
                rnd100_rewind_ns += rnd100_rewind.elapsed().as_nanos();
                let rnd100_index = std::time::Instant::now();
                index.index_pinned_relation_delta(Arc::clone(receipt), relation, result_type)?;
                if index.support_at(effect.target_revision, relation)
                    .is_some_and(|existing| existing != support)
                {
                    return Err(PhysicalExecutionError::InvalidRevisionTransition);
                }
                index.insert_support(effect.target_revision, relation, support.clone());
                supports.insert(relation, rewound.clone());
                index.insert_support(effect.source_revision, relation, rewound);
                rnd100_index_ns += rnd100_index.elapsed().as_nanos();
            }
            floor = effect.source_revision;
        }

        if std::env::var_os("CFMD_RND100_STAGE").is_some() { eprintln!("RND100|historical_footprint_ms={:.3}|historical_rewind_rows_ms={:.3}|historical_index_insert_ms={:.3}",rnd100_footprint_ns as f64/1e6,rnd100_rewind_ns as f64/1e6,rnd100_index_ns as f64/1e6); }
        if std::env::var_os("CFMD_RND100_STAGE").is_some() { eprintln!("RND100|historical_rewind_loop_ms={:.3}",rnd100_loop.elapsed().as_secs_f64()*1000.0); }
        for (relation, support) in supports {
            index.insert_support(floor, relation, support);
        }
        let rnd100_capsules = std::time::Instant::now();
        for (route_revision, effect_id, observation_id, capsule) in self
            .reconstruct_retained_relational_causal_capsules(
                head_revision,
                effects_backwards,
                registry,
            )?
        {
            index.index_relational_causal_capsule(
                route_revision,
                effect_id,
                observation_id,
                &capsule,
            )?;
        }
        if std::env::var_os("CFMD_RND100_STAGE").is_some() { eprintln!("RND100|historical_capsules_ms={:.3}",rnd100_capsules.elapsed().as_secs_f64()*1000.0); }
        index.lineage_floor = Some(floor);
        self.historical = index;
        if std::env::var_os("CFMD_RND84_STAGE").is_some() {
            eprintln!("RND84_HISTORY|elapsed_ms={:.3}|effects={}|receipts={}",rnd84_t0.elapsed().as_secs_f64()*1000.0,effects_backwards.len(),receipts_backwards.len());
        }
        Ok(())
    }

    fn reconstruct_retained_relational_causal_capsules(
        &self,
        head_revision: RevisionId,
        effects_backwards: &[RuntimeHistoryEffect],
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RebuiltRelationalCapsules, PhysicalExecutionError> {
        self.reconstruct_retained_causal_capsules_from_physical162(
            head_revision, effects_backwards, self.physical.as_ref(), registry,
        )
    }

    // The entire factor-seeded history reconstruction now consumes the same
    // immutable physical capability as DirectRelationSetRoot. The public
    // active owner still supplies its native source until exclusive adoption;
    // no parallel PhysicalStore is constructed or stored by this adapter.
    fn reconstruct_retained_causal_capsules_from_physical162(
        &self,
        head_revision: RevisionId,
        effects_backwards: &[RuntimeHistoryEffect],
        physical: &impl crate::semantic_quotient_store::SemanticJointMassStoreView,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RebuiltRelationalCapsules, PhysicalExecutionError> {
        let factor_seed_queries = effects_backwards
            .iter()
            .flat_map(|effect| effect.relational_causal_observations.iter())
            .map(|observation| observation.query.clone())
            .collect::<Vec<_>>();
        let factor_mass_seeds = Self::factor_mass_seed_catalog(
            &factor_seed_queries,
            physical,
            &self.relation_layouts,
            self.revision.semantic_context(),
            registry,
        )?;
        reconstruct_relational_causal_capsules_with_factor_mass_seeds(
            head_revision,
            &self.revision.state().model,
            effects_backwards,
            self.revision.semantic_context(),
            registry,
            &factor_mass_seeds,
            self.revision.schema_binding(),
        )
    }
}

fn reconstruct_relational_causal_capsules(
    boundary_revision: RevisionId,
    boundary_model: &kernel_model::FiniteModel,
    effects_backwards: &[RuntimeHistoryEffect],
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<Vec<(RevisionId, u128, u32, RelCausalCapsule)>, PhysicalExecutionError> {
    reconstruct_relational_causal_capsules_with_stats(
        boundary_revision,
        boundary_model,
        effects_backwards,
        context,
        registry,
    )
    .map(|(capsules, _)| capsules)
}

fn reconstruct_relational_causal_capsules_with_factor_mass_seeds(
    boundary_revision: RevisionId,
    boundary_model: &kernel_model::FiniteModel,
    effects_backwards: &[RuntimeHistoryEffect],
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
    factor_mass_seeds: &kernel_query::factor_program::FactorMassSeedCatalog,
    binding: &kernel_semantics::SchemaBinding,
) -> Result<Vec<(RevisionId, u128, u32, RelCausalCapsule)>, PhysicalExecutionError> {
    reconstruct_relational_causal_capsules_with_stats_inner(
        boundary_revision,
        boundary_model,
        effects_backwards,
        context,
        registry,
        Some(factor_mass_seeds),
        Some(binding),
    )
    .map(|(capsules, _)| capsules)
}

type RebuiltRelationalCapsules = Vec<(RevisionId, u128, u32, RelCausalCapsule)>;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct RelationalCapsuleRebuildStats {
    unique_lineages: usize,
    root_occurrences: usize,
    unique_nodes: usize,
    fanout_edges: usize,
    exact_effects_scanned: usize,
    effect_delta_maps_built: usize,
    forest_rewinds: usize,
    node_transitions: usize,
    observation_routes: usize,
}

#[allow(
    clippy::too_many_lines,
    reason = "Keep the complete operator or protocol case analysis together."
)]
fn reconstruct_relational_causal_capsules_with_stats(
    boundary_revision: RevisionId,
    boundary_model: &kernel_model::FiniteModel,
    effects_backwards: &[RuntimeHistoryEffect],
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<
    (
        RebuiltRelationalCapsules,
        RelationalCapsuleRebuildStats,
    ),
    PhysicalExecutionError,
> {
    reconstruct_relational_causal_capsules_with_stats_inner(
        boundary_revision,
        boundary_model,
        effects_backwards,
        context,
        registry,
        None,
        None,
    )
}

type RelationalCapsuleRequest = (
    usize,
    RevisionId,
    u128,
    u32,
    kernel_durability::DurableIntentPrefix,
    Option<u64>,
);
type RelationalCapsuleRequests = BTreeMap<RevisionId, Vec<RelationalCapsuleRequest>>;

struct RelationalCapsuleRebuildInput<'a> {
    queries: Vec<RelExpr>,
    requests_by_revision: RelationalCapsuleRequests,
    exact_effects: Vec<&'a RuntimeHistoryEffect>,
    observation_routes: usize,
}

fn collect_relational_capsule_rebuild_input(
    effects_backwards: &[RuntimeHistoryEffect],
) -> Result<RelationalCapsuleRebuildInput<'_>, PhysicalExecutionError> {
    type RequestedObservation = (
        RevisionId,
        u128,
        u32,
        kernel_durability::DurableIntentPrefix,
        Option<u64>,
    );
    let mut lineages = BTreeMap::<
        Vec<u8>,
        (RelExpr, BTreeMap<RevisionId, Vec<RequestedObservation>>),
    >::new();
    let mut exact_effects = Vec::new();
    let mut lineage_order = Vec::new();
    for effect in effects_backwards {
        let exact = effect.reversibility == RuntimeHistoryReversibility::ExactPlanInverse
            && effect.semantic_change.is_none()
            && matches!(
                effect.kind,
                RuntimeHistoryEffectKind::RelationData
                    | RuntimeHistoryEffectKind::RelationRewrite
                    | RuntimeHistoryEffectKind::RelationResolution
                    | RuntimeHistoryEffectKind::MixedRevision
            );
        if !exact {
            break;
        }
        exact_effects.push(effect);
        for observation in &effect.relational_causal_observations {
            let identity = kernel_durability::canonical_rel_expr_identity(&observation.query)
                .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
            let (_, revisions) = match lineages.entry(identity.clone()) {
                std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
                std::collections::btree_map::Entry::Vacant(entry) => {
                    lineage_order.push(identity);
                    entry.insert((observation.query.clone(), BTreeMap::new()))
                }
            };
            revisions
                .entry(observation.observed_revision)
                .or_default()
                .push((
                    effect.target_revision,
                    effect.effect_id,
                    observation.observation_id,
                    observation.intent_prefix.clone(),
                    observation.source_transition_epoch,
                ));
        }
    }

    let mut queries = Vec::with_capacity(lineages.len());
    let mut requests_by_revision = RelationalCapsuleRequests::new();
    let mut observation_routes = 0usize;
    // Source-issued observation order, not lexical expression identity, defines
    // the shared Forest's root routes and the resulting node/fanout topology.
    // Keep canonical identities solely for deduplication across WAL effects.
    for identity in lineage_order {
        let (query, requested) = lineages.remove(&identity)
            .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
        let root = queries.len();
        queries.push(query);
        for (observed_revision, refs) in requested {
            let routes = requests_by_revision.entry(observed_revision).or_default();
            for (route_revision, effect_id, observation_id, intent_prefix, epoch) in refs {
                routes.push((root, route_revision, effect_id, observation_id, intent_prefix, epoch));
                observation_routes = observation_routes
                    .checked_add(1)
                    .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
            }
        }
    }
    Ok(RelationalCapsuleRebuildInput {
        queries,
        requests_by_revision,
        exact_effects,
        observation_routes,
    })
}

fn build_relational_capsule_forest(
    queries: &[RelExpr],
    boundary_model: &kernel_model::FiniteModel,
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
    factor_mass_seeds: Option<&kernel_query::factor_program::FactorMassSeedCatalog>,
    binding: Option<&kernel_semantics::SchemaBinding>,
) -> Result<kernel_query::RelObservationForest, PhysicalExecutionError> {
    if let Some(binding) = binding {
        if binding.context() != context {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        if let Some(factor_mass_seeds) = factor_mass_seeds {
            kernel_query::RelObservationForest::build_with_factor_mass_seeds_bound(
                queries, boundary_model, binding, registry, factor_mass_seeds,
            )
            .map_err(PhysicalExecutionError::from)
        } else {
            kernel_query::RelObservationForest::build_with_stats_bound(
                queries, boundary_model, binding, registry,
            )
            .map(|(forest, _)| forest)
            .map_err(PhysicalExecutionError::from)
        }
    } else if let Some(factor_mass_seeds) = factor_mass_seeds {
        kernel_query::RelObservationForest::build_with_factor_mass_seeds(
            queries,
            boundary_model,
            context,
            registry,
            factor_mass_seeds,
        )
        .map_err(PhysicalExecutionError::from)
    } else {
        kernel_query::RelObservationForest::build(queries, boundary_model, context, registry)
            .map_err(PhysicalExecutionError::from)
    }
}

struct RelationalCapsuleEmitState<'a> {
    requests_by_revision: &'a mut RelationalCapsuleRequests,
    prefix_result_types: &'a mut BTreeMap<SemanticId, kernel_query::RelType>,
    out: &'a mut RebuiltRelationalCapsules,
}

fn emit_relational_capsule_requests(
    revision: RevisionId,
    forest: &kernel_query::RelObservationForest,
    source_relations: &BTreeSet<SemanticId>,
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
    state: &mut RelationalCapsuleEmitState<'_>,
) -> Result<(), PhysicalExecutionError> {
    let Some(refs) = state.requests_by_revision.remove(&revision) else {
        return Ok(());
    };
    let shared = Arc::new(forest.clone());
    let mut prefixed = BTreeMap::<
        usize,
        (
            kernel_durability::DurableIntentPrefix,
            Vec<(usize, RevisionId, u128, u32, Option<u64>)>,
        ),
    >::new();
    for (root, route_revision, effect_id, observation_id, intent_prefix, origin_epoch) in refs {
        if intent_prefix.is_empty() {
            let capsule = RelCausalCapsule::capture_forest_root(Arc::clone(&shared), root)?;
            state.out.push((
                route_revision,
                effect_id,
                observation_id,
                origin_epoch.map_or_else(|| capsule.clone(), |epoch| {
                    capsule.with_source_issued_transition_epoch692(epoch)
                }),
            ));
            continue;
        }
        let identity = Arc::as_ptr(
            intent_prefix
                .tail()
                .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?,
        ) as usize;
        prefixed
            .entry(identity)
            .or_insert_with(|| (intent_prefix, Vec::new()))
            .1
            .push((root, route_revision, effect_id, observation_id, origin_epoch));
    }

    for (_, (intent_prefix, routes)) in prefixed {
        let mut candidate = forest.clone();
        let mut candidate_revision = revision;
        for segment in intent_prefix.segments_oldest_first() {
            let mut deltas = BTreeMap::new();
            for mutation in segment {
                if !source_relations.contains(&mutation.relation) {
                    continue;
                }
                let result_type = if let Some(cached) = state.prefix_result_types.get(&mutation.relation) {
                    cached.clone()
                } else {
                    let ty = RelExpr::Scan(mutation.relation).typecheck(context, registry)?;
                    state.prefix_result_types.insert(mutation.relation, ty.clone());
                    ty
                };
                let delta = deltas.entry(mutation.relation).or_insert_with(|| RelationDelta {
                    inserted: Vec::new(), removed: Vec::new(), result_type: result_type.clone(),
                });
                if delta.result_type != result_type {
                    return Err(PhysicalExecutionError::InvalidRevisionTransition);
                }
                delta.inserted.extend(mutation.inserted.iter().cloned());
                delta.removed.extend(mutation.removed.iter().cloned());
            }
            candidate_revision = RevisionId::new(
                candidate_revision
                    .raw()
                    .checked_add(1)
                    .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?,
            );
            candidate = if deltas.is_empty() {
                candidate.advance_certified_unaffected_epoch596(candidate_revision, context)?
            } else {
                candidate.candidate_from_relation_deltas_for_revision(
                    candidate_revision, &deltas, context, registry,
                )?.0
            };
        }
        let candidate = Arc::new(candidate);
        for (root, route_revision, effect_id, observation_id, origin_epoch) in routes {
            let capsule = RelCausalCapsule::capture_forest_root(Arc::clone(&candidate), root)?;
            state.out.push((
                route_revision,
                effect_id,
                observation_id,
                origin_epoch.map_or_else(|| capsule.clone(), |epoch| {
                    capsule.with_source_issued_transition_epoch692(epoch)
                }),
            ));
        }
    }
    Ok(())
}

fn rewind_relational_capsule_forest(
    forest: &kernel_query::RelObservationForest,
    effect: &RuntimeHistoryEffect,
    source_relations: &BTreeSet<SemanticId>,
    result_types: &mut BTreeMap<SemanticId, kernel_query::RelType>,
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<Option<(kernel_query::RelObservationForest, usize)>, PhysicalExecutionError> {
    let materialized_mutations = effect.relation_mutations_view();
    let relevant_mutations = materialized_mutations
        .iter()
        .filter(|mutation| source_relations.contains(&mutation.relation))
        .collect::<Vec<_>>();
    if relevant_mutations.is_empty() {
        return Ok(None);
    }
    let mut deltas = BTreeMap::new();
    for mutation in relevant_mutations {
        let result_type = if let Some(cached) = result_types.get(&mutation.relation) {
            cached.clone()
        } else {
            let ty = RelExpr::Scan(mutation.relation).typecheck(context, registry)?;
            result_types.insert(mutation.relation, ty.clone());
            ty
        };
        match deltas.entry(mutation.relation) {
            std::collections::btree_map::Entry::Vacant(entry) => {
                entry.insert(RelationDelta {
                    inserted: mutation.inserted.clone(),
                    removed: mutation.removed.clone(),
                    result_type,
                });
            }
            std::collections::btree_map::Entry::Occupied(mut entry) => {
                if entry.get().result_type != result_type {
                    return Err(PhysicalExecutionError::InvalidRevisionTransition);
                }
                entry.get_mut().inserted.extend(mutation.inserted.clone());
                entry.get_mut().removed.extend(mutation.removed.clone());
            }
        }
    }
    forest
        .rewind_certified_source_epoch_with_stats1149(
            effect.source_revision,
            &deltas,
            context,
            registry,
        )
        .map(Some)
        .map_err(PhysicalExecutionError::from)
}

fn reconstruct_relational_causal_capsules_with_stats_inner(
    boundary_revision: RevisionId,
    boundary_model: &kernel_model::FiniteModel,
    effects_backwards: &[RuntimeHistoryEffect],
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
    factor_mass_seeds: Option<&kernel_query::factor_program::FactorMassSeedCatalog>,
    binding: Option<&kernel_semantics::SchemaBinding>,
) -> Result<
    (
        RebuiltRelationalCapsules,
        RelationalCapsuleRebuildStats,
    ),
    PhysicalExecutionError,
> {
    if effects_backwards.iter().flat_map(|effect| &effect.relational_causal_observations)
        .any(|observation| observation.forest_cohort_receipt732.is_some_and(|receipt|receipt.native_source1160.is_some())) {
        return Err(PhysicalExecutionError::InvalidRevisionTransition);
    }
    let cohorts = effects_backwards.iter()
        .flat_map(|effect| &effect.relational_causal_observations)
        .filter_map(|observation| observation.forest_cohort_receipt732.map(|receipt| receipt.group_commitment))
        .collect::<BTreeSet<_>>();
    if !cohorts.is_empty() {
        let mut group_keys = cohorts.into_iter().map(Some).collect::<BTreeSet<_>>();
        if effects_backwards.iter().any(|effect| effect.relational_causal_observations.iter()
            .any(|observation| observation.forest_cohort_receipt732.is_none())) {
            group_keys.insert(None);
        }
        let mut all = Vec::new();
        let mut combined = RelationalCapsuleRebuildStats::default();
        for group_key in group_keys {
            let mut restricted = effects_backwards.to_vec();
            let mut expected = BTreeMap::new();
            for effect in &mut restricted {
                effect.relational_causal_observations.retain(|observation| {
                    observation.forest_cohort_receipt732.map(|receipt| receipt.group_commitment) == group_key
                });
                if group_key.is_some() {
                    effect.relational_causal_observations.sort_by_key(|observation| {
                        observation.forest_cohort_receipt732.unwrap().root_index
                    });
                    for observation in &mut effect.relational_causal_observations {
                        expected.insert((effect.target_revision, effect.effect_id, observation.observation_id),
                            observation.forest_cohort_receipt732.unwrap());
                        observation.forest_cohort_receipt732 = None;
                    }
                }
            }
            let (rebuilt, stats) = reconstruct_relational_causal_capsules_with_stats_inner(
                boundary_revision, boundary_model, &restricted, context, registry,
                factor_mass_seeds, binding,
            )?;
            for (revision, effect, observation, capsule) in &rebuilt {
                if let Some(receipt) = expected.get(&(*revision, *effect, *observation)) {
                    let (_, root, count, node, nodes) = capsule.forest_source_route732()
                        .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
                    if (root, count, node, nodes) != (
                        receipt.root_index as usize, receipt.root_count as usize,
                        receipt.root_node as usize, receipt.node_count as usize,
                    ) { return Err(PhysicalExecutionError::InvalidRevisionTransition); }
                }
            }
            combined.unique_lineages += stats.unique_lineages;
            combined.root_occurrences += stats.root_occurrences;
            combined.unique_nodes += stats.unique_nodes;
            combined.fanout_edges += stats.fanout_edges;
            combined.exact_effects_scanned += stats.exact_effects_scanned;
            combined.effect_delta_maps_built += stats.effect_delta_maps_built;
            combined.forest_rewinds += stats.forest_rewinds;
            combined.node_transitions += stats.node_transitions;
            combined.observation_routes += stats.observation_routes;
            all.extend(rebuilt);
        }
        return Ok((all, combined));
    }
    let mut input = collect_relational_capsule_rebuild_input(effects_backwards)?;
    if input.queries.is_empty() {
        return Ok((
            Vec::new(),
            RelationalCapsuleRebuildStats {
                exact_effects_scanned: input.exact_effects.len(),
                ..RelationalCapsuleRebuildStats::default()
            },
        ));
    }

    let mut forest = build_relational_capsule_forest(
        &input.queries,
        boundary_model,
        context,
        registry,
        factor_mass_seeds,
        binding,
    )?;
    forest.bind_revision(boundary_revision)?;
    let source_relations = input
        .queries
        .iter()
        .flat_map(RelExpr::scan_relations)
        .collect::<BTreeSet<_>>();
    let mut stats = RelationalCapsuleRebuildStats {
        unique_lineages: input.queries.len(),
        root_occurrences: forest.root_count(),
        unique_nodes: forest.unique_node_count(),
        fanout_edges: forest.fanout_edge_count(),
        exact_effects_scanned: input.exact_effects.len(),
        observation_routes: input.observation_routes,
        ..RelationalCapsuleRebuildStats::default()
    };
    let mut out = Vec::new();
    let mut prefix_result_types = BTreeMap::<SemanticId, kernel_query::RelType>::new();
    let mut result_types = BTreeMap::<SemanticId, kernel_query::RelType>::new();
    let mut world_revision = boundary_revision;
    emit_relational_capsule_requests(
        world_revision,
        &forest,
        &source_relations,
        context,
        registry,
        &mut RelationalCapsuleEmitState {
            requests_by_revision: &mut input.requests_by_revision,
            prefix_result_types: &mut prefix_result_types,
            out: &mut out,
        },
    )?;

    for effect in input.exact_effects {
        if effect.target_revision != world_revision {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        if let Some((rewound, visited_nodes)) = rewind_relational_capsule_forest(
            &forest,
            effect,
            &source_relations,
            &mut result_types,
            context,
            registry,
        )? {
            stats.effect_delta_maps_built += 1;
            stats.forest_rewinds += 1;
            stats.node_transitions = stats
                .node_transitions
                .checked_add(visited_nodes)
                .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
            forest = rewound;
        } else {
            forest = forest.rewind_certified_unaffected_epoch594(effect.source_revision, context)?;
        }
        world_revision = effect.source_revision;
        emit_relational_capsule_requests(
            world_revision,
            &forest,
            &source_relations,
            context,
            registry,
            &mut RelationalCapsuleEmitState {
                requests_by_revision: &mut input.requests_by_revision,
                prefix_result_types: &mut prefix_result_types,
                out: &mut out,
            },
        )?;
    }
    if !input.requests_by_revision.is_empty() {
        return Err(PhysicalExecutionError::InvalidRevisionTransition);
    }
    Ok((out, stats))
}

#[cfg(test)]
mod causal_group_index_compression_tests {
    use super::*;

    fn indexed_shape(field_count: usize) -> (usize, usize, usize) {
        let mut index = RuntimeHistoricalDerivedIndex::default();
        let relation = SemanticId::new(0x4840);
        let owner = kernel_types::EntityId::new(0x4841);
        let observed_fields = (0..field_count)
            .map(|offset| {
                (
                    SemanticId::new(0x5000 + offset as u128),
                    Value::I64(i64::try_from(offset).expect("fixture value fits i64")),
                )
            })
            .collect::<BTreeMap<_, _>>();
        index.index_causal_observation_groups(
            RevisionId::new(2),
            0x4842,
            [RuntimeJointCausalObservationGroup {
                group_id: 7,
                relation,
                owner,
                observed_fields,
                predicate: kernel_schema::SemanticRuleExpr::True,
            }],
        );

        let payload_count = index.joint_observation_groups.len();
        let payload_fields = index
            .joint_observation_groups
            .values()
            .map(|group| group.observed_fields.len())
            .sum::<usize>();
        let route_refs = index
            .observations
            .values()
            .flat_map(kernel_persistent::PersistentOrdMap::values)
            .map(|observation| observation.joint_group_ids.len())
            .sum::<usize>();
        (payload_count, payload_fields, route_refs)
    }

    #[test]
    fn p484_joint_group_index_interns_payload_once_and_scales_linearly() {
        for field_count in [8usize, 64, 512] {
            let (payload_count, payload_fields, route_refs) = indexed_shape(field_count);
            assert_eq!(payload_count, 1, "field_count={field_count}");
            assert_eq!(payload_fields, field_count, "field_count={field_count}");
            assert_eq!(route_refs, field_count * 2, "field_count={field_count}");
        }
    }
}

#[cfg(test)]
mod p486_relational_capsule_index_tests {
    use super::*;
    use kernel_model::FiniteModel;
    use kernel_schema::{
        RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment,
        TypeExpr,
    };
    use kernel_semantics::{EquivalenceModule, SemanticRegistry};
    use kernel_types::{SchemaRevisionId, SemanticEnvId};

    fn capsule() -> (RelCausalCapsule, SemanticId) {
        let equivalence = SemanticId::new(0x4860);
        let relation = SemanticId::new(0x4861);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1));
        environment.pin_module(equivalence, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(1));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![equivalence],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let mut model = FiniteModel::default();
        model.relations.insert(relation, Vec::new());
        let mut maintained =
            MaterializedRelPlanState::build(&RelExpr::Scan(relation), &model, &context, &registry)
                .unwrap();
        maintained.bind_revision(RevisionId::new(10)).unwrap();
        (RelCausalCapsule::capture(&maintained).unwrap(), relation)
    }

    #[test]
    fn cont731_multiple_forest_cohorts_intern_by_exact_continuation_not_query() {
        let relation = SemanticId::new(0x7311);
        let equivalence = SemanticId::new(0x7312);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(731));
        environment.pin_module(equivalence, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(731));
        schema.define_relation(RelationDef {
            id: relation,
            columns: vec![TypeExpr::Scalar(ScalarType::I64)],
            semantics: RelationSemantics::Bag { column_equivalences: vec![equivalence] },
        }).unwrap();
        let context = SemanticContext { schema, environment };
        let mut model = FiniteModel::default();
        model.relations.insert(relation, vec![vec![Value::I64(7)]]);
        let scan = RelExpr::Scan(relation);
        let filtered = RelExpr::FilterEqConst {
            input: Box::new(scan.clone()), column: 0,
            value: Value::I64(7), equivalence,
        };
        let build = |queries: &[RelExpr]| {
            let (mut forest, _) = kernel_query::RelObservationForest::build_with_stats(
                queries, &model, &context, &registry,
            ).unwrap();
            forest.bind_revision(RevisionId::new(731)).unwrap();
            Arc::new(forest)
        };
        let first = RelCausalCapsule::capture_forest_root(
            build(&[scan.clone(), filtered.clone()]), 0,
        ).unwrap();
        let second = RelCausalCapsule::capture_forest_root(
            build(&[filtered, scan]), 1,
        ).unwrap();
        assert_eq!(first.query(), second.query());
        assert_eq!(first.revision(), second.revision());
        assert_ne!(first, second);
        let mut history = RuntimeHistoricalDerivedIndex::default();
        history.index_relational_causal_capsule(
            RevisionId::new(732), 73101, 1, &first,
        ).unwrap();
        history.index_relational_causal_capsule(
            RevisionId::new(732), 73102, 2, &first,
        ).unwrap();
        history.index_relational_causal_capsule(
            RevisionId::new(732), 73103, 3, &second,
        ).unwrap();
        assert_eq!(history.relational_capsules.len(), 2);
        assert_eq!(history.relational_capsule_keys.len(), 1);
        assert_eq!(history.relational_observations.len(), 3);
        assert_ne!(history.relational_observations
            .get(&RuntimeRelationalObservationRef { effect_id: 73101, observation_id: 1 }),
            history.relational_observations
            .get(&RuntimeRelationalObservationRef { effect_id: 73103, observation_id: 3 }));

        let mut retained = RuntimeRetainedEpochIndex::default();
        retained.index_relational_causal_capsule(
            RevisionId::new(732), 73101, 1, &first,
        ).unwrap();
        retained.index_relational_causal_capsule(
            RevisionId::new(732), 73103, 3, &second,
        ).unwrap();
        let mut reversed = RuntimeRetainedEpochIndex::default();
        reversed.index_relational_causal_capsule(
            RevisionId::new(732), 73103, 3, &second,
        ).unwrap();
        reversed.index_relational_causal_capsule(
            RevisionId::new(732), 73101, 1, &first,
        ).unwrap();
        assert!(retained.certifies_rebuilt_observations691(&reversed, &registry));
        let mut swapped = RuntimeRetainedEpochIndex::default();
        swapped.index_relational_causal_capsule(
            RevisionId::new(732), 73103, 3, &first,
        ).unwrap();
        swapped.index_relational_causal_capsule(
            RevisionId::new(732), 73101, 1, &second,
        ).unwrap();
        assert!(!retained.certifies_rebuilt_observations691(&swapped, &registry));
        assert_eq!(retained.relational_capsules.len(), 2);
        assert_eq!(retained.relational_observations.len(), 2);
    }

    #[test]
    fn cont1151_cold_scalar_and_joint_observation_parity() {
        let owner = kernel_types::EntityId::new(1151001);
        let field = SemanticId::new(1151002);
        let relation = SemanticId::new(1151003);
        let revision = RevisionId::new(1151);
        let coordinate = RuntimeHistoryCoordinate::Field { owner, field };
        let mut pinned = RuntimeRetainedEpochIndex::default();
        let mut timeline = PersistentOrdMap::default();
        timeline.insert(revision, RuntimeIndexedCausalObservation { effect_id:1151004,
            exact_value:Some(Value::I64(7)), preservation_rule:Some(kernel_schema::SemanticRuleExpr::True), joint_group_ids:Vec::new() });
        pinned.observations.insert(coordinate.clone(), timeline);
        let group = RuntimeJointCausalObservationGroup { group_id:1, relation, owner,
            observed_fields:BTreeMap::from([(field, Value::I64(7))]), predicate:kernel_schema::SemanticRuleExpr::True };
        pinned.index_causal_observation_groups(revision, 1151004, [group]);
        let registry = SemanticRegistry::default();
        let rebuilt = pinned.clone();
        assert!(pinned.certifies_rebuilt_observations691(&rebuilt, &registry));
        let mut missing = rebuilt.clone();
        missing.observations.remove(&coordinate);
        assert!(!pinned.certifies_rebuilt_observations691(&missing, &registry));
        let mut changed = rebuilt.clone();
        let mut group = changed.joint_observation_groups.get(&(1151004, 1)).unwrap().clone();
        group.observed_fields.insert(field, Value::I64(8));
        changed.joint_observation_groups.insert((1151004, 1), group);
        assert!(!pinned.certifies_rebuilt_observations691(&changed, &registry));
        let mut changed_value = rebuilt;
        let mut timeline = changed_value.observations.get(&coordinate).unwrap().clone();
        let mut observation = timeline.get(&revision).unwrap().clone();
        observation.exact_value = Some(Value::I64(8));
        timeline.insert(revision, observation);
        changed_value.observations.insert(coordinate, timeline);
        assert!(!pinned.certifies_rebuilt_observations691(&changed_value, &registry));
    }

    #[test]
    fn p486_hot_relation_routes_compact_refs_to_one_interned_capsule() {
        let (capsule, relation) = capsule();
        let mut index = RuntimeHistoricalDerivedIndex::default();
        for observation_id in 0..1024u32 {
            index
                .index_relational_causal_capsule(
                    RevisionId::new(11),
                    0x4862 + u128::from(observation_id),
                    observation_id,
                    &capsule,
                )
                .unwrap();
        }
        assert_eq!(index.relational_capsules.len(), 1);
        assert_eq!(index.relational_capsule_keys.len(), 1);
        assert_eq!(index.relational_observations.len(), 1024);
        let timeline = index.relational_routes.get(&relation).unwrap();
        assert_eq!(timeline.len(), 1);
        assert_eq!(timeline.get(&RevisionId::new(11)).unwrap().len(), 1024);
    }
}

#[cfg(test)]
mod p488_relational_capsule_rebuild_scaling_tests {
    use super::*;
    use kernel_durability::DurableRelationalCausalObservation;
    use kernel_model::FiniteModel;
    use kernel_schema::{
        RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment,
        TypeExpr,
    };
    use kernel_semantics::{EquivalenceModule, SemanticRegistry};
    use kernel_types::{SchemaRevisionId, SemanticEnvId};

    fn context() -> (
        SemanticContext,
        SemanticRegistry,
        SemanticId,
        SemanticId,
        SemanticId,
    ) {
        let equivalence = SemanticId::new(0x4880);
        let hot = SemanticId::new(0x4881);
        let cold = SemanticId::new(0x4882);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(0x4880));
        environment.pin_module(equivalence, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(0x4880));
        for relation in [hot, cold] {
            schema
                .define_relation(RelationDef {
                    id: relation,
                    columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                    semantics: RelationSemantics::Bag {
                        column_equivalences: vec![equivalence],
                    },
                })
                .unwrap();
        }
        (
            SemanticContext {
                schema,
                environment,
            },
            registry,
            equivalence,
            hot,
            cold,
        )
    }

    #[test]
    #[allow(
        clippy::too_many_lines,
        reason = "Keep the complete operator or protocol case analysis together."
    )]
    fn p488_reopen_rebuild_sweeps_history_once_and_rewinds_only_semantically_affected_lineages() {
        let (context, registry, equivalence, hot, cold) = context();
        let query_count = 64usize;
        let history_depth = 128usize;
        let hot_stride = 32usize;
        let boundary = RevisionId::new(20_000);
        let oldest = RevisionId::new(boundary.raw() - history_depth as u64);

        let mut model = FiniteModel::default();
        let mut hot_rows = Vec::new();
        let mut cold_rows = Vec::new();
        let mut effects = Vec::with_capacity(history_depth);
        for offset in 0..history_depth {
            let target = RevisionId::new(boundary.raw() - offset as u64);
            let source = RevisionId::new(target.raw() - 1);
            let is_hot = offset % hot_stride == 0;
            let relation = if is_hot { hot } else { cold };
            let row = vec![Value::I64(100_000 + i64::try_from(offset).expect("fixture value fits i64"))];
            if is_hot {
                hot_rows.push(row.clone());
            } else {
                cold_rows.push(row.clone());
            }
            let relational_causal_observations = if offset == 0 {
                (0..query_count)
                    .map(|query| DurableRelationalCausalObservation {
            forest_cohort_receipt732: None,
                        observation_id: u32::try_from(query).expect("fixture observation id fits u32"),
                        observed_revision: oldest,
                        intent_prefix: kernel_durability::DurableIntentPrefix::empty(),
                        source_transition_epoch: None,
                        plan_factor_count_commitment700: None,
            multi_root_count_receipt703: None,
            mixed_count_sum_receipt707: None,
                        query: RelExpr::FilterEqConst {
                            input: Box::new(RelExpr::Scan(hot)),
                            column: 0,
                            value: Value::I64(i64::try_from(query).expect("fixture value fits i64")),
                            equivalence,
                        },
                    })
                    .collect()
            } else {
                Vec::new()
            };
            effects.push(RuntimeHistoryEffect {
                effect_id: 0x4880_0000 + offset as u128,
                prerequisites: Vec::new(),
                transaction_id: ClientTransactionId::new(0x4880_0000 + offset as u128),
                source_revision: source,
                target_revision: target,
                kind: RuntimeHistoryEffectKind::RelationData,
                reversibility: RuntimeHistoryReversibility::ExactPlanInverse,
                carrier_effect: None,
                relation_mutations: vec![RuntimeHistoryRelationMutation {
                    relation,
                    inserted: vec![row],
                    removed: Vec::new(),
                    object_field_writes: Vec::new(),
                    authorization: kernel_durability::DurableRelationAuthorization::default(),
                }],
                model_delta: None,
                model_complement: None,
                semantic_change: None,
                schema_migration_program: None,
                causal_observations: Vec::new(),
                causal_observation_values: BTreeMap::new(),
                causal_observation_predicates: BTreeMap::new(),
                causal_observation_groups: Vec::new(),
                relational_causal_observations,
            });
        }
        model.relations.insert(hot, hot_rows);
        model.relations.insert(cold, cold_rows);

        let (capsules, stats) = reconstruct_relational_causal_capsules_with_stats(
            boundary,
            &model,
            &effects,
            &context,
            &registry,
        )
        .unwrap();
        let hot_effects = history_depth.div_ceil(hot_stride);
        assert_eq!(capsules.len(), query_count);
        assert_eq!(stats.unique_lineages, query_count);
        assert_eq!(stats.exact_effects_scanned, history_depth);
        assert_eq!(stats.effect_delta_maps_built, hot_effects);
        assert_eq!(stats.observation_routes, query_count);
        assert_eq!(stats.root_occurrences, query_count);
        assert_eq!(stats.unique_nodes, query_count + 1);
        assert_eq!(stats.fanout_edges, query_count);
        assert_eq!(stats.forest_rewinds, hot_effects);
        assert_eq!(
            stats.node_transitions, hot_effects,
            "P493 equality-family dispatch proves these hot rows miss every root without transitioning 64 stateless filter cells"
        );
        assert!(stats.node_transitions < (query_count * 2) * history_depth);

        let capsule_refs = capsules
            .iter()
            .map(|(_, _, _, capsule)| capsule)
            .collect::<Vec<_>>();
        let probe_delta = RelationDelta {
            inserted: vec![vec![Value::I64(7)]],
            removed: Vec::new(),
            result_type: RelExpr::Scan(hot).typecheck(&context, &registry).unwrap(),
        };
        let (_, plan_count) = RelCausalCapsule::impact_many_relation_deltas_with_stats(
            &capsule_refs,
            &BTreeMap::from([(hot, probe_delta)]),
            &context,
            &registry,
        )
        .unwrap();
        assert_eq!(
            plan_count, 1,
            "all reconstructed observation roots at one frontier must share one forest plan"
        );
    }
}

#[cfg(test)]
mod cont129_atomic_history_patch_tests {
    use super::*;

    fn oracle_index(
        index: &mut RuntimeHistoricalDerivedIndex,
        revision: RevisionId,
        effect_id: u128,
        footprint: RuntimeHistoryFootprint,
    ) {
        index.exact_effects.insert(revision, effect_id);
        for (coordinate, action) in footprint.writes {
            let mut timeline = index.writes.get(&coordinate).cloned().unwrap_or_default();
            timeline.insert(revision, action);
            index.writes.insert(coordinate, timeline);
        }
    }

    fn coordinate(n: u32) -> RuntimeHistoryCoordinate {
        RuntimeHistoryCoordinate::RelationClass {
            relation: SemanticId::new(0x129),
            canonical_key: HistoryCanonicalKey1064::from_bytes(&n.to_be_bytes()),
        }
    }

    #[test]
    fn cont1707_owner_sharing_exact_actions_and_old_pin(){
        use HistoryFixedScope1703 as S;
        use RewriteActionLaw as A;
        let scopes=[S::LifecycleEntity,S::LifecycleRoot,S::Field(SemanticId::new(1)),
            S::ObjectField(SemanticId::new(2),SemanticId::new(1))];
        let mut writes=PersistentOrdMap::default();
        let mut oracle=BTreeMap::new();
        let mut first=None;
        for revision in 1..=5{
            let r=RevisionId::new(revision);
            let mut rosters=BTreeMap::new();
            for (i,&scope) in scopes.iter().enumerate(){
                let mut edits=Vec::new_in(cfmd_allocator::HistoryScratchAllocation);
                let keys:Vec<u128>=match revision{
                    1=>(1..=4096).collect(),
                    2=>(2048..=2222).collect(),
                    3=>vec![199,209,4096],
                    4=>(12000..=12064).collect(),
                    _=>vec![1,199,4096],
                };
                for k in keys{
                    let action=match (i,revision,k) {
                        (0,3,199)=>A::EnsureAbsent,
                        (0|1,_,_)=>A::EnsurePresent,
                        _=>A::Opaque,
                    };
                    oracle.insert((scope,k,r),action.clone());
                    edits.push((k,action));
                }
                rosters.insert(scope,edits);
            }
            apply_fixed_history_rosters1707(&mut writes,r,rosters);
            let [a,b,c,d]=scopes.map(|key|writes.get(&key).unwrap());
            assert!(c.shares_root_with(d));
            assert!(!a.shares_root_with(c));
            assert_eq!(a.shares_root_with(b),revision<=2);
            if revision==1{
                let sum=a.audit_requested_owners1665(&mut BTreeSet::new(), |_|true)
                    +b.audit_requested_owners1665(&mut BTreeSet::new(), |_|true);
                let mut pages=BTreeSet::new();
                let unique=a.audit_requested_owners1665(&mut pages, |_|true)
                    +b.audit_requested_owners1665(&mut pages, |_|true);
                assert!(unique>100_000);
                assert_eq!(sum,unique*2);
                println!("CONT1707 retained distinct exact lane owners {sum} -> {unique} B (4096 coordinates, one exact equal act roster)");
                first=Some(writes.clone());
            }
            for (&(scope,key,rev),expected) in &oracle{
                let got=writes.get(&scope).unwrap().get(&key).unwrap();
                assert_eq!(got.get(&rev).as_ref(),Some(expected));
                if rev.raw()==1{
                    let before=first.as_ref().unwrap().get(&scope).unwrap().get(&key).unwrap();
                    assert_eq!(before.len(),1);
                    assert_eq!(before.get(&rev).as_ref(),Some(expected));
                }
            }
        }
        let pinned=first.unwrap();
        assert_eq!(pinned.get(&scopes[0]).unwrap().len(),4096);
        assert!(pinned.get(&scopes[0]).unwrap().shares_root_with(pinned.get(&scopes[1]).unwrap()));
    }

    #[test]
    fn cont1703_partition_is_injective_and_preserves_every_original_timeline(){
        // External oracle deliberately retains the original full-coordinate
        // BTreeMap, not the new in-memory projection. Identical low bits
        // appear in every domain and under different parents/fields.
        use RuntimeHistoryCoordinate::*;
        let id=kernel_types::EntityId::new;
        let sid=SemanticId::new;
        let mut candidate=RuntimeHistoricalDerivedIndex::default();
        let mut oracle=BTreeMap::<RuntimeHistoryCoordinate,BTreeMap<RevisionId,RewriteActionLaw>>::new();
        let mut coordinates=std::collections::BTreeSet::new();
        for n in 0..73u128{
            for m in [0u128,7,u128::MAX]{
                coordinates.extend([
                    RelationClass{relation:sid(m),canonical_key:HistoryCanonicalKey1064::from_bytes(&n.to_le_bytes())},
                    CarrierPresence{carrier:sid(n)}, CarrierMember{carrier:sid(m),entity:id(n)},
                    Field{field:sid(m),owner:id(n)}, ObjectField{relation:sid(m),owner:id(n),field:sid(1)},
                    ObjectField{relation:sid(m),owner:id(n),field:sid(2)},
                    LifecycleEntity{entity:id(n)},LifecycleRoot{entity:id(n)},
                    KeepsAlivePresence{parent:id(n)}, KeepsAliveEdge{parent:id(m),child:id(n)}, KeepsAliveEdge{parent:id(n),child:id(m)}
                ]);
            }
        }
        let coords:Vec<_>=coordinates.into_iter().collect();
        for year in [1u64,5,9,13,17,21,25,29,33,37,41,45]{
            let before=candidate.clone();
            let revision=RevisionId::new(year);
            let mut footprint=RuntimeHistoryFootprint::default();
            for (i,key) in coords.iter().enumerate(){
                if (i as u64+year)%5==0{continue;}
                let action=match (i+year as usize)%5 {
                    0=>RewriteActionLaw::EnsurePresent,1=>RewriteActionLaw::EnsureAbsent,
                    2=>RewriteActionLaw::CommutativeAdd{algebra:sid(i as u128)},
                    3=>RewriteActionLaw::IdempotentAssign{semantic_value:sid(i as u128)},
                    _=>RewriteActionLaw::Opaque,
                };
                oracle.entry(key.clone()).or_default().insert(revision,action.clone());
                footprint.writes.insert(key.clone(),action);
            }
            candidate.index_exact_effect(revision,u128::from(year)*41,footprint).unwrap();
            assert_eq!(candidate.writes.timelines1703().count(),oracle.len());
            for (key,timeline) in &oracle{
                let got=candidate.writes.get(key).unwrap();
                assert_eq!(got.len(),timeline.len());
                for (rank,(r,a)) in timeline.iter().enumerate(){
                    assert_eq!(got.key_at_rank(rank),Some(r));
                    assert_eq!(got.get(r).as_ref(),Some(a));
                    let indexed=got.get_indexed(r,&candidate.exact_effects).unwrap();
                    assert_eq!(indexed.effect_id,u128::from(r.raw())*41);
                    assert_eq!(&indexed.action,a);
                    if *r!=revision{assert_eq!(before.writes.get(key).unwrap().get(r).as_ref(),Some(a));}
                }
            }
        }
        assert_eq!(std::mem::size_of::<u128>(),16);
        assert!(std::mem::size_of::<HistoryCanonicalKey1064>()<std::mem::size_of::<RuntimeHistoryCoordinate>());
    }

    #[test]
    fn cont1064_canonical_key_shares_payload_and_preserves_durable_bytes() {
        for bytes in [vec![], vec![0], vec![0, 255, 1], (0..=255).collect()] {
            let key = HistoryCanonicalKey1064::from_bytes(&bytes);
            let shared = key.clone();
            assert_eq!(key.as_bytes().as_ptr(), shared.as_bytes().as_ptr());
            assert_eq!(key.as_bytes(), bytes.as_slice());
            let coordinate = RuntimeHistoryCoordinate::RelationClass {
                relation: SemanticId::new(u128::MAX), canonical_key: key,
            };
            let encoded = durable_causal_observation_coordinate(&coordinate);
            assert!(matches!(&encoded, kernel_durability::DurableCausalObservationCoordinate::RelationClass { canonical_key, .. } if canonical_key.as_ref() == bytes.as_slice()));
            assert_eq!(runtime_causal_observation_coordinate(&encoded), coordinate);
            assert_eq!(shared, HistoryCanonicalKey1064::from_bytes(&bytes));
        }
        assert!(HistoryCanonicalKey1064::from_bytes(&[0, 255]) < HistoryCanonicalKey1064::from_bytes(&[1]));
        assert!(std::mem::size_of::<PackedHistoryAction1064>() < std::mem::size_of::<RuntimeIndexedHistoryAction>());
    }

    #[test]
    fn cont1067_model_footprint_capacity_matches_actual_emissions() {
        use kernel_durability::{DurableCarrierPatch, DurableFieldPatch, DurableKeepsAlivePatch};
        let a = kernel_types::EntityId::new(1);
        let b = kernel_types::EntityId::new(2);
        let delta = DurableModelDelta::from_parts(kernel_durability::DurableModelDeltaFields {
            carriers: vec![DurableCarrierPatch { carrier: SemanticId::new(10),
                target_present: true, inserted: (vec![a]).into(), removed: (vec![b]).into()}],
            fields: vec![DurableFieldPatch { field: SemanticId::new(20), owner: a, value: None }],
            lifecycle_entities_inserted: (vec![a]).into(), lifecycle_entities_removed: (vec![b]).into(),
            lifecycle_roots_inserted: (vec![a]).into(), lifecycle_roots_removed: (vec![b]).into(),
            lifecycle_keeps_alive: vec![DurableKeepsAlivePatch { parent: a,
                target_present: true, inserted: vec![b], removed: vec![a] }],
        });
        let capacity = model_history_action_count1067(&delta);
        let mut batch = RuntimeHistoryActionBatch1060::with_capacity(capacity);
        let mut oracle = RuntimeHistoryFootprint::default();
        add_model_delta_footprint(&mut batch, &delta, None);
        add_model_delta_footprint(&mut oracle.writes, &delta, None);
        assert_eq!(capacity, 11);
        assert_eq!(batch.0.len(), capacity);
        assert_eq!(batch.0.capacity(), capacity);
        let actions = batch.finish();
        assert_eq!(actions.len(), oracle.writes.len());
        assert!(actions.iter().zip(&oracle.writes).all(|((k, v), (ok, ov))| k == ok && v == ov));
    }

    #[test]
    fn cont1060_history_action_batch_matches_map_fold_and_retains_interleaved_timelines() {
        let mut candidate = RuntimeHistoricalDerivedIndex::default();
        let mut oracle = RuntimeHistoricalDerivedIndex::default();
        for revision in 1..=32u64 {
            let before = candidate.clone();
            let expected_before = oracle.clone();
            let mut batch = RuntimeHistoryActionBatch1060::new();
            let mut footprint = RuntimeHistoryFootprint::default();
            for i in 0..128u32 {
                let n = ((revision as u32 * 97 + i * 11) % 1024) + 1;
                for key in [coordinate(n), RuntimeHistoryCoordinate::LifecycleEntity {
                    entity: kernel_types::EntityId::new(u128::from(n)),
                }, RuntimeHistoryCoordinate::CarrierMember {
                    carrier: SemanticId::new(0x1060), entity: kernel_types::EntityId::new(u128::from(n)),
                }] {
                    for action in [RewriteActionLaw::EnsurePresent, if i % 4 == 0 {
                        RewriteActionLaw::EnsureAbsent
                    } else { RewriteActionLaw::EnsurePresent }] {
                        insert_runtime_history_action(&mut batch, key.clone(), action.clone());
                        insert_runtime_history_action(&mut footprint.writes, key.clone(), action);
                    }
                }
            }
            let actions = batch.finish();
            assert_eq!(actions.len(), footprint.writes.len());
            assert!(actions.iter().zip(&footprint.writes).all(|((a,b),(k,v))| a == k && b == v));
            let target = RevisionId::new(revision);
            let effect = u128::from(revision) + 1000;
            oracle_index(&mut oracle, target, effect, footprint);
            candidate.index_exact_actions1060(target, effect, actions).unwrap();
            assert_eq!(candidate, oracle);
            assert_eq!(before, expected_before);
        }
    }

    #[test]
    fn cont129_atomic_history_patch_matches_sequential_oracle_and_retains_roots() {
        for width in [0u32, 1, 17, 512] {
            let mut candidate = RuntimeHistoricalDerivedIndex::default();
            let mut oracle = RuntimeHistoricalDerivedIndex::default();
            for revision in [2u64, 3, 5, 8] {
                let before = candidate.clone();
                let retained_values = (0..width)
                    .map(|key| before.writes.get(&coordinate(key)).cloned())
                    .collect::<Vec<_>>();
                let mut footprint = RuntimeHistoryFootprint::default();
                for key in 0..width {
                    if revision != 2 && key % 3 == 2 {
                        continue;
                    }
                    let action = if revision % 2 == 0 {
                        RewriteActionLaw::EnsurePresent
                    } else {
                        RewriteActionLaw::Opaque
                    };
                    footprint.writes.insert(coordinate(key), action);
                }
                let target = RevisionId::new(revision);
                let effect_id = u128::from(revision) + 100;
                oracle_index(&mut oracle, target, effect_id, footprint.clone());
                candidate.index_exact_effect(target, effect_id, footprint).unwrap();
                assert_eq!(candidate, oracle, "width={width}, revision={revision}");
                for (key, stored) in retained_values.into_iter().enumerate() {
                    assert_eq!(
                        before.writes.get(&coordinate(key as u32)),
                        stored.as_ref(),
                        "old immutable history timeline changed"
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod cont134_inline_history_timeline_tests {
    use super::*;

    #[test]
    fn inline_history_timeline_matches_persistent_oracle_and_retains_snapshots() {
        let mut optimized = RuntimeIndexedHistoryTimeline::default();
        let mut oracle = PersistentOrdMap::default();
        let mut exact_effects = PersistentOrdMap::default();
        for revision in [10, 10, 4, 16, 2, 16, 30, 21, 3, 1, 5, 18, 9, 21] {
            let retained = optimized.clone();
            let retained_effects = exact_effects.clone();
            let observed = (0..optimized.len())
                .map(|rank| {
                    let key = *optimized.key_at_rank(rank).unwrap();
                    (key, optimized.get_indexed(&key, &exact_effects).unwrap())
                })
                .collect::<Vec<_>>();
            let key = RevisionId::new(revision);
            let action = RuntimeIndexedHistoryAction {
                effect_id: u128::MAX - u128::from(revision),
                action: match revision % 5 {
                    0 => RewriteActionLaw::EnsurePresent,
                    1 => RewriteActionLaw::EnsureAbsent,
                    2 => RewriteActionLaw::Opaque,
                    3 => RewriteActionLaw::IdempotentAssign { semantic_value: SemanticId::new(u128::MAX - u128::from(revision)) },
                    _ => RewriteActionLaw::CommutativeAdd { algebra: SemanticId::new((1u128 << 100) + u128::from(revision)) },
                },
            };
            exact_effects.insert(key, action.effect_id);
            optimized.insert(key, action.action.clone());
            oracle.insert(key, action);
            assert_eq!(optimized.len(), oracle.len());
            for query in 0..35 {
                let key = RevisionId::new(query);
                assert_eq!(optimized.get_indexed(&key, &exact_effects), oracle.get(&key).cloned());
                assert_eq!(optimized.rank_before(&key), oracle.rank_before(&key));
            }
            for rank in 0..optimized.len() + 2 {
                assert_eq!(optimized.key_at_rank(rank), oracle.key_at_rank(rank));
            }
            for (old_key, old_action) in observed {
                assert_eq!(retained.get_indexed(&old_key, &retained_effects), Some(old_action));
            }
        }
    }

    #[test]
    fn cont1067_history_effect_identity_has_one_revision_owner() {
        let mut current = RuntimeHistoricalDerivedIndex::default();
        let coordinate = RuntimeHistoryCoordinate::LifecycleEntity {
            entity: kernel_types::EntityId::new(1),
        };
        let revision = RevisionId::new(2);
        let id = (1_u128 << 117) + 43;
        let mut footprint = RuntimeHistoryFootprint::default();
        footprint.writes.insert(coordinate.clone(), RewriteActionLaw::EnsurePresent);
        current.index_exact_effect(revision, id, footprint).unwrap();
        let retained = current.clone();
        let mut footprint = RuntimeHistoryFootprint::default();
        footprint.writes.insert(coordinate.clone(), RewriteActionLaw::EnsureAbsent);
        current.index_exact_effect(RevisionId::new(3), id + 1, footprint).unwrap();
        let actions = current.actions_after(RevisionId::new(1), &coordinate);
        assert_eq!(actions, vec![
            RuntimeIndexedHistoryAction { effect_id: id, action: RewriteActionLaw::EnsurePresent },
            RuntimeIndexedHistoryAction { effect_id: id + 1, action: RewriteActionLaw::EnsureAbsent },
        ]);
        assert_eq!(retained.actions_after(RevisionId::new(1), &coordinate), actions[..1]);
        assert!(std::mem::size_of::<PackedHistoryAction1064>() <= 17);
    }

    #[test]
    fn cont1067_history_rejects_rebinding_revision_identity() {
        let mut current = RuntimeHistoricalDerivedIndex::default();
        let revision = RevisionId::new(2);
        current.index_exact_effect(revision, 1, RuntimeHistoryFootprint::default()).unwrap();
        let retained = current.clone();
        assert!(matches!(current.index_exact_effect(revision, 2, RuntimeHistoryFootprint::default()),
            Err(PhysicalExecutionError::InvalidRevisionTransition)));
        assert_eq!(current, retained);
    }

    #[test]
    fn cont1067_retained_history_rejects_missing_revision_foreign_key() {
        let mut timeline = RuntimeIndexedHistoryTimeline::default();
        let mut effects = PersistentOrdMap::default();
        for revision in 1..=20 {
            let key = RevisionId::new(revision);
            timeline.insert(key, RewriteActionLaw::Opaque);
            assert!(!timeline.all_revisions_admitted(&effects));
            effects.insert(key, u128::from(revision));
            assert!(timeline.all_revisions_admitted(&effects));
        }
    }

    #[test]
    fn single_coordinate_history_remains_inline_until_second_distinct_revision() {
        let mut timeline = RuntimeIndexedHistoryTimeline::default();
        let first = RewriteActionLaw::EnsurePresent;
        timeline.insert(RevisionId::new(10), first.clone());
        assert!(matches!(timeline, RuntimeIndexedHistoryTimeline::One { .. }));
        timeline.insert(RevisionId::new(10), first);
        assert!(matches!(timeline, RuntimeIndexedHistoryTimeline::One { .. }));
        let retained = timeline.clone();
        timeline.insert(
            RevisionId::new(11),
            RewriteActionLaw::Opaque,
        );
        assert!(matches!(timeline, RuntimeIndexedHistoryTimeline::Short(_)));
        assert!(matches!(retained, RuntimeIndexedHistoryTimeline::One { .. }));
    }
}

#[cfg(test)]
mod cont209_causal_history_batch_tests {
    use super::*;

    fn fixtures(
        count: usize,
    ) -> (
        Vec<(
            RuntimeHistoryCoordinate,
            Option<Value>,
            Option<kernel_schema::SemanticRuleExpr>,
        )>,
        Vec<RuntimeJointCausalObservationGroup>,
    ) {
        let relation = SemanticId::new(0x2090);
        let owner = kernel_types::EntityId::new(0x2091);
        let mut observations = Vec::new();
        let mut groups = Vec::new();
        for i in 0..count {
            let field = SemanticId::new(0x5000 + u128::try_from(i).unwrap());
            observations.push((
                RuntimeHistoryCoordinate::Field { owner, field },
                Some(Value::I64(i64::try_from(i).unwrap())),
                Some(kernel_schema::SemanticRuleExpr::True),
            ));
            groups.push(RuntimeJointCausalObservationGroup {
                group_id: u32::try_from(i).unwrap(),
                relation,
                owner,
                observed_fields: BTreeMap::from([(field, Value::I64(i64::try_from(i).unwrap()))]),
                predicate: kernel_schema::SemanticRuleExpr::True,
            });
        }
        (observations, groups)
    }

    fn legacy_index(
        index: &mut RuntimeHistoricalDerivedIndex,
        revision: RevisionId,
        effect_id: u128,
        observations: impl IntoIterator<
            Item = (
                RuntimeHistoryCoordinate,
                Option<Value>,
                Option<kernel_schema::SemanticRuleExpr>,
            ),
        >,
        groups: impl IntoIterator<Item = RuntimeJointCausalObservationGroup>,
    ) {
        for (coordinate, exact_value, preservation_rule) in observations {
            let mut timeline = index.observations.get(&coordinate).cloned().unwrap_or_default();
            timeline.insert(revision, RuntimeIndexedCausalObservation {
                effect_id, exact_value, preservation_rule, joint_group_ids: Vec::new(),
            });
            index.observations.insert(coordinate, timeline);
        }
        for group in groups {
            let key = (effect_id, group.group_id);
            if let Some(existing) = index.joint_observation_groups.get(&key) {
                debug_assert_eq!(existing, &group);
            } else {
                index.joint_observation_groups.insert(key, group.clone());
            }
            for field in group.observed_fields.keys() {
                for coordinate in [
                    RuntimeHistoryCoordinate::Field { owner: group.owner, field: *field },
                    RuntimeHistoryCoordinate::ObjectField {
                        relation: group.relation, owner: group.owner, field: *field,
                    },
                ] {
                    let mut timeline = index.observations.get(&coordinate).cloned().unwrap_or_default();
                    let mut indexed = timeline.get(&revision).cloned().unwrap_or(
                        RuntimeIndexedCausalObservation {
                            effect_id, exact_value: None, preservation_rule: None,
                            joint_group_ids: Vec::new(),
                        },
                    );
                    if !indexed.joint_group_ids.contains(&group.group_id) {
                        indexed.joint_group_ids.push(group.group_id);
                    }
                    timeline.insert(revision, indexed);
                    index.observations.insert(coordinate, timeline);
                }
            }
        }
    }

    #[test]
    fn cont209_batch_causal_history_is_identical_to_original_timeline_index() {
        for count in [0, 1, 2, 7, 32, 256] {
            let (mut observations, groups) = fixtures(count);
            if let Some(value) = observations.first().cloned() {
                observations.push(value);
            }
            let mut old = RuntimeHistoricalDerivedIndex::default();
            let mut candidate = old.clone();
            for revision in [RevisionId::new(11), RevisionId::new(12)] {
                legacy_index(&mut old, revision, 0x2092, observations.clone(), groups.clone());
                candidate.index_causal_observations(revision, 0x2092, observations.clone());
                candidate.index_causal_observation_groups(revision, 0x2092, groups.clone());
                assert_eq!(old.observations, candidate.observations, "count={count}");
                assert_eq!(old.joint_observation_groups, candidate.joint_observation_groups);
                assert_eq!(old, candidate);
            }
            let mut retained = RuntimeRetainedEpochIndex::default();
            retained.index_causal_observation_groups(RevisionId::new(12), 0x2092, groups.clone());
            let mut historical_group_only = RuntimeHistoricalDerivedIndex::default();
            historical_group_only.index_causal_observation_groups(
                RevisionId::new(12), 0x2092, groups,
            );
            assert_eq!(retained.observations, historical_group_only.observations);
            assert_eq!(retained.joint_observation_groups, historical_group_only.joint_observation_groups);
        }
    }

    #[test]
    #[ignore]
    fn cont209_causal_history_batch_benchmark() {
        for count in [64usize, 512, 2048] {
            let (observations, groups) = fixtures(count);
            let mut samples = [Vec::new(), Vec::new()];
            for run in 0..21 {
                let mut old = RuntimeHistoricalDerivedIndex::default();
                let mut new = RuntimeHistoricalDerivedIndex::default();
                if run % 2 == 0 {
                    let start = std::time::Instant::now();
                    legacy_index(&mut old, RevisionId::new(12), 0x2092, observations.clone(), groups.clone());
                    samples[0].push(start.elapsed().as_micros());
                    let start = std::time::Instant::now();
                    new.index_causal_observations(RevisionId::new(12), 0x2092, observations.clone());
                    new.index_causal_observation_groups(RevisionId::new(12), 0x2092, groups.clone());
                    samples[1].push(start.elapsed().as_micros());
                } else {
                    let start = std::time::Instant::now();
                    new.index_causal_observations(RevisionId::new(12), 0x2092, observations.clone());
                    new.index_causal_observation_groups(RevisionId::new(12), 0x2092, groups.clone());
                    samples[1].push(start.elapsed().as_micros());
                    let start = std::time::Instant::now();
                    legacy_index(&mut old, RevisionId::new(12), 0x2092, observations.clone(), groups.clone());
                    samples[0].push(start.elapsed().as_micros());
                }
                assert_eq!(old.observations, new.observations);
            }
            for values in &mut samples { values.sort_unstable(); }
            println!("CONT209_CAUSAL|count={count}|old_us={}|new_us={}",samples[0][10],samples[1][10]);
        }
    }
}

impl<R> RuntimeRevisionBundle<R> {
    fn index_support_successors(
        historical: &mut RuntimeHistoricalDerivedIndex,
        target_revision: RevisionId,
        relation_authorities: &PersistentOrdMap<SemanticId, Arc<crate::DirectRelationRoot>>,
        changed_relations: impl IntoIterator<Item = SemanticId>,
    ) {
        for relation in changed_relations {
            if let Some(authority) = relation_authorities.get(&relation) {
                historical.insert_support(target_revision, relation, authority.occurrence().support_witness());
            }
        }
    }

}

fn replay_mixed_operator_support_transcript706(
    roots: &[kernel_query::RelExpr],
    initial: RevisionId,
    boundary: RevisionId,
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
    mut images_at: impl FnMut(RevisionId) -> Result<Vec<kernel_query::SourceGammaSupportImage662>, kernel_durability::DurabilityError>,
    deltas: BTreeMap<RevisionId, BTreeMap<SemanticId, RelationDelta>>,
) -> Result<(RevisionId, [u8; 32], u64), kernel_durability::DurabilityError> {
    let invalid = || kernel_durability::DurabilityError::Protocol {
        offset: 0, reason: "PFC3 source operator replay is not independently certified",
    };
    let initial_images = images_at(initial)?;
    let mut transitions = Vec::with_capacity(deltas.len());
    for (revision, changes) in deltas {
        transitions.push((revision, changes, images_at(revision)?));
    }
    if transitions.last().map_or(initial, |step| step.0) != boundary { return Err(invalid()); }
    kernel_query::SourceCountExactSumFactorWitness705::certify_authenticated_operator_history1159(
        roots, initial, &initial_images, &transitions, context, registry,
    ).map_err(|_| invalid())
}

impl RuntimeHistoricalDerivedIndex {
    pub(crate) fn replay_count_exact_sum_history706(
        &self, roots: &[kernel_query::RelExpr],
        initial: RevisionId, boundary: RevisionId,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(RevisionId, [u8; 32], u64), kernel_durability::DurabilityError> {
        let invalid = || kernel_durability::DurabilityError::Protocol {
            offset: 0, reason: "PFC3 original source history is not retained",
        };
        if initial > boundary || !self.contains_revision(initial) { return Err(invalid()); }
        let relations = roots.first().ok_or_else(invalid)?.scan_relations();
        if relations.len() != 3 { return Err(invalid()); }
        let first = self.support_at(initial, *relations.iter().next().ok_or_else(invalid)?)
            .ok_or_else(invalid)?;
        let deltas = self.relation_deltas_between511(initial, boundary, &relations)
            .ok_or_else(invalid)?;
        replay_mixed_operator_support_transcript706(
            roots, initial, boundary, first.semantic_context(), registry,
            |revision| relations.iter().map(|relation| {
                let support = self.support_at(revision, *relation).ok_or_else(invalid)?;
                kernel_query::SourceGammaSupportImage662::issue(support).map_err(|_| invalid())
            }).collect(),
            deltas,
        )
    }
}

impl RuntimeRetainedEpochIndex {
    pub(crate) fn replay_count_exact_sum_history706(
        &self, roots: &[kernel_query::RelExpr],
        initial: RevisionId, boundary: RevisionId,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(RevisionId, [u8; 32], u64), kernel_durability::DurabilityError> {
        let invalid = || kernel_durability::DurabilityError::Protocol {
            offset: 0, reason: "PFC3 retained source history is not certified",
        };
        if initial > boundary || self.lineage_floor.is_none_or(|floor| initial < floor) {
            return Err(invalid());
        }
        let relations = roots.first().ok_or_else(invalid)?.scan_relations();
        if relations.len() != 3 { return Err(invalid()); }
        let first = self.support_at(initial, *relations.iter().next().ok_or_else(invalid)?)
            .ok_or_else(invalid)?;
        let deltas = self.relation_deltas_between(initial, boundary, &relations)
            .ok_or_else(invalid)?;
        replay_mixed_operator_support_transcript706(
            roots, initial, boundary, first.semantic_context(), registry,
            |revision| relations.iter().map(|relation| {
                let support = self.support_at(revision, *relation).ok_or_else(invalid)?;
                kernel_query::SourceGammaSupportImage662::issue(support).map_err(|_| invalid())
            }).collect(),
            deltas,
        )
    }
}

/// The same source-issued B1 transcript that feeds PFC3 now authenticates
/// every locally supported typed DAG, including nonmonotone projections.
/// An arbitrary quotient representative is never synthesized.
fn replay_typed_graph_transcript710(
    roots: &[kernel_query::RelExpr],
    initial: RevisionId,
    boundary: RevisionId,
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
    mut images_at: impl FnMut(RevisionId) -> Result<Vec<kernel_query::SourceGammaSupportImage662>, kernel_durability::DurabilityError>,
    deltas: BTreeMap<RevisionId, BTreeMap<SemanticId, RelationDelta>>,
) -> Result<kernel_query::SourceTypedGraphReplay710, kernel_durability::DurabilityError> {
    let invalid = || kernel_durability::DurabilityError::Protocol {
        offset: 0, reason: "typed operator graph cannot certify exact source history",
    };
    let initial_images = images_at(initial)?;
    let mut transitions = Vec::with_capacity(deltas.len());
    for (revision, changes) in deltas {
        transitions.push((revision, changes, images_at(revision)?));
    }
    if transitions.last().map_or(initial, |step| step.0) != boundary {
        return Err(invalid());
    }
    let replay = kernel_query::SourceTypedGraphReplay710::replay(
        roots, initial, &initial_images, &transitions, context, registry,
    ).map_err(|_| invalid())?;
    if replay.revision() != Some(boundary)
        || replay.verified_steps() != transitions.len() {
        return Err(invalid());
    }
    Ok(replay)
}

impl RuntimeHistoricalDerivedIndex {
    pub(crate) fn replay_typed_graph_history710(
        &self, roots: &[kernel_query::RelExpr], initial: RevisionId,
        boundary: RevisionId, registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<kernel_query::SourceTypedGraphReplay710, kernel_durability::DurabilityError> {
        let invalid = || kernel_durability::DurabilityError::Protocol {
            offset: 0, reason: "historical typed graph source authority not retained",
        };
        if initial > boundary || !self.contains_revision(initial) { return Err(invalid()); }
        let relations = roots.iter().flat_map(kernel_query::RelExpr::scan_relations)
            .collect::<BTreeSet<_>>();
        let relation = *relations.iter().next().ok_or_else(invalid)?;
        let context = self.support_at(initial, relation)
            .ok_or_else(invalid)?.semantic_context();
        let deltas = self.relation_deltas_between511(initial, boundary, &relations)
            .ok_or_else(invalid)?;
        replay_typed_graph_transcript710(
            roots, initial, boundary, context, registry,
            |revision| relations.iter().map(|relation| {
                kernel_query::SourceGammaSupportImage662::issue(
                    self.support_at(revision, *relation).ok_or_else(invalid)?,
                ).map_err(|_| invalid())
            }).collect(),
            deltas,
        )
    }
}

impl RuntimeRetainedEpochIndex {
    pub(crate) fn replay_typed_graph_history710(
        &self, roots: &[kernel_query::RelExpr], initial: RevisionId,
        boundary: RevisionId, registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<kernel_query::SourceTypedGraphReplay710, kernel_durability::DurabilityError> {
        let invalid = || kernel_durability::DurabilityError::Protocol {
            offset: 0, reason: "retained typed graph source authority not retained",
        };
        if initial > boundary || self.lineage_floor.is_none_or(|floor| initial < floor) {
            return Err(invalid());
        }
        let relations = roots.iter().flat_map(kernel_query::RelExpr::scan_relations)
            .collect::<BTreeSet<_>>();
        let relation = *relations.iter().next().ok_or_else(invalid)?;
        let context = self.support_at(initial, relation)
            .ok_or_else(invalid)?.semantic_context();
        let deltas = self.relation_deltas_between(initial, boundary, &relations)
            .ok_or_else(invalid)?;
        replay_typed_graph_transcript710(
            roots, initial, boundary, context, registry,
            |revision| relations.iter().map(|relation| {
                kernel_query::SourceGammaSupportImage662::issue(
                    self.support_at(revision, *relation).ok_or_else(invalid)?,
                ).map_err(|_| invalid())
            }).collect(),
            deltas,
        )
    }
}

type SourceQuotientTranscript712 = (
    Vec<kernel_query::SourceGammaSupportImage662>,
    Vec<(RevisionId, BTreeMap<SemanticId, RelationDelta>, Vec<kernel_query::SourceGammaSupportImage662>)>,
);

fn collect_quotient_transcript712(
    initial: RevisionId, boundary: RevisionId,
    mut images_at: impl FnMut(RevisionId) -> Result<Vec<kernel_query::SourceGammaSupportImage662>, kernel_durability::DurabilityError>,
    deltas: BTreeMap<RevisionId, BTreeMap<SemanticId, RelationDelta>>,
) -> Result<SourceQuotientTranscript712, kernel_durability::DurabilityError> {
    let invalid = || kernel_durability::DurabilityError::Protocol {
        offset: 0, reason: "source quotient history boundary is not certified",
    };
    let first = images_at(initial)?;
    let mut transitions = Vec::with_capacity(deltas.len());
    for (revision, changes) in deltas {
        transitions.push((revision, changes, images_at(revision)?));
    }
    if transitions.last().map_or(initial, |last| last.0) != boundary { return Err(invalid()); }
    Ok((first, transitions))
}

fn replay_quotient_transcript711(
    relations: &BTreeSet<SemanticId>, initial: RevisionId, boundary: RevisionId,
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
    images_at: impl FnMut(RevisionId) -> Result<Vec<kernel_query::SourceGammaSupportImage662>, kernel_durability::DurabilityError>,
    deltas: BTreeMap<RevisionId, BTreeMap<SemanticId, RelationDelta>>,
) -> Result<kernel_query::SourceQuotientMassReplay711, kernel_durability::DurabilityError> {
    let invalid = || kernel_durability::DurabilityError::Protocol {
        offset: 0, reason: "source quotient class chronology is not certified",
    };
    let (first, transitions) = collect_quotient_transcript712(initial, boundary, images_at, deltas)?;
    let replay = kernel_query::SourceQuotientMassReplay711::replay(
        relations, initial, &first, &transitions, context, registry,
    ).map_err(|_| invalid())?;
    if replay.revision() != boundary { return Err(invalid()); }
    Ok(replay)
}

fn replay_quotient_operator_transcript712(
    roots: &[kernel_query::RelExpr], initial: RevisionId, boundary: RevisionId,
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
    images_at: impl FnMut(RevisionId) -> Result<Vec<kernel_query::SourceGammaSupportImage662>, kernel_durability::DurabilityError>,
    deltas: BTreeMap<RevisionId, BTreeMap<SemanticId, RelationDelta>>,
) -> Result<kernel_query::SourceQuotientOperatorReplay712, kernel_durability::DurabilityError> {
    let invalid = || kernel_durability::DurabilityError::Protocol {
        offset: 0, reason: "source quotient operator chronology is not certified",
    };
    let (first, transitions) = collect_quotient_transcript712(initial, boundary, images_at, deltas)?;
    let replay = kernel_query::SourceQuotientOperatorReplay712::replay(
        roots, initial, &first, &transitions, context, registry,
    ).map_err(|_| invalid())?;
    if replay.revisions().last() != Some(&boundary) { return Err(invalid()); }
    Ok(replay)
}

impl RuntimeHistoricalDerivedIndex {
    pub(crate) fn replay_quotient_history711(
        &self, relations: &BTreeSet<SemanticId>, initial: RevisionId, boundary: RevisionId,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<kernel_query::SourceQuotientMassReplay711, kernel_durability::DurabilityError> {
        let invalid = || kernel_durability::DurabilityError::Protocol {
            offset: 0, reason: "source quotient history is not retained",
        };
        if initial > boundary || relations.is_empty() || !self.contains_revision(initial) { return Err(invalid()); }
        let relation = *relations.iter().next().ok_or_else(invalid)?;
        let context = self.support_at(initial, relation).ok_or_else(invalid)?.semantic_context();
        let deltas = self.relation_deltas_between511(initial, boundary, relations).ok_or_else(invalid)?;
        replay_quotient_transcript711(relations, initial, boundary, context, registry,
            |revision| relations.iter().map(|relation| {
                kernel_query::SourceGammaSupportImage662::issue(
                    self.support_at(revision, *relation).ok_or_else(invalid)?,
                ).map_err(|_| invalid())
            }).collect(), deltas)
    }
}

impl RuntimeRetainedEpochIndex {
    pub(crate) fn replay_quotient_history711(
        &self, relations: &BTreeSet<SemanticId>, initial: RevisionId, boundary: RevisionId,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<kernel_query::SourceQuotientMassReplay711, kernel_durability::DurabilityError> {
        let invalid = || kernel_durability::DurabilityError::Protocol {
            offset: 0, reason: "retained quotient history is not certified",
        };
        if initial > boundary || relations.is_empty() || self.lineage_floor.is_none_or(|floor| initial < floor) { return Err(invalid()); }
        let relation = *relations.iter().next().ok_or_else(invalid)?;
        let context = self.support_at(initial, relation).ok_or_else(invalid)?.semantic_context();
        let deltas = self.relation_deltas_between(initial, boundary, relations).ok_or_else(invalid)?;
        replay_quotient_transcript711(relations, initial, boundary, context, registry,
            |revision| relations.iter().map(|relation| {
                kernel_query::SourceGammaSupportImage662::issue(
                    self.support_at(revision, *relation).ok_or_else(invalid)?,
                ).map_err(|_| invalid())
            }).collect(), deltas)
    }
}

impl RuntimeHistoricalDerivedIndex {
    pub(crate) fn replay_quotient_operator_history712(
        &self, roots: &[kernel_query::RelExpr], initial: RevisionId, boundary: RevisionId,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<kernel_query::SourceQuotientOperatorReplay712, kernel_durability::DurabilityError> {
        let invalid = || kernel_durability::DurabilityError::Protocol {
            offset: 0, reason: "source quotient operator history is not retained",
        };
        let relations = roots.iter().flat_map(kernel_query::RelExpr::scan_relations).collect::<BTreeSet<_>>();
        if initial > boundary || relations.is_empty() || !self.contains_revision(initial) { return Err(invalid()); }
        let relation = *relations.iter().next().ok_or_else(invalid)?;
        let context = self.support_at(initial, relation).ok_or_else(invalid)?.semantic_context();
        let deltas = self.relation_deltas_between511(initial, boundary, &relations).ok_or_else(invalid)?;
        replay_quotient_operator_transcript712(roots, initial, boundary, context, registry,
            |revision| relations.iter().map(|relation| {
                kernel_query::SourceGammaSupportImage662::issue(
                    self.support_at(revision, *relation).ok_or_else(invalid)?,
                ).map_err(|_| invalid())
            }).collect(), deltas)
    }
}

impl RuntimeRetainedEpochIndex {
    pub(crate) fn replay_quotient_operator_history712(
        &self, roots: &[kernel_query::RelExpr], initial: RevisionId, boundary: RevisionId,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<kernel_query::SourceQuotientOperatorReplay712, kernel_durability::DurabilityError> {
        let invalid = || kernel_durability::DurabilityError::Protocol {
            offset: 0, reason: "retained quotient operator history is not certified",
        };
        let relations = roots.iter().flat_map(kernel_query::RelExpr::scan_relations).collect::<BTreeSet<_>>();
        if initial > boundary || relations.is_empty() || self.lineage_floor.is_none_or(|floor| initial < floor) { return Err(invalid()); }
        let relation = *relations.iter().next().ok_or_else(invalid)?;
        let context = self.support_at(initial, relation).ok_or_else(invalid)?.semantic_context();
        let deltas = self.relation_deltas_between(initial, boundary, &relations).ok_or_else(invalid)?;
        replay_quotient_operator_transcript712(roots, initial, boundary, context, registry,
            |revision| relations.iter().map(|relation| {
                kernel_query::SourceGammaSupportImage662::issue(
                    self.support_at(revision, *relation).ok_or_else(invalid)?,
                ).map_err(|_| invalid())
            }).collect(), deltas)
    }
}
