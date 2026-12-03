#[derive(Debug, Clone, PartialEq, Eq)]
struct RuntimeIndexedHistoryAction {
    effect_id: u128,
    action: RewriteActionLaw,
}

/// Private in-memory representation; this is not a wire encoding. Keep the
/// full semantic parameter without alignment padding. Effect identity belongs
/// exclusively to the epoch's exact_effects revision directory, not each write.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum HistoryLawTag1064 { Assign, Present, Absent, Add, Opaque }

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct PackedHistoryAction1064 {
    parameter: [u8; 16],
    tag: HistoryLawTag1064,
}
impl PackedHistoryAction1064 {
    fn new(action: RewriteActionLaw) -> Self {
        use RewriteActionLaw::*;
        let (tag, parameter) = match action {
            IdempotentAssign { semantic_value } => (HistoryLawTag1064::Assign, semantic_value.raw()),
            EnsurePresent => (HistoryLawTag1064::Present, 0),
            EnsureAbsent => (HistoryLawTag1064::Absent, 0),
            CommutativeAdd { algebra } => (HistoryLawTag1064::Add, algebra.raw()),
            Opaque => (HistoryLawTag1064::Opaque, 0),
        };
        Self { parameter: parameter.to_le_bytes(), tag }
    }
    fn unpack(&self) -> RewriteActionLaw {
        let id = SemanticId::new(u128::from_le_bytes(self.parameter));
        match self.tag {
            HistoryLawTag1064::Assign => RewriteActionLaw::IdempotentAssign { semantic_value: id },
            HistoryLawTag1064::Present => RewriteActionLaw::EnsurePresent,
            HistoryLawTag1064::Absent => RewriteActionLaw::EnsureAbsent,
            HistoryLawTag1064::Add => RewriteActionLaw::CommutativeAdd { algebra: id },
            HistoryLawTag1064::Opaque => RewriteActionLaw::Opaque,
        }
    }
}

type ShortHistoryEntries1064 = Vec<(RevisionId, PackedHistoryAction1064), cfmd_allocator::HistoryAllocation>;
const SHORT_HISTORY_LIMIT1064: usize = 8;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
enum RuntimeIndexedHistoryTimeline {
    #[default]
    Empty,
    One { revision: RevisionId, action: PackedHistoryAction1064 },
    Short(Arc<ShortHistoryEntries1064>),
    Many(PersistentOrdMap<RevisionId, PackedHistoryAction1064>),
}

/// Lossless coordinate factorization for the retained write index. Shared
/// relation/type/field/role prefixes occur once per persistent tree, not
/// once in every leaf cell and separator. Original coordinates are used for
/// wire/authorization; this is only their injective in-memory projection.
#[derive(Debug,Clone,Copy,PartialEq,Eq,PartialOrd,Ord)]
enum HistoryFixedScope1703 {
    CarrierPresence,
    CarrierMember(SemanticId),
    Field(SemanticId),
    ObjectField(SemanticId,SemanticId),
    LifecycleEntity,
    LifecycleRoot,
    KeepsAlivePresence,
}
enum HistoryLane1703<'a>{
    Relation(SemanticId,&'a HistoryCanonicalKey1064),
    Fixed(HistoryFixedScope1703,u128),
    DynamicEdge(kernel_types::EntityId,kernel_types::EntityId),
}

impl<'a> From<&'a RuntimeHistoryCoordinate> for HistoryLane1703<'a>{
    fn from(coordinate:&'a RuntimeHistoryCoordinate)->Self{
        use RuntimeHistoryCoordinate::*;
        use HistoryFixedScope1703 as S;
        match *coordinate {
            RelationClass{relation,ref canonical_key}=>Self::Relation(relation,canonical_key),
            CarrierPresence{carrier}=>Self::Fixed(S::CarrierPresence,carrier.raw()),
            CarrierMember{carrier,entity}=>Self::Fixed(S::CarrierMember(carrier),entity.raw()),
            Field{field,owner}=>Self::Fixed(S::Field(field),owner.raw()),
            ObjectField{relation,owner,field}=>Self::Fixed(S::ObjectField(relation,field),owner.raw()),
            LifecycleEntity{entity}=>Self::Fixed(S::LifecycleEntity,entity.raw()),
            LifecycleRoot{entity}=>Self::Fixed(S::LifecycleRoot,entity.raw()),
            KeepsAlivePresence{parent}=>Self::Fixed(S::KeepsAlivePresence,parent.raw()),
            KeepsAliveEdge{parent,child}=>Self::DynamicEdge(parent,child),
        }
    }
}

#[derive(Debug,Clone,PartialEq,Eq,Default)]
struct RuntimeHistoryWrites1703{
    relations:PersistentOrdMap<SemanticId,PersistentOrdMap<HistoryCanonicalKey1064,RuntimeIndexedHistoryTimeline>>,
    fixed:PersistentOrdMap<HistoryFixedScope1703,PersistentOrdMap<u128,RuntimeIndexedHistoryTimeline>>,
    // Parent is a data coordinate, not stable schema metadata. A distinct tree
    // per parent would retain a page for every one-child parent.
    edges:PersistentOrdMap<(kernel_types::EntityId,kernel_types::EntityId),RuntimeIndexedHistoryTimeline>,
}

impl RuntimeHistoryWrites1703{
    fn get(&self,coordinate:&RuntimeHistoryCoordinate)->Option<&RuntimeIndexedHistoryTimeline>{
        match HistoryLane1703::from(coordinate){
            HistoryLane1703::Relation(r,k)=>self.relations.get(&r)?.get(k),
            HistoryLane1703::Fixed(s,k)=>self.fixed.get(&s)?.get(&k),
            HistoryLane1703::DynamicEdge(p,c)=>self.edges.get(&(p,c)),
        }
    }
    fn timelines1703(&self)->impl Iterator<Item=&RuntimeIndexedHistoryTimeline>{
        self.relations.values().flat_map(|lane|lane.values()).chain(self.fixed.values().flat_map(|lane|lane.values())).chain(self.edges.values())
    }
    #[cfg(test)]
    fn insert(&mut self,coordinate:RuntimeHistoryCoordinate,timeline:RuntimeIndexedHistoryTimeline){
        match HistoryLane1703::from(&coordinate) {
            HistoryLane1703::Relation(r,k)=>{
                let mut lane=self.relations.get(&r).cloned().unwrap_or_default();
                lane.insert(k.clone(),timeline);self.relations.insert(r,lane);
            }
            HistoryLane1703::Fixed(s,k)=>{
                let mut lane=self.fixed.get(&s).cloned().unwrap_or_default();
                lane.insert(k,timeline);self.fixed.insert(s,lane);
            }
            HistoryLane1703::DynamicEdge(p,c)=>{self.edges.insert((p,c),timeline);}
        }
    }
}

impl RuntimeIndexedHistoryTimeline {
    fn one(revision: RevisionId, action: RewriteActionLaw) -> Self {
        Self::One { revision, action: PackedHistoryAction1064::new(action) }
    }
    fn insert(&mut self, revision: RevisionId, action: RewriteActionLaw) {
        let action = PackedHistoryAction1064::new(action);
        match self {
            Self::Empty => { *self = Self::One { revision, action }; }
            Self::One { revision: old_revision, action: old_action } if *old_revision == revision => {
                *old_action = action;
            }
            Self::One { revision: old_revision, action: old_action } => {
                let mut entries = Vec::with_capacity_in(2, cfmd_allocator::HistoryAllocation);
                if *old_revision < revision {
                    entries.extend([(*old_revision, *old_action), (revision, action)]);
                } else {
                    entries.extend([(revision, action), (*old_revision, *old_action)]);
                }
                *self = Self::Short(Arc::new(entries));
            }
            Self::Short(entries) => {
                let position = entries.binary_search_by_key(&revision, |(key, _)| *key);
                match position {
                    Ok(i) => Arc::make_mut(entries)[i].1 = action,
                    Err(i) if entries.len() < SHORT_HISTORY_LIMIT1064 => {
                        let entries = Arc::make_mut(entries);
                        if entries.len() == entries.capacity() {
                            let capacity = (entries.len() * 2).min(SHORT_HISTORY_LIMIT1064);
                            entries.reserve_exact(capacity - entries.len());
                        }
                        entries.insert(i, (revision, action));
                    }
                    Err(i) => {
                        let mut all = Vec::with_capacity_in(entries.len() + 1, cfmd_allocator::HistoryScratchAllocation);
                        all.extend_from_slice(&entries[..i]);
                        all.push((revision, action));
                        all.extend_from_slice(&entries[i..]);
                        *self = Self::Many(PersistentOrdMap::from_sorted_unique_in1059(all)
                            .expect("strict short history order"));
                    }
                }
            }
            Self::Many(tree) => { tree.insert(revision, action); }
        }
    }

    fn get(&self, revision: &RevisionId) -> Option<RewriteActionLaw> {
        let packed = match self {
            Self::Empty => None,
            Self::One { revision: key, action } if key == revision => Some(action),
            Self::One { .. } => None,
            Self::Short(entries) => entries.binary_search_by_key(revision, |(key, _)| *key)
                .ok().map(|i| &entries[i].1),
            Self::Many(tree) => tree.get(revision),
        }?;
        Some(packed.unpack())
    }

    fn get_indexed(
        &self, revision: &RevisionId, exact_effects: &PersistentOrdMap<RevisionId, u128>,
    ) -> Option<RuntimeIndexedHistoryAction> {
        let action = self.get(revision)?;
        let effect_id = *exact_effects.get(revision)
            .expect("history action must reference an admitted exact effect");
        Some(RuntimeIndexedHistoryAction { effect_id, action })
    }

    fn all_revisions_admitted(&self, exact_effects: &PersistentOrdMap<RevisionId, u128>) -> bool {
        match self {
            Self::Empty => true,
            Self::One { revision, .. } => exact_effects.contains_key(revision),
            Self::Short(entries) => entries.iter().all(|(revision, _)| exact_effects.contains_key(revision)),
            Self::Many(entries) => entries.iter().all(|(revision, _)| exact_effects.contains_key(revision)),
        }
    }

    fn rank_before(&self, revision: &RevisionId) -> usize {
        match self {
            Self::Empty => 0,
            Self::One { revision: key, .. } => usize::from(key < revision),
            Self::Short(entries) => entries.partition_point(|(key, _)| key < revision),
            Self::Many(tree) => tree.rank_before(revision),
        }
    }

    fn key_at_rank(&self, rank: usize) -> Option<&RevisionId> {
        match self {
            Self::Empty => None,
            Self::One { revision, .. } if rank == 0 => Some(revision),
            Self::One { .. } => None,
            Self::Short(entries) => entries.get(rank).map(|(key, _)| key),
            Self::Many(tree) => tree.key_at_rank(rank),
        }
    }

    fn len(&self) -> usize {
        match self {
            Self::Empty => 0,
            Self::One { .. } => 1,
            Self::Short(entries) => entries.len(),
            Self::Many(tree) => tree.len(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct RuntimeIndexedCausalObservation {
    effect_id: u128,
    exact_value: Option<Value>,
    preservation_rule: Option<kernel_schema::SemanticRuleExpr>,
    joint_group_ids: Vec<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct RuntimeRelationalObservationRef {
    effect_id: u128,
    observation_id: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct RuntimeIndexedRelationalCausalObservation {
    capsule_ref: u32,
}

/// A single historical coordinate pins the canonical immutable causal
/// receipt. Live publication and cold recovery have identical ownership.
#[derive(Debug, Clone, PartialEq, Eq)]
enum RuntimeIndexedRelationTransition {
    Pinned {
        receipt: Arc<DurableRevisionEffectRecord>,
        relation: SemanticId,
        source_revision: RevisionId,
        target_revision: RevisionId,
        result_type: cfmd_allocator::PayloadBox<kernel_query::RelType>,
    },
}

impl RuntimeIndexedRelationTransition {
    fn materialize_checked(
        &self,
        expected_relation: SemanticId,
        expected_target: RevisionId,
    ) -> Option<RelationDelta> {
        match self {
            Self::Pinned {
                receipt,
                relation,
                source_revision,
                target_revision,
                result_type,
            } => {
                if *relation != expected_relation
                    || *target_revision != expected_target
                    || receipt.source_revision != *source_revision
                    || receipt.target_revision != *target_revision
                    || receipt.validate_identity().is_err()
                {
                    return None;
                }
                // Reuse the durable decoder's Carrier/legacy selection law; the
                // row vectors are *transient* and do not become retained roots.
                let decoded = RuntimeHistoryEffect::from_durable(receipt);
                if decoded.effect_id != receipt.id.0
                    || decoded.source_revision != *source_revision
                    || decoded.target_revision != *target_revision
                {
                    return None;
                }
                let view = decoded.relation_mutations_view();
                // Legacy relation timelines overwrite repeated relation keys within
                // one revision; match the final certified mutation.
                let mutation = view.iter().rev().find(|m| m.relation == *relation)?;
                Some(RelationDelta {
                    inserted: mutation.inserted.clone(),
                    removed: mutation.removed.clone(),
                    result_type: result_type.as_ref().clone(),
                })
            }
        }
    }
}

/// One source-issued witness at the enclosing epoch's implicit floor, then
/// exact native transitions only. The floor is stored once for the full
/// catalogue, so a private target retry can rebind untouched witnesses
/// without copying or retagging their immutable B1 payloads.
#[derive(Debug,Clone,PartialEq,Eq,Default)]
struct RuntimeSupportTimeline1568{
    floor:Option<Arc<RelationSupportWitness>>,
    updates:PersistentOrdMap<RevisionId,RelationSupportWitness>,
}
impl RuntimeSupportTimeline1568{
    fn with_floor1568(witness:RelationSupportWitness)->Self{
        Self{floor:Some(Arc::new(witness)),updates:PersistentOrdMap::default()}
    }
    fn from_explicit1568(mut updates:PersistentOrdMap<RevisionId,RelationSupportWitness>,floor:Option<RevisionId>)->Self{
        let floor=floor.and_then(|key|updates.remove(&key)).map(Arc::new);
        Self{floor,updates}
    }
    fn len1568(&self)->usize{self.updates.len()+usize::from(self.floor.is_some())}
    fn insert1568(&mut self,revision:RevisionId,witness:RelationSupportWitness,floor:Option<RevisionId>){
        if floor==Some(revision){self.floor=Some(Arc::new(witness));}
        else {self.updates.insert(revision,witness);}
    }
    fn get1568(&self,revision:RevisionId,floor:Option<RevisionId>)->Option<&RelationSupportWitness>{
        if floor==Some(revision){self.floor.as_deref().or_else(||self.updates.get(&revision))}
        else {self.updates.get(&revision)}
    }
    fn at1568(&self,revision:RevisionId,floor:Option<RevisionId>)->Option<&RelationSupportWitness>{
        self.get1568(revision,floor).or_else(||{
            let rank=self.updates.rank_before(&revision);
            self.updates.key_at_rank(rank.checked_sub(1)?).and_then(|key|self.updates.get(key))
        }).or_else(||floor.filter(|at|*at<=revision).and(self.floor.as_deref()))
    }
    fn iter1568(&self,floor:Option<RevisionId>)->impl Iterator<Item=(RevisionId,&RelationSupportWitness)> {
        self.floor.as_deref().map(|value|(floor.expect("implicit native floor belongs to an exact epoch"),value))
            .into_iter().chain(self.updates.iter().map(|(&revision,value)|(revision,value)))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct RuntimeRetainedEpochIndex {
    lineage_floor: Option<RevisionId>,
    relation_supports:
        PersistentOrdMap<SemanticId, RuntimeSupportTimeline1568>,
    relation_deltas: PersistentOrdMap<
        SemanticId,
        PersistentOrdMap<RevisionId, RuntimeIndexedRelationTransition>,
    >,
    writes: RuntimeHistoryWrites1703,
    observations: PersistentOrdMap<
        RuntimeHistoryCoordinate,
        PersistentOrdMap<RevisionId, RuntimeIndexedCausalObservation>,
    >,
    joint_observation_groups: PersistentOrdMap<(u128, u32), RuntimeJointCausalObservationGroup>,
    relational_observations: PersistentOrdMap<
        RuntimeRelationalObservationRef,
        RuntimeIndexedRelationalCausalObservation,
    >,
    relational_capsule_keys: PersistentOrdMap<(RevisionId, Vec<u8>), Vec<u32>>,
    relational_capsules: PersistentOrdMap<u32, RelCausalCapsule>,
    relational_routes: PersistentOrdMap<
        SemanticId,
        PersistentOrdMap<RevisionId, PersistentOrdSet<RuntimeRelationalObservationRef>>,
    >,
    exact_effects: PersistentOrdMap<RevisionId, u128>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct RuntimeRetainedSchemaEpoch {
    effect_id: u128,
    source_revision: RevisionId,
    target_revision: RevisionId,
    source_context: Arc<kernel_schema::SemanticContext>,
    source_nonrelation: kernel_model::ModelNonRelationState,
    program: kernel_transport::SchemaMigrationProgram,
    index: RuntimeRetainedEpochIndex,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct RuntimeHistoricalDerivedIndex {
    lineage_floor: Option<RevisionId>,
    support_floor_only1568:bool,
    floor_opaque_effect: Option<u128>,
    /// Process-local exact Carrier transition authority for migrated slices.
    /// Durable replay still reconstructs legacy row mutations until the
    /// durability framing cut-over is completed.
    carrier_effects: PersistentOrdMap<RevisionId, kernel_semantics::CarrierCommitEffect>,
    relation_supports:
        PersistentOrdMap<SemanticId, RuntimeSupportTimeline1568>,
    relation_deltas: PersistentOrdMap<
        SemanticId,
        PersistentOrdMap<RevisionId, RuntimeIndexedRelationTransition>,
    >,
    writes: RuntimeHistoryWrites1703,
    observations: PersistentOrdMap<
        RuntimeHistoryCoordinate,
        PersistentOrdMap<RevisionId, RuntimeIndexedCausalObservation>,
    >,
    joint_observation_groups: PersistentOrdMap<(u128, u32), RuntimeJointCausalObservationGroup>,
    relational_observations: PersistentOrdMap<
        RuntimeRelationalObservationRef,
        RuntimeIndexedRelationalCausalObservation,
    >,
    relational_capsule_keys: PersistentOrdMap<(RevisionId, Vec<u8>), Vec<u32>>,
    relational_capsules: PersistentOrdMap<u32, RelCausalCapsule>,
    relational_routes: PersistentOrdMap<
        SemanticId,
        PersistentOrdMap<RevisionId, PersistentOrdSet<RuntimeRelationalObservationRef>>,
    >,
    exact_effects: PersistentOrdMap<RevisionId, u128>,
    retained_schema_epochs: PersistentOrdMap<RevisionId, Arc<RuntimeRetainedSchemaEpoch>>,
    /// Process-local identity of the exact retained schema-proof incarnation.
    ///
    /// Data-only revisions preserve this Arc. Publishing or releasing retained
    /// schema authority replaces it atomically with the runtime root.
    retained_epoch_authority: Arc<()>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CarrierSelectedMaterializationStatic {
    query: RelExpr,
    semantic_context: kernel_semantics::SchemaBinding,
    exact_successor_capability: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CarrierSelectedMaterializationRoot {
    static_owner: Arc<CarrierSelectedMaterializationStatic>,
    output: RelationValue,
    observation_plan: kernel_query::WorkloadSelectedObservationPlan,
    revision: RevisionId,
    transition_epoch: u64,
}

/// Historical physical values are retained only if the admitted source leaf
/// is no longer a member of the current physical relation catalog. The
/// capsule is a lossless historical value authority, not a duplicate live row.
#[derive(Debug, Clone, PartialEq, Eq)]
struct CausalHistoricalValueCapsule415 {
    relation: SemanticId,
    source_revision: RevisionId,
    handle: kernel_types::StableRowHandle,
    exact_row: kernel_query::Row,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum CausalOccurrenceSource415 {
    Physical(Arc<crate::DirectRelationRoot>),
    Historical(Arc<CausalHistoricalValueCapsule415>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CausalPhysicalOccurrence414 {
    source: CausalOccurrenceSource415,
    handle: kernel_types::StableRowHandle,
}

impl CausalPhysicalOccurrence414 {
    fn row(&self) -> Result<kernel_query::Row, kernel_query::RelQueryError> {
        match &self.source {
            CausalOccurrenceSource415::Physical(source) => source.row(self.handle)
                .ok_or(kernel_query::RelQueryError::InconsistentIncrementalDelta),
            CausalOccurrenceSource415::Historical(capsule) if capsule.handle == self.handle =>
                Ok(capsule.exact_row.clone()),
            CausalOccurrenceSource415::Historical(_) =>
                Err(kernel_query::RelQueryError::InconsistentIncrementalDelta),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CausalCheckpointEvent415 {
    sequence: u64,
    mass: u64,
    relation: SemanticId,
    source_revision: RevisionId,
    handle: kernel_types::StableRowHandle,
    historical_row: Option<kernel_query::Row>,
}

/// A generation-scoped candidate image. Its checksum detects damage but is
/// not a publication signature: the caller must obtain the domain token from
/// an independently admitted CommittedRoot/checkpoint manifest.
/// Reissue the relative event order of source-owned Bag occurrences through a
/// verified RowLocal migration. The physical source supplies complete old B1
/// handles, while the target B1 supplies the same numerical handles and transformed rows.
/// Neither row equality nor value sorting identifies an occurrence.
fn lift_bag_source_events873(
    events: &[CausalCheckpointEvent415],
    source_revision: RevisionId,
    target_revision: RevisionId,
    witnesses: &[kernel_durability::DurableRowLocalPreimage718],
    source_order: &BTreeMap<SemanticId, Vec<kernel_types::StableRowHandle>>,
    target_b1: &BTreeMap<SemanticId, Vec<(kernel_types::StableRowHandle, kernel_query::Row)>>,
    mut transform: impl FnMut(SemanticId, &kernel_query::Row)
        -> Result<kernel_query::Row, kernel_query::RelQueryError>,
) -> Result<Vec<CausalCheckpointEvent415>, kernel_query::RelQueryError> {
    use kernel_types::StableRowHandle;
    let invalid = || kernel_query::RelQueryError::InconsistentIncrementalDelta;
    if source_revision >= target_revision || witnesses.is_empty()
        || witnesses.len() != target_b1.len() || witnesses.len() != source_order.len()
    {
        return Err(invalid());
    }
    let mut by_old = BTreeMap::<(SemanticId, StableRowHandle),
        (SemanticId, StableRowHandle)>::new();
    let mut targets = BTreeSet::new();
    let mut previous_target = None;
    let mut source_relations = BTreeSet::new();
    for witness in witnesses {
        if witness.source_revision != source_revision
            || witness.target_revision != target_revision
            || witness.source_next_occurrence_slot719.is_none()
            || previous_target.is_some_and(|prior| prior >= witness.target_relation)
            || !source_relations.insert(witness.source_relation)
        {
            return Err(invalid());
        }
        previous_target = Some(witness.target_relation);
        let actual = target_b1.get(&witness.target_relation).ok_or_else(invalid)?;
        let order = source_order.get(&witness.source_relation).ok_or_else(invalid)?;
        if actual.len() != witness.old_occurrences.len()
            || !actual.iter().map(|(handle, _)| handle).eq(order.iter())
        { return Err(invalid()); }
        let frontier = witness.source_next_occurrence_slot719.ok_or_else(invalid)?;
        let mut by_identity = Vec::with_capacity_in(actual.len(), cfmd_allocator::HistoryScratchAllocation);
        by_identity.extend(actual.iter().map(|(handle, row)| (*handle, row)));
        by_identity.sort_unstable_by_key(|(handle, _)| *handle);
        if by_identity.windows(2).any(|pair| pair[0].0 == pair[1].0) { return Err(invalid()); }
        for (old_handle, old_row) in witness.old_occurrences.iter() {
            let new_handle = old_handle;
            let rank = by_identity.binary_search_by_key(old_handle, |(handle, _)| *handle).map_err(|_| invalid())?;
            let new_row = by_identity[rank].1;
            if u64::try_from(old_handle.slot).map_or(true, |slot| slot >= frontier)
                || transform(witness.target_relation, old_row)? != *new_row
                || !targets.insert((witness.target_relation, *new_handle))
                || by_old.insert((witness.source_relation, *old_handle),
                    (witness.target_relation, *new_handle)).is_some()
            {
                return Err(invalid());
            }
        }
    }
    let mut emitted = BTreeSet::new();
    let mut lifted = Vec::with_capacity(events.len());
    let mut previous_sequence = None;
    for event in events {
        if event.mass != 1 || event.source_revision != source_revision || event.historical_row.is_some()
            || previous_sequence.is_some_and(|seq| seq >= event.sequence)
            || !emitted.insert((event.relation, event.handle))
        {
            return Err(invalid());
        }
        let (relation, handle) = *by_old.get(&(event.relation, event.handle))
            .ok_or_else(invalid)?;
        lifted.push(CausalCheckpointEvent415 {
            sequence: event.sequence, mass: 1, relation,
            source_revision: target_revision, handle,
            historical_row: None,
        });
        previous_sequence = Some(event.sequence);
    }
    if emitted.len() != by_old.len() || lifted.len() != targets.len() {
        return Err(invalid());
    }
    Ok(lifted)
}

/// A source-WAL mutation, not a materialized-output 415 event. Sequence numbers
/// belong to the original WAL domain; they must never be inferred from a
/// current Bag row set or conflated with 415 materialization event numbers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SourceBagMutation875 {
    pub(crate) sequence: u64,
    pub(crate) revision: RevisionId,
    pub(crate) relation: SemanticId,
    pub(crate) handle: kernel_types::StableRowHandle,
    pub(crate) before: Option<kernel_query::Row>,
    pub(crate) after: Option<kernel_query::Row>,
}

/// Historical source identity remains original; target_handle is present only
/// if the occurrence is still alive at SchemaBridge cutover and its target B1
/// slot is independently pinned. Deleted occurrences have no target handle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TransportedBagMutation875 {
    pub(crate) original: SourceBagMutation875,
    pub(crate) target_relation: SemanticId,
    pub(crate) target_handle: Option<kernel_types::StableRowHandle>,
    before: Option<kernel_query::Row>,
    after: Option<kernel_query::Row>,
}

/// Replay the complete original Bag mutation stream before transporting each
/// value through a row-local bridge. This is an event-algebra transformation,
/// not a new publisher or authority: the caller must supply independently
/// recovered genesis B1, WAL mutations, cutover B1 and canonical target B1.
/// An archived deletion is never converted into an invented target occurrence.
fn transport_bag_wal_history875(
    genesis: &BTreeMap<SemanticId,
        Vec<(kernel_types::StableRowHandle, kernel_query::Row)>>,
    mutations: &[SourceBagMutation875],
    source_revision: RevisionId,
    target_revision: RevisionId,
    witnesses: &[kernel_durability::DurableRowLocalPreimage718],
    source_order: &BTreeMap<SemanticId, Vec<kernel_types::StableRowHandle>>,
    target_b1: &BTreeMap<SemanticId,
        Vec<(kernel_types::StableRowHandle, kernel_query::Row)>>,
    mut transform: impl FnMut(SemanticId, &kernel_query::Row)
        -> Result<kernel_query::Row, kernel_query::RelQueryError>,
) -> Result<Vec<TransportedBagMutation875>, kernel_query::RelQueryError> {
    use kernel_types::StableRowHandle;
    let invalid = || kernel_query::RelQueryError::InconsistentIncrementalDelta;
    if source_revision >= target_revision || witnesses.is_empty()
        || genesis.len() != witnesses.len() || target_b1.len() != witnesses.len()
    {
        return Err(invalid());
    }
    let mut mapping = BTreeMap::<SemanticId, SemanticId>::new();
    let mut live = BTreeMap::<(SemanticId, StableRowHandle), kernel_query::Row>::new();
    let mut born = BTreeSet::<(SemanticId, StableRowHandle)>::new();
    let mut generations = BTreeMap::<(SemanticId, usize), u64>::new();
    for witness in witnesses {
        if witness.source_revision != source_revision || witness.target_revision != target_revision
            || witness.source_next_occurrence_slot719.is_none()
            || mapping.insert(witness.source_relation, witness.target_relation).is_some()
        {
            return Err(invalid());
        }
        let initial = genesis.get(&witness.source_relation).ok_or_else(invalid)?;
        for (handle, row) in initial {
            if !born.insert((witness.source_relation, *handle))
                || generations.insert((witness.source_relation, handle.slot), handle.generation)
                    .is_some()
                || live.insert((witness.source_relation, *handle), row.clone()).is_some()
            {
                return Err(invalid());
            }
        }
    }
    if mapping.values().copied().collect::<BTreeSet<_>>().len() != mapping.len() {
        return Err(invalid());
    }
    let mut output = Vec::with_capacity(mutations.len());
    let mut prior = None;
    for event in mutations {
        if event.revision > source_revision
            || prior.is_some_and(|(seq, rev)| seq >= event.sequence || rev > event.revision)
            || (event.before.is_none() && event.after.is_none())
            || event.before == event.after
        {
            return Err(invalid());
        }
        prior = Some((event.sequence, event.revision));
        let target_relation = *mapping.get(&event.relation).ok_or_else(invalid)?;
        let id = (event.relation, event.handle);
        if live.get(&id) != event.before.as_ref() { return Err(invalid()); }
        match (&event.before, &event.after) {
            (None, Some(row)) => {
                if !born.insert(id) { return Err(invalid()); }
                if generations.get(&(event.relation, event.handle.slot))
                    .is_some_and(|previous| *previous >= event.handle.generation)
                {
                    return Err(invalid());
                }
                generations.insert((event.relation, event.handle.slot), event.handle.generation);
                live.insert(id, row.clone());
            }
            (Some(_), None) => { if live.remove(&id).is_none() { return Err(invalid()); } }
            (Some(_), Some(row)) => { live.insert(id, row.clone()); }
            (None, None) => return Err(invalid()),
        }
        let before = event.before.as_ref().map(|r| transform(target_relation, r)).transpose()?;
        let after = event.after.as_ref().map(|r| transform(target_relation, r)).transpose()?;
        if before == after { return Err(invalid()); }
        output.push(TransportedBagMutation875 {
            original: event.clone(), target_relation, target_handle: None, before, after,
        });
    }

    // Exact cutover state must equal the original pinned B1: this rules out a
    // missing WAL mutation even when the resulting values contain duplicates.
    for witness in witnesses {
        let mut expected = BTreeMap::new();
        for (handle, row) in witness.old_occurrences.iter() {
            if expected.insert(*handle, row).is_some()
                || live.get(&(witness.source_relation, *handle)) != Some(row)
            {
                return Err(invalid());
            }
        }
        if live.iter().filter(|((relation, _), _)| *relation == witness.source_relation).count()
            != expected.len()
        {
            return Err(invalid());
        }
    }
    // Reuse the already-established B1 identity transport, not a separate path for
    // matching rows by value. The synthetic order is solely a bijection check;
    // original WAL sequence numbers are retained independently in `output`.
    let mut rank_events = Vec::new();
    for witness in witnesses {
        for (handle, _) in witness.old_occurrences.iter() {
            rank_events.push(CausalCheckpointEvent415 {
                sequence: rank_events.len() as u64, mass: 1,
                relation: witness.source_relation, source_revision,
                handle: *handle, historical_row: None,
            });
        }
    }
    rank_events.sort_by_key(|event| (event.relation, event.handle));
    for (index, event) in rank_events.iter_mut().enumerate() {
        event.sequence = index as u64;
    }
    let checked = lift_bag_source_events873(
        &rank_events, source_revision, target_revision, witnesses, source_order, target_b1,
        |relation, row| transform(relation, row),
    )?;
    let ranks = rank_events.into_iter().zip(checked).map(|(old, new)|
        ((old.relation, old.handle), new.handle)
    ).collect::<BTreeMap<_, _>>();
    for event in &mut output {
        event.target_handle = ranks.get(&(event.original.relation, event.original.handle)).copied();
    }
    Ok(output)
}

/// Project original Carrier mutations, not materialized-output 415 events.
/// A Carrier Update keeps its exact B1 handle; a Delete has no replacement.
/// Each source mutation consumes one monotonically increasing source-chronology
/// ordinal, even when its relation is outside the selected Bag domain.
fn append_original_carrier_events876(
    carrier: &kernel_semantics::CarrierCommitEffect,
    tracked: &BTreeSet<SemanticId>,
    sequence: &mut u64,
    output: &mut Vec<SourceBagMutation875>,
) -> Result<(), kernel_query::RelQueryError> {
    use kernel_model::CarrierOwner;
    use kernel_semantics::CarrierMutation;
    let invalid = || kernel_query::RelQueryError::InconsistentIncrementalDelta;
    if carrier.source_revision() >= carrier.target_revision()
        || carrier.inverse_requirements640().is_err()
    {
        return Err(invalid());
    }
    for mutation in carrier.mutations() {
        let ordinal = *sequence;
        *sequence = sequence.checked_add(1).ok_or_else(invalid)?;
        let CarrierOwner::Relation(relation) = mutation.owner() else { continue };
        if !tracked.contains(&relation) { continue; }
        let (handle, before, after) = match mutation {
            CarrierMutation::Create { new } => {
                if new.owner() != CarrierOwner::Relation(relation)
                    || new.source_revision() != carrier.target_revision()
                { return Err(invalid()); }
                (new.occurrence(), None, Some(new.relation_row().ok_or_else(invalid)?.clone()))
            }
            CarrierMutation::Update { source, old, new } => {
                if source.owner != CarrierOwner::Relation(relation)
                    || source.revision != carrier.source_revision()
                    || source.occurrence != old.occurrence()
                    || old.owner() != source.owner
                    || old.source_revision() > carrier.source_revision()
                    || new.owner() != source.owner
                    || new.source_revision() != carrier.target_revision()
                    || new.occurrence() != source.occurrence
                { return Err(invalid()); }
                (source.occurrence,
                    Some(old.relation_row().ok_or_else(invalid)?.clone()),
                    Some(new.relation_row().ok_or_else(invalid)?.clone()))
            }
            CarrierMutation::Delete { source, old } => {
                if source.owner != CarrierOwner::Relation(relation)
                    || source.revision != carrier.source_revision()
                    || old.owner() != source.owner
                    || old.occurrence() != source.occurrence
                    || old.source_revision() > carrier.source_revision()
                { return Err(invalid()); }
                (source.occurrence, Some(old.relation_row().ok_or_else(invalid)?.clone()), None)
            }
        };
        output.push(SourceBagMutation875 {
            sequence: ordinal, revision: carrier.target_revision(),
            relation, handle, before, after,
        });
    }
    Ok(())
}

/// End-to-end *read-only* Bag history derivation from a cold, admitted original
/// generation. Source rows are taken from its physical checkpoint, not supplied
/// by a caller; exact WAL descriptors are paired with published causal receipts.
/// Any non-Carrier step or incomplete historical prefix fails closed. This
/// neither publishes a new 416 nor grants physical retention-cut rights.
pub(crate) fn transport_bag_from_original_recovery877(
    archive: &kernel_durability::HistoricalEpochMaterial,
    target_revision: RevisionId,
) -> Result<Vec<TransportedBagMutation875>, kernel_query::RelQueryError> {
    use kernel_durability::PublishedNativeReplayEvidence557 as _;
    let invalid = || kernel_query::RelQueryError::InconsistentIncrementalDelta;
    if target_revision <= archive.checkpoint().id() { return Err(invalid()); }
    // The same *authenticated* WAL must contain the exact RowLocal migration.
    // Neither a caller-supplied witness nor a caller-supplied target B1 grants
    // authority by matching the source history in isolation.
    let migration_prefix = archive.recovery_scan().committed_prefix_through721(target_revision)
        .ok_or_else(invalid)?;
    let migration = migration_prefix.committed().last().ok_or_else(invalid)?;
    let descriptor = &migration.descriptor;
    let source_revision = descriptor.source_revision;
    let kernel_durability::DurableTransactionIntent::SchemaMigration { program, .. } =
        &descriptor.intent else { return Err(invalid()); };
    let witnesses = &descriptor.physical_transition.as_ref()
        .ok_or_else(invalid)?.row_local_preimages718;
    if witnesses.is_empty() || witnesses.iter().any(|w|
        w.source_revision != source_revision || w.target_revision != target_revision
        || w.source_next_occurrence_slot719.is_none()
    ) || archive.checkpoint().id() > source_revision { return Err(invalid()); }
    let source = crate::recovery::replay_durable_revisions_until(
        archive.checkpoint(), archive.recovery_scan(), archive.semantic_registry(),
        source_revision,
    ).map_err(|_| invalid())?;
    let bridge = program.verify(source.semantic_context(), archive.semantic_registry())
        .map_err(|_| invalid())?;
    if descriptor.source_revision != source_revision
        || descriptor.target_revision != target_revision
        || !matches!(&descriptor.change,
            kernel_durability::DurableRevisionChange::SchemaMigration)
    { return Err(invalid()); }
    let receipts = archive.certified_native_replay_evidence789(target_revision)
        .map_err(|_| invalid())?;
    let migration_receipt = receipts.receipt(target_revision).ok_or_else(invalid)?;
    if migration_receipt.source_revision != source_revision
        || migration_receipt.target_revision != target_revision
        || migration_receipt.transaction_id != descriptor.transaction_id
        || migration_receipt.transaction_epoch != descriptor.idempotency_epoch
        || migration_receipt.intent != descriptor.intent
        || migration_receipt.change != descriptor.change.canonical_causal_projection()
    { return Err(invalid()); }
    let prefix = archive.recovery_scan().committed_prefix_through721(source_revision)
        .ok_or_else(invalid)?;
    let original_target = crate::recovery::replay_durable_revisions_until(
        archive.checkpoint(), archive.recovery_scan(), archive.semantic_registry(),
        target_revision,
    ).map_err(|_| invalid())?;
    let physical_target = crate::runtime_impl::recover_cold_historical_physical_source721(
        archive, &original_target,
    ).map_err(|_| invalid())?;
    let physical_source = crate::runtime_impl::recover_cold_historical_physical_source721(
        archive, &source,
    ).map_err(|_| invalid())?;
    let mut source_order = BTreeMap::new();
    let mut target_b1 = BTreeMap::new();
    for witness in witnesses {
        let source_leaf = physical_source.relation(witness.source_relation).ok_or_else(invalid)?;
        if source_order.insert(witness.source_relation, source_leaf.occurrence().iter_occurrence_handles_in_logical_order().into_iter().collect()).is_some() { return Err(invalid()); }
        let leaf = physical_target.relation(witness.target_relation).ok_or_else(invalid)?;
        let actual = leaf.occurrence().iter_occurrence_handles_in_logical_order()
            .into_iter().map(|handle| {
                leaf.row(handle).map(|row| (handle, row)).ok_or_else(invalid)
            }).collect::<Result<Vec<_>, _>>()?;
        if target_b1.insert(witness.target_relation, actual).is_some() {
            return Err(invalid());
        }
    }
    let base = crate::runtime_impl::recover_cold_historical_physical_source721(
        archive, archive.checkpoint(),
    ).map_err(|_| invalid())?;
    let mut genesis = BTreeMap::new();
    let mut tracked = BTreeSet::new();
    for witness in witnesses {
        if !tracked.insert(witness.source_relation) { return Err(invalid()); }
        let leaf = base.relation(witness.source_relation).ok_or_else(invalid)?;
        let mut rows = Vec::new();
        for handle in leaf.occurrence().iter_occurrence_handles_in_logical_order() {
            rows.push((handle, leaf.row(handle).ok_or_else(invalid)?));
        }
        if genesis.insert(witness.source_relation, rows).is_some() {
            return Err(invalid());
        }
    }
    let mut mutations = Vec::new();
    let mut seq = 0u64;
    let mut prior = archive.checkpoint().id();
    for step in prefix.committed() {
        let descriptor = &step.descriptor;
        if descriptor.source_revision != prior
            || descriptor.target_revision <= prior
            || step.prepare_lsn >= step.commit_lsn
            || step.prepare_lsn == 0
        { return Err(invalid()); }
        let receipt = receipts.receipt(descriptor.target_revision).ok_or_else(invalid)?;
        if receipt.source_revision != descriptor.source_revision
            || receipt.target_revision != descriptor.target_revision
            || receipt.transaction_id != descriptor.transaction_id
            || receipt.transaction_epoch != descriptor.idempotency_epoch
            || receipt.change != descriptor.change.canonical_causal_projection()
        { return Err(invalid()); }
        let carrier = match &receipt.change {
            kernel_durability::DurableRevisionChange::RelationData {
                carrier_effect: Some(carrier), ..
            } | kernel_durability::DurableRevisionChange::MixedRevision {
                carrier_effect: Some(carrier), ..
            } => carrier,
            _ => return Err(invalid()),
        };
        if carrier.source_revision() != prior
            || carrier.target_revision() != descriptor.target_revision
        { return Err(invalid()); }
        append_original_carrier_events876(carrier, &tracked, &mut seq, &mut mutations)?;
        prior = descriptor.target_revision;
    }
    if prior != source_revision { return Err(invalid()); }
    transport_bag_wal_history875(
        &genesis, &mutations, source_revision, target_revision,
        witnesses, &source_order, &target_b1,
        |relation, row| bridge.transform_row_local_slice(relation, row)
            .map_err(|_| invalid()),
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CausalOrderCheckpointImage415 {
    materialization_id: kernel_types::MaterializationId,
    checkpoint_revision: RevisionId,
    query: RelExpr,
    result_type: kernel_query::RelType,
    next_event: u64,
    domain_token: [u8; 32],
    events: Vec<CausalCheckpointEvent415>,
    integrity: [u8; 32],
}

impl CausalOrderCheckpointImage415 {
    /// Bounded, self-contained candidate image. The enclosing generation's
    /// authenticated metadata/manifest must publish these bytes atomically.
    fn encode415(&self) -> Result<Vec<u8>, kernel_query::RelQueryError> {
        let invalid = || kernel_query::RelQueryError::InconsistentIncrementalDelta;
        if self.integrity != self.compute_integrity()? {
            return Err(invalid());
        }
        self.validate_run_geometry1123()?;
        let mut out = Vec::new();
        out.extend_from_slice(b"CFCO1123");
        out.extend_from_slice(&self.materialization_id.raw().to_le_bytes());
        out.extend_from_slice(&self.checkpoint_revision.raw().to_le_bytes());
        out.extend_from_slice(&self.next_event.to_le_bytes());
        out.extend_from_slice(&self.domain_token);
        out.extend_from_slice(&u64::try_from(self.events.len()).map_err(|_| invalid())?.to_le_bytes());
        for event in &self.events {
            out.extend_from_slice(&event.sequence.to_le_bytes());
            out.extend_from_slice(&event.relation.raw().to_le_bytes());
            out.extend_from_slice(&event.source_revision.raw().to_le_bytes());
            out.extend_from_slice(&u64::try_from(event.handle.slot).map_err(|_| invalid())?.to_le_bytes());
            out.extend_from_slice(&event.handle.generation.to_le_bytes());
            let weighted = event.mass > 1;
            out.push(u8::from(event.historical_row.is_some()) | if weighted { 2 } else { 0 });
            if weighted { out.extend_from_slice(&event.mass.to_le_bytes()); }
            if let Some(row) = &event.historical_row {
                let encoded = kernel_durability::encode_checkpoint_rows(&[row.clone()])
                    .map_err(|_| invalid())?;
                out.extend_from_slice(&u64::try_from(encoded.len()).map_err(|_| invalid())?.to_le_bytes());
                out.extend_from_slice(&encoded);
            }
        }
        out.extend_from_slice(&self.integrity);
        Ok(out)
    }

    fn decode415(
        bytes: &[u8],
        expected_query: &RelExpr,
        expected_type: &kernel_query::RelType,
    ) -> Result<Self, kernel_query::RelQueryError> {
        fn take<'a>(bytes: &'a [u8], position: &mut usize, count: usize) -> Option<&'a [u8]> {
            let end = position.checked_add(count)?;
            let slice = bytes.get(*position..end)?;
            *position = end;
            Some(slice)
        }
        fn number<const N: usize>(bytes: &[u8], position: &mut usize) -> Option<[u8; N]> {
            Some(take(bytes, position, N)?.try_into().ok()?)
        }
        let invalid = || kernel_query::RelQueryError::InconsistentIncrementalDelta;
        if bytes.len() > 64 * 1024 * 1024 {
            return Err(invalid());
        }
        let mut position = 0;
        if take(bytes, &mut position, 8) != Some(&b"CFCO1123"[..]) {
            return Err(invalid());
        }
        let materialization_id = kernel_types::MaterializationId::new(
            u128::from_le_bytes(number(bytes, &mut position).ok_or_else(invalid)?));
        let checkpoint_revision = RevisionId::new(
            u64::from_le_bytes(number(bytes, &mut position).ok_or_else(invalid)?));
        let next_event = u64::from_le_bytes(number(bytes, &mut position).ok_or_else(invalid)?);
        let domain_token = number(bytes, &mut position).ok_or_else(invalid)?;
        let event_count = usize::try_from(u64::from_le_bytes(
            number(bytes, &mut position).ok_or_else(invalid)?)).map_err(|_| invalid())?;
        // 49 bytes minimum per event plus a trailing 32-byte digest.
        if event_count > bytes.len().saturating_sub(position + 32) / 49 {
            return Err(invalid());
        }
        let mut events = Vec::with_capacity(event_count);
        for _ in 0..event_count {
            let sequence = u64::from_le_bytes(number(bytes, &mut position).ok_or_else(invalid)?);
            let relation = SemanticId::new(u128::from_le_bytes(number(bytes, &mut position).ok_or_else(invalid)?));
            let source_revision = RevisionId::new(u64::from_le_bytes(number(bytes, &mut position).ok_or_else(invalid)?));
            let slot = usize::try_from(u64::from_le_bytes(number(bytes, &mut position).ok_or_else(invalid)?))
                .map_err(|_| invalid())?;
            let generation = u64::from_le_bytes(number(bytes, &mut position).ok_or_else(invalid)?);
            let flag = take(bytes, &mut position, 1).ok_or_else(invalid)?[0];
            if flag > 3 { return Err(invalid()); }
            let mass = if flag & 2 != 0 {
                let mass = u64::from_le_bytes(number(bytes, &mut position).ok_or_else(invalid)?);
                if mass <= 1 { return Err(invalid()); }
                mass
            } else { 1 };
            let historical_row = match flag & 1 {
                0 => None,
                1 => {
                    let size = usize::try_from(u64::from_le_bytes(
                        number(bytes, &mut position).ok_or_else(invalid)?)).map_err(|_| invalid())?;
                    let encoded = take(bytes, &mut position, size).ok_or_else(invalid)?;
                    let mut rows = kernel_durability::decode_checkpoint_rows(encoded)
                        .map_err(|_| invalid())?;
                    if rows.len() != 1 { return Err(invalid()); }
                    Some(rows.remove(0))
                }
                _ => return Err(invalid()),
            };
            events.push(CausalCheckpointEvent415 {
                sequence, mass, relation, source_revision,
                handle: kernel_types::StableRowHandle { slot, generation },
                historical_row,
            });
        }
        let integrity = number(bytes, &mut position).ok_or_else(invalid)?;
        if position != bytes.len() { return Err(invalid()); }
        let image = Self {
            materialization_id, checkpoint_revision, next_event, domain_token,
            query: expected_query.clone(), result_type: expected_type.clone(),
            events, integrity,
        };
        if image.compute_integrity()? != image.integrity {
            return Err(invalid());
        }
        image.validate_run_geometry1123()?;
        Ok(image)
    }

    fn validate_run_geometry1123(&self) -> Result<(), kernel_query::RelQueryError> {
        let invalid = || kernel_query::RelQueryError::InconsistentIncrementalDelta;
        let mut end = 0u64;
        for event in &self.events {
            if event.mass == 0 || event.sequence < end || event.source_revision > self.checkpoint_revision { return Err(invalid()); }
            end = event.sequence.checked_add(event.mass).ok_or_else(invalid)?;
            if end > self.next_event { return Err(invalid()); }
        }
        Ok(())
    }

    /// Derive a new Bag chronology from the *original* authenticated 415
    /// order and the single canonical RowLocal B1 transition. The target rows
    /// must come from the pinned native Physical/B1 owners, never a candidate
    /// ordered by value. This derives an image; it does not publish a checkpoint.
    fn lift_row_local_bag_epoch873(
        &self,
        target_revision: RevisionId,
        target_query: &RelExpr,
        target_type: &kernel_query::RelType,
        target_domain: [u8; 32],
        witnesses: &[kernel_durability::DurableRowLocalPreimage718],
        source_roots: &BTreeMap<SemanticId, Arc<crate::DirectRelationRoot>>,
        target_roots: &BTreeMap<SemanticId, Arc<crate::DirectRelationRoot>>,
        transport: &kernel_transport::SchemaMigrationTransport,
    ) -> Result<Self, kernel_query::RelQueryError> {
        let invalid = || kernel_query::RelQueryError::InconsistentIncrementalDelta;
        if self.compute_integrity()? != self.integrity
            || !matches!(self.result_type.semantics, kernel_schema::RelationSemantics::Bag { .. })
            || !matches!(target_type.semantics, kernel_schema::RelationSemantics::Bag { .. })
            || target_revision <= self.checkpoint_revision
        {
            return Err(invalid());
        }
        let old_sources = CausalOutputOrderWitness414::checkpoint_source_relations572(&self.query)
            .ok_or_else(invalid)?;
        let new_sources = CausalOutputOrderWitness414::checkpoint_source_relations572(target_query)
            .ok_or_else(invalid)?;
        if old_sources.len() != witnesses.len() || new_sources.len() != witnesses.len()
            || old_sources.iter().copied().collect::<BTreeSet<_>>()
                != witnesses.iter().map(|w| w.source_relation).collect()
            || new_sources.iter().copied().collect::<BTreeSet<_>>()
                != witnesses.iter().map(|w| w.target_relation).collect()
        {
            return Err(invalid());
        }
        let mut source_order = BTreeMap::new();
        let mut physical = BTreeMap::new();
        for witness in witnesses {
            let source_leaf = source_roots.get(&witness.source_relation).ok_or_else(invalid)?;
            if source_leaf.revision() != self.checkpoint_revision { return Err(invalid()); }
            if source_order.insert(witness.source_relation, source_leaf.occurrence().iter_occurrence_handles_in_logical_order().into_iter().collect()).is_some() { return Err(invalid()); }
            let leaf = target_roots.get(&witness.target_relation).ok_or_else(invalid)?;
            if leaf.revision() != target_revision { return Err(invalid()); }
            let mut rows = Vec::new();
            for handle in leaf.occurrence().occurrence_handles_in_logical_order() {
                rows.push((handle, leaf.row(handle).ok_or_else(invalid)?));
            }
            if physical.insert(witness.target_relation, rows).is_some() {
                return Err(invalid());
            }
        }
        let events = lift_bag_source_events873(
            &self.events, self.checkpoint_revision, target_revision,
            witnesses, &source_order, &physical,
            |relation, row| transport.transform_row_local_slice(relation, row)
                .map_err(|_| invalid()),
        )?;
        if events.last().is_some_and(|last| last.sequence >= self.next_event) {
            return Err(invalid());
        }
        let mut result = Self {
            materialization_id: self.materialization_id,
            checkpoint_revision: target_revision,
            query: target_query.clone(),
            result_type: target_type.clone(),
            next_event: self.next_event,
            domain_token: target_domain,
            events,
            integrity: [0; 32],
        };
        result.integrity = result.compute_integrity()?;
        Ok(result)
    }

    fn compute_integrity(&self) -> Result<[u8; 32], kernel_query::RelQueryError> {
        use sha2::Digest;
        let mut hash = sha2::Sha256::new();
        hash.update(b"CFMD/causal-order-checkpoint/1123/v1");
        hash.update(self.domain_token);
        hash.update(self.materialization_id.raw().to_le_bytes());
        hash.update(self.checkpoint_revision.raw().to_le_bytes());
        hash.update(self.next_event.to_le_bytes());
        let query = format!("{:?}", (&self.query, &self.result_type));
        hash.update(u64::try_from(query.len()).map_err(|_| kernel_query::RelQueryError::InconsistentIncrementalDelta)?.to_le_bytes());
        hash.update(query.as_bytes());
        hash.update(u64::try_from(self.events.len()).map_err(|_| kernel_query::RelQueryError::InconsistentIncrementalDelta)?.to_le_bytes());
        for item in &self.events {
            hash.update(item.sequence.to_le_bytes());
            hash.update(item.relation.raw().to_le_bytes());
            hash.update(item.source_revision.raw().to_le_bytes());
            hash.update(u64::try_from(item.handle.slot).map_err(|_| kernel_query::RelQueryError::InconsistentIncrementalDelta)?.to_le_bytes());
            hash.update(item.handle.generation.to_le_bytes());
            let weighted = item.mass > 1;
            hash.update([u8::from(item.historical_row.is_some()) | if weighted { 2 } else { 0 }]);
            if weighted { hash.update(item.mass.to_le_bytes()); }
            if let Some(row) = &item.historical_row {
                let payload = kernel_durability::encode_checkpoint_rows(&[row.clone()])
                    .map_err(|_| kernel_query::RelQueryError::InconsistentIncrementalDelta)?;
                hash.update(u64::try_from(payload.len()).map_err(|_| kernel_query::RelQueryError::InconsistentIncrementalDelta)?.to_le_bytes());
                hash.update(payload);
            }
        }
        Ok(hash.finalize().into())
    }
    /// Match row-bearing 415 coordinates against independently recovered native
    /// B1 source roots. This proves the coordinates of historical capsules,
    /// not their causal ordering or authorization for atomic publication.
    fn certify_archived_b1_births779(
        &self,
        reconstructed: &BTreeMap<RevisionId, Arc<crate::DirectRelationSetRoot>>,
        context: &kernel_schema::SemanticContext,
    ) -> Result<usize, kernel_query::RelQueryError> {
        let invalid = || kernel_query::RelQueryError::InconsistentIncrementalDelta;
        if kernel_durability::DurableCausalCheckpoint416::rowfree_bag_union_sources765(
            &self.query, context,
        ).is_none() {
            return Err(invalid());
        }
        let mut verified = 0usize;
        for event in &self.events {
            if event.mass != 1 { return Err(invalid()); }
            let Some(row) = &event.historical_row else { continue; };
            if event.source_revision >= self.checkpoint_revision {
                return Err(invalid());
            }
            let source = reconstructed.get(&event.source_revision).ok_or_else(invalid)?;
            if source.revision() != event.source_revision
                || !source.semantic_context().definitionally_equivalent(context)
            {
                return Err(invalid());
            }
            let birth = source.pin_relation_epoch307(event.relation).map_err(|_| invalid())?;
            if birth.source().revision() != event.source_revision
                || birth.source().row(event.handle).as_ref() != Some(row)
            {
                return Err(invalid());
            }
            verified += 1;
        }
        if verified == 0 { return Err(invalid()); }
        Ok(verified)
    }

}

/// A row-preserving unary expression has exactly one physical Bag occurrence
/// for each surviving output occurrence. This admits no value-transforming
/// projection, join product, grouping, or duplicate-producing union.
fn row_preserving_source881(query: &RelExpr) -> Option<SemanticId> {
    match query {
        RelExpr::Scan(relation) => Some(*relation),
        RelExpr::FilterEqConst { input, .. }
        | RelExpr::FilterEqColumns { input, .. }
        | RelExpr::FilterOrderConst { input, .. } => row_preserving_source881(input),
        _ => None,
    }
}

/// Evaluate the complete unary operator path against the original physical row.
/// The physical handle is never manufactured from output equality.
fn row_preserving_matches881(
    query: &RelExpr,
    row: &kernel_query::Row,
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<bool, kernel_query::RelQueryError> {
    match query {
        RelExpr::Scan(_) => Ok(true),
        RelExpr::FilterEqConst { input, column, value, equivalence } => {
            if !row_preserving_matches881(input, row, context, registry)? { return Ok(false); }
            let candidate = row.get(*column)
                .ok_or(kernel_query::RelQueryError::ColumnOutOfBounds)?;
            registry.equivalent(context, *equivalence, candidate, value).map_err(Into::into)
        }
        RelExpr::FilterEqColumns { input, left_column, right_column, equivalence } => {
            if !row_preserving_matches881(input, row, context, registry)? { return Ok(false); }
            let left = row.get(*left_column)
                .ok_or(kernel_query::RelQueryError::ColumnOutOfBounds)?;
            let right = row.get(*right_column)
                .ok_or(kernel_query::RelQueryError::ColumnOutOfBounds)?;
            registry.equivalent(context, *equivalence, left, right).map_err(Into::into)
        }
        RelExpr::FilterOrderConst { input, column, value, ordering, comparison } => {
            if !row_preserving_matches881(input, row, context, registry)? { return Ok(false); }
            let candidate = row.get(*column)
                .ok_or(kernel_query::RelQueryError::ColumnOutOfBounds)?;
            let order = registry.compare(context, *ordering, candidate, value)?;
            Ok(match comparison {
                kernel_query::OrderComparison::Less => order.is_lt(),
                kernel_query::OrderComparison::LessOrEqual => order.is_le(),
                kernel_query::OrderComparison::Greater => order.is_gt(),
                kernel_query::OrderComparison::GreaterOrEqual => order.is_ge(),
            })
        }
        _ => Err(kernel_query::RelQueryError::InconsistentIncrementalDelta),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CausalEventRun1122 {
    occurrence: CausalPhysicalOccurrence414,
    mass: u64,
}

impl CausalPhysicalOccurrence414 {
    fn same_birth1122(&self, other: &Self) -> bool {
        self.handle == other.handle && match (&self.source, &other.source) {
            (CausalOccurrenceSource415::Physical(a), CausalOccurrenceSource415::Physical(b)) => Arc::ptr_eq(a, b),
            (CausalOccurrenceSource415::Historical(a), CausalOccurrenceSource415::Historical(b)) => a == b,
            _ => false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CausalBaselineLaw1123 {
    AntiJoin(usize),
    Difference,
    Union,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CausalBaseline1122 {
    left: Arc<crate::DirectRelationRoot>,
    right: Arc<crate::DirectRelationRoot>,
    law: CausalBaselineLaw1123,
    retired: PersistentOrdMap<kernel_query::CanonicalRowKey, u64>,
}

impl CausalBaseline1122 {
    fn blocked_prefix1123(&self, row: &[Value]) -> Result<u64, kernel_query::RelQueryError> {
        let invalid = || kernel_query::RelQueryError::InconsistentIncrementalDelta;
        let left_mass = self.left.occurrence().live_gamma_class_mass1122(row)?;
        let blocked = match self.law {
            CausalBaselineLaw1123::AntiJoin(column) => {
                if self.right.occurrence().live_gamma_class_mass1122(std::slice::from_ref(row.get(column).ok_or_else(invalid)?))? == 0 { 0 } else { left_mass }
            }
            CausalBaselineLaw1123::Difference => left_mass.min(self.right.occurrence().live_gamma_class_mass1122(row)?),
            CausalBaselineLaw1123::Union => 0,
        };
        u64::try_from(blocked).map_err(|_| invalid())
    }

    fn initial_mass1123(&self, row: &[Value]) -> Result<u64, kernel_query::RelQueryError> {
        let invalid = || kernel_query::RelQueryError::InconsistentIncrementalDelta;
        let left = u64::try_from(self.left.occurrence().live_gamma_class_mass1122(row)?).map_err(|_| invalid())?;
        if self.law == CausalBaselineLaw1123::Union {
            let right = u64::try_from(self.right.occurrence().live_gamma_class_mass1122(row)?).map_err(|_| invalid())?;
            return left.checked_add(right).ok_or_else(invalid);
        }
        left.checked_sub(self.blocked_prefix1123(row)?).ok_or_else(invalid)
    }

    fn consume1122(&mut self, row: &[Value], key: &kernel_query::CanonicalRowKey, mass: u64) -> Result<u64, kernel_query::RelQueryError> {
        let initial = self.initial_mass1123(row)?;
        let retired = self.retired.get(key).copied().unwrap_or(0);
        let consumed = mass.min(initial.checked_sub(retired).ok_or(kernel_query::RelQueryError::InconsistentIncrementalDelta)?);
        if consumed != 0 { self.retired.insert(key.clone(), retired + consumed); }
        Ok(mass - consumed)
    }

    fn visit1122(&self, mut visit: impl FnMut(u64, &CausalPhysicalOccurrence414) -> Result<(), kernel_query::RelQueryError>) -> Result<(), kernel_query::RelQueryError> {
        let invalid = || kernel_query::RelQueryError::InconsistentIncrementalDelta;
        let mut skip = BTreeMap::<&kernel_query::CanonicalRowKey, u64>::new();
        let sources = [&self.left, &self.right];
        let count = if self.law == CausalBaselineLaw1123::Union { 2 } else { 1 };
        let mut sequence = 0u64;
        for source in &sources[..count] {
            for handle in source.occurrence().iter_occurrence_handles_in_logical_order() {
                let rank = sequence;
                sequence = sequence.checked_add(1).ok_or_else(invalid)?;
                let key = source.occurrence().canonical_class_key1122(handle).ok_or_else(invalid)?;
                let remaining = match skip.entry(key) {
                    std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
                    std::collections::btree_map::Entry::Vacant(entry) => {
                        let row = source.row(handle).ok_or_else(invalid)?;
                        let blocked = self.blocked_prefix1123(&row)?;
                        entry.insert(blocked.checked_add(self.retired.get(key).copied().unwrap_or(0)).ok_or_else(invalid)?)
                    }
                };
                if *remaining != 0 { *remaining -= 1; continue; }
                visit(rank, &CausalPhysicalOccurrence414 { source: CausalOccurrenceSource415::Physical(Arc::clone(source)), handle })?;
            }
        }
        if skip.values().any(|mass| *mass != 0) { return Err(invalid()); }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CausalOutputOrderWitness414 {
    key_product1127: Option<KeyProductChronology1127>,
    baseline: Option<CausalBaseline1122>,
    ordered: PersistentOrdMap<u64, CausalEventRun1122>,
    by_class: PersistentOrdMap<kernel_query::CanonicalRowKey, PersistentOrdSet<u64>>,
    next_event: u64,
    result_type: kernel_query::RelType,
}

impl CausalOutputOrderWitness414 {
    fn source_relations(query: &RelExpr) -> Option<Vec<SemanticId>> {
        query.causal_identity_sources414()
    }

    fn checkpoint_source_relations572(query: &RelExpr) -> Option<Vec<SemanticId>> {
        row_preserving_source881(query).map(|relation| vec![relation])
            .or_else(|| Self::source_relations(query))
    }

    fn source_occurrences(
        query: &RelExpr,
        roots: &BTreeMap<SemanticId, Arc<crate::DirectRelationRoot>>,
    ) -> Result<Vec<CausalPhysicalOccurrence414>, kernel_query::RelQueryError> {
        let mut result = Vec::new();
        for relation in Self::source_relations(query)
            .ok_or(kernel_query::RelQueryError::InconsistentIncrementalDelta)? {
            let leaf = roots.get(&relation)
                .ok_or(kernel_query::RelQueryError::UnknownRelation(relation))?;
            for handle in leaf.occurrence().occurrence_handles_in_logical_order() {
                result.push(CausalPhysicalOccurrence414 {
                    source: CausalOccurrenceSource415::Physical(Arc::clone(leaf)), handle,
                });
            }
        }
        Ok(result)
    }

    fn key(
        row: &kernel_query::Row,
        canonicalizer: &kernel_query::RelationRowCanonicalizer,
    ) -> Result<kernel_query::CanonicalRowKey, kernel_query::RelQueryError> {
        Ok(canonicalizer.certify_row(row)?.canonical_key().clone())
    }

    fn exact_row_fingerprint418(row: &[kernel_model::Value]) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        row.hash(&mut hasher);
        hasher.finish()
    }

    fn insert_run_at1122(
        &mut self,
        id: u64,
        occurrence: CausalPhysicalOccurrence414,
        mass: u64,
        canonicalizer: &kernel_query::RelationRowCanonicalizer,
    ) -> Result<(), kernel_query::RelQueryError> {
        let invalid = || kernel_query::RelQueryError::InconsistentIncrementalDelta;
        if mass == 0 || id.checked_add(mass).is_none() { return Err(invalid()); }
        // Only an identical certified birth can share an event run. Equal Γ
        // classes, or even equal rows from distinct births, do not suffice.
        if let Some((previous, run)) = self.ordered.iter().next_back() {
            let previous = *previous;
            let end = previous.checked_add(run.mass).ok_or_else(invalid)?;
            if end > id { return Err(invalid()); }
            if end == id && run.occurrence.same_birth1122(&occurrence) {
                let new_mass = run.mass.checked_add(mass).ok_or_else(invalid)?;
                self.ordered.get_mut(&previous).ok_or_else(invalid)?.mass = new_mass;
                return Ok(());
            }
        }
        let key = Self::key(&occurrence.row()?, canonicalizer)?;
        let mut bucket = self.by_class.get(&key).cloned().unwrap_or_default();
        if !bucket.insert(id) { return Err(invalid()); }
        if self.ordered.insert(id, CausalEventRun1122 { occurrence, mass }).is_some() {
            return Err(invalid());
        }
        self.by_class.insert(key, bucket);
        Ok(())
    }

    fn insert_weighted1122(
        &mut self,
        occurrence: CausalPhysicalOccurrence414,
        mass: u64,
        canonicalizer: &kernel_query::RelationRowCanonicalizer,
    ) -> Result<(), kernel_query::RelQueryError> {
        let id = self.next_event;
        let end = id.checked_add(mass).ok_or(kernel_query::RelQueryError::TransitionEpochExhausted)?;
        self.insert_run_at1122(id, occurrence, mass, canonicalizer)?;
        self.next_event = end;
        Ok(())
    }

    fn insert(
        &mut self,
        occurrence: CausalPhysicalOccurrence414,
        canonicalizer: &kernel_query::RelationRowCanonicalizer,
    ) -> Result<(), kernel_query::RelQueryError> {
        self.insert_weighted1122(occurrence, 1, canonicalizer)
    }

    fn remove_weighted1122(
        &mut self, row: &[Value], key: kernel_query::CanonicalRowKey, mut mass: u64,
    ) -> Result<(), kernel_query::RelQueryError> {
        let invalid = || kernel_query::RelQueryError::InconsistentIncrementalDelta;
        if let Some(baseline) = &mut self.baseline { mass = baseline.consume1122(row, &key, mass)?; }
        if mass == 0 { return Ok(()); }
        let mut bucket = self.by_class.get(&key).cloned().ok_or_else(invalid)?;
        while mass != 0 {
            let id = *bucket.iter().next().ok_or_else(invalid)?;
            let mut run = self.ordered.remove(&id).ok_or_else(invalid)?;
            if !bucket.remove(&id) { return Err(invalid()); }
            if mass < run.mass {
                let remaining = id.checked_add(mass).ok_or_else(invalid)?;
                run.mass -= mass;
                if !bucket.insert(remaining) || self.ordered.insert(remaining, run).is_some() {
                    return Err(invalid());
                }
                break;
            }
            mass -= run.mass;
        }
        if bucket.is_empty() { self.by_class.remove(&key); }
        else { self.by_class.insert(key, bucket); }
        Ok(())
    }

    fn logical_mass1122(&self) -> Result<usize, kernel_query::RelQueryError> {
        if let Some(product) = &self.key_product1127 { return usize::try_from(product.mass()).map_err(|_| invalid_key_product1127()); }
        self.ordered.values().try_fold(0usize, |sum, run| {
            usize::try_from(run.mass).ok().and_then(|mass| sum.checked_add(mass))
                .ok_or(kernel_query::RelQueryError::DerivedIdentityExhausted)
        })
    }

    fn occurrences1122(&self) -> impl Iterator<Item=(u64, &CausalPhysicalOccurrence414)> {
        self.ordered.iter().flat_map(|(start, run)| {
            (*start..(*start + run.mass)).map(move |sequence| (sequence, &run.occurrence))
        })
    }

    fn visit_occurrences1122(&self, mut visit: impl FnMut(u64, &CausalPhysicalOccurrence414) -> Result<(), kernel_query::RelQueryError>) -> Result<(), kernel_query::RelQueryError> {
        if self.key_product1127.is_some() { return Err(invalid_key_product1127()); }
        if let Some(baseline) = &self.baseline { baseline.visit1122(&mut visit)?; }
        for (sequence, occurrence) in self.occurrences1122() { visit(sequence, occurrence)?; }
        Ok(())
    }

    fn visit_runs1123(&self, mut visit: impl FnMut(u64, u64, &CausalPhysicalOccurrence414) -> Result<(), kernel_query::RelQueryError>) -> Result<(), kernel_query::RelQueryError> {
        if self.key_product1127.is_some() { return Err(invalid_key_product1127()); }
        if let Some(baseline) = &self.baseline { baseline.visit1122(|sequence, occurrence| visit(sequence, 1, occurrence))?; }
        for (sequence, run) in self.ordered.iter() { visit(*sequence, run.mass, &run.occurrence)?; }
        Ok(())
    }

    fn bind_baseline1123(query: &RelExpr, roots: &BTreeMap<SemanticId, Arc<crate::DirectRelationRoot>>,
        context: &kernel_schema::SemanticContext,
    ) -> Result<Option<CausalBaseline1122>, kernel_query::RelQueryError> {
        if !kernel_query::WorkloadSelectedObservationPlan::certifies_lazy_bag_shape1123(query, context) { return Ok(None); }
        let (left, right, law) = match query {
            RelExpr::AntiJoin { left, right, left_column, .. } => (left, right, CausalBaselineLaw1123::AntiJoin(*left_column)),
            RelExpr::Difference { left, right } => (left, right, CausalBaselineLaw1123::Difference),
            RelExpr::Union { left, right } => (left, right, CausalBaselineLaw1123::Union),
            _ => unreachable!(),
        };
        let (RelExpr::Scan(left), RelExpr::Scan(right)) = (left.as_ref(), right.as_ref()) else { unreachable!() };
        let left = roots.get(left).ok_or(kernel_query::RelQueryError::UnknownRelation(*left))?.clone();
        let right = roots.get(right).ok_or(kernel_query::RelQueryError::UnknownRelation(*right))?.clone();
        Ok(Some(CausalBaseline1122 { left, right, law, retired: PersistentOrdMap::default() }))
    }

    fn seed_lazy_bag1123(query: &RelExpr, roots: &BTreeMap<SemanticId, Arc<crate::DirectRelationRoot>>,
        plan: &kernel_query::WorkloadSelectedObservationPlan, context: &kernel_schema::SemanticContext, revision: RevisionId,
        migration: Option<(&Self, &BTreeMap<SemanticId, Arc<crate::DirectRelationRoot>>, RevisionId, &crate::direct_relation_root::CertifiedMigrationTargetTransition1193)>,
    ) -> Result<Option<Self>, kernel_query::RelQueryError> {
        if plan.certifies_key_product1127(query, context) {
            let _phase = cfmd_allocator::AllocationPhase::start("key_product1127_seed");
            let input = if let Some((prior, old_roots, old_revision, delta)) = migration {
                let chronology=prior.key_product1127.as_ref().ok_or_else(invalid_key_product1127)?;
                if chronology.mass()!=prior.next_event || prior.baseline.is_some() || !prior.ordered.is_empty() || !prior.by_class.is_empty(){return Err(invalid_key_product1127());}
                KeyProductInput1127::capture_migration1193(query,roots,context,revision,chronology,old_roots,old_revision,delta)?
            } else { KeyProductInput1127::capture(query, roots, context, revision)? };
            let (product, next_event) = KeyProductChronology1127::seed(&input)?;
            return Ok(Some(Self { key_product1127: Some(product), baseline: None, ordered: PersistentOrdMap::default(), by_class: PersistentOrdMap::default(), next_event, result_type: plan.result_type().clone() }));
        }
        if !plan.certifies_lazy_bag1123(query, context) { return Ok(None); }
        let baseline = Self::bind_baseline1123(query, roots, context)?.ok_or(kernel_query::RelQueryError::InconsistentIncrementalDelta)?;
        let next_event = baseline.left.occurrence().occurrence_count().checked_add(if baseline.law == CausalBaselineLaw1123::Union { baseline.right.occurrence().occurrence_count() } else { 0 }).and_then(|mass| u64::try_from(mass).ok()).ok_or(kernel_query::RelQueryError::DerivedIdentityExhausted)?;
        Ok(Some(Self { key_product1127: None, baseline: Some(baseline), ordered: PersistentOrdMap::default(), by_class: PersistentOrdMap::default(), next_event, result_type: plan.result_type().clone() }))
    }

    fn pristine_baseline_digest1125(&self, query: &RelExpr,
        roots: &BTreeMap<SemanticId, Arc<crate::DirectRelationRoot>>,
        context: &kernel_schema::SemanticContext,
    ) -> Result<Option<[u8;32]>, kernel_query::RelQueryError> {
        use sha2::Digest;
        let invalid=||kernel_query::RelQueryError::InconsistentIncrementalDelta;
        let Some(baseline)=&self.baseline else { return Ok(None); };
        // Union still uses the explicit identity history required by the
        // original archived Carrier witness. Never replace published events
        // or an old pinned generation by a fresh seed of equal current rows.
        if baseline.law==CausalBaselineLaw1123::Union || !baseline.retired.is_empty()
            || !self.ordered.is_empty() || !self.by_class.is_empty() { return Ok(None); }
        let Some(current)=Self::bind_baseline1123(query,roots,context)? else { return Ok(None); };
        if current.law!=baseline.law || !current.left.shares_passthrough_content1118(&baseline.left)
            || !current.right.shares_passthrough_content1118(&baseline.right) { return Ok(None); }
        if u64::try_from(current.left.occurrence().occurrence_count()).map_err(|_|invalid())? != self.next_event { return Ok(None); }
        let mut hash=sha2::Sha256::new();
        hash.update(b"CFMD/B1-pristine-ordered-sources/1125/v1");
        for (alias,source) in [&current.left,&current.right].into_iter().enumerate() {
            hash.update([alias as u8]);
            let occurrence=source.occurrence();
            hash.update(u64::try_from(occurrence.occurrence_count()).map_err(|_|invalid())?.to_le_bytes());
            hash.update(u64::try_from(occurrence.next_occurrence_slot()).map_err(|_|invalid())?.to_le_bytes());
            for handle in occurrence.iter_occurrence_handles_in_logical_order() {
                hash.update(u64::try_from(handle.slot).map_err(|_|invalid())?.to_le_bytes());
                hash.update(handle.generation.to_le_bytes());
            }
        }
        Ok(Some(hash.finalize().into()))
    }

    // Verify the extensional multiplicity of the imported chronology against
    // the independently admitted B1 class indexes, not expanded output rows.
    // This does not replace authentication of the historical birth/order.
    fn certify_direct_bag_mass1123(&self, baseline: &CausalBaseline1122) -> Result<(), kernel_query::RelQueryError> {
        let invalid = || kernel_query::RelQueryError::InconsistentIncrementalDelta;
        let mut seen = BTreeSet::new();
        let mut nonempty = 0usize;
        let sources = [&baseline.left, &baseline.right];
        let count = if baseline.law == CausalBaselineLaw1123::Union { 2 } else { 1 };
        for source in &sources[..count] {
            for handle in source.occurrence().iter_occurrence_handles_in_logical_order() {
                let key = source.occurrence().canonical_class_key1122(handle).ok_or_else(invalid)?;
                if !seen.insert(key) { continue; }
                let row = source.row(handle).ok_or_else(invalid)?;
                let expected = baseline.initial_mass1123(&row)?;
                let actual = if let Some(bucket) = self.by_class.get(key) {
                    bucket.iter().try_fold(0u64, |total, event| total.checked_add(self.ordered.get(event).ok_or_else(invalid)?.mass).ok_or_else(invalid))?
                } else { 0 };
                if expected != actual { return Err(invalid()); }
                if expected != 0 { nonempty += 1; }
            }
        }
        if nonempty != self.by_class.len() { return Err(invalid()); }
        Ok(())
    }

    fn seed(
        query: &RelExpr,
        roots: &BTreeMap<SemanticId, Arc<crate::DirectRelationRoot>>,
        output: &RelationValue,
        result_type: &kernel_query::RelType,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Option<Self>, kernel_query::RelQueryError> {
        if Self::source_relations(query).is_none()
            || !matches!(result_type.semantics, kernel_schema::RelationSemantics::Bag { .. }) {
            return Ok(None);
        }
        let canonicalizer = kernel_query::RelationRowCanonicalizer::compile(
            result_type.clone(), context, registry,
        )?;
        let candidates = if output.rows().is_empty() {
            Vec::new()
        } else {
            Self::source_occurrences(query, roots)?
        };
        // First partition by Γ, then by exact-row fingerprint. The bucket
        // retains only source-bound physical coordinates, never a row catalog.
        // A fingerprint is an accelerator, not an equality certificate: the
        // candidate is still checked against the complete output row.
        let mut pool = BTreeMap::<kernel_query::CanonicalRowKey,
            BTreeMap<u64, VecDeque<CausalPhysicalOccurrence414>>>::new();
        for candidate in candidates {
            let row = candidate.row()?;
            let key = Self::key(&row, &canonicalizer)?;
            let fingerprint = Self::exact_row_fingerprint418(&row);
            pool.entry(key).or_default().entry(fingerprint).or_default().push_back(candidate);
        }
        let mut witness = Self {
            key_product1127: None,
            baseline: None,
            ordered: PersistentOrdMap::default(),
            by_class: PersistentOrdMap::default(),
            next_event: 0,
            result_type: result_type.clone(),
        };
        for row in output.rows() {
            let key = Self::key(row, &canonicalizer)?;
            let bucket = pool.get_mut(&key)
                .and_then(|group| group.get_mut(&Self::exact_row_fingerprint418(row)))
                .ok_or(kernel_query::RelQueryError::InconsistentIncrementalDelta)?;
            let position = bucket.iter().position(|candidate| candidate.row().ok().as_ref() == Some(row))
                .ok_or(kernel_query::RelQueryError::InconsistentIncrementalDelta)?;
            let candidate = bucket.remove(position)
                .ok_or(kernel_query::RelQueryError::InconsistentIncrementalDelta)?;
            witness.insert(candidate, &canonicalizer)?;
        }
        Ok(Some(witness))
    }

    /// Capture only causal coordinates for live physical leaves; if a value
    /// has left the current physical authority, carry its exact historical
    /// representative. No current base relation is duplicated in the image.
    fn checkpoint_image415(
        &self,
        materialization_id: kernel_types::MaterializationId,
        checkpoint_revision: RevisionId,
        query: &RelExpr,
        domain_token: [u8; 32],
        current: &BTreeMap<SemanticId, Arc<crate::DirectRelationRoot>>,
        checkpoint_epoch_lift: bool,
    ) -> Result<CausalOrderCheckpointImage415, kernel_query::RelQueryError> {
        let permitted = Self::checkpoint_source_relations572(query)
            .ok_or(kernel_query::RelQueryError::InconsistentIncrementalDelta)?;
        let mut events = Vec::new();
        events.try_reserve_exact(self.ordered.len())
            .map_err(|_| kernel_query::RelQueryError::DerivedIdentityExhausted)?;
        self.visit_runs1123(|sequence, mass, occurrence| {
            let (relation, source_revision, historical_row) = match &occurrence.source {
                CausalOccurrenceSource415::Physical(source) => {
                    let relation = source.relation();
                    let historic = !current.get(&relation)
                        .is_some_and(|live| Arc::ptr_eq(live, source));
                    (relation, if historic || !checkpoint_epoch_lift { source.revision() } else { checkpoint_revision },
                        if historic { Some(occurrence.row()?) } else { None })
                }
                CausalOccurrenceSource415::Historical(capsule) =>
                    (capsule.relation, capsule.source_revision, Some(occurrence.row()?)),
            };
            if !permitted.contains(&relation) || source_revision > checkpoint_revision {
                return Err(kernel_query::RelQueryError::InconsistentIncrementalDelta);
            }
            events.push(CausalCheckpointEvent415 {
                sequence, mass, relation, source_revision,
                handle: occurrence.handle, historical_row,
            });
            Ok(())
        })?;
        let mut image = CausalOrderCheckpointImage415 {
            materialization_id, checkpoint_revision, query: query.clone(),
            result_type: self.result_type.clone(), next_event: self.next_event,
            domain_token, events, integrity: [0; 32],
        };
        image.integrity = image.compute_integrity()?;
        Ok(image)
    }

    /// Certify an issued 415 against the original immutable B1 leaves still
    /// pinned by this runtime witness. Inherited, already-compacted capsules
    /// are explicitly not counted as independently certified births.
    fn certify_native_causal_births770(
        &self,
        image: &CausalOrderCheckpointImage415,
        current: &BTreeMap<SemanticId, Arc<crate::DirectRelationRoot>>,
    ) -> Result<(usize, usize), kernel_query::RelQueryError> {
        let invalid = || kernel_query::RelQueryError::InconsistentIncrementalDelta;
        if self.next_event != image.next_event
            || self.result_type != image.result_type
        {
            return Err(invalid());
        }
        let mut verified = 0usize;
        let mut inherited = 0usize;
        let mut events = image.events.iter();
        self.visit_runs1123(|sequence, mass, occurrence| {
            let event = events.next().ok_or_else(invalid)?;
            if sequence != event.sequence || mass != event.mass || occurrence.handle != event.handle {
                return Err(invalid());
            }
            match &occurrence.source {
                CausalOccurrenceSource415::Physical(birth) => {
                    let old = !current.get(&birth.relation())
                        .is_some_and(|live| Arc::ptr_eq(live, birth));
                    let source_row = birth.row(event.handle).ok_or_else(invalid)?;
                    if birth.relation() != event.relation
                        || (old && (birth.revision() >= image.checkpoint_revision
                            || birth.revision() != event.source_revision
                            || event.historical_row.as_ref() != Some(&source_row)))
                        || (!old && (event.source_revision != image.checkpoint_revision
                            || event.historical_row.is_some()))
                    {
                        return Err(invalid());
                    }
                    if old { verified = verified.checked_add(usize::try_from(mass).map_err(|_| invalid())?).ok_or_else(invalid)?; }
                }
                CausalOccurrenceSource415::Historical(capsule) => {
                    if capsule.relation != event.relation
                        || capsule.source_revision != event.source_revision
                        || capsule.handle != event.handle
                        || event.historical_row.as_ref() != Some(&capsule.exact_row)
                    {
                        return Err(invalid());
                    }
                    inherited = inherited.checked_add(usize::try_from(mass).map_err(|_| invalid())?).ok_or_else(invalid)?;
                }
            }
            Ok(())
        })?;
        if events.next().is_some() { return Err(invalid()); }
        Ok((verified, inherited))
    }

    /// Identity Scan is a Bag-order homomorphism: its live event order is
    /// exactly the B1 occurrence order. Issue coordinates, never row-derived
    /// history. Other producers still require an existing causal witness.
    fn issued_row_preserving_scan_checkpoint880(
        id: kernel_types::MaterializationId,
        checkpoint_revision: RevisionId,
        query: &RelExpr,
        result_type: &kernel_query::RelType,
        domain_token: [u8; 32],
        sources: &BTreeMap<SemanticId, Arc<crate::DirectRelationRoot>>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Option<CausalOrderCheckpointImage415>, kernel_query::RelQueryError> {
        let Some(relation) = row_preserving_source881(query) else {
            return Ok(None);
        };
        if !matches!(result_type.semantics, kernel_schema::RelationSemantics::Bag { .. }) {
            return Ok(None);
        }
        let leaf = sources.get(&relation)
            .ok_or(kernel_query::RelQueryError::UnknownRelation(relation))?;
        let mut events = Vec::new();
        for handle in leaf.occurrence().occurrence_handles_in_logical_order() {
            let row = leaf.row(handle)
                .ok_or(kernel_query::RelQueryError::InconsistentIncrementalDelta)?;
            let selected = row_preserving_matches881(query, &row, context, registry)?;
            if selected {
                events.push(CausalCheckpointEvent415 {
                    mass: 1, sequence: u64::try_from(events.len())
                        .map_err(|_| kernel_query::RelQueryError::TransitionEpochExhausted)?,
                    relation, source_revision: checkpoint_revision,
                    handle, historical_row: None,
                });
            }
        }
        let mut image = CausalOrderCheckpointImage415 {
            materialization_id: id,
            checkpoint_revision,
            query: query.clone(),
            result_type: result_type.clone(),
            next_event: u64::try_from(events.len())
                .map_err(|_| kernel_query::RelQueryError::TransitionEpochExhausted)?,
            domain_token,
            events,
            integrity: [0; 32],
        };
        image.integrity = image.compute_integrity()?;
        Ok(Some(image))
    }

    /// Identity Bag Scan is owned by the admitted B1/physical source. Its
    /// checkpoint is validated directly; building a second causal index and
    /// discarding it cannot contribute to its admission or runtime reads.
    fn validate_identity_scan415(
        image: &CausalOrderCheckpointImage415,
        expected_id: kernel_types::MaterializationId,
        expected_revision: RevisionId,
        expected_query: &RelExpr,
        expected_type: &kernel_query::RelType,
        expected_domain: [u8; 32],
        admitted: &BTreeMap<SemanticId, Arc<crate::DirectRelationRoot>>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), kernel_query::RelQueryError> {
        let invalid = || kernel_query::RelQueryError::InconsistentIncrementalDelta;
        let RelExpr::Scan(relation) = expected_query else { return Err(invalid()); };
        let leaf = admitted.get(relation).ok_or_else(invalid)?;
        let occurrence = leaf.occurrence();
        if image.materialization_id != expected_id
            || image.checkpoint_revision != expected_revision
            || &image.query != expected_query
            || &image.result_type != expected_type
            || image.domain_token != expected_domain
            || image.integrity != image.compute_integrity()?
            || !matches!(expected_type.semantics, kernel_schema::RelationSemantics::Bag { .. })
            || leaf.relation() != *relation
            || leaf.revision() != expected_revision
            || occurrence.result_type() != expected_type
            || occurrence.semantic_context() != context
            || image.events.len() != occurrence.occurrence_count()
        { return Err(invalid()); }
        occurrence.schema_projection(registry)?;
        let mut events = image.events.iter();
        let mut previous = None;
        leaf.visit_certified_logical_occurrences1039(|handle, _| {
            let event = events.next().ok_or_else(invalid)?;
            if event.relation != *relation
                || event.source_revision != expected_revision
                || event.handle != handle
                || event.historical_row.is_some()
                || event.mass != 1 || event.sequence >= image.next_event
                || previous.is_some_and(|old| old >= event.sequence)
            { return Err(invalid()); }
            previous = Some(event.sequence);
            Ok(())
        })?;
        if events.next().is_some() { return Err(invalid()); }
        Ok(())
    }

    /// Rebuild a witness only after independently authenticating the image's
    /// publication domain and the current physical roots. Source-relative
    /// stable handles never stand in for unadmitted physical allocations.
    fn from_checkpoint_image415(
        image: &CausalOrderCheckpointImage415,
        expected_id: kernel_types::MaterializationId,
        expected_revision: RevisionId,
        expected_query: &RelExpr,
        expected_type: &kernel_query::RelType,
        expected_domain: [u8; 32],
        admitted: &BTreeMap<SemanticId, Arc<crate::DirectRelationRoot>>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, kernel_query::RelQueryError> {
        if image.materialization_id != expected_id
            || image.checkpoint_revision != expected_revision
            || &image.query != expected_query
            || &image.result_type != expected_type
            || image.domain_token != expected_domain
            || image.integrity != image.compute_integrity()?
        {
            return Err(kernel_query::RelQueryError::InconsistentIncrementalDelta);
        }
        image.validate_run_geometry1123()?;
        let permitted = Self::checkpoint_source_relations572(expected_query)
            .ok_or(kernel_query::RelQueryError::InconsistentIncrementalDelta)?;
        // A range wire can encode a huge mass in a few bytes. Bound it by
        // independently admitted physical input cardinalities before creating
        // an owner, including non-I64 legacy direct causal shapes. Repeated
        // Union aliases intentionally count the same input twice.
        let invalid = || kernel_query::RelQueryError::InconsistentIncrementalDelta;
        let ceiling = permitted.iter().try_fold(0u64, |total, relation| {
            let count = admitted.get(relation).ok_or_else(invalid)?.occurrence().occurrence_count();
            total.checked_add(u64::try_from(count).map_err(|_| invalid())?).ok_or_else(invalid)
        })?;
        let declared_mass = image.events.iter().try_fold(0u64, |total, event| total.checked_add(event.mass).ok_or_else(invalid))?;
        if declared_mass > ceiling || (matches!(expected_query, RelExpr::Union { .. }) && declared_mass != ceiling) { return Err(invalid()); }
        if let RelExpr::Scan(relation) = expected_query {
            if matches!(expected_type.semantics, kernel_schema::RelationSemantics::Bag { .. }) {
                let leaf = admitted.get(relation)
                    .ok_or(kernel_query::RelQueryError::InconsistentIncrementalDelta)?;
                let issued = leaf.occurrence().occurrence_handles_in_logical_order();
                if leaf.revision() != expected_revision || image.events.len() != issued.len() {
                    return Err(kernel_query::RelQueryError::InconsistentIncrementalDelta);
                }
                for (event, handle) in image.events.iter().zip(issued.iter()) {
                    if event.mass != 1 || event.relation != *relation
                        || event.source_revision != expected_revision
                        || event.handle != *handle
                        || event.historical_row.is_some()
                    {
                        return Err(kernel_query::RelQueryError::InconsistentIncrementalDelta);
                    }
                }
            }
        }
        if !matches!(expected_query, RelExpr::Scan(_))
            && row_preserving_source881(expected_query).is_some() {
            let exact = Self::issued_row_preserving_scan_checkpoint880(
                expected_id, expected_revision, expected_query, expected_type,
                expected_domain, admitted, context, registry,
            )?.ok_or(kernel_query::RelQueryError::InconsistentIncrementalDelta)?;
            let source_handles = exact.events.iter()
                .map(|event| (event.relation, event.handle))
                .collect::<BTreeSet<_>>();
            let live_handles = image.events.iter()
                .map(|event| (event.relation, event.handle))
                .collect::<BTreeSet<_>>();
            if image.events.len() != exact.events.len()
                || source_handles != live_handles
                || image.events.iter().any(|event|
                    event.mass != 1 || event.source_revision != expected_revision
                        || event.historical_row.is_some())
            {
                return Err(kernel_query::RelQueryError::InconsistentIncrementalDelta);
            }
        }
        let canonicalizer = kernel_query::RelationRowCanonicalizer::compile(
            expected_type.clone(), context, registry,
        )?;
        let mut next = Self {
            key_product1127: None,
            baseline: None,
            ordered: PersistentOrdMap::default(),
            by_class: PersistentOrdMap::default(),
            next_event: image.next_event,
            result_type: expected_type.clone(),
        };
        let mut previous = None;
        for item in &image.events {
            if !permitted.contains(&item.relation)
                || item.source_revision > expected_revision
                || item.sequence >= image.next_event
                || previous.is_some_and(|old| old >= item.sequence)
            {
                return Err(kernel_query::RelQueryError::InconsistentIncrementalDelta);
            }
            previous = Some(item.sequence);
            let source = if let Some(row) = &item.historical_row {
                CausalOccurrenceSource415::Historical(Arc::new(CausalHistoricalValueCapsule415 {
                    relation: item.relation,
                    source_revision: item.source_revision,
                    handle: item.handle,
                    exact_row: row.clone(),
                }))
            } else {
                let live = admitted.get(&item.relation)
                    .ok_or(kernel_query::RelQueryError::InconsistentIncrementalDelta)?;
                if live.revision() != item.source_revision || live.row(item.handle).is_none() {
                    return Err(kernel_query::RelQueryError::InconsistentIncrementalDelta);
                }
                CausalOccurrenceSource415::Physical(Arc::clone(live))
            };
            let occurrence = CausalPhysicalOccurrence414 { source, handle: item.handle };
            next.insert_run_at1122(item.sequence, occurrence, item.mass, &canonicalizer)?;
        }
        if let Some(baseline) = Self::bind_baseline1123(expected_query, admitted, context)? {
            next.certify_direct_bag_mass1123(&baseline)?;
        }
        Ok(next)
    }

    /// Replace obsolete whole-leaf pins with the exact historical values that
    /// surviving output events still require. This is an explicit compaction
    /// operation (O(K) at a checkpoint boundary), never an O(K) write payer.
    /// The admitted current leaf must be supplied by the owning runtime.
    fn compact_historical_sources415(
        &self,
        admitted_current: &BTreeMap<SemanticId, Arc<crate::DirectRelationRoot>>,
    ) -> Result<(Self, usize), kernel_query::RelQueryError> {
        let mut next = self.clone();
        if let Some(baseline) = next.baseline.take() {
            baseline.visit1122(|sequence, occurrence| {
                let CausalOccurrenceSource415::Physical(source) = &occurrence.source else { return Err(kernel_query::RelQueryError::InconsistentIncrementalDelta); };
                let key = source.occurrence().canonical_class_key1122(occurrence.handle).ok_or(kernel_query::RelQueryError::InconsistentIncrementalDelta)?.clone();
                let mut bucket = next.by_class.get(&key).cloned().unwrap_or_default();
                if !bucket.insert(sequence) || next.ordered.insert(sequence, CausalEventRun1122 { occurrence: occurrence.clone(), mass: 1 }).is_some() { return Err(kernel_query::RelQueryError::InconsistentIncrementalDelta); }
                next.by_class.insert(key, bucket);
                Ok(())
            })?;
        }
        let mut archived = BTreeMap::<(usize, kernel_types::StableRowHandle),
            Arc<CausalHistoricalValueCapsule415>>::new();
        for (event, run) in next.ordered.clone().iter() {
            let occurrence = &run.occurrence;
            let CausalOccurrenceSource415::Physical(source) = &occurrence.source else {
                continue;
            };
            if admitted_current.get(&source.relation())
                .is_some_and(|live| Arc::ptr_eq(live, source)) {
                continue;
            }
            let source_id = (Arc::as_ptr(source) as usize, occurrence.handle);
            let capsule = if let Some(existing) = archived.get(&source_id) {
                Arc::clone(existing)
            } else {
                let new = Arc::new(CausalHistoricalValueCapsule415 {
                    relation: source.relation(),
                    source_revision: source.revision(),
                    handle: occurrence.handle,
                    exact_row: occurrence.row()?,
                });
                archived.insert(source_id, Arc::clone(&new));
                new
            };
            next.ordered.insert(*event, CausalEventRun1122 {
                occurrence: CausalPhysicalOccurrence414 {
                    source: CausalOccurrenceSource415::Historical(capsule),
                    handle: occurrence.handle,
                },
                mass: run.mass,
            });
        }
        Ok((next, archived.len()))
    }

    #[cfg(test)]
    fn pinned_obsolete_leaves415(
        &self,
        admitted_current: &BTreeMap<SemanticId, Arc<crate::DirectRelationRoot>>,
    ) -> usize {
        let mut obsolete = std::collections::BTreeSet::new();
        if let Some(baseline) = &self.baseline {
            for source in [&baseline.left, &baseline.right] { if !admitted_current.get(&source.relation()).is_some_and(|live| Arc::ptr_eq(live, source)) { obsolete.insert(Arc::as_ptr(source) as usize); } }
        }
        for run in self.ordered.values() {
            if let CausalOccurrenceSource415::Physical(source) = &run.occurrence.source {
                if !admitted_current.get(&source.relation())
                    .is_some_and(|live| Arc::ptr_eq(live, source)) {
                    obsolete.insert(Arc::as_ptr(source) as usize);
                }
            }
        }
        obsolete.len()
    }

    fn output_value(&self) -> Result<RelationValue, kernel_query::RelQueryError> {
        if let Some(product) = &self.key_product1127 { return product.output(); }
        let mut rows = Vec::new();
        rows.try_reserve_exact(self.logical_mass1122()?)
            .map_err(|_| kernel_query::RelQueryError::DerivedIdentityExhausted)?;
        if let Some(baseline) = &self.baseline { baseline.visit1122(|_, occurrence| { rows.push(occurrence.row()?); Ok(()) })?; }
        for run in self.ordered.values() {
            let row = run.occurrence.row()?;
            let count = usize::try_from(run.mass).map_err(|_| kernel_query::RelQueryError::DerivedIdentityExhausted)?;
            rows.extend(std::iter::repeat_n(row, count));
        }
        Ok(RelationValue::Bag(rows))
    }

    fn append_row_run1122(
        &mut self,
        row: &kernel_query::Row,
        mass: u64,
        source_relations: &[SemanticId],
        target_roots: &BTreeMap<SemanticId, Arc<crate::DirectRelationRoot>>,
        canonicalizer: &kernel_query::RelationRowCanonicalizer,
    ) -> Result<(), kernel_query::RelQueryError> {
        for relation in source_relations {
            let leaf = target_roots.get(relation)
                .ok_or(kernel_query::RelQueryError::UnknownRelation(*relation))?;
            for handle in leaf.occurrence().live_gamma_class_handles(row)? {
                if leaf.row(handle).as_ref() == Some(row) {
                    return self.insert_weighted1122(CausalPhysicalOccurrence414 {
                        source: CausalOccurrenceSource415::Physical(Arc::clone(leaf)), handle,
                    }, mass, canonicalizer);
                }
            }
        }
        Err(kernel_query::RelQueryError::InconsistentIncrementalDelta)
    }

    fn successor_weighted1122(
        &self,
        query: &RelExpr,
        target_roots: &BTreeMap<SemanticId, Arc<crate::DirectRelationRoot>>,
        delta: &kernel_query::ExactDelta<kernel_query::Row>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, kernel_query::RelQueryError> {
        use kernel_query::ExactDeltaView;
        let canonicalizer = kernel_query::RelationRowCanonicalizer::compile(
            self.result_type.clone(), context, registry,
        )?;
        let mut next = self.clone();
        let source_relations = Self::checkpoint_source_relations572(query)
            .ok_or(kernel_query::RelQueryError::InconsistentIncrementalDelta)?;
        // RelationDelta applies all FIFO removals before appending births.
        // Preserve support order within each sign, without expanding a coefficient.
        for negative in [true, false] {
            let mut result = Ok(());
            delta.visit_exact(|weight, row| {
                if result.is_err() || weight.is_zero() || weight.is_negative() != negative { return; }
                result = (|| {
                    let mass = weight.magnitude().to_u64().ok_or(kernel_query::RelQueryError::DerivedIdentityExhausted)?;
                    if negative { next.remove_weighted1122(row, Self::key(row, &canonicalizer)?, mass) }
                    else { next.append_row_run1122(row, mass, &source_relations, target_roots, &canonicalizer) }
                })();
            });
            result?;
        }
        Ok(next)
    }

    fn successor_direct_union1123(
        &self,
        target_roots: &BTreeMap<SemanticId, Arc<crate::DirectRelationRoot>>,
        effect: &kernel_query::CarrierObservationEffect,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, kernel_query::RelQueryError> {
        let invalid = || kernel_query::RelQueryError::InconsistentIncrementalDelta;
        if effect.result_type != self.result_type { return Err(invalid()); }
        let canonicalizer = kernel_query::RelationRowCanonicalizer::compile(self.result_type.clone(), context, registry)?;
        let mut next = self.clone();
        for removed in &effect.removed {
            let row = removed.row()?;
            next.remove_weighted1122(row, Self::key(row, &canonicalizer)?, 1)?;
        }
        // A direct Union's linear producer emits the original Carrier birth,
        // including repeated scan aliases. Never resolve the birth by row equality.
        for inserted in &effect.inserted {
            let carrier = inserted.carrier().ok_or_else(invalid)?;
            let kernel_model::CarrierOwner::Relation(relation) = carrier.owner() else { return Err(invalid()); };
            let leaf = target_roots.get(&relation).ok_or_else(invalid)?;
            let handle = carrier.occurrence();
            if leaf.row(handle).as_ref() != Some(inserted.row()?) { return Err(invalid()); }
            next.insert(CausalPhysicalOccurrence414 { source: CausalOccurrenceSource415::Physical(Arc::clone(leaf)), handle }, &canonicalizer)?;
        }
        Ok(next)
    }

    fn successor(
        &self,
        query: &RelExpr,
        target_roots: &BTreeMap<SemanticId, Arc<crate::DirectRelationRoot>>,
        delta: &RelationDelta,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, kernel_query::RelQueryError> {
        if delta.result_type != self.result_type {
            return Err(kernel_query::RelQueryError::InconsistentIncrementalDelta);
        }
        let canonicalizer = kernel_query::RelationRowCanonicalizer::compile(
            self.result_type.clone(), context, registry,
        )?;
        let mut next = self.clone();
        let source_relations = Self::checkpoint_source_relations572(query)
            .ok_or(kernel_query::RelQueryError::InconsistentIncrementalDelta)?;
        for (negative, rows) in [(true, &delta.removed), (false, &delta.inserted)] {
            let mut start = 0;
            while start < rows.len() {
                let row = &rows[start];
                let mut end = start + 1;
                while end < rows.len() && &rows[end] == row { end += 1; }
                let mass = u64::try_from(end - start).map_err(|_| kernel_query::RelQueryError::DerivedIdentityExhausted)?;
                if negative {
                    next.remove_weighted1122(row, Self::key(row, &canonicalizer)?, mass)?;
                } else {
                    next.append_row_run1122(row, mass, &source_relations, target_roots, &canonicalizer)?;
                }
                start = end;
            }
        }
        Ok(next)
    }

}

/// A source-issued physical leaf remains the only base-value owner.
/// Deferred output is valid for producer classes with a proven order law.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeferredPhysicalObservation413 {
    static_owner: Arc<CarrierSelectedMaterializationStatic>,
    sources: BTreeMap<SemanticId, Arc<crate::DirectRelationRoot>>,
    observation_plan: kernel_query::WorkloadSelectedObservationPlan,
    output_owner: DeferredPhysicalOutput413,
    revision: RevisionId,
    transition_epoch: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum DeferredPhysicalOutput413 {
    Head,
    Causal(CausalOutputOrderWitness414),
    NativeSet(Arc<PayloadInput1130>),
}
impl DeferredPhysicalOutput413 {
    fn causal(&self) -> Option<&CausalOutputOrderWitness414> {
        match self { Self::Causal(owner) => Some(owner), _ => None }
    }
    fn native_set(&self) -> Option<&PayloadInput1130> {
        match self { Self::NativeSet(owner) => Some(owner.as_ref()), _ => None }
    }
    fn set_axis1176(endpoint:&PayloadInput1130)->Result<usize,kernel_query::RelQueryError>{
        let structural=endpoint.projection.structural.as_ref().ok_or_else(invalid_key_product1127)?;
        let role=match endpoint.projection.output.first(){Some(&(role,_))=>role,None=>structural.roles.len().checked_sub(1).ok_or_else(invalid_key_product1127)?};
        let spec=&structural.roles[role];
        if spec.optional || !matches!(spec.kind, StructuralRoleKind1134::Reduction1171{..}|StructuralRoleKind1134::SetDifference1176{..})
            || endpoint.projection.output.iter().any(|&(r,_)|r!=role) {
            return Err(invalid_key_product1127());
        }
        let axis=&endpoint.roles[role];
        if axis.rows.len() as u64 != endpoint.mass || axis.rows.iter().any(|r|r.class[0]!=1||r.branch!=0) { return Err(invalid_key_product1127()); }
        Ok(role)
    }
    fn capture_native_set(query: &RelExpr, roots: &BTreeMap<SemanticId, Arc<crate::DirectRelationRoot>>,
        plan: &kernel_query::WorkloadSelectedObservationPlan, context: &kernel_schema::SemanticContext,
        revision: RevisionId, previous:Option<(&PayloadInput1130,&BTreeMap<SemanticId,Arc<crate::DirectRelationRoot>>)>,edge:Option<PayloadSourceTransition1193<'_>>) -> Result<Self, kernel_query::RelQueryError> {
        if !plan.certifies_native_set1173(query, context) || !matches!(plan.result_type().semantics,kernel_schema::RelationSemantics::Set{..}) { return Err(invalid_key_product1127()); }
        let graph=kernel_query::WorkloadSelectedObservationPlan::native_set_plan1173(query, context).ok_or_else(invalid_key_product1127)?;
        let mut endpoint=PayloadInput1130::capture_reusing(&graph,roots,revision,previous,edge)?;
        // A Set has no retired atom history. Compact the private vocabulary
        // when it exceeds a conservative current source/derived class budget.
        // This is the same native graph producer, with fresh local symbols.
        if previous.is_some(){
            let spec=endpoint.projection.structural.as_ref().ok_or_else(invalid_key_product1127)?;
            let budget=spec.roles.iter().zip(&endpoint.roles).try_fold(0usize,|n,(axis,role)|{
                let rows=if let StructuralRoleKind1134::Scan{relation,..}=axis.kind{roots.get(&relation)?.logical_row_count()}else{role.classes.len()};
                n.checked_add(rows.checked_mul(axis.width)?)
            }).ok_or_else(invalid_key_product1127)?;
            if endpoint.atoms.len()>budget.saturating_mul(2).saturating_add(64){endpoint=PayloadInput1130::capture(&graph,roots,revision)?;}
        }
        Self::set_axis1176(&endpoint)?;
        Ok(Self::NativeSet(Arc::new(endpoint)))
    }
    fn native_set_value1176(&self,result_type:&kernel_query::RelType)->Result<Option<RelationValue>,kernel_query::RelQueryError>{
        let Some(endpoint)=self.native_set() else{return Ok(None);};
        let role=Self::set_axis1176(endpoint)?;
        let structural=endpoint.projection.structural.as_ref().ok_or_else(invalid_key_product1127)?;
        let axis=&endpoint.roles[role];
        let mut rows=Vec::with_capacity(axis.rows.len());
        for occurrence in &axis.rows {
            let row=endpoint.projection.output.iter().zip(&structural.output_codecs).map(|(&(_,c),codec)|
                endpoint.atoms.decode(codec,occurrence.class[c]).ok_or_else(invalid_key_product1127)
            ).collect::<Result<Vec<_>,_>>()?;
            rows.push(row);
        }
        let kernel_schema::RelationSemantics::Set{column_equivalences}= &result_type.semantics else {return Err(invalid_key_product1127());};
        Ok(Some(RelationValue::Set{rows,column_equivalences:column_equivalences.clone()}))
    }
    fn set_digest(&self,result_type:&kernel_query::RelType) -> Result<Option<[u8;32]>,kernel_query::RelQueryError> {
        use sha2::Digest;
        let Some(value)=self.native_set_value1176(result_type)? else{return Ok(None);};
        let bytes=kernel_durability::encode_checkpoint_rows(value.rows()).map_err(|_|invalid_key_product1127())?;
        let mut hash=sha2::Sha256::new();hash.update(b"CFMD/structural-extensional-set/1173");hash.update(bytes);Ok(Some(hash.finalize().into()))
    }

}

struct PhysicalLeavesRead413<'a> {
    sources: &'a BTreeMap<SemanticId, Arc<crate::DirectRelationRoot>>,
}

impl kernel_query::RelationReadSource for PhysicalLeavesRead413<'_> {
    fn visit_rows(
        &self,
        relation: SemanticId,
        visitor: &mut dyn FnMut(&[Value]) -> Result<(), kernel_query::RelQueryError>,
    ) -> Result<(), kernel_query::RelQueryError> {
        self.sources.get(&relation)
            .ok_or(kernel_query::RelQueryError::UnknownRelation(relation))?
            .visit_logical_rows(visitor)
    }

    fn row_count(&self, relation: SemanticId) -> Result<usize, kernel_query::RelQueryError> {
        Ok(self.sources.get(&relation)
            .ok_or(kernel_query::RelQueryError::UnknownRelation(relation))?
            .logical_row_count())
    }
}

impl DeferredPhysicalObservation413 {
    fn retained_set_digest1173(&self, context: &kernel_schema::SemanticContext) -> Result<Option<[u8;32]>,kernel_query::RelQueryError> {
        if let Some(digest)=self.output_owner.set_digest(self.observation_plan.result_type())? { return Ok(Some(digest)); }
        self.observation_plan.retained_factor_set_digest1121(context)
    }
    #[cfg(test)]
    pub(crate) fn test_native_set1173(&self) -> bool { self.output_owner.native_set().is_some() }
    #[cfg(test)]
    pub(crate) fn test_native_set_atoms1177(&self)->usize{self.output_owner.native_set().unwrap().atoms.len()}
    #[cfg(test)]
    pub(crate) fn test_scan_rows1188()->usize{SCAN_ROWS1188.with(|n|n.replace(0))}
    #[cfg(test)]
    fn test_payload_endpoint1188(&self)->&PayloadInput1130{
        if let Some(set)=self.output_owner.native_set(){return set;}
        let Some(KeyProductChronology1127::Payload(history))=self.output_owner.causal().and_then(|v|v.key_product1127.as_ref()) else{panic!("payload endpoint")};
        history.epochs.values().next_back().unwrap()
    }
    #[cfg(test)]
    pub(crate) fn test_endpoint_reuse1188(&self,prior:&Self)->(usize,usize,bool){
        let old=prior.test_payload_endpoint1188();let new=self.test_payload_endpoint1188();
        assert_eq!(old.projection,new.projection);
        (old.roles.iter().zip(&new.roles).filter(|(a,b)|Arc::ptr_eq(a,b)).count(),new.roles.len(),old.tree.as_ref().zip(new.tree.as_ref()).is_some_and(|(a,b)|Arc::ptr_eq(a,b)))
    }
    #[cfg(test)]
    pub(crate) fn test_native_set_reuse1176(&self,prior:&Self)->(usize,usize,usize){
        let old=prior.output_owner.native_set().unwrap();let new=self.output_owner.native_set().unwrap();
        assert_eq!(old.projection,new.projection);
        let spec=new.projection.structural.as_ref().unwrap();let mut scans=0;let mut shared_scans=0;let mut shared_derived=0;
        for (i,axis) in spec.roles.iter().enumerate(){let shared=Arc::ptr_eq(&old.roles[i],&new.roles[i]);
            if matches!(axis.kind,StructuralRoleKind1134::Scan{..}){scans+=1;shared_scans+=usize::from(shared);}else{shared_derived+=usize::from(shared);}
        }(shared_scans,scans,shared_derived)
    }
    #[cfg(test)]
    pub(crate) fn test_weighted_checkpoint1123(&self, id: kernel_types::MaterializationId,
        context: &kernel_schema::SemanticContext, registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(usize, u64, usize), kernel_query::RelQueryError> {
        let invalid = || kernel_query::RelQueryError::InconsistentIncrementalDelta;
        let witness = self.output_owner.causal().ok_or_else(invalid)?;
        let domain = [0x23; 32];
        let query = &self.static_owner.query;
        let image = witness.checkpoint_image415(id, self.revision, query, domain, &self.sources, false)?;
        let encoded = image.encode415()?;
        let decoded = CausalOrderCheckpointImage415::decode415(&encoded, query, &witness.result_type)?;
        assert_eq!(decoded, image);
        let import = |candidate: &CausalOrderCheckpointImage415| CausalOutputOrderWitness414::from_checkpoint_image415(candidate, id, self.revision, query, &witness.result_type, domain, &self.sources, context, registry);
        let rebuilt = import(&decoded)?;
        assert_eq!(rebuilt.output_value()?, witness.output_value()?);
        let count = image.events.len();
        let mass = image.events.iter().try_fold(0u64, |total, event| total.checked_add(event.mass).ok_or_else(invalid))?;
        if count > 0 {
            // SHA-valid forged mass, with a correspondingly extended frontier;
            // geometry alone would accept this candidate.
            let mut forged = image.clone();
            let last = forged.events.last_mut().unwrap();
            last.mass += 1;
            forged.next_event = forged.next_event.max(last.sequence + last.mass);
            forged.integrity = forged.compute_integrity()?;
            let forged_wire = forged.encode415()?;
            let forged = CausalOrderCheckpointImage415::decode415(&forged_wire, query, &witness.result_type)?;
            assert!(import(&forged).is_err(), "B1 mass proof accepted a forged range");
            let mut zero = image.clone();
            zero.events[0].mass = 0;
            zero.integrity = zero.compute_integrity()?;
            assert!(zero.encode415().is_err());
            assert!(import(&zero).is_err());
            let mut overrun = image.clone();
            overrun.events.last_mut().unwrap().mass = u64::MAX;
            overrun.integrity = overrun.compute_integrity()?;
            assert!(overrun.encode415().is_err());
            assert!(import(&overrun).is_err());
        }
        if count > 1 {
            let mut overlap = image.clone();
            overlap.events[1].sequence = overlap.events[0].sequence;
            overlap.integrity = overlap.compute_integrity()?;
            assert!(overlap.encode415().is_err());
            assert!(import(&overlap).is_err());
        }
        assert!(CausalOrderCheckpointImage415::decode415(&encoded[..encoded.len()-1], query, &witness.result_type).is_err());
        Ok((count, mass, encoded.len()))
    }

    #[cfg(test)]
    pub(crate) fn test_key_product_coordinates1127(&self, limit: usize)
        -> Result<Vec<(Vec<kernel_types::StableRowHandle>, kernel_query::Row)>, kernel_query::RelQueryError> {
        let product = self.output_owner.causal().and_then(|order| order.key_product1127.as_ref()).ok_or_else(invalid_key_product1127)?;
        product.coordinates(limit)
    }

    #[cfg(test)]
    pub(crate) fn test_qualified_product_coordinates1133(&self,limit:usize)->Result<Vec<(Vec<(usize,kernel_types::StableRowHandle)>,kernel_query::Row)>,kernel_query::RelQueryError>{
        let product=self.output_owner.causal().and_then(|order|order.key_product1127.as_ref()).ok_or_else(invalid_key_product1127)?;
        product.qualified_coordinates1133(limit)
    }
    #[cfg(test)]
    pub(crate) fn test_join_runs1126(&self) -> Result<(usize,u64,usize,u64),kernel_query::RelQueryError> {
        let order=self.output_owner.causal().ok_or_else(invalid_key_product1127)?;
        let product=order.key_product1127.as_ref().ok_or_else(invalid_key_product1127)?;
        let payload=product.encode()?;
        Ok((product.descriptor_count()?,product.mass(),payload.len()+104,order.next_event))
    }
    #[cfg(test)]
    pub(crate) fn test_causal_runs1122(&self) -> Option<(usize, usize, bool)> { self.output_owner.causal().map(|order| (order.ordered.len(), order.logical_mass1122().unwrap(), order.baseline.is_some())) }
    #[cfg(test)]
    pub(crate) fn test_static_owner_identity1119(&self) -> usize { Arc::as_ptr(&self.static_owner) as usize }
    fn preserves_causal_passthrough1124(&self, transport: &kernel_transport::SchemaMigrationTransport) -> bool {
        self.output_owner.causal().is_some()
            && self.observation_plan.certifies_lazy_bag1123(&self.static_owner.query, transport.source())
            && self.observation_plan.certifies_lazy_bag1123(&self.static_owner.query, transport.target())
            && self.static_owner.query.scan_relations().into_iter().all(|relation|
                matches!(transport.relation_slice(relation), Some(kernel_transport::MigrationRelationSlice::Passthrough { relation: original }) if original == relation))
    }

    fn rebind_migration1118(&self,
        source: &crate::DirectRelationSetRoot, target: &crate::DirectRelationSetRoot,
        transport: &kernel_transport::SchemaMigrationTransport,
        binding: &kernel_semantics::SchemaBinding, registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Option<Self>, PhysicalExecutionError> {
        if (self.output_owner.causal().is_some() && !self.preserves_causal_passthrough1124(transport)) || self.static_owner.semantic_context.context() != transport.source()
            || source.semantic_context() != transport.source() || target.semantic_context() != transport.target()
            || binding.context() != transport.target() || self.observation_plan.bound_revision() != Some(self.revision)
            || self.revision > source.revision() { return Ok(None); }
        let mut sources = BTreeMap::new();
        for (&relation, retained) in &self.sources {
            if !matches!(transport.relation_slice(relation), Some(kernel_transport::MigrationRelationSlice::Passthrough { relation: original }) if original == relation) { return Ok(None); }
            let Some(current) = source.relation(relation) else { return Ok(None); };
            let Some(next) = target.relation(relation) else { return Ok(None); };
            if !current.shares_passthrough_content1118(retained) || !next.shares_passthrough_content1118(current) { return Ok(None); }
            sources.insert(relation, Arc::clone(next));
        }
        if sources.len() != self.static_owner.query.scan_relations().len() { return Ok(None); }
        let Some(observation_plan) = self.observation_plan.rebind_passthrough_schema1118(
            &self.static_owner.query, transport.source(), transport.target(), registry, target.revision())? else { return Ok(None); };
        Ok(Some(Self { static_owner: Arc::new(CarrierSelectedMaterializationStatic {
            query: self.static_owner.query.clone(), semantic_context: binding.clone(),
            exact_successor_capability: observation_plan.supports_exact_successor(),
        }), sources, observation_plan, output_owner: self.output_owner.clone(), revision: target.revision(),
            transition_epoch: self.transition_epoch.checked_add(1).ok_or(PhysicalExecutionError::InvalidRevisionTransition)? }))
    }

    fn advance_migration1119(&self, prior: &crate::DirectRelationSetRoot,
        target: &crate::DirectRelationSetRoot, delta: &crate::direct_relation_root::CertifiedMigrationTargetTransition1193,
        binding: &kernel_semantics::SchemaBinding, registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Option<Self>, PhysicalExecutionError> {
        let context = binding.context();
        if (self.output_owner.causal().is_some() && !self.observation_plan.certifies_lazy_bag1123(&self.static_owner.query, context)) || self.static_owner.semantic_context.context() != context
            || prior.semantic_context() != context || target.semantic_context() != context
            || self.observation_plan.bound_revision() != Some(self.revision) || self.revision > prior.revision()
            || prior.revision() >= target.revision() { return Ok(None); }
        let invalid = || PhysicalExecutionError::InvalidRevisionTransition;
        if !delta.binds(prior,target){return Err(invalid());}
        let mut sources = BTreeMap::new();
        for (&relation, retained) in &self.sources {
            let old = prior.relation(relation).ok_or_else(invalid)?;
            let new = target.relation(relation).ok_or_else(invalid)?;
            if !old.shares_passthrough_content1118(retained) { return Ok(None); }
            if delta.relation_changes(relation,retained,new).is_none(){return Err(invalid());}
            sources.insert(relation, Arc::clone(new));
        }
        if sources.len() != self.static_owner.query.scan_relations().len() { return Ok(None); }
        let mut plan = self.observation_plan.clone();
        if self.revision != prior.revision() { plan.certify_dependency_frontier_rebind(self.revision, prior.revision())?; }
        let _phase = cfmd_allocator::AllocationPhase::start("migration1119_observation_derivative");
        let Some(observation_plan) = plan.advance_migration_rows1119(&self.static_owner.query,
            prior.revision(), target.revision(), context, registry, |visit| {
                for edit in delta.edits() {
                    let Some(old) = self.sources.get(&edit.relation) else { continue; };
                    old.visit_migration_ranks1119(&edit.removed, |row| visit(edit.relation, false, row))?;
                    for row in &edit.inserted { visit(edit.relation, true, row)?; }
                }
                Ok(())
            })? else { return Ok(None); };
        let output_owner = if self.output_owner.native_set().is_some() {
            DeferredPhysicalOutput413::capture_native_set(&self.static_owner.query,&sources,&observation_plan,context,target.revision(),self.output_owner.native_set().map(|old|(old,&self.sources)),Some(PayloadSourceTransition1193::Migration(delta)))?
        } else if let Some(prior_output)=self.output_owner.causal() {
            DeferredPhysicalOutput413::Causal(CausalOutputOrderWitness414::seed_lazy_bag1123(&self.static_owner.query, &sources, &observation_plan, context, target.revision(), Some((prior_output,&self.sources,self.revision,delta)))?.ok_or_else(invalid)?)
        } else { DeferredPhysicalOutput413::Head };
        Ok(Some(Self { static_owner: Arc::clone(&self.static_owner), sources, observation_plan,
            output_owner, revision: target.revision(),
            transition_epoch: self.transition_epoch.checked_add(1).ok_or_else(invalid)? }))
    }

    fn output_value(
        &self,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelationValue, kernel_query::RelQueryError> {
        if self.static_owner.semantic_context.context() != context {
            return Err(kernel_query::RelQueryError::SemanticRevisionMismatch);
        }
        if let Some(witness) = self.output_owner.causal() {
            return witness.output_value();
        }
        if let Some(output) = self.output_owner.native_set_value1176(self.observation_plan.result_type())? { return Ok(output); }
        if let Some(output) = self.observation_plan.retained_count_output1118(context)? { return Ok(output); }
        if let Some(output) = self.observation_plan.retained_factor_set_output1121(context)? { return Ok(output); }
        self.static_owner.query.evaluate(
            &PhysicalLeavesRead413 { sources: &self.sources },
            context,
            registry,
        )
    }

    fn successor(
        &self,
        source_revision: RevisionId,
        target_revision: RevisionId,
        sources: BTreeMap<SemanticId, Arc<crate::DirectRelationRoot>>,
        carrier_effect: &kernel_semantics::CarrierCommitEffect,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(RuntimeMaterializationState, MaterializationOutputDelta), kernel_query::RelQueryError> {
        if self.static_owner.semantic_context.context() != context
            || carrier_effect.source_revision()!=source_revision || carrier_effect.target_revision()!=target_revision
            || self.revision == target_revision
        {
            return Err(kernel_query::RelQueryError::RevisionBindingMismatch);
        }
        let mut observation_plan = self.observation_plan.clone();
        if observation_plan.bound_revision() != Some(source_revision) {
            observation_plan.certify_dependency_frontier_rebind(self.revision, source_revision)?;
        }
        let (delta, output_owner) = if let Some(old) = self.output_owner.native_set() {
            observation_plan.advance_physical_owner1173(&self.static_owner.query,source_revision,target_revision,context)?;
            let next=DeferredPhysicalOutput413::capture_native_set(&self.static_owner.query,&sources,&observation_plan,context,target_revision,Some((old,&self.sources)),Some(PayloadSourceTransition1193::Carrier(carrier_effect)))?;
            let new=next.native_set().ok_or_else(invalid_key_product1127)?;
            let old_axis=DeferredPhysicalOutput413::set_axis1176(old)?;
            let new_axis=DeferredPhysicalOutput413::set_axis1176(new)?;
            let delta=if old.projection==new.projection&&Arc::ptr_eq(&old.roles[old_axis],&new.roles[new_axis]) {
                RelationDelta{inserted:Vec::new(),removed:Vec::new(),result_type:observation_plan.result_type().clone()}
            }else{
                let old_value=self.output_owner.native_set_value1176(observation_plan.result_type())?.ok_or_else(invalid_key_product1127)?;
                let new_value=next.native_set_value1176(observation_plan.result_type())?.ok_or_else(invalid_key_product1127)?;
                RelationDelta::between_values(&old_value,&new_value,observation_plan.result_type().clone(),context,registry)?
            };
            (MaterializationOutputDelta::Rows(cfmd_allocator::PayloadBox::new(delta)),next)
        } else if let Some(witness) = self.output_owner.causal() {
            if let Some(product) = &witness.key_product1127 {
                let _phase = cfmd_allocator::AllocationPhase::start("key_product1127_successor");
                observation_plan.advance_physical_owner1173(&self.static_owner.query, source_revision, target_revision, context)?;
                let (old,new) = KeyProductInput1127::capture_pair(&self.static_owner.query,&self.sources,&sources,context,source_revision,target_revision,product,carrier_effect)?;
                let (product, next_event, weighted) = product.successor(witness.next_event, &old, &new)?;
                let mut order = witness.clone();
                order.key_product1127 = Some(product);
                order.next_event = next_event;
                (MaterializationOutputDelta::Product { effect: cfmd_allocator::PayloadBox::new(weighted), result_type: observation_plan.result_type().clone() }, DeferredPhysicalOutput413::Causal(order))
            } else if let Some(weighted) = observation_plan.observe_blocker_weighted1122(carrier_effect, context, registry)? {
                let order = witness.successor_weighted1122(&self.static_owner.query, &sources, &weighted, context, registry)?;
                (MaterializationOutputDelta::checked_exact(weighted, observation_plan.result_type().clone())?, DeferredPhysicalOutput413::Causal(order))
            } else if matches!(&self.static_owner.query, RelExpr::Union { .. }) && observation_plan.certifies_lazy_bag1123(&self.static_owner.query, context) {
                let effect = observation_plan.observe(carrier_effect, context, registry)?;
                let order = witness.successor_direct_union1123(&sources, &effect, context, registry)?;
                let delta = effect.into_relation_delta().ok_or(kernel_query::RelQueryError::InconsistentIncrementalDelta)?;
                (MaterializationOutputDelta::Rows(cfmd_allocator::PayloadBox::new(delta)), DeferredPhysicalOutput413::Causal(order))
            } else {
                let delta = observation_plan.observe(carrier_effect, context, registry)?
                    .into_relation_delta().ok_or(kernel_query::RelQueryError::InconsistentIncrementalDelta)?;
                let order = witness.successor(&self.static_owner.query, &sources, &delta, context, registry)?;
                (MaterializationOutputDelta::Rows(cfmd_allocator::PayloadBox::new(delta)), DeferredPhysicalOutput413::Causal(order))
            }
        } else {
            let delta = observation_plan.observe(carrier_effect, context, registry)?
                .into_relation_delta().ok_or(kernel_query::RelQueryError::InconsistentIncrementalDelta)?;
            (MaterializationOutputDelta::Rows(cfmd_allocator::PayloadBox::new(delta)), DeferredPhysicalOutput413::Head)
        };
        let successor = Self {
            static_owner: Arc::clone(&self.static_owner),
            sources,
            observation_plan,
            output_owner,
            revision: target_revision,
            transition_epoch: self.transition_epoch.checked_add(1)
                .ok_or(kernel_query::RelQueryError::TransitionEpochExhausted)?,
        };
        Ok((RuntimeMaterializationState::DeferredPhysicalObservation(Arc::new(successor)), delta))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GammaPrimaryViewKind {
    AntiJoin,
    Gamma,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct GammaPrimaryMaterializationStatic {
    query: RelExpr,
    context: kernel_semantics::SchemaBinding,
    result_type: kernel_query::RelType,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GammaPrimaryMaterializationView {
    static_owner: Arc<GammaPrimaryMaterializationStatic>,
    pub(crate) frame: Arc<kernel_query::gamma_primary_cfmd::GammaPrimaryCarrierFrame>,
    peer: kernel_types::MaterializationId,
    kind: GammaPrimaryViewKind,
    transition_epoch: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuntimeMaterializationState {
    Maintained(MaterializedRelPlanState),
    CarrierSelected(Arc<CarrierSelectedMaterializationRoot>),
    DeferredPhysicalObservation(Arc<DeferredPhysicalObservation413>),
    GammaPrimary(Arc<GammaPrimaryMaterializationView>),
}

impl RuntimeMaterializationState {
    #[must_use]
    pub fn query(&self) -> &RelExpr {
        match self {
            Self::Maintained(state) => state.query(),
            Self::CarrierSelected(root) => &root.static_owner.query,
            Self::DeferredPhysicalObservation(root) => &root.static_owner.query,
            Self::GammaPrimary(view) => &view.static_owner.query,
        }
    }

    #[must_use]
    pub fn schema_binding(&self) -> &kernel_semantics::SchemaBinding {
        match self {
            Self::Maintained(state) => state.schema_binding(),
            Self::CarrierSelected(root) => &root.static_owner.semantic_context,
            Self::DeferredPhysicalObservation(root) => &root.static_owner.semantic_context,
            Self::GammaPrimary(view) => &view.static_owner.context,
        }
    }

    pub fn output_value(
        &self,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelationValue, kernel_query::RelQueryError> {
        match self {
            Self::Maintained(state) => state.output_value(context, registry),
            Self::DeferredPhysicalObservation(root) => root.output_value(context, registry),
            Self::GammaPrimary(view) => {
                if view.static_owner.context.context() != context {
                    return Err(kernel_query::RelQueryError::SemanticRevisionMismatch);
                }
                let rows = match view.kind {
                    GammaPrimaryViewKind::AntiJoin => match view.frame.anti_count() {
                        0 => Vec::new(),
                        1 => vec![
                            view.frame
                                .singleton_row()
                                .and_then(|carrier| carrier.relation_row().cloned())
                                .ok_or(kernel_query::RelQueryError::InconsistentIncrementalDelta)?,
                        ],
                        _ => view.frame.anti_rows(),
                    },
                    GammaPrimaryViewKind::Gamma => vec![vec![Value::I64(
                        i64::try_from(view.frame.gamma_count()).map_err(|_| {
                            kernel_query::RelQueryError::InconsistentIncrementalDelta
                        })?,
                    )]],
                };
                let output_type = view.static_owner.result_type.clone();
                Ok(match output_type.semantics {
                    kernel_schema::RelationSemantics::Bag { .. } => RelationValue::Bag(rows),
                    kernel_schema::RelationSemantics::Set {
                        column_equivalences,
                    } => RelationValue::Set {
                        rows,
                        column_equivalences,
                    },
                })
            }
            Self::CarrierSelected(root) => {
                if root.static_owner.semantic_context.context() != context {
                    return Err(kernel_query::RelQueryError::SemanticRevisionMismatch);
                }
                Ok(root.output.clone())
            }
        }
    }

    #[must_use]
    pub fn revision(&self) -> Option<RevisionId> {
        match self {
            Self::Maintained(state) => state.revision(),
            Self::CarrierSelected(root) => Some(root.revision),
            Self::DeferredPhysicalObservation(root) => Some(root.revision),
            Self::GammaPrimary(view) => Some(view.frame.revision()),
        }
    }

    #[must_use]
    pub fn transition_epoch(&self) -> u64 {
        match self {
            Self::Maintained(state) => state.transition_epoch(),
            Self::CarrierSelected(root) => root.transition_epoch,
            Self::DeferredPhysicalObservation(root) => root.transition_epoch,
            Self::GammaPrimary(view) => view.transition_epoch,
        }
    }

    fn advance_carrier_selected(
        &self,
        source_revision: RevisionId,
        target_revision: RevisionId,
        carrier_effect: &kernel_semantics::CarrierCommitEffect,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(Self, RelationDelta), kernel_query::RelQueryError> {
        let Self::CarrierSelected(root) = self else {
            return Err(kernel_query::RelQueryError::InconsistentIncrementalDelta);
        };
        if root.static_owner.semantic_context.context() != context
            || root.revision == target_revision
        {
            return Err(kernel_query::RelQueryError::RevisionBindingMismatch);
        }
        let mut observation_plan = root.observation_plan.clone();
        if observation_plan.bound_revision() != Some(source_revision) {
            observation_plan.certify_dependency_frontier_rebind(root.revision, source_revision)?;
        }
        let (delta, output) = if root.static_owner.exact_successor_capability {
            let effect = observation_plan.observe(carrier_effect, context, registry)?;
            let direct = observation_plan.exact_successor_from_effect(&root.output, &effect)?;
            let delta = effect
                .into_relation_delta()
                .ok_or(kernel_query::RelQueryError::InconsistentIncrementalDelta)?;
            let output = match direct {
                Some(output) => output,
                None => delta.apply_to_value(root.output.clone(), context, registry)?,
            };
            (delta, output)
        } else {
            let delta = observation_plan
                .observe(carrier_effect, context, registry)?
                .into_relation_delta()
                .ok_or(kernel_query::RelQueryError::InconsistentIncrementalDelta)?;
            let output = delta.apply_to_value(root.output.clone(), context, registry)?;
            (delta, output)
        };
        let successor = CarrierSelectedMaterializationRoot {
            static_owner: Arc::clone(&root.static_owner),
            output,
            observation_plan,
            revision: target_revision,
            transition_epoch: root
                .transition_epoch
                .checked_add(1)
                .ok_or(kernel_query::RelQueryError::TransitionEpochExhausted)?,
        };
        Ok((Self::CarrierSelected(Arc::new(successor)), delta))
    }

    #[cfg(test)]
    pub(crate) fn causal_checkpoint_probe415(
        &self,
        materialization_id: kernel_types::MaterializationId,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(RelationValue, usize), kernel_query::RelQueryError> {
        let Self::DeferredPhysicalObservation(root) = self else {
            return Err(kernel_query::RelQueryError::InconsistentIncrementalDelta);
        };
        let witness = root.output_owner.causal()
            .ok_or(kernel_query::RelQueryError::InconsistentIncrementalDelta)?;
        let domain = [0x51; 32];
        let image = witness.checkpoint_image415(
            materialization_id, root.revision, &root.static_owner.query,
            domain, &root.sources, false,
        )?;
        let encoded = image.encode415()?;
        let decoded = CausalOrderCheckpointImage415::decode415(
            &encoded, &root.static_owner.query, &witness.result_type,
        )?;
        if image != decoded { return Err(kernel_query::RelQueryError::InconsistentIncrementalDelta); }
        let mut corrupt_bytes = encoded;
        if let Some(last) = corrupt_bytes.last_mut() { *last ^= 0x40; }
        if CausalOrderCheckpointImage415::decode415(
            &corrupt_bytes, &root.static_owner.query, &witness.result_type,
        ).is_ok() { return Err(kernel_query::RelQueryError::InconsistentIncrementalDelta); }
        let recovered = CausalOutputOrderWitness414::from_checkpoint_image415(
            &image, materialization_id, root.revision, &root.static_owner.query,
            &witness.result_type, domain, &root.sources, context, registry,
        )?;
        let actual = recovered.output_value()?;
        if actual != witness.output_value()? {
            return Err(kernel_query::RelQueryError::InconsistentIncrementalDelta);
        }
        if CausalOutputOrderWitness414::from_checkpoint_image415(
            &image, materialization_id, root.revision, &root.static_owner.query,
            &witness.result_type, [0x52; 32], &root.sources, context, registry,
        ).is_ok() {
            return Err(kernel_query::RelQueryError::InconsistentIncrementalDelta);
        }
        let mut damaged = image.clone();
        damaged.integrity[0] ^= 1;
        if CausalOutputOrderWitness414::from_checkpoint_image415(
            &damaged, materialization_id, root.revision, &root.static_owner.query,
            &witness.result_type, domain, &root.sources, context, registry,
        ).is_ok() {
            return Err(kernel_query::RelQueryError::InconsistentIncrementalDelta);
        }
        let mut invalid_epoch = image.clone();
        if let Some(live) = invalid_epoch.events.iter_mut().find(|event| event.historical_row.is_none()) {
            live.source_revision = RevisionId::new(live.source_revision.raw().saturating_add(1));
            invalid_epoch.integrity = invalid_epoch.compute_integrity()?;
            if CausalOutputOrderWitness414::from_checkpoint_image415(
                &invalid_epoch, materialization_id, root.revision, &root.static_owner.query,
                &witness.result_type, domain, &root.sources, context, registry,
            ).is_ok() {
                return Err(kernel_query::RelQueryError::InconsistentIncrementalDelta);
            }
        }
        Ok((actual, image.events.iter().filter(|item| item.historical_row.is_some()).count()))
    }

    /// First-issuer proof for a 416 created from this exact live owner. This
    /// cannot be called on a foreign 416 as a replacement for persisted G or
    /// a cold-replayed source B1 proof at the low-level durability boundary.
    #[cfg(test)]
    pub(crate) fn certify_first_native_issuer770(
        &self,
        materialization_id: kernel_types::MaterializationId,
        bytes: &[u8],
        checkpoint_revision: RevisionId,
        domain: [u8; 32],
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<usize, kernel_query::RelQueryError> {
        let Self::DeferredPhysicalObservation(root) = self else {
            return Err(kernel_query::RelQueryError::InconsistentIncrementalDelta);
        };
        let witness = root.output_owner.causal()
            .ok_or(kernel_query::RelQueryError::InconsistentIncrementalDelta)?;
        let ty = root.static_owner.query.typecheck(context, registry)?;
        let image = CausalOrderCheckpointImage415::decode415(
            bytes, &root.static_owner.query, &ty,
        )?;
        if image.materialization_id != materialization_id
            || image.checkpoint_revision != checkpoint_revision
            || image.domain_token != domain
        {
            return Err(kernel_query::RelQueryError::InconsistentIncrementalDelta);
        }
        let (verified, inherited) = witness.certify_native_causal_births770(
            &image, &root.sources,
        )?;
        if inherited != 0 || verified == 0 {
            return Err(kernel_query::RelQueryError::InconsistentIncrementalDelta);
        }
        Ok(verified)
    }

    /// Require the complete 415 chronology to agree with the source-owned
    /// causal witness, not just with independently recovered B1 birth rows.
    /// This proves completeness relative to this retained runtime witness;
    /// it does not authenticate an arbitrary foreign first issuer.
    fn certify_source_witness_chronology785(
        &self,
        image: &CausalOrderCheckpointImage415,
    ) -> Result<(), kernel_query::RelQueryError> {
        let invalid = || kernel_query::RelQueryError::InconsistentIncrementalDelta;
        let Self::DeferredPhysicalObservation(root) = self else { return Err(invalid()); };
        if root.revision != image.checkpoint_revision {
            return Err(invalid());
        }
        let witness = root.output_owner.causal().ok_or_else(invalid)?;
        let original = witness.checkpoint_image415(
            image.materialization_id,
            image.checkpoint_revision,
            &root.static_owner.query,
            image.domain_token,
            &root.sources,
            true,
        )?;
        if original != *image {
            return Err(invalid());
        }
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn certify_source_witness_image_for_test785(
        &self,
        materialization_id: kernel_types::MaterializationId,
        bytes: &[u8],
        physical: &kernel_durability::DurablePhysicalCheckpointImage,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<usize, kernel_query::RelQueryError> {
        let invalid = || kernel_query::RelQueryError::InconsistentIncrementalDelta;
        let Self::DeferredPhysicalObservation(root) = self else { return Err(invalid()); };
        let ty = root.static_owner.query.typecheck(context, registry)?;
        let decoded = CausalOrderCheckpointImage415::decode415(bytes, &root.static_owner.query, &ty)?;
        if decoded.materialization_id != materialization_id
            || decoded.domain_token != kernel_durability::DurableCausalCheckpoint416::domain416(physical)
        {
            return Err(invalid());
        }
        self.certify_source_witness_chronology785(&decoded)?;
        Ok(decoded.events.len())
    }

    /// Independently replay the archived committed WAL for every historical
    /// birth revision before matching its B1 occurrence handle and row.
    /// Retired source revisions without a complete archived prefix are refused.
    /// Read-only: it grants no durability publisher admission and retains no
    /// second historical owner or WAL.
    pub(crate) fn certify_cold_archived_b1_issuer779(
        &self,
        material: &kernel_durability::HistoricalEpochMaterial,
        materialization_id: kernel_types::MaterializationId,
        bytes: &[u8],
        physical: &kernel_durability::DurablePhysicalCheckpointImage,
    ) -> Result<usize, kernel_query::RelQueryError> {
        let invalid = || kernel_query::RelQueryError::InconsistentIncrementalDelta;
        let Self::DeferredPhysicalObservation(root) = self else { return Err(invalid()); };
        let registry = material.semantic_registry();
        let target_context = root.sources.values().next()
            .map(|source| source.occurrence().semantic_context())
            .ok_or_else(invalid)?;
        if physical.revision <= material.checkpoint().id()
            || !target_context.definitionally_equivalent(material.checkpoint().semantic_context())
        {
            return Err(invalid());
        }
        let result_type = root.static_owner.query.typecheck(target_context, registry)?;
        let decoded = CausalOrderCheckpointImage415::decode415(
            bytes, &root.static_owner.query, &result_type,
        )?;
        if decoded.materialization_id != materialization_id
            || decoded.checkpoint_revision != physical.revision
            || decoded.domain_token != kernel_durability::DurableCausalCheckpoint416::domain416(physical)
        {
            return Err(invalid());
        }
        self.certify_source_witness_chronology785(&decoded)?;
        let certified_image = kernel_durability::DurableCausalCheckpoint416 {
            revision: physical.revision,
            schema_revision: physical.schema_revision,
            physical_digest: kernel_durability::DurableCausalCheckpoint416::physical_digest416(physical),
            images: vec![kernel_durability::DurableCausalOutputImage416 {
                materialization: materialization_id, bytes: bytes.to_vec(),
            }],
        };
        let spec = kernel_durability::DurableMaterializationSpec {
            id: materialization_id, query: root.static_owner.query.clone(),
        };
        certified_image.audit_rowbearing_bag_union766(
            physical, &[spec], target_context, registry,
        ).map_err(|_| invalid())?;
        let target = crate::recovery::replay_durable_revisions_until(
            material.checkpoint(), material.recovery_scan(), material.semantic_registry(),
            physical.revision,
        ).map_err(|_| invalid())?;
        let recovered_head = crate::runtime_impl::recover_cold_historical_physical_source721(
            material, &target,
        ).map_err(|_| invalid())?;
        if recovered_head.durable_physical_images324().map_err(|_| invalid())?
            != physical.relations
            || !recovered_head.semantic_context().definitionally_equivalent(target_context)
        {
            return Err(invalid());
        }
        let mut sources = BTreeMap::new();
        for event in &decoded.events {
            if event.historical_row.is_none() { continue; }
            if event.source_revision < material.checkpoint().id()
                || event.source_revision >= physical.revision
            {
                return Err(invalid());
            }
            if sources.contains_key(&event.source_revision) { continue; }
            if sources.len() >= 128 { return Err(invalid()); }
            let born = crate::recovery::replay_durable_revisions_until(
                material.checkpoint(), material.recovery_scan(), material.semantic_registry(),
                event.source_revision,
            ).map_err(|_| invalid())?;
            let original = crate::runtime_impl::recover_cold_historical_physical_source721(
                material, &born,
            ).map_err(|_| invalid())?;
            sources.insert(event.source_revision, original);
        }
        decoded.certify_archived_b1_births779(&sources, target_context)
    }

    #[cfg(test)]
    pub(crate) fn certify_recovered_b1_births_for_test779(
        &self,
        materialization_id: kernel_types::MaterializationId,
        bytes: &[u8],
        checkpoint_revision: RevisionId,
        domain: [u8; 32],
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        sources: &BTreeMap<RevisionId, Arc<crate::DirectRelationSetRoot>>,
    ) -> Result<usize, kernel_query::RelQueryError> {
        let invalid = || kernel_query::RelQueryError::InconsistentIncrementalDelta;
        let Self::DeferredPhysicalObservation(root) = self else { return Err(invalid()); };
        let ty = root.static_owner.query.typecheck(context, registry)?;
        let image = CausalOrderCheckpointImage415::decode415(bytes, &root.static_owner.query, &ty)?;
        if image.materialization_id != materialization_id
            || image.checkpoint_revision != checkpoint_revision
            || image.domain_token != domain
        {
            return Err(invalid());
        }
        image.certify_archived_b1_births779(sources, context)
    }

    #[cfg(test)]
    pub(crate) fn compact_causal_output415(
        &self,
    ) -> Result<(Self, usize, usize), kernel_query::RelQueryError> {
        let Self::DeferredPhysicalObservation(root) = self else {
            return Err(kernel_query::RelQueryError::InconsistentIncrementalDelta);
        };
        let witness = root.output_owner.causal()
            .ok_or(kernel_query::RelQueryError::InconsistentIncrementalDelta)?;
        let previous_pins = witness.pinned_obsolete_leaves415(&root.sources);
        let (witness, archived_rows) = witness.compact_historical_sources415(&root.sources)?;
        if witness.pinned_obsolete_leaves415(&root.sources) != 0 {
            return Err(kernel_query::RelQueryError::InconsistentIncrementalDelta);
        }
        let mut next = root.as_ref().clone();
        next.output_owner = DeferredPhysicalOutput413::Causal(witness);
        Ok((Self::DeferredPhysicalObservation(Arc::new(next)), previous_pins, archived_rows))
    }

    #[cfg(test)]
    pub(crate) fn has_causal_output_order414(&self) -> bool {
        matches!(self, Self::DeferredPhysicalObservation(root) if root.output_owner.causal().is_some())
    }

    #[cfg(test)]
    pub(crate) fn deferred_physical_sources413(
        &self,
    ) -> Option<&BTreeMap<SemanticId, Arc<crate::DirectRelationRoot>>> {
        match self {
            Self::DeferredPhysicalObservation(root) => Some(&root.sources),
            _ => None,
        }
    }

    #[cfg(test)]
    pub(crate) fn deferred_physical_leaf413(&self) -> Option<&Arc<crate::DirectRelationRoot>> {
        match self {
            Self::DeferredPhysicalObservation(root) if root.sources.len() == 1 =>
                root.sources.values().next(),
            _ => None,
        }
    }

    #[cfg(test)]
    #[must_use]
    fn carrier_selected_observation_plan(
        &self,
    ) -> Option<&kernel_query::WorkloadSelectedObservationPlan> {
        match self {
            Self::CarrierSelected(root) => Some(&root.observation_plan),
            Self::DeferredPhysicalObservation(root) => Some(&root.observation_plan),
            Self::Maintained(_) | Self::GammaPrimary(_) => None,
        }
    }
}

/// Reader-visible owner for one coherent authoritative revision.
///
/// The logical revision, authoritative physical relation layouts, and every
/// registered maintained materialization are published together. Bootstrap
/// constructs maintained states from the revision itself rather than trusting
/// arbitrary externally supplied snapshots.
/// In-process source-epoch admission token. Issued only when the immutable
/// physical root is incorporated into a certified runtime candidate.
/// A Weak pointer keeps the allocation identity reserved (ABA-safe) without
/// retaining any row payload. This is NOT a durable/cryptographic certificate:
/// checkpoint/WAL recovery must independently verify its physical image.
#[derive(Debug, Clone)]
struct SourceEpochRootToken403 {
    issued: std::sync::Weak<crate::DirectRelationSetRoot>,
}

impl SourceEpochRootToken403 {
    fn issue(root: &Arc<crate::DirectRelationSetRoot>) -> Self {
        Self { issued: Arc::downgrade(root) }
    }

    fn certifies(&self, root: &Arc<crate::DirectRelationSetRoot>) -> bool {
        self.issued.upgrade().is_some_and(|issued| Arc::ptr_eq(&issued, root))
    }
}

impl PartialEq for SourceEpochRootToken403 {
    fn eq(&self, other: &Self) -> bool {
        std::sync::Weak::ptr_eq(&self.issued, &other.issued)
    }
}
impl Eq for SourceEpochRootToken403 {}

impl<R: kernel_revision::RevisionSemanticAuthority> RuntimeRevisionBundle<R> {
    pub(crate) fn durable_causal_checkpoint416(
        &self,
        physical: &kernel_durability::DurablePhysicalCheckpointImage,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Option<kernel_durability::DurableCausalCheckpoint416>, PhysicalExecutionError> {
        if self.revision.id() != physical.revision
            || self.physical.revision() != physical.revision
            || self.physical.semantic_context() != self.revision.semantic_context()
            || self.revision.semantic_context().schema.revision != physical.schema_revision
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let domain = kernel_durability::DurableCausalCheckpoint416::domain416(physical);
        let mut images = Vec::new();
        for (&id, state) in self.materializations.iter() {
            if let RuntimeMaterializationState::GammaPrimary(view) = state {
                let Some(RuntimeMaterializationState::GammaPrimary(peer)) =
                    self.materializations.get(&view.peer) else {
                    return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
                };
                if view.peer == id || peer.peer != id
                    || peer.kind == view.kind
                    || !Arc::ptr_eq(&view.frame, &peer.frame)
                    || view.frame.revision() != physical.revision
                    || view.frame.gamma_carrier_reference_count() != 0
                    || view.frame.authoritative_views().is_none_or(|views|
                        !views.iter().all(|v| v.physical_backed404()))
                {
                    return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
                }
                images.push(kernel_durability::DurableCausalCheckpoint416::issue_gamma_pair_image799(
                    physical, id, &view.static_owner.query, view.peer,
                    view.kind == GammaPrimaryViewKind::AntiJoin,
                    view.frame.anti_count(), view.frame.gamma_count(),
                ).map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)?);
                continue;
            }
            let RuntimeMaterializationState::DeferredPhysicalObservation(root) = state else {
                continue;
            };
            if !kernel_durability::DurableCausalCheckpoint416::requires_output_image_for_query416(
                &root.static_owner.query, self.revision.semantic_context(),
            ) {
                continue;
            }
            if let Some(output) = root.observation_plan.retained_count_output1118(self.revision.semantic_context())? {
                if root.output_owner.causal().is_some() || root.sources.iter().any(|(relation, source)| {
                    !self.physical.relation(*relation).is_some_and(|current| current.shares_passthrough_content1118(source))
                }) { return Err(PhysicalExecutionError::InvalidRevisionTransition); }
                let [row] = output.rows() else { return Err(PhysicalExecutionError::InvalidRevisionTransition); };
                let [Value::I64(count)] = row.as_slice() else { return Err(PhysicalExecutionError::InvalidRevisionTransition); };
                images.push(kernel_durability::DurableCausalCheckpoint416::issue_global_join_count_image1118(
                    physical, id, &root.static_owner.query, *count,
                ).map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)?);
                continue;
            }
            if let Some(digest) = root.retained_set_digest1173(self.revision.semantic_context())? {
                if root.output_owner.causal().is_some() || root.sources.iter().any(|(relation, source)| {
                    !self.physical.relation(*relation).is_some_and(|current| current.shares_passthrough_content1118(source))
                }) { return Err(PhysicalExecutionError::InvalidRevisionTransition); }
                images.push(kernel_durability::DurableCausalCheckpoint416::issue_factor_set_image1121(
                    physical, id, &root.static_owner.query, self.revision.semantic_context(), digest,
                ).map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)?);
                continue;
            }
            if root.output_owner.causal().is_none()
                && !matches!(root.static_owner.query,
                    RelExpr::Scan(_) | RelExpr::FilterEqConst { .. }
                    | RelExpr::FilterEqColumns { .. } | RelExpr::FilterOrderConst { .. })
            {
                continue;
            }
            // A chronological witness is issuer-authoritative only while its
            // current leaves are the very same pinned Physical/B1 owners.
            // Event capsules may refer to older leaves, but current source
            // bindings cannot silently drift to another revision/root.
            if root.sources.iter().any(|(relation, source)| {
                !self.physical.relation(*relation).is_some_and(|current| Arc::ptr_eq(current, source))
            }) {
                return Err(PhysicalExecutionError::InvalidRevisionTransition);
            }
            if let Some(witness)=root.output_owner.causal() {
                if let Some(product)=&witness.key_product1127 {
                    let _phase=cfmd_allocator::AllocationPhase::start("key_product1127_checkpoint");
                    if !root.observation_plan.certifies_key_product1127(&root.static_owner.query,self.revision.semantic_context()) {
                        return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
                    }
                    let input=KeyProductInput1127::capture(&root.static_owner.query,&root.sources,self.revision.semantic_context(),physical.revision)?;
                    let payload=product.encode()?;
                    let decoded=KeyProductChronology1127::decode(&payload,witness.next_event,physical.revision,&input)?;
                    if &decoded!=product {return Err(PhysicalExecutionError::InvalidRevisionTransition);}
                    images.push(kernel_durability::DurableCausalCheckpoint416::issue_key_product1187(
                        physical,id,&root.static_owner.query,self.revision.semantic_context(),witness.next_event,&payload,
                    ).map_err(|_|PhysicalExecutionError::UnsupportedPhysicalPlan)?);
                    continue;
                }
                if let Some(digest)=witness.pristine_baseline_digest1125(&root.static_owner.query,&root.sources,self.revision.semantic_context())? {
                    images.push(kernel_durability::DurableCausalCheckpoint416::issue_pristine_bag_baseline1125(
                        physical,id,&root.static_owner.query,witness.next_event,digest,
                    ).map_err(|_|PhysicalExecutionError::UnsupportedPhysicalPlan)?);
                    continue;
                }
            }
            let image = if let Some(witness) = root.output_owner.causal() {
                witness.checkpoint_image415(
                    id, physical.revision, &root.static_owner.query, domain, &root.sources, true,
                ).map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)?
            } else {
                CausalOutputOrderWitness414::issued_row_preserving_scan_checkpoint880(
                    id, physical.revision, &root.static_owner.query,
                    root.observation_plan.result_type(), domain, &root.sources,
                    self.revision.semantic_context(), registry,
                ).map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)?
                    .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?
            };
            if let Some(witness) = root.output_owner.causal() {
                witness.certify_native_causal_births770(&image, &root.sources)
                    .map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)?;
            }
            // Check that the actual issued chronological witness can be
            // imported from exactly the published Physical/B1 owners. A valid
            // header, domain and checksum do not by themselves prove that its
            // event handles or historical values are admissible.
            let encoded = image.encode415()
                .map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)?;
            let result_type = root.static_owner.query
                .typecheck(self.revision.semantic_context(), registry)
                .map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)?;
            let decoded = CausalOrderCheckpointImage415::decode415(
                &encoded, &root.static_owner.query, &result_type,
            ).map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)?;
            if decoded != image {
                return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
            }
            // A checkpoint lifts *current* physical leaves to the published
            // revision. At issuance their immutable Arc roots may still have
            // older source revisions, so importing into those old owners is
            // invalid. Instead certify exact live handle membership against
            // the pinned leaves now. The normal cold importer independently
            // reconstructs those leaves at the published revision.
            for event in &decoded.events {
                if event.historical_row.is_none() {
                    if event.source_revision != physical.revision
                        || !root.sources.get(&event.relation).is_some_and(|source| {
                            source.row(event.handle).is_some()
                        })
                    {
                        return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
                    }
                } else if event.source_revision > physical.revision {
                    return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
                }
            }
            if let (None, RelExpr::Scan(relation)) = (root.output_owner.causal(), &root.static_owner.query) {
                let source = root.sources.get(relation)
                    .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?;
                let handles = source.occurrence().occurrence_handles_in_logical_order();
                if decoded.events.len() != handles.len()
                    || decoded.events.iter().zip(handles.iter()).any(|(event, handle)| {
                        event.mass != 1 || event.relation != *relation || event.handle != *handle
                            || event.historical_row.is_some()
                    })
                {
                    return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
                }
            }
            images.push(kernel_durability::DurableCausalOutputImage416 {
                materialization: id,
                bytes: encoded,
            });
        }
        if images.is_empty() { return Ok(None); }
        let bundle = kernel_durability::DurableCausalCheckpoint416 {
            revision: physical.revision,
            schema_revision: physical.schema_revision,
            physical_digest: kernel_durability::DurableCausalCheckpoint416::physical_digest416(physical),
            images,
        };
        bundle.validate_typed1177(physical, &self.durable_materialization_specs(), self.revision.semantic_context())
            .map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)?;
        Ok(Some(bundle))
    }

    /// A current-head rowless publication must carry a complete issued cut.
    /// Unlike the full checkpoint writer, it cannot rebuild missing views
    /// from a retained semantic Revision. Both callers use the *same* causal
    /// image construction and physical domain certification above.
    pub(crate) fn durable_causal_checkpoint_source_issued461(
        &self,
        physical: &kernel_durability::DurablePhysicalCheckpointImage,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Option<kernel_durability::DurableCausalCheckpoint416>, PhysicalExecutionError> {
        let issued = self.durable_causal_checkpoint416(physical, registry)?;
        let supplied = issued.as_ref().map_or(0, |cut| cut.images.len());
        let required = self.materialization_specs.iter().filter(|(_, query)| {
            kernel_durability::DurableCausalCheckpoint416::requires_output_image_for_query416(
                query, self.revision.semantic_context(),
            )
        }).map(|(id, _)| *id).collect::<Vec<_>>();
        if supplied != required.len()
            || required.iter().any(|id| {
                !issued.as_ref().is_some_and(|cut| cut.images.iter().any(|image| image.materialization == *id))
            })
        {
            return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
        }
        Ok(issued)
    }

    #[cfg(test)]
    pub(crate) fn cont573_reject_forged_scan_checkpoint_for_test(
        &self,
        physical: &kernel_durability::DurablePhysicalCheckpointImage,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        let domain = kernel_durability::DurableCausalCheckpoint416::domain416(physical);
        let published = self.durable_causal_checkpoint416(physical, registry)?
            .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?;
        for entry in &published.images {
            let Some(RuntimeMaterializationState::DeferredPhysicalObservation(root)) =
                self.materializations.get(&entry.materialization) else { continue; };
            if !matches!(root.static_owner.query, RelExpr::Scan(_)) { continue; }
            let result_type = root.static_owner.query
                .typecheck(self.revision.semantic_context(), registry)
                .map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)?;
            if !matches!(result_type.semantics, kernel_schema::RelationSemantics::Bag { .. }) {
                continue;
            }
            let image = CausalOrderCheckpointImage415::decode415(
                &entry.bytes, &root.static_owner.query, &result_type,
            ).map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)?;
            let validate = |candidate: &CausalOrderCheckpointImage415| {
                let direct = CausalOutputOrderWitness414::validate_identity_scan415(
                    candidate, entry.materialization, physical.revision,
                    &root.static_owner.query, &result_type, domain, &root.sources,
                    self.revision.semantic_context(), registry,
                );
                let reference = CausalOutputOrderWitness414::from_checkpoint_image415(
                    candidate, entry.materialization, physical.revision,
                    &root.static_owner.query, &result_type, domain, &root.sources,
                    self.revision.semantic_context(), registry,
                );
                assert_eq!(direct.is_ok(), reference.is_ok());
                direct
            };
            validate(&image).map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)?;
            if image.events.len() < 2 { continue; }
            let mut mutated = Vec::new();
            let mut reordered = image.clone();
            reordered.events.swap(0, 1);
            mutated.push(reordered);
            let mut duplicate = image.clone();
            duplicate.events[1].handle = duplicate.events[0].handle;
            mutated.push(duplicate);
            let mut aba = image.clone();
            aba.events[0].handle.generation = aba.events[0].handle.generation.wrapping_add(1);
            mutated.push(aba);
            let mut missing = image.clone();
            missing.events.remove(0);
            mutated.push(missing);
            let mut forged_epoch = image.clone();
            forged_epoch.events[0].source_revision =
                RevisionId::new(forged_epoch.events[0].source_revision.raw().saturating_sub(1));
            mutated.push(forged_epoch);
            let mut duplicated_sequence = image.clone();
            duplicated_sequence.events[1].sequence = duplicated_sequence.events[0].sequence;
            mutated.push(duplicated_sequence);
            for mut candidate in mutated {
                candidate.integrity = candidate.compute_integrity()
                    .map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)?;
                if validate(&candidate).is_ok() {
                    return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
                }
            }
            let mut malformed = entry.bytes.clone();
            malformed.truncate(malformed.len().saturating_sub(1));
            if CausalOrderCheckpointImage415::decode415(
                &malformed, &root.static_owner.query, &result_type,
            ).is_ok() {
                return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
            }
            return Ok(());
        }
        Err(PhysicalExecutionError::UnsupportedPhysicalPlan)
    }

    #[cfg(test)]
    pub(crate) fn cont461_revoke_causal_witness_for_test(
        &mut self,
        id: kernel_types::MaterializationId,
    ) -> bool {
        let Some(RuntimeMaterializationState::DeferredPhysicalObservation(root)) =
            self.materializations.get(&id)
        else {
            return false;
        };
        let mut next = root.as_ref().clone();
        next.output_owner = DeferredPhysicalOutput413::Head;
        self.materializations.insert(
            id,
            RuntimeMaterializationState::DeferredPhysicalObservation(Arc::new(next)),
        );
        true
    }

    pub(crate) fn import_causal_checkpoint416(
        &mut self,
        bundle: &kernel_durability::DurableCausalCheckpoint416,
        physical: &kernel_durability::DurablePhysicalCheckpointImage,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        bundle.validate_typed1177(physical, &self.durable_materialization_specs(), self.revision.semantic_context())
            .map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)?;
        if bundle.images.iter().any(|image| image.bytes.starts_with(b"CFGP7991") || image.bytes.starts_with(b"CFGC1118") || image.bytes.starts_with(b"CFSF1121") || image.bytes.starts_with(b"CFBL1125") || image.is_key_product1136())
            && (self.physical.revision() != physical.revision
                || self.revision.semantic_context().schema.revision != physical.schema_revision
                || self.physical.durable_physical_images324()? != physical.relations)
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        if self.revision.id() != bundle.revision || self.revision.semantic_context().schema.revision != bundle.schema_revision {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        for encoded in &bundle.images {
            if encoded.bytes.starts_with(b"CFGP7991") {
                let Some(RuntimeMaterializationState::GammaPrimary(view)) =
                    self.materializations.get(&encoded.materialization) else {
                    return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
                };
                let Some(RuntimeMaterializationState::GammaPrimary(peer)) =
                    self.materializations.get(&view.peer) else {
                    return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
                };
                if view.peer == encoded.materialization || peer.peer != encoded.materialization
                    || peer.kind == view.kind || !Arc::ptr_eq(&view.frame, &peer.frame)
                    || view.frame.revision() != physical.revision
                    || view.frame.gamma_carrier_reference_count() != 0
                    || view.frame.authoritative_views().is_none_or(|views|
                        !views.iter().all(|v| v.physical_backed404()))
                {
                    return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
                }
                let expected = kernel_durability::DurableCausalCheckpoint416::issue_gamma_pair_image799(
                    physical, encoded.materialization, &view.static_owner.query, view.peer,
                    view.kind == GammaPrimaryViewKind::AntiJoin,
                    view.frame.anti_count(), view.frame.gamma_count(),
                ).map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)?;
                if expected != *encoded {
                    return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
                }
                continue;
            }
            let RuntimeMaterializationState::DeferredPhysicalObservation(root) = self.materializations
                .get(&encoded.materialization)
                .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)? else {
                return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
            };
            let query = &root.static_owner.query;
            if root.output_owner.native_set().is_some() && !encoded.bytes.starts_with(b"CFSF1121") {
                return Err(PhysicalExecutionError::InvalidRevisionTransition);
            }
            if encoded.is_key_product1136() {
                let _phase=cfmd_allocator::AllocationPhase::start("key_product1127_recovery");
                if !root.observation_plan.certifies_key_product1127(query,self.revision.semantic_context()) {
                    return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
                }
                let frontier=u64::from_le_bytes(encoded.bytes[32..40].try_into().map_err(|_|PhysicalExecutionError::InvalidRevisionTransition)?);
                let payload=&encoded.bytes[72..encoded.bytes.len()-32];
                let input=KeyProductInput1127::capture(query,&root.sources,self.revision.semantic_context(),physical.revision)?;
                let product=KeyProductChronology1127::decode(payload,frontier,physical.revision,&input)?;
                if product.encode()?.as_slice()!=payload {return Err(PhysicalExecutionError::InvalidRevisionTransition);}
                let mut next=root.as_ref().clone();
                next.output_owner=DeferredPhysicalOutput413::Causal(CausalOutputOrderWitness414 {key_product1127:Some(product),baseline:None,ordered:PersistentOrdMap::default(),by_class:PersistentOrdMap::default(),next_event:frontier,result_type:root.observation_plan.result_type().clone()});
                self.materializations.insert(encoded.materialization,RuntimeMaterializationState::DeferredPhysicalObservation(Arc::new(next)));
                continue;
            }
            if encoded.bytes.starts_with(b"CFBL1125") {
                let witness=root.output_owner.causal().ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?;
                let digest=witness.pristine_baseline_digest1125(query,&root.sources,self.revision.semantic_context())?
                    .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?;
                let expected=kernel_durability::DurableCausalCheckpoint416::issue_pristine_bag_baseline1125(
                    physical,encoded.materialization,query,witness.next_event,digest,
                ).map_err(|_|PhysicalExecutionError::UnsupportedPhysicalPlan)?;
                if expected!=*encoded { return Err(PhysicalExecutionError::InvalidRevisionTransition); }
                continue;
            }
            if encoded.bytes.starts_with(b"CFSF1121") {
                let digest = root.retained_set_digest1173(self.revision.semantic_context())?
                    .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?;
                let expected = kernel_durability::DurableCausalCheckpoint416::issue_factor_set_image1121(
                    physical, encoded.materialization, query, self.revision.semantic_context(), digest,
                ).map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)?;
                if expected != *encoded { return Err(PhysicalExecutionError::InvalidRevisionTransition); }
                continue;
            }
            if encoded.bytes.starts_with(b"CFGC1118") {
                let output = root.observation_plan.retained_count_output1118(self.revision.semantic_context())?
                    .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?;
                let [row] = output.rows() else { return Err(PhysicalExecutionError::InvalidRevisionTransition); };
                let [Value::I64(count)] = row.as_slice() else { return Err(PhysicalExecutionError::InvalidRevisionTransition); };
                let expected = kernel_durability::DurableCausalCheckpoint416::issue_global_join_count_image1118(
                    physical, encoded.materialization, query, *count,
                ).map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)?;
                if expected != *encoded { return Err(PhysicalExecutionError::InvalidRevisionTransition); }
                continue;
            }
            let result_type = query.typecheck(self.revision.semantic_context(), registry)
                .map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)?;
            let image = CausalOrderCheckpointImage415::decode415(&encoded.bytes, query, &result_type)
                .map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)?;
            let domain = kernel_durability::DurableCausalCheckpoint416::domain416(physical);
            if matches!(query, RelExpr::Scan(_)) {
                CausalOutputOrderWitness414::validate_identity_scan415(
                    &image, encoded.materialization, bundle.revision, query, &result_type,
                    domain, &root.sources, self.revision.semantic_context(), registry,
                ).map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)?;
                if root.output_owner.causal().is_none() { continue; }
                let mut next = root.as_ref().clone();
                next.output_owner = DeferredPhysicalOutput413::Head;
                self.materializations.insert(encoded.materialization,
                    RuntimeMaterializationState::DeferredPhysicalObservation(Arc::new(next)));
                continue;
            }
            // If the exact issued Filter image is the current B1 order, the
            // independently compiled append-homomorphic producer already owns
            // that order. Do not synthesize a chronological witness: on the
            // next commit it would retain obsolete physical leaves and make
            // another otherwise valid checkpoint unrecoverable.
            if root.output_owner.causal().is_none() && row_preserving_source881(query).is_some()
                && root.observation_plan.certifies_deferred_output_order413(query, self.revision.semantic_context(), registry)?
                && CausalOutputOrderWitness414::issued_row_preserving_scan_checkpoint880(
                    encoded.materialization, bundle.revision, query, &result_type, domain,
                    &root.sources, self.revision.semantic_context(), registry,
                )?.as_ref() == Some(&image)
            { continue; }
            let witness = CausalOutputOrderWitness414::from_checkpoint_image415(
                &image, encoded.materialization, bundle.revision, query, &result_type,
                domain, &root.sources, self.revision.semantic_context(), registry,
            ).map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)?;
            let mut next = root.as_ref().clone();
            next.output_owner = DeferredPhysicalOutput413::Causal(witness);
            self.materializations.insert(encoded.materialization,
                RuntimeMaterializationState::DeferredPhysicalObservation(Arc::new(next)));
        }
        Ok(())
    }
}

#[derive(Debug, PartialEq, Eq)]
// HOSTILE[P161][ACTIVE][CLEAN]: authoritative in-memory revision + physical/materialized state.
// HOSTILE[P173][ACTIVE][CLEAN]: owner state is runtime_impl-private; root keeps re-exports only.
pub struct RuntimeRevisionBundle<R = kernel_revision::Revision> {
    root_identity: RuntimeRootIdentity,
    gamma_build_policy: GammaBuildPolicy,
    revision: R,
    violation_state: RuntimeViolationState,
    physical: Arc<crate::DirectRelationSetRoot>,
    source_epoch_token403: SourceEpochRootToken403,
    relation_layouts: PersistentOrdMap<SemanticId, LayoutBinding>,
    historical: RuntimeHistoricalDerivedIndex,
    materialization_specs: PersistentOrdMap<kernel_types::MaterializationId, RelExpr>,
    materializations:
        PersistentOrdMap<kernel_types::MaterializationId, RuntimeMaterializationState>,
    materialization_dependencies:
        PersistentOrdMap<kernel_types::MaterializationId, PersistentOrdSet<SemanticId>>,
    materializations_by_relation:
        PersistentOrdMap<SemanticId, PersistentOrdSet<kernel_types::MaterializationId>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct BootstrapRelationAuthority {
    base: RelationBaseWitness,
    locations: crate::direct_relation_root::NativePhysicalLocations1655,
}

/// Immutable reader snapshot of one coherent runtime root.
///
/// Readers retain the old `Arc` across publication, so a writer can swap the
/// live root without exposing a mixed logical/physical/materialized revision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeRevisionSnapshot<R = kernel_revision::Revision> {
    root: Arc<RuntimeRevisionBundle<R>>,
}

/// Borrowed, revision-pinned view into the single direct physical authority.
/// No row payload, index or publication state is retained by this reader.
#[derive(Debug, Clone, Copy)]
pub struct PinnedDirectRelationRead<'a> {
    physical: &'a crate::DirectRelationSetRoot,
    revision: RevisionId,
}

impl<'a> PinnedDirectRelationRead<'a> {
    pub fn bind(
        physical: &'a crate::DirectRelationSetRoot,
        revision: RevisionId,
    ) -> Result<Self, kernel_query::RelQueryError> {
        if physical.revision() != revision {
            return Err(kernel_query::RelQueryError::InvalidRevisionTransition);
        }
        Ok(Self { physical, revision })
    }

    pub(crate) fn bind_with_expected_layouts(
        physical: &'a crate::DirectRelationSetRoot,
        revision: &impl kernel_revision::RevisionSemanticAuthority,
        relations: impl IntoIterator<Item = SemanticId>,
        expected_layout: impl Fn(SemanticId) -> Option<LayoutBinding>,
    ) -> Result<Self, PhysicalExecutionError> {
        if physical.semantic_context() != revision.semantic_context() {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let reader = Self::bind(physical, revision.id())?;
        for relation in relations {
            let expected = expected_layout(relation).ok_or(
                PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
            )?;
            let actual = physical.relation(relation).ok_or(
                PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
            )?;
            if actual.layout() != expected {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                    relation,
                ));
            }
        }
        Ok(reader)
    }

    #[must_use]
    pub const fn revision(&self) -> RevisionId {
        self.revision
    }

    fn relation(
        &self,
        relation: SemanticId,
    ) -> Result<
        crate::direct_relation_root::RootRelativeRelationRead313<'_>,
        kernel_query::RelQueryError,
    > {
        let layout = self
            .physical
            .relation(relation)
            .ok_or(kernel_query::RelQueryError::UnknownRelation(relation))?
            .layout();
        self.physical
            .read_relation_epoch320(relation, layout)
            .map_err(|_| kernel_query::RelQueryError::InvalidRevisionTransition)
    }
}

/// An ephemeral source-epoch binding issued by one immutable runtime root.
/// The Physical reader, semantic SchemaBinding, revision and root identity
/// cannot be assembled from independently supplied or equivalent-valued roots.
/// Retains no rows, indexes or publication authority.
#[derive(Debug, Clone, Copy)]
pub struct SourceEpochBinding<'a> {
    reader: PinnedDirectRelationRead<'a>,
    schema_binding: &'a kernel_semantics::SchemaBinding,
    root_version: RuntimeRootVersion,
}

impl<'a> SourceEpochBinding<'a> {
    #[must_use]
    pub const fn reader(&self) -> &PinnedDirectRelationRead<'a> {
        &self.reader
    }

    #[must_use]
    pub const fn schema_binding(&self) -> &'a kernel_semantics::SchemaBinding {
        self.schema_binding
    }

    #[must_use]
    pub const fn root_version(&self) -> RuntimeRootVersion {
        self.root_version
    }

    #[must_use]
    pub const fn revision(&self) -> RevisionId {
        self.reader.revision()
    }
}

/// Synchronization/publication owner for one runtime root lineage.
///
/// Writers publish by replacing one `Arc<RuntimeRevisionBundle>` under the
/// write lock. Readers only clone the current `Arc` and never observe partial
/// field mutation.
#[derive(Debug)]
enum RuntimeRevisionCellState<R = kernel_revision::Revision> {
    Serving(Arc<RuntimeRevisionBundle<R>>),
    RecoveryRequired,
}

#[derive(Debug)]
pub struct RuntimeRevisionCell<R = kernel_revision::Revision> {
    root: RwLock<RuntimeRevisionCellState<R>>,
}

/// One runtime lineage owns exactly one durable-store authority. Persistence
/// state lives in the store backend itself; no duplicate runtime state wrapper
/// is permitted here.
#[derive(Debug, Clone)]
struct CachedVerifiedSchemaEpoch {
    source_context: kernel_schema::SemanticContext,
    program: kernel_transport::SchemaMigrationProgram,
    transport: Arc<kernel_transport::SchemaMigrationTransport>,
}

#[derive(Debug, Default)]
struct CurrentSchemaBridgeCache {
    target_context: Option<kernel_schema::SemanticContext>,
    bridges: BTreeMap<kernel_types::SchemaRevisionId, CurrentSchemaBridge>,
    bridge_authority: Option<Arc<()>>,
    verified_epochs: BTreeMap<kernel_types::SemanticRevision, CachedVerifiedSchemaEpoch>,
    chain_builds: u64,
    chain_cache_hits: u64,
    epoch_verification_builds: u64,
    epoch_cache_hits: u64,
}

impl CurrentSchemaBridgeCache {
    fn bind_bridge_authority(&mut self, observed: &Arc<()>) {
        if self
            .bridge_authority
            .as_ref()
            .is_some_and(|authority| Arc::ptr_eq(authority, observed))
        {
            return;
        }
        self.bridges.clear();
        self.bridge_authority = Some(Arc::clone(observed));
    }

    fn retarget(&mut self, target_context: &kernel_schema::SemanticContext) {
        if self.target_context.as_ref() == Some(target_context) {
            return;
        }
        self.target_context = Some(target_context.clone());
        self.bridges.clear();
    }
}

#[derive(Debug)]
pub struct DurableRuntime<R = kernel_revision::Revision> {
    cell: RuntimeRevisionCell<R>,
    durability: Arc<DurableAdmission1090<DurableRevisionStore>>,
    registry: kernel_semantics::SemanticRegistry,
    revision_publication: Arc<dyn RuntimeRevisionPublicationNotifier>,
    schema_bridge_cache: Mutex<CurrentSchemaBridgeCache>,
    rowless_births: Mutex<Option<CheckpointCarrierOrigins382>>,
    rowless_deferred_authority589: Option<RowlessDeferredAuthority589>,
    strict_serving_authority1023: Option<Arc<DurableAdmission1090<DurableRevisionStore>>>,
}

/// Wake-only backend for reader-visible Revision publication.
///
/// This is deliberately not a state authority. Implementations may emit
/// duplicate or spurious wakes; subscribers recover the real transition from
/// durable causal history. A notifier therefore cannot publish database state
/// or certify concurrent-writer compatibility.
pub trait RuntimeRevisionPublicationNotifier: std::fmt::Debug + Send + Sync {
    #[must_use]
    fn generation(&self) -> u64;

    /// Latest wake generation relevant to the supplied relation dependency set.
    ///
    /// An empty dependency set is a wildcard and observes every publication.
    /// Providers that do not implement dependency-aware wake filtering may
    /// conservatively return the global generation.
    #[must_use]
    fn generation_for(&self, _dependencies: &[SemanticId]) -> u64 {
        self.generation()
    }

    #[must_use]
    fn wait_after(&self, observed: u64) -> u64;

    /// Blocking wait for a publication relevant to `dependencies`.
    #[must_use]
    fn wait_after_relations(&self, observed: u64, _dependencies: &[SemanticId]) -> u64 {
        self.wait_after(observed)
    }

    /// Registers or refreshes one executor waker for a waiter generation.
    ///
    /// The returned generation is sampled after registration. If it is greater
    /// than `observed`, the caller must treat the source as already ready and
    /// must not rely on a future wake. Implementations must make registration
    /// race-free with `notify_waiters`.
    #[must_use]
    fn register_waker_after(&self, waiter_id: u64, observed: u64, waker: &std::task::Waker) -> u64;

    /// Dependency-aware counterpart of [`Self::register_waker_after`].
    ///
    /// The returned generation is the latest generation relevant to the
    /// dependency set, not necessarily the runtime-global generation.
    #[must_use]
    fn register_waker_after_relations(
        &self,
        waiter_id: u64,
        observed: u64,
        _dependencies: &[SemanticId],
        waker: &std::task::Waker,
    ) -> u64 {
        self.register_waker_after(waiter_id, observed, waker)
    }

    /// Removes a previously registered executor waker.
    fn unregister_waker(&self, waiter_id: u64);

    /// Wakes publication waiters without asserting that database state changed.
    ///
    /// Providers may use the same primitive for real publication, cancellation,
    /// runtime shutdown, duplicate wakes and spurious wakes. Callers must always
    /// re-read authoritative Revision/history state after wake-up.
    fn notify_waiters(&self);

    fn notify_revision_published(&self) {
        self.notify_waiters();
    }

    /// Signals one exact relation-data publication. Implementations may use
    /// the relation frontier to avoid waking subscriptions whose maintained
    /// program cannot observe the transition.
    fn notify_relations_published(&self, _relations: &[SemanticId]) {
        self.notify_revision_published();
    }
}

/// Per-subscription cancellation + wait capability for Revision publication.
///
/// This handle owns only the wake backend, never the runtime or database state,
/// so a blocking waiter cannot keep `DurableRuntime` alive. Cancellation is a
/// liveness event only and cannot fabricate a Revision transition.
#[derive(Debug, Clone)]
pub struct RuntimeRevisionPublicationWaitHandle {
    inner: Arc<RuntimeRevisionPublicationWaitState>,
}

static NEXT_RUNTIME_PUBLICATION_WAITER_ID: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(1);

#[derive(Debug)]
struct RuntimeRevisionPublicationWaitState {
    waiter_id: u64,
    cancelled: std::sync::atomic::AtomicBool,
    notifier: Arc<dyn RuntimeRevisionPublicationNotifier>,
    dependencies: Box<[SemanticId]>,
}

impl Drop for RuntimeRevisionPublicationWaitState {
    fn drop(&mut self) {
        self.notifier.unregister_waker(self.waiter_id);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeRevisionPublicationWaitOutcome {
    Woken(u64),
    Cancelled,
}

impl RuntimeRevisionPublicationWaitHandle {
    pub(crate) fn new(
        notifier: Arc<dyn RuntimeRevisionPublicationNotifier>,
        dependencies: Box<[SemanticId]>,
    ) -> Self {
        Self {
            inner: Arc::new(RuntimeRevisionPublicationWaitState {
                waiter_id: NEXT_RUNTIME_PUBLICATION_WAITER_ID
                    .fetch_add(1, std::sync::atomic::Ordering::Relaxed),
                cancelled: std::sync::atomic::AtomicBool::new(false),
                notifier,
                dependencies,
            }),
        }
    }

    #[must_use]
    pub fn generation(&self) -> u64 {
        self.inner.notifier.generation_for(&self.inner.dependencies)
    }

    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.inner
            .cancelled
            .load(std::sync::atomic::Ordering::Acquire)
    }

    pub fn cancel(&self) {
        if !self
            .inner
            .cancelled
            .swap(true, std::sync::atomic::Ordering::AcqRel)
        {
            self.inner.notifier.notify_waiters();
        }
    }

    #[must_use]
    pub fn wait_after(&self, observed: u64) -> RuntimeRevisionPublicationWaitOutcome {
        if self.is_cancelled() {
            return RuntimeRevisionPublicationWaitOutcome::Cancelled;
        }
        let generation = self
            .inner
            .notifier
            .wait_after_relations(observed, &self.inner.dependencies);
        if self.is_cancelled() {
            RuntimeRevisionPublicationWaitOutcome::Cancelled
        } else {
            RuntimeRevisionPublicationWaitOutcome::Woken(generation)
        }
    }

    pub fn clear_waker(&self) {
        self.inner.notifier.unregister_waker(self.inner.waiter_id);
    }

    pub fn poll_after(
        &self,
        observed: u64,
        context: &mut std::task::Context<'_>,
    ) -> std::task::Poll<RuntimeRevisionPublicationWaitOutcome> {
        if self.is_cancelled() {
            return std::task::Poll::Ready(RuntimeRevisionPublicationWaitOutcome::Cancelled);
        }
        let generation = self.inner.notifier.register_waker_after_relations(
            self.inner.waiter_id,
            observed,
            &self.inner.dependencies,
            context.waker(),
        );
        if self.is_cancelled() {
            self.inner.notifier.unregister_waker(self.inner.waiter_id);
            std::task::Poll::Ready(RuntimeRevisionPublicationWaitOutcome::Cancelled)
        } else if generation > observed {
            self.inner.notifier.unregister_waker(self.inner.waiter_id);
            std::task::Poll::Ready(RuntimeRevisionPublicationWaitOutcome::Woken(generation))
        } else {
            std::task::Poll::Pending
        }
    }
}

#[derive(Debug)]
struct RegisteredPublicationWaker {
    waker: std::task::Waker,
    dependencies: Box<[SemanticId]>,
}

#[derive(Debug, Default)]
struct InProcessRevisionPublicationState {
    generation: u64,
    opaque_generation: u64,
    relation_generation: BTreeMap<SemanticId, u64>,
    wakers: BTreeMap<u64, RegisteredPublicationWaker>,
    waiters_by_relation: BTreeMap<SemanticId, BTreeSet<u64>>,
    wildcard_waiters: BTreeSet<u64>,
}

impl InProcessRevisionPublicationState {
    fn relevant_generation(&self, dependencies: &[SemanticId]) -> u64 {
        if dependencies.is_empty() {
            return self.generation;
        }
        dependencies
            .iter()
            .fold(self.opaque_generation, |generation, relation| {
                generation.max(self.relation_generation.get(relation).copied().unwrap_or(0))
            })
    }

    fn remove_waiter(&mut self, waiter_id: u64) -> Option<std::task::Waker> {
        let registered = self.wakers.remove(&waiter_id)?;
        if registered.dependencies.is_empty() {
            self.wildcard_waiters.remove(&waiter_id);
        } else {
            for relation in &registered.dependencies {
                let remove_relation =
                    self.waiters_by_relation
                        .get_mut(relation)
                        .is_some_and(|waiters| {
                            waiters.remove(&waiter_id);
                            waiters.is_empty()
                        });
                if remove_relation {
                    self.waiters_by_relation.remove(relation);
                }
            }
        }
        Some(registered.waker)
    }

    fn register_waiter(
        &mut self,
        waiter_id: u64,
        dependencies: &[SemanticId],
        waker: &std::task::Waker,
    ) {
        let unchanged = self.wakers.get(&waiter_id).is_some_and(|registered| {
            registered.dependencies.as_ref() == dependencies && registered.waker.will_wake(waker)
        });
        if unchanged {
            return;
        }
        self.remove_waiter(waiter_id);
        let dependencies: Box<[SemanticId]> = dependencies.into();
        if dependencies.is_empty() {
            self.wildcard_waiters.insert(waiter_id);
        } else {
            for relation in dependencies.iter().copied() {
                self.waiters_by_relation
                    .entry(relation)
                    .or_default()
                    .insert(waiter_id);
            }
        }
        self.wakers.insert(
            waiter_id,
            RegisteredPublicationWaker {
                waker: waker.clone(),
                dependencies,
            },
        );
    }
}

#[derive(Debug, Default)]
pub struct InProcessRevisionPublicationNotifier {
    state: Mutex<InProcessRevisionPublicationState>,
    changed: std::sync::Condvar,
}

impl RuntimeRevisionPublicationNotifier for InProcessRevisionPublicationNotifier {
    fn generation(&self) -> u64 {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .generation
    }

    fn generation_for(&self, dependencies: &[SemanticId]) -> u64 {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .relevant_generation(dependencies)
    }

    fn wait_after(&self, observed: u64) -> u64 {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        while state.generation <= observed {
            state = self
                .changed
                .wait(state)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
        }
        state.generation
    }

    fn wait_after_relations(&self, observed: u64, dependencies: &[SemanticId]) -> u64 {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        while state.relevant_generation(dependencies) <= observed {
            state = self
                .changed
                .wait(state)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
        }
        state.relevant_generation(dependencies)
    }

    fn register_waker_after(&self, waiter_id: u64, observed: u64, waker: &std::task::Waker) -> u64 {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if state.generation <= observed {
            state.register_waiter(waiter_id, &[], waker);
        }
        state.generation
    }

    fn register_waker_after_relations(
        &self,
        waiter_id: u64,
        observed: u64,
        dependencies: &[SemanticId],
        waker: &std::task::Waker,
    ) -> u64 {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let generation = state.relevant_generation(dependencies);
        if generation <= observed {
            state.register_waiter(waiter_id, dependencies, waker);
        }
        generation
    }

    fn unregister_waker(&self, waiter_id: u64) {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove_waiter(waiter_id);
    }

    fn notify_waiters(&self) {
        let wakers = {
            let mut state = self
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            state.generation = state.generation.saturating_add(1);
            state.opaque_generation = state.generation;
            self.changed.notify_all();
            state.waiters_by_relation.clear();
            state.wildcard_waiters.clear();
            std::mem::take(&mut state.wakers)
        };
        for registered in wakers.into_values() {
            registered.waker.wake();
        }
    }

    fn notify_relations_published(&self, relations: &[SemanticId]) {
        let wakers = {
            let mut state = self
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            state.generation = state.generation.saturating_add(1);
            let generation = state.generation;
            for relation in relations.iter().copied() {
                state.relation_generation.insert(relation, generation);
            }
            self.changed.notify_all();

            let mut ready = state.wildcard_waiters.clone();
            for relation in relations {
                if let Some(waiters) = state.waiters_by_relation.get(relation) {
                    ready.extend(waiters.iter().copied());
                }
            }
            ready
                .into_iter()
                .filter_map(|waiter_id| state.remove_waiter(waiter_id))
                .collect::<Vec<_>>()
        };
        for waker in wakers {
            waker.wake();
        }
    }
}

impl<R> Drop for DurableRuntime<R> {
    fn drop(&mut self) {
        let notifier = Arc::clone(&self.revision_publication);
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
            notifier.notify_waiters();
        }));
    }
}

/// Process-level owner that can discard a fail-stopped runtime, reopen the
/// authoritative durable generation, and resolve an uncertain client commit
/// before retrying it under the same transaction identity.
#[derive(Debug)]
pub struct DurableRuntimeSupervisor {
    directory: std::path::PathBuf,
    runtime: Mutex<Option<DurableRuntime>>,
    physical_recovery_policy: PhysicalRecoveryPolicy,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PhysicalTransitionReceipt196 {
    pub(crate) relation: SemanticId,
    pub(crate) removed: Vec<(kernel_types::StableRowHandle, PhysicalRowId)>,
    pub(crate) inserted: Vec<(kernel_types::StableRowHandle, PhysicalRowId)>,
    pub(crate) removed_rows: Vec<kernel_query::Row>,
    pub(crate) inserted_rows: Vec<kernel_query::Row>,
}

impl PhysicalTransitionReceipt196 {
    pub(crate) fn encode(&self) -> Result<Vec<u8>, PhysicalExecutionError> {
        let removed = u32::try_from(self.removed.len())
            .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
        let inserted = u32::try_from(self.inserted.len())
            .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
        let mut bytes = Vec::with_capacity(8 + 32 * (self.removed.len() + self.inserted.len()));
        bytes.extend_from_slice(&removed.to_le_bytes());
        for (handle, physical) in &self.removed {
            Self::encode_pair(&mut bytes, *handle, *physical)?;
        }
        bytes.extend_from_slice(&inserted.to_le_bytes());
        for (handle, physical) in &self.inserted {
            Self::encode_pair(&mut bytes, *handle, *physical)?;
        }
        if self.removed.len() != self.removed_rows.len()
            || self.inserted.len() != self.inserted_rows.len()
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        for rows in [&self.removed_rows, &self.inserted_rows] {
            let payload = kernel_durability::encode_checkpoint_rows(rows)
                .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
            let len = u32::try_from(payload.len())
                .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
            bytes.extend_from_slice(&len.to_le_bytes());
            bytes.extend_from_slice(&payload);
        }
        Ok(bytes)
    }

    fn encode_pair(
        bytes: &mut Vec<u8>,
        handle: kernel_types::StableRowHandle,
        physical: PhysicalRowId,
    ) -> Result<(), PhysicalExecutionError> {
        for value in [handle.slot, physical.slot] {
            u64::try_from(value).map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
        }
        bytes.extend_from_slice(&(handle.slot as u64).to_le_bytes());
        bytes.extend_from_slice(&handle.generation.to_le_bytes());
        bytes.extend_from_slice(&(physical.slot as u64).to_le_bytes());
        bytes.extend_from_slice(&physical.generation.to_le_bytes());
        Ok(())
    }

    pub(crate) fn decode(relation: SemanticId, bytes: &[u8]) -> Result<Self, &'static str> {
        fn word<'a>(input: &mut &'a [u8], len: usize) -> Result<&'a [u8], &'static str> {
            if input.len() < len {
                return Err("truncated physical transition receipt");
            }
            let (word, tail) = input.split_at(len);
            *input = tail;
            Ok(word)
        }
        fn u32_word(input: &mut &[u8]) -> Result<u32, &'static str> {
            Ok(u32::from_le_bytes(
                word(input, 4)?
                    .try_into()
                    .map_err(|_| "invalid receipt count")?,
            ))
        }
        fn u64_word(input: &mut &[u8]) -> Result<u64, &'static str> {
            Ok(u64::from_le_bytes(
                word(input, 8)?
                    .try_into()
                    .map_err(|_| "invalid receipt word")?,
            ))
        }
        fn pairs(
            input: &mut &[u8],
        ) -> Result<Vec<(kernel_types::StableRowHandle, PhysicalRowId)>, &'static str> {
            let count = usize::try_from(u32_word(input)?).map_err(|_| "receipt count overflow")?;
            if count > input.len() / 32 {
                return Err("receipt count exceeds payload");
            }
            let mut result = Vec::with_capacity(count);
            for _ in 0..count {
                let handle_slot =
                    usize::try_from(u64_word(input)?).map_err(|_| "semantic slot overflow")?;
                let handle_generation = u64_word(input)?;
                let physical_slot =
                    usize::try_from(u64_word(input)?).map_err(|_| "physical slot overflow")?;
                let physical_generation = u64_word(input)?;
                result.push((
                    kernel_types::StableRowHandle {
                        slot: handle_slot,
                        generation: handle_generation,
                    },
                    PhysicalRowId {
                        slot: physical_slot,
                        generation: physical_generation,
                    },
                ));
            }
            Ok(result)
        }
        let mut input = bytes;
        let removed = pairs(&mut input)?;
        let inserted = pairs(&mut input)?;
        fn rows(input: &mut &[u8]) -> Result<Vec<kernel_query::Row>, &'static str> {
            let len =
                usize::try_from(u32_word(input)?).map_err(|_| "row payload length overflow")?;
            kernel_durability::decode_checkpoint_rows(word(input, len)?)
                .map_err(|_| "invalid physical receipt row payload")
        }
        let removed_rows = rows(&mut input)?;
        let inserted_rows = rows(&mut input)?;
        if !input.is_empty()
            || removed.len() != removed_rows.len()
            || inserted.len() != inserted_rows.len()
        {
            return Err("inconsistent physical transition receipt payload");
        }
        Ok(Self {
            relation,
            removed,
            inserted,
            removed_rows,
            inserted_rows,
        })
    }
}

/// Fully prepared but not yet freshness-sealed revision transition.
#[derive(Debug, PartialEq, Eq)]
pub struct PreparedRuntimeRevisionTransition {
    descriptor: RevisionCommitDescriptor,
    source_identity: RuntimeRootIdentity,
    source_context: kernel_schema::SemanticContext,
    source_nonrelation: kernel_model::ModelNonRelationState,
    source_historical: RuntimeHistoricalDerivedIndex,
    candidate: Box<RuntimeRevisionBundle>,
    output_deltas: MaterializationOutputDeltaMap,
    physical_receipts196: Vec<PhysicalTransitionReceipt196>,
    p09_admission338: Option<crate::direct_relation_root::RootIssuedP16Admission338>,
}

/// One prepared single-relation resolution candidate whose concrete endpoint
/// is bound to a complete residual cube and to exact candidate Γ-VMF closure.
///
/// This wrapper does not create a second state authority: the candidate still
/// lives exclusively inside `PreparedRuntimeRevisionTransition`. The cube and
/// VMF certificate only justify publishing that exact candidate.
#[derive(Debug, PartialEq, Eq)]
pub struct PreparedCoherentResolutionTransition<I = Value> {
    prepared: PreparedRuntimeRevisionTransition,
    relation: SemanticId,
    cube: RewriteResidualCubeCertificate<RelationValue, I>,
    invariant_closure: RuntimeInvariantClosureCertificate,
}

/// Exclusive pre-publication capability.
///
/// The write guard is held from successful freshness validation until
/// `publish` or guard drop. A later WAL layer can append/fsync its COMMIT marker
/// while this guard exists without allowing the live root to advance first.
pub struct SealedRuntimeRevisionTransition<'a> {
    live: RwLockWriteGuard<'a, RuntimeRevisionCellState>,
    candidate: RuntimeRevisionBundle,
    descriptor: RevisionCommitDescriptor,
    output_deltas: MaterializationOutputDeltaMap,
}

#[derive(Debug, PartialEq, Eq)]
struct PreparedMaterializationConfiguration {
    source_identity: RuntimeRootIdentity,
    candidate: Box<RuntimeRevisionBundle>,
}

struct SealedMaterializationConfiguration<'a> {
    live: RwLockWriteGuard<'a, RuntimeRevisionCellState>,
    candidate: RuntimeRevisionBundle,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DurableMaterializationConfigOutcome {
    Applied(DurableGenerationReceipt),
    AlreadyApplied,
}

// One immutable registry belongs to each durable owner regardless of whether
// its semantic authority retains rows. No full Revision read is needed.
impl<R> DurableRuntime<R> {
    #[must_use]
    pub const fn semantic_registry(&self) -> &kernel_semantics::SemanticRegistry {
        &self.registry
    }
}

#[cfg(test)]
mod cont873_causal_epoch_lift_tests {
    use super::*;
    use kernel_model::Value;
    use kernel_types::{SemanticId, StableRowHandle};

    fn handle(slot: usize, generation: u64) -> StableRowHandle {
        StableRowHandle { slot, generation }
    }

    fn witness(
        source: SemanticId,
        target: SemanticId,
        old: Vec<(StableRowHandle, kernel_query::Row)>,
    ) -> kernel_durability::DurableRowLocalPreimage718 {
        kernel_durability::DurableRowLocalPreimage718 {
            source_revision: RevisionId::new(873_000),
            target_revision: RevisionId::new(873_001),
            source_relation: source,
            target_relation: target,
            source_next_occurrence_slot719: Some(20),
            old_occurrences: kernel_durability::RowLocalPreimages1095::from_ordered(old).unwrap(),
        }
    }

    fn event(sequence: u64, relation: SemanticId, row: StableRowHandle)
        -> CausalCheckpointEvent415
    {
        CausalCheckpointEvent415 {
            sequence, mass: 1, relation, source_revision: RevisionId::new(873_000),
            handle: row, historical_row: None,
        }
    }

    fn original() -> (
        Vec<CausalCheckpointEvent415>,
        Vec<kernel_durability::DurableRowLocalPreimage718>,
        BTreeMap<SemanticId, Vec<(StableRowHandle, kernel_query::Row)>>,
    ) {
        let a = SemanticId::new(873_010);
        let b = SemanticId::new(873_011);
        let events = vec![
            event(3, a, handle(9, 2)),
            event(8, b, handle(7, 4)),
            event(15, a, handle(2, 9)),
            event(17, b, handle(1, 1)),
        ];
        let source = vec![
            witness(a, a, vec![
                (handle(2, 9), vec![Value::I64(5)]),
                (handle(9, 2), vec![Value::I64(5)]),
            ]),
            witness(b, b, vec![
                (handle(1, 1), vec![Value::I64(3)]),
                (handle(7, 4), vec![Value::I64(4)]),
            ]),
        ];
        let target = BTreeMap::from([
            (a, vec![
                (handle(2, 9), vec![Value::I64(15)]),
                (handle(9, 2), vec![Value::I64(15)]),
            ]),
            (b, vec![
                (handle(1, 1), vec![Value::I64(13)]),
                (handle(7, 4), vec![Value::I64(14)]),
            ]),
        ]);
        (events, source, target)
    }

    fn lift(
        events: &[CausalCheckpointEvent415],
        witnesses: &[kernel_durability::DurableRowLocalPreimage718],
        target: &BTreeMap<SemanticId, Vec<(StableRowHandle, kernel_query::Row)>>,
    ) -> Result<Vec<CausalCheckpointEvent415>, kernel_query::RelQueryError> {
        lift_bag_source_events873(
            events, RevisionId::new(873_000), RevisionId::new(873_001),
            witnesses, &BTreeMap::from([
                (SemanticId::new(873_010), vec![handle(2,9),handle(9,2)]),
                (SemanticId::new(873_011), vec![handle(1,1),handle(7,4)]),
            ]), target,
            |_, row| match row.as_slice() {
                [Value::I64(value)] => Ok(vec![Value::I64(value + 10)]),
                _ => Err(kernel_query::RelQueryError::InconsistentIncrementalDelta),
            },
        )
    }

    #[test]
    fn cont873_interleaved_bag_duplicates_preserve_original_event_order_and_physical_rank() {
        let (events, witnesses, target) = original();
        let lifted = lift(&events, &witnesses, &target).unwrap();
        assert_eq!(lifted.iter().map(|entry| entry.sequence).collect::<Vec<_>>(),
            vec![3, 8, 15, 17]);
        assert_eq!(lifted.iter().map(|entry| entry.handle).collect::<Vec<_>>(),
            vec![handle(9, 2), handle(7, 4), handle(2, 9), handle(1, 1)]);
        assert_eq!(lifted.iter().map(|entry| entry.relation).collect::<Vec<_>>(),
            vec![SemanticId::new(873_010), SemanticId::new(873_011),
                SemanticId::new(873_010), SemanticId::new(873_011)]);
        assert!(lifted.iter().all(|entry|
            entry.source_revision == RevisionId::new(873_001)
                && entry.historical_row.is_none()));
        assert_ne!(lifted[0].handle, lifted[2].handle,
            "identical Bag values remain distinct source-born occurrences");
    }

    #[test]
    fn cont1125_rowlocal_transport_uses_independent_nonmonotone_b1_order() {
        let (events,witnesses,mut target)=original();
        let a=SemanticId::new(873_010); let b=SemanticId::new(873_011);
        target.get_mut(&a).unwrap().swap(0,1);
        let source_order=BTreeMap::from([(a,vec![handle(9,2),handle(2,9)]),(b,vec![handle(1,1),handle(7,4)])]);
        let lifted=lift_bag_source_events873(&events,RevisionId::new(873_000),RevisionId::new(873_001),&witnesses,&source_order,&target,|_,row|match row.as_slice(){[Value::I64(n)]=>Ok(vec![Value::I64(n+10)]),_=>Err(kernel_query::RelQueryError::InconsistentIncrementalDelta)}).unwrap();
        assert_eq!(lifted.iter().map(|e|e.sequence).collect::<Vec<_>>(),vec![3,8,15,17]);
        assert!(lift(&events,&witnesses,&target).is_err());
    }

    #[test]
    fn cont873_fails_closed_on_incomplete_bijection_tampered_rows_and_reordered_history() {
        let (events, witnesses, target) = original();
        let mut incomplete = events.clone();
        incomplete.remove(2);
        assert!(lift(&incomplete, &witnesses, &target).is_err());
        let mut repeated = events.clone();
        repeated[2].handle = repeated[0].handle;
        assert!(lift(&repeated, &witnesses, &target).is_err());
        let mut reversed = events.clone();
        reversed.swap(0, 1);
        assert!(lift(&reversed, &witnesses, &target).is_err());
        let mut obsolete = events.clone();
        obsolete[0].source_revision = RevisionId::new(872_999);
        assert!(lift(&obsolete, &witnesses, &target).is_err());
        let mut historical = events.clone();
        historical[0].historical_row = Some(vec![Value::I64(5)]);
        assert!(lift(&historical, &witnesses, &target).is_err());
        let mut forged = target.clone();
        forged.get_mut(&SemanticId::new(873_010)).unwrap()[1].1 = vec![Value::I64(16)];
        assert!(lift(&events, &witnesses, &forged).is_err());
        let mut wrong_handle = target.clone();
        wrong_handle.get_mut(&SemanticId::new(873_010)).unwrap()[1].0 = handle(8, 0);
        assert!(lift(&events, &witnesses, &wrong_handle).is_err());
        let mut reordered_target = target.clone();
        reordered_target.get_mut(&SemanticId::new(873_010)).unwrap().swap(0, 1);
        assert!(lift(&events, &witnesses, &reordered_target).is_err());
        let mut wrong_frontier = witnesses.clone();
        wrong_frontier[0].source_next_occurrence_slot719 = Some(9);
        assert!(lift(&events, &wrong_frontier, &target).is_err());
        let mut wrong_generation = witnesses.clone();
        let removed = wrong_generation[0].old_occurrences.iter().nth(1).unwrap().0;
        wrong_generation[0].old_occurrences.set_slot(removed.slot, None).unwrap();
        assert!(lift(&events, &wrong_generation, &target).is_err());
    }
}


#[cfg(test)]
mod cont875_wal_history_algebra_tests {
    use super::*;
    use kernel_model::Value;
    use kernel_types::{SemanticId, StableRowHandle};

    fn h(slot: usize, generation: u64) -> StableRowHandle {
        StableRowHandle { slot, generation }
    }
    fn row(value: i64) -> kernel_query::Row { vec![Value::I64(value)] }
    fn rev(n: u64) -> RevisionId { RevisionId::new(n) }
    fn event(
        sequence: u64, revision: u64, relation: u128, handle: StableRowHandle,
        before: Option<i64>, after: Option<i64>,
    ) -> SourceBagMutation875 {
        SourceBagMutation875 {
            sequence, revision: rev(revision), relation: SemanticId::new(relation), handle,
            before: before.map(row), after: after.map(row),
        }
    }
    type Genesis = BTreeMap<SemanticId, Vec<(StableRowHandle, kernel_query::Row)>>;
    type Target = Genesis;
    fn fixture() -> (
        Genesis, Vec<SourceBagMutation875>,
        Vec<kernel_durability::DurableRowLocalPreimage718>, Target,
    ) {
        let a = SemanticId::new(875_010);
        let b = SemanticId::new(875_011);
        let genesis = BTreeMap::from([
            (a, vec![(h(0, 0), row(5)), (h(2, 0), row(5))]),
            (b, vec![(h(5, 0), row(2))]),
        ]);
        let mutations = vec![
            event(3, 874_991, 875_010, h(0, 0), Some(5), Some(6)),
            event(5, 874_992, 875_010, h(2, 0), Some(5), None),
            event(7, 874_993, 875_010, h(2, 1), None, Some(5)),
            event(9, 874_994, 875_011, h(5, 0), Some(2), Some(3)),
            event(11, 874_995, 875_011, h(9, 0), None, Some(7)),
            event(14, 874_996, 875_011, h(9, 0), Some(7), None),
        ];
        let witnesses = vec![
            kernel_durability::DurableRowLocalPreimage718 {
                source_revision: rev(875_000), target_revision: rev(875_001),
                source_relation: a, target_relation: a,
                source_next_occurrence_slot719: Some(10),
                old_occurrences: kernel_durability::RowLocalPreimages1095::from_ordered([(h(0, 0), row(6)), (h(2, 1), row(5))]).unwrap(),
            },
            kernel_durability::DurableRowLocalPreimage718 {
                source_revision: rev(875_000), target_revision: rev(875_001),
                source_relation: b, target_relation: b,
                source_next_occurrence_slot719: Some(10),
                old_occurrences: kernel_durability::RowLocalPreimages1095::from_ordered([(h(5, 0), row(3))]).unwrap(),
            },
        ];
        let target = BTreeMap::from([
            (a, vec![(h(0, 0), row(16)), (h(2, 1), row(15))]),
            (b, vec![(h(5, 0), row(13))]),
        ]);
        (genesis, mutations, witnesses, target)
    }
    fn lift(
        genesis: &Genesis, events: &[SourceBagMutation875],
        witnesses: &[kernel_durability::DurableRowLocalPreimage718], target: &Target,
    ) -> Result<Vec<TransportedBagMutation875>, kernel_query::RelQueryError> {
        transport_bag_wal_history875(
            genesis, events, rev(875_000), rev(875_001), witnesses,
            &BTreeMap::from([(SemanticId::new(875_010),vec![h(0,0),h(2,1)]),(SemanticId::new(875_011),vec![h(5,0)])]), target,
            |_, row| match row.as_slice() {
                [Value::I64(n)] => Ok(vec![Value::I64(n + 10)]),
                _ => Err(kernel_query::RelQueryError::InconsistentIncrementalDelta),
            },
        )
    }

    #[test]
    fn cont875_historical_delete_update_aba_and_duplicate_bag_occurrences() {
        let (genesis, events, witnesses, target) = fixture();
        let emitted = lift(&genesis, &events, &witnesses, &target).unwrap();
        assert_eq!(emitted.len(), 6);
        assert_eq!(emitted.iter().map(|e| e.original.sequence).collect::<Vec<_>>(),
            vec![3, 5, 7, 9, 11, 14]);
        assert_eq!(emitted[0].target_handle, Some(h(0, 0)));
        assert_eq!(emitted[1].target_handle, None);
        assert_eq!(emitted[2].target_handle, Some(h(2, 1)));
        assert_eq!(emitted[4].target_handle, None);
        assert_eq!(emitted[5].target_handle, None);
        assert_eq!(emitted[1].before, Some(row(15)));
        assert_eq!(emitted[2].after, Some(row(15)));
        assert_eq!(emitted[4].after, Some(row(17)));
        assert_eq!(emitted[5].before, Some(row(17)));
        assert_ne!(emitted[1].original.handle, emitted[2].original.handle);
    }

    #[test]
    fn cont875_fail_closed_missing_wal_aba_wrong_preimage_and_target_b1() {
        let (genesis, events, witnesses, target) = fixture();
        let mut omitted = events.clone(); omitted.remove(0);
        assert!(lift(&genesis, &omitted, &witnesses, &target).is_err());
        let mut wrong_before = events.clone(); wrong_before[0].before = Some(row(10));
        assert!(lift(&genesis, &wrong_before, &witnesses, &target).is_err());
        let mut reorder = events.clone(); reorder.swap(1, 2);
        assert!(lift(&genesis, &reorder, &witnesses, &target).is_err());
        let mut aba = events.clone(); aba[2].handle = h(2, 0);
        assert!(lift(&genesis, &aba, &witnesses, &target).is_err());
        let mut reused_generation = events.clone(); reused_generation[2].handle = h(2, 0);
        assert!(lift(&genesis, &reused_generation, &witnesses, &target).is_err());
        let mut stale_revision = events.clone(); stale_revision[2].revision = rev(874_990);
        assert!(lift(&genesis, &stale_revision, &witnesses, &target).is_err());
        let mut wrong_target = target.clone();
        wrong_target.get_mut(&SemanticId::new(875_010)).unwrap()[1].1 = row(99);
        assert!(lift(&genesis, &events, &witnesses, &wrong_target).is_err());
        let mut wrong_b1 = witnesses.clone();
        wrong_b1[0].old_occurrences.set_slot(2, Some((h(2, 0), row(5)))).unwrap();
        assert!(lift(&genesis, &events, &wrong_b1, &target).is_err());
        let mut bogus_delete = events.clone(); bogus_delete[5].after = Some(row(8));
        assert!(lift(&genesis, &bogus_delete, &witnesses, &target).is_err());
    }
}

#[cfg(test)]
mod cont876_original_carrier_event_projection_tests {
    use super::*;
    use kernel_model::{Carrier, CarrierSemanticCoordinate, Value};
    use kernel_semantics::{CarrierCommitEffect, CarrierMutation, SourceOccurrenceHandle};
    use kernel_types::{SemanticId, StableRowHandle};

    fn h(slot: usize, generation: u64) -> StableRowHandle {
        StableRowHandle { slot, generation }
    }
    fn row(n: i64) -> kernel_query::Row { vec![Value::I64(n)] }
    fn carrier(
        relation: SemanticId, value: i64, revision: u64, handle: StableRowHandle,
    ) -> Arc<Carrier> {
        Arc::new(Carrier::new_relation_occurrence(
            relation, row(value), RevisionId::new(revision), handle,
            Arc::<[CarrierSemanticCoordinate]>::from([]),
        ))
    }
    #[test]
    fn cont876_original_carrier_events_replay_multiple_bag_occurrences_and_aba() {
        let rel = SemanticId::new(876_010);
        let source = RevisionId::new(876_000);
        let target = RevisionId::new(876_001);
        let effect = CarrierCommitEffect::new(source, target, vec![
            CarrierMutation::Update {
                source: SourceOccurrenceHandle::new(source, kernel_model::CarrierOwner::Relation(rel), h(0, 0)),
                old: carrier(rel, 5, 876_000, h(0, 0)),
                new: carrier(rel, 6, 876_001, h(0, 0)),
            },
            CarrierMutation::Delete {
                source: SourceOccurrenceHandle::new(source, kernel_model::CarrierOwner::Relation(rel), h(2, 0)),
                old: carrier(rel, 5, 876_000, h(2, 0)),
            },
            CarrierMutation::Create { new: carrier(rel, 5, 876_001, h(2, 1)) },
        ]);
        let mut seq = 0;
        let mut events = Vec::new();
        append_original_carrier_events876(&effect, &BTreeSet::from([rel]), &mut seq, &mut events).unwrap();
        assert_eq!(seq, 3);
        assert_eq!(events.iter().map(|m| m.sequence).collect::<Vec<_>>(), vec![0, 1, 2]);
        assert_eq!(events.iter().map(|m| m.revision).collect::<Vec<_>>(), vec![target; 3]);
        let witness = kernel_durability::DurableRowLocalPreimage718 {
            source_revision: target, target_revision: RevisionId::new(876_002),
            source_relation: rel, target_relation: rel,
            source_next_occurrence_slot719: Some(3),
            old_occurrences: kernel_durability::RowLocalPreimages1095::from_ordered([(h(0, 0), row(6)), (h(2, 1), row(5))]).unwrap(),
        };
        let transformed = transport_bag_wal_history875(
            &BTreeMap::from([(rel, vec![(h(0, 0), row(5)), (h(2, 0), row(5))])]),
            &events, target, RevisionId::new(876_002), &[witness],
            &BTreeMap::from([(rel,vec![h(0,0),h(2,1)])]),
            &BTreeMap::from([(rel, vec![(h(0, 0), row(16)), (h(2, 1), row(15))])]),
            |_, row| match row.as_slice() {
                [Value::I64(n)] => Ok(vec![Value::I64(n + 10)]),
                _ => Err(kernel_query::RelQueryError::InconsistentIncrementalDelta),
            },
        ).unwrap();
        assert_eq!(transformed.len(), 3);
        assert_eq!(transformed[1].target_handle, None);
        assert_eq!(transformed[2].target_handle, Some(h(2, 1)));
        assert_ne!(transformed[1].original.handle, transformed[2].original.handle);
    }

    #[test]
    fn cont876_carrier_projection_rejects_forged_birth_and_source_lineage() {
        let rel = SemanticId::new(876_011);
        let source = RevisionId::new(876_100);
        let target = RevisionId::new(876_101);
        let tracked = BTreeSet::from([rel]);
        let invalid_source = CarrierCommitEffect::new(source, target, vec![
            CarrierMutation::Delete {
                source: SourceOccurrenceHandle::new(
                    RevisionId::new(876_099), kernel_model::CarrierOwner::Relation(rel), h(0, 0)),
                old: carrier(rel, 5, 876_099, h(0, 0)),
            },
        ]);
        assert!(append_original_carrier_events876(
            &invalid_source, &tracked, &mut 0, &mut Vec::new(),
        ).is_err());
        let invalid_birth = CarrierCommitEffect::new(source, target, vec![
            CarrierMutation::Create { new: carrier(rel, 7, 876_100, h(1, 0)) },
        ]);
        assert!(append_original_carrier_events876(
            &invalid_birth, &tracked, &mut 0, &mut Vec::new(),
        ).is_err());
        let valid = CarrierCommitEffect::new(source, target, vec![
            CarrierMutation::Create { new: carrier(rel, 7, 876_101, h(1, 0)) },
        ]);
        let mut seq = u64::MAX;
        assert!(append_original_carrier_events876(
            &valid, &tracked, &mut seq, &mut Vec::new(),
        ).is_err());
    }
}
