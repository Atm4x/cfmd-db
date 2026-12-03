use sha2::{Digest, Sha256};

/// Source-issued commitment for the admitted two-scan bag equijoin COUNT bridge.
/// This is not a generic Plan/Forest equivalence certificate. Issuance requires
/// the original source-built dual-state witness, and use requires the same
/// WAL-recorded source masses, semantic binding, query, revision and epoch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourcePlanFactorCountProof700 {
    commitment: [u8; 32],
    native_source1157: Option<[u8; 32]>,
}

fn source_plan_factor_count_digest700(
    query: &kernel_query::RelExpr,
    revision: RevisionId,
    epoch: u64,
    images: &[(SemanticId, kernel_query::SourceGammaSupportImage662)],
) -> Result<[u8; 32], DurabilityError> {
    use kernel_query::SourceGammaSupportKind662;
    let invalid = || DurabilityError::Protocol {
        offset: 0,
        reason: "Plan/Factor source COUNT bridge lacks canonical source-issued authority",
    };
    let kernel_query::RelExpr::Group {
        input,
        aggregate: kernel_query::AggregateSpec::Count { .. },
        ..
    } = query else { return Err(invalid()); };
    let kernel_query::RelExpr::JoinEq { left, right, .. } = input.as_ref()
    else { return Err(invalid()); };
    if !matches!(left.as_ref(), kernel_query::RelExpr::Scan(_))
        || !matches!(right.as_ref(), kernel_query::RelExpr::Scan(_))
        || epoch != 1
        || images.len() != query.scan_relations().len()
        || images.is_empty()
    {
        return Err(invalid());
    }
    let query_bytes = kernel_durability::canonical_rel_expr_identity(query)
        .map_err(|_| invalid())?;
    let mut digest = Sha256::new();
    digest.update(b"CFMD-PFC1-source-mass-and-typed-query");
    digest.update(revision.raw().to_le_bytes());
    digest.update(epoch.to_le_bytes());
    digest.update((query_bytes.len() as u64).to_le_bytes());
    digest.update(query_bytes);
    digest.update((images.len() as u64).to_le_bytes());
    let mut previous = None;
    let mut binding = None;
    for (relation, image) in images {
        if previous.is_some_and(|last| *relation <= last)
            || *relation != image.relation
            || image.revision > revision
        {
            return Err(invalid());
        }
        previous = Some(*relation);
        let semantic = (image.schema_revision, image.environment_revision);
        if binding.is_some_and(|old| old != semantic) {
            return Err(invalid());
        }
        binding = Some(semantic);
        digest.update(relation.raw().to_le_bytes());
        digest.update(image.schema_revision.raw().to_le_bytes());
        digest.update(image.environment_revision.raw().to_le_bytes());
        let masses = match &image.support {
            SourceGammaSupportKind662::Current { classes, .. } => classes
                .iter().map(|(key, handles)| (key, handles.len() as u64)).collect::<Vec<_>>(),
            SourceGammaSupportKind662::Historical { classes } => classes
                .iter().map(|(key, mass)| (key, *mass)).collect::<Vec<_>>(),
        };
        digest.update((masses.len() as u64).to_le_bytes());
        for (key, mass) in masses {
            if mass == 0 { return Err(invalid()); }
            digest.update((key.len() as u64).to_le_bytes());
            digest.update(key);
            digest.update(mass.to_le_bytes());
        }
    }
    Ok(digest.finalize().into())
}

impl RuntimeRelationalCausalObservation {
    /// Adds a typed bridge only from the original pinned B1 source and a
    /// separately issued exact Plan+Factor operator witness. No recovered
    /// output or cold factor state is eligible to mint this commitment.
    pub fn with_source_plan_factor_count_proof700<R: kernel_revision::RevisionSemanticAuthority>(
        mut self,
        witness: &kernel_query::SourcePlanFactorCountWitness699,
        pinned: &RuntimeRevisionSnapshot<R>,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, DurabilityError> {
        let invalid = || DurabilityError::Protocol {
            offset: 0,
            reason: "Plan/Factor proof issuance requires the original pinned Plan source",
        };
        if !self.intent_prefix.is_empty()
            || self.observed_revision != pinned.source_revision_id460()
            || self.capsule.revision() != self.observed_revision
            || !witness.certifies_issued_plan_source700(&self.capsule, pinned, registry)
        {
            return Err(invalid());
        }
        let mut images = Vec::new();
        for relation in self.capsule.source_relations() {
            let base = pinned.source_relation_b1_witness475(relation).ok_or_else(invalid)?;
            let image = kernel_query::SourceGammaSupportImage662::issue(
                &RelationSupportWitness::Current(base.clone()),
            ).map_err(|_| invalid())?;
            images.push((relation, image));
        }
        self.plan_factor_count_proof700 = Some(SourcePlanFactorCountProof700 {
            commitment: source_plan_factor_count_digest700(
                self.capsule.query(), self.observed_revision,
                self.capsule.source_transition_epoch692(), &images,
            )?,
            native_source1157: None,
        });
        Ok(self)
    }
}

/// Live native COUNT authority binds the exact B1 support roster, occurrence
/// frontier and physical page root, in addition to the historical mass receipt.
/// Historical support deliberately retains masses, so this additional seal is
/// not silently substituted for the WAL commitment during cold replay.
fn native_count_source_seal1157<R: kernel_revision::RevisionSemanticAuthority>(
    source: &RuntimeRevisionBundle<R>, query: &RelExpr,
    images: &[(SemanticId, kernel_query::SourceGammaSupportImage662)],
) -> Result<[u8; 32], DurabilityError> {
    let invalid = || DurabilityError::Protocol { offset: 0, reason: "native COUNT requires exact current Physical/B1 source" };
    if images.len() != query.scan_relations().len() { return Err(invalid()); }
    let mut digest = Sha256::new();
    digest.update(b"CFMD-native-count-live-b1-1157");
    digest.update(source.revision.id().raw().to_le_bytes());
    for (relation, image) in images {
        if *relation != image.relation || !matches!(&image.support, kernel_query::SourceGammaSupportKind662::Current { .. }) {
            return Err(invalid());
        }
        let physical = source.physical.relation(*relation).ok_or_else(invalid)?;
        let bytes = image.encode().map_err(|_| invalid())?;
        digest.update(relation.raw().to_le_bytes());
        digest.update((bytes.len() as u64).to_le_bytes());
        digest.update(bytes);
        digest.update(physical.physical_page_root_digest121());
    }
    Ok(digest.finalize().into())
}

impl RuntimeRelationalCausalObservation {
    /// Issues one source-native factor owner directly from a pinned B1 reader.
    /// No dense Plan or materialized join is required. The existing PFC1
    /// durable mass/query receipt is emitted only after independent arithmetic
    /// and exact factor topology have been checked.
    pub fn issue_source_native_count1157<R: kernel_revision::RevisionSemanticAuthority>(
        observation_id: u32, query: &RelExpr, pinned: &RuntimeRevisionSnapshot<R>,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, DurabilityError> {
        let invalid = || DurabilityError::Protocol { offset: 0, reason: "native COUNT issuance lacks source factor authority" };
        let revision = pinned.source_revision_id460();
        let reader = pinned.root().admitted_relation_reader409(query.scan_relations()).map_err(|_| invalid())?;
        let forest = kernel_query::RelObservationForest::build_source_native_count1157(
            query, &reader, pinned.root().revision.schema_binding(), registry, revision,
        ).map_err(|_| invalid())?;
        let capsule = RelCausalCapsule::capture_forest_root(Arc::new(forest), 0).map_err(|_| invalid())?;
        let mut images = Vec::new();
        for relation in query.scan_relations() {
            let base = pinned.source_relation_b1_witness475(relation).ok_or_else(invalid)?;
            images.push((relation, kernel_query::SourceGammaSupportImage662::issue(
                &RelationSupportWitness::Current(base.clone()),
            ).map_err(|_| invalid())?));
        }
        let native_source1157 = native_count_source_seal1157(pinned.root(), query, &images)?;
        let commitment = source_plan_factor_count_digest700(query, revision, 1, &images)?;
        Ok(Self { observation_id, observed_revision: revision,
            intent_prefix: kernel_durability::DurableIntentPrefix::empty(), capsule,
            plan_factor_count_proof700: Some(SourcePlanFactorCountProof700 { commitment, native_source1157: Some(native_source1157) }),
            multi_root_count_proof703: None, mixed_count_sum_proof707: None, forest_cohort_receipt732: None,
        })
    }

    fn is_native_count_origin1157(&self, schema: &kernel_schema::Schema) -> bool {
        self.plan_factor_count_proof700.is_some_and(|proof| proof.native_source1157.is_some())
            && self.intent_prefix.is_empty() && self.capsule.revision() == self.observed_revision
            && self.capsule.source_transition_epoch692() == 1 && !self.capsule.is_plan_origin700()
            && self.capsule.query().is_native_count_shape1157(schema)
            && self.multi_root_count_proof703.is_none() && self.mixed_count_sum_proof707.is_none()
            && self.forest_cohort_receipt732.is_none()
    }
}

/// PFC3 receipt is never authority by itself; all original/retained
/// relation and operator transitions must be independently verified.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourceMixedCountSumProof707 {
    pub(crate) receipt: kernel_durability::DurableMixedCountSumReceipt707,
    native_source1159: Option<[u8;32]>,
}

/// PFC2 binds two ordered typed roots to one source-issued chronological
/// transition transcript. The receipt is not itself a reconstruction of the
/// retained operator graph; replay must independently validate that graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourceMultiRootCountProof703 {
    pub(crate) receipt: kernel_durability::DurableMultiRootCountReceipt703,
    native_source1158: Option<[u8;32]>,
}

fn source_multi_root_digest703(
    queries: &[kernel_query::RelExpr],
    revision: RevisionId,
    epoch: u64,
    initial_revision: RevisionId,
    chain: &[u8; 32],
    images: &[(SemanticId, kernel_query::SourceGammaSupportImage662)],
) -> Result<[u8; 32], DurabilityError> {
    use kernel_query::SourceGammaSupportKind662;
    let invalid = || DurabilityError::Protocol {
        offset: 0, reason: "PFC2 lacks a complete typed multi-root source transcript",
    };
    if !kernel_query::SourceMultiRootFactorCountWitness702::admits_count_roots703(queries)
        || initial_revision > revision || epoch == 0
        || images.len() != 2
        || queries[0].scan_relations() != queries[1].scan_relations()
        || queries[0].scan_relations().len() != 2
    { return Err(invalid()); }
    let mut digest = Sha256::new();
    digest.update(b"CFMD-PFC2-source-multi-root-bag-and-typed-chain-v1");
    digest.update(revision.raw().to_le_bytes());
    digest.update(initial_revision.raw().to_le_bytes());
    digest.update(epoch.to_le_bytes());
    digest.update(chain);
    digest.update((queries.len() as u64).to_le_bytes());
    for (root, query) in queries.iter().enumerate() {
        let bytes = kernel_durability::canonical_rel_expr_identity(query)
            .map_err(|_| invalid())?;
        digest.update((root as u64).to_le_bytes());
        digest.update((bytes.len() as u64).to_le_bytes());
        digest.update(&bytes);
    }
    let mut previous = None;
    let mut semantic = None;
    for (relation, image) in images {
        if previous.is_some_and(|old| *relation <= old)
            || image.relation != *relation || image.revision > revision
        { return Err(invalid()); }
        previous = Some(*relation);
        let current = (image.schema_revision, image.environment_revision);
        if semantic.is_some_and(|old| old != current) { return Err(invalid()); }
        semantic = Some(current);
        digest.update(relation.raw().to_le_bytes());
        digest.update(image.schema_revision.raw().to_le_bytes());
        digest.update(image.environment_revision.raw().to_le_bytes());
        let masses = match &image.support {
            SourceGammaSupportKind662::Current { classes, .. } => classes.iter()
                .map(|(key, handles)| (key, handles.len() as u64)).collect::<Vec<_>>(),
            SourceGammaSupportKind662::Historical { classes } => classes.iter()
                .map(|(key, mass)| (key, *mass)).collect::<Vec<_>>(),
        };
        digest.update((masses.len() as u64).to_le_bytes());
        for (key, mass) in masses {
            if mass == 0 { return Err(invalid()); }
            digest.update((key.len() as u64).to_le_bytes());
            digest.update(key);
            digest.update(mass.to_le_bytes());
        }
    }
    Ok(digest.finalize().into())
}

fn verify_multi_root_source_receipts703(
    observations: &[kernel_durability::DurableRelationalCausalObservation],
    mut images_at: impl FnMut(RevisionId, &[SemanticId])
        -> Result<Vec<(SemanticId, kernel_query::SourceGammaSupportImage662)>, DurabilityError>,
) -> Result<(), DurabilityError> {
    let invalid = || DurabilityError::Protocol {
        offset: 0, reason: "PFC2 source receipts disagree with ordered owner/roots or B1",
    };
    let mut groups = std::collections::BTreeMap::<[u8; 32], Vec<_>>::new();
    for observation in observations {
        if let Some(receipt) = observation.multi_root_count_receipt703 {
            if observation.plan_factor_count_commitment700.is_some()
                || observation.source_transition_epoch.is_none_or(|epoch| epoch == 0)
                || !observation.intent_prefix.is_empty()
            { return Err(invalid()); }
            groups.entry(receipt.group_commitment).or_default().push((observation, receipt));
        }
    }
    for members in groups.values_mut() {
        if members.len() != 2 { return Err(invalid()); }
        members.sort_by_key(|(_, receipt)| receipt.root_index);
        let (a, first) = members[0];
        let (b, second) = members[1];
        if first.root_index != 0 || second.root_index != 1
            || first.root_count != 2 || second.root_count != 2
            || first.transition_chain != second.transition_chain
            || first.initial_revision != second.initial_revision
            || a.observed_revision != b.observed_revision
            || a.source_transition_epoch != b.source_transition_epoch
        { return Err(invalid()); }
        let queries = [a.query.clone(), b.query.clone()];
        let relations = queries[0].scan_relations().into_iter().collect::<Vec<_>>();
        let images = images_at(a.observed_revision, &relations)?;
        let computed = source_multi_root_digest703(
            &queries, a.observed_revision, a.source_transition_epoch.ok_or_else(invalid)?,
            first.initial_revision, &first.transition_chain, &images,
        )?;
        if computed != first.group_commitment { return Err(invalid()); }
    }
    Ok(())
}

/// Re-derives the PFC2 chain from retained, authenticated source transitions.
/// Both prepare and cold certification use the same strict replay contract.
fn verify_multi_root_source_replay704(
    observations: &[kernel_durability::DurableRelationalCausalObservation],
    mut images_at: impl FnMut(RevisionId, &std::collections::BTreeSet<SemanticId>)
        -> Result<Vec<kernel_query::SourceGammaSupportImage662>, DurabilityError>,
    mut deltas_between: impl FnMut(RevisionId, RevisionId,
        &std::collections::BTreeSet<SemanticId>)
        -> Result<std::collections::BTreeMap<RevisionId, std::collections::BTreeMap<SemanticId, kernel_query::RelationDelta>>, DurabilityError>,
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<(), DurabilityError> {
    let invalid = || DurabilityError::Protocol {
        offset: 0, reason: "PFC2 chronological B1 transcript does not certify issued chain",
    };
    for observation in observations {
        let Some(receipt) = observation.multi_root_count_receipt703 else { continue; };
        if receipt.root_index != 0 { continue; }
        let relations = observation.query.scan_relations();
        let initial = images_at(receipt.initial_revision, &relations)?;
        let deltas = deltas_between(
            receipt.initial_revision, observation.observed_revision, &relations,
        )?;
        let mut steps = Vec::with_capacity(deltas.len());
        for (revision, source_delta) in deltas {
            steps.push((revision, source_delta, images_at(revision, &relations)?));
        }
        let last = steps.last().map_or(receipt.initial_revision, |step| step.0);
        if last != observation.observed_revision { return Err(invalid()); }
        let (chain, epoch) =
            kernel_query::SourceMultiRootFactorCountWitness702::replay_source_chain704(
                receipt.initial_revision, &initial, &steps, context, registry,
            ).map_err(|_| invalid())?;
        if chain != receipt.transition_chain || observation.source_transition_epoch != Some(epoch) {
            return Err(invalid());
        }
    }
    Ok(())
}

impl RuntimeRelationalCausalObservation {
    /// Issue global and grouped COUNT directly from one pinned B1 factor owner.
    pub fn issue_source_native_count_pair1158<R: kernel_revision::RevisionSemanticAuthority>(
        ids: [u32;2], queries: &[RelExpr;2], pinned: &RuntimeRevisionSnapshot<R>,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<[Self;2], DurabilityError> {
        let invalid = || DurabilityError::Protocol { offset: 0, reason: "native COUNT pair requires complete ordered source authority" };
        if ids[0] >= ids[1] { return Err(invalid()); }
        let revision = pinned.source_revision_id460();
        let reader = pinned.root().admitted_relation_reader409(queries[0].scan_relations()).map_err(|_| invalid())?;
        let forest = Arc::new(kernel_query::RelObservationForest::build_source_native_count_roots1158(
            queries, &reader, pinned.root().revision.schema_binding(), registry, revision,
        ).map_err(|_| DurabilityError::Protocol { offset:0,reason:"native COUNT pair factor build rejected" })?);
        let mut images = Vec::new();
        for relation in queries[0].scan_relations() {
            let base = pinned.source_relation_b1_witness475(relation).ok_or_else(invalid)?;
            images.push(kernel_query::SourceGammaSupportImage662::issue(&RelationSupportWitness::Current(base.clone())).map_err(|_| invalid())?);
        }
        let (chain, epoch) = kernel_query::SourceMultiRootFactorCountWitness702::replay_source_chain704(
            revision, &images, &[], pinned.root().revision.semantic_context(), registry,
        ).map_err(|_| DurabilityError::Protocol {offset:0,reason:"native COUNT pair initial chain rejected"})?;
        if epoch != 1 { return Err(invalid()); }
        let images = images.into_iter().map(|image| (image.relation, image)).collect::<Vec<_>>();
        let seal = native_count_source_seal1157(pinned.root(), &queries[0], &images)?;
        let group_commitment = source_multi_root_digest703(queries, revision, epoch, revision, &chain, &images)?;
        let make = |root: usize| -> Result<Self, DurabilityError> {
            let capsule = RelCausalCapsule::capture_forest_root(Arc::clone(&forest),root).map_err(|_| invalid())?;
            let receipt = kernel_durability::DurableMultiRootCountReceipt703 { group_commitment,
                transition_chain: chain, initial_revision: revision, root_index: root as u32, root_count: 2 };
            Ok(Self { observation_id: ids[root], observed_revision: revision,
                intent_prefix: kernel_durability::DurableIntentPrefix::empty(), capsule,
                plan_factor_count_proof700: None,
                multi_root_count_proof703: Some(SourceMultiRootCountProof703 { receipt, native_source1158: Some(seal) }),
                mixed_count_sum_proof707: None, forest_cohort_receipt732: None })
        };
        Ok([make(0)?,make(1)?])
    }

    fn is_native_count_pair_root1158(&self, schema: &kernel_schema::Schema) -> bool {
        self.multi_root_count_proof703.is_some_and(|p| p.native_source1158.is_some()
            && p.receipt.root_count == 2 && p.receipt.root_index < 2 && p.receipt.initial_revision == self.observed_revision)
            && self.intent_prefix.is_empty() && self.capsule.revision() == self.observed_revision
            && self.capsule.source_transition_epoch692() == 1 && !self.capsule.is_plan_origin700()
            && self.capsule.query().is_native_count_shape1157(schema)
            && self.plan_factor_count_proof700.is_none() && self.mixed_count_sum_proof707.is_none()
            && self.forest_cohort_receipt732.is_none()
    }

    fn admits_native_count_pair1158(observations: &[Self], schema: &kernel_schema::Schema) -> bool {
        let [a,b] = observations else { return false; };
        if !a.is_native_count_pair_root1158(schema) || !b.is_native_count_pair_root1158(schema) { return false; }
        let (pa,pb) = (a.multi_root_count_proof703.unwrap(),b.multi_root_count_proof703.unwrap());
        let (Some(ra),Some(rb)) = (a.capsule.forest_source_route732(),b.capsule.forest_source_route732()) else { return false; };
        a.observation_id < b.observation_id && a.observed_revision == b.observed_revision
            && pa.native_source1158 == pb.native_source1158 && pa.receipt.group_commitment == pb.receipt.group_commitment
            && pa.receipt.transition_chain == pb.receipt.transition_chain && pa.receipt.root_index == 0 && pb.receipt.root_index == 1
            && ra.0 == rb.0 && ra.1 == 0 && rb.1 == 1 && ra.2 == 2 && rb.2 == 2 && ra.4 == 3 && rb.4 == 3
            && kernel_query::SourceMultiRootFactorCountWitness702::admits_count_roots703(&[a.capsule.query().clone(), b.capsule.query().clone()])
    }

    pub fn with_source_multi_root_count_proof703<R: kernel_revision::RevisionSemanticAuthority>(
        mut self,
        witness: &kernel_query::SourceMultiRootFactorCountWitness702,
        root_index: usize,
        pinned: &RuntimeRevisionSnapshot<R>,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, DurabilityError> {
        let invalid = || DurabilityError::Protocol {
            offset: 0, reason: "PFC2 issuance requires the original source-issued Plan owner",
        };
        let queries = witness.root_queries703();
        if self.plan_factor_count_proof700.is_some()
            || self.multi_root_count_proof703.is_some()
            || !self.intent_prefix.is_empty()
            || root_index >= queries.len()
            || witness.source_revision703() != Some(pinned.source_revision_id460())
            || self.observed_revision != pinned.source_revision_id460()
            || !witness.certifies_original_root_at_source703(
                &self.capsule, root_index, pinned, registry,
            )
        { return Err(invalid()); }
        let mut images = Vec::new();
        for relation in queries[0].scan_relations() {
            let source = pinned.source_relation_b1_witness475(relation).ok_or_else(invalid)?;
            images.push((relation, kernel_query::SourceGammaSupportImage662::issue(
                &RelationSupportWitness::Current(source.clone()),
            ).map_err(|_| invalid())?));
        }
        let chain = witness.transition_chain703();
        let receipt = kernel_durability::DurableMultiRootCountReceipt703 {
            group_commitment: source_multi_root_digest703(
                queries, self.observed_revision, witness.transition_epoch702(),
                witness.initial_revision703(), &chain, &images,
            )?,
            transition_chain: chain,
            initial_revision: witness.initial_revision703(),
            root_index: u32::try_from(root_index).map_err(|_| invalid())?,
            root_count: u32::try_from(queries.len()).map_err(|_| invalid())?,
        };
        self.multi_root_count_proof703 = Some(SourceMultiRootCountProof703 { receipt, native_source1158: None });
        Ok(self)
    }
}


fn source_mixed_count_sum_digest707(
    queries: &[kernel_query::RelExpr],
    revision: RevisionId,
    epoch: u64,
    initial_revision: RevisionId,
    chain: &[u8; 32],
    images: &[(SemanticId, kernel_query::SourceGammaSupportImage662)],
) -> Result<[u8; 32], DurabilityError> {
    use kernel_query::SourceGammaSupportKind662;
    let invalid = || DurabilityError::Protocol {
        offset: 0, reason: "PFC3 lacks a strict three-source mixed operator witness",
    };
    if !kernel_query::SourceCountExactSumFactorWitness705::admits_mixed_count_sum_roots707(queries)
        || initial_revision > revision || epoch == 0
        || images.len() != 3 || queries[0].scan_relations().len() != 3
        || queries[0].scan_relations() != queries[1].scan_relations()
    { return Err(invalid()); }
    let mut digest = Sha256::new();
    digest.update(b"CFMD-PFC3-three-source-mixed-COUNT-ExactF64Sum-v1");
    digest.update(revision.raw().to_le_bytes());
    digest.update(initial_revision.raw().to_le_bytes());
    digest.update(epoch.to_le_bytes());
    digest.update(chain);
    for (root, query) in queries.iter().enumerate() {
        let canonical = kernel_durability::canonical_rel_expr_identity(query)
            .map_err(|_| invalid())?;
        digest.update((root as u64).to_le_bytes());
        digest.update((canonical.len() as u64).to_le_bytes());
        digest.update(canonical);
    }
    let mut previous = None;
    let mut semantic = None;
    for (relation, image) in images {
        if previous.is_some_and(|old| *relation <= old)
            || image.relation != *relation || image.revision > revision
        { return Err(invalid()); }
        previous = Some(*relation);
        let current = (image.schema_revision, image.environment_revision);
        if semantic.is_some_and(|old| old != current) { return Err(invalid()); }
        semantic = Some(current);
        digest.update(relation.raw().to_le_bytes());
        digest.update(image.schema_revision.raw().to_le_bytes());
        digest.update(image.environment_revision.raw().to_le_bytes());
        let masses = match &image.support {
            SourceGammaSupportKind662::Current { classes, .. } => classes.iter()
                .map(|(key, handles)| (key, handles.len() as u64)).collect::<Vec<_>>(),
            SourceGammaSupportKind662::Historical { classes } => classes.iter()
                .map(|(key, mass)| (key, *mass)).collect::<Vec<_>>(),
        };
        digest.update((masses.len() as u64).to_le_bytes());
        let mut last_key = None;
        for (key, mass) in masses {
            if mass == 0 || last_key.as_ref().is_some_and(|last| last >= key) {
                return Err(invalid());
            }
            last_key = Some(key.clone());
            digest.update((key.len() as u64).to_le_bytes());
            digest.update(key);
            digest.update(mass.to_le_bytes());
        }
    }
    Ok(digest.finalize().into())
}

fn verify_mixed_count_sum_receipts707(
    observations: &[kernel_durability::DurableRelationalCausalObservation],
    mut images_at: impl FnMut(RevisionId, &[SemanticId])
        -> Result<Vec<(SemanticId, kernel_query::SourceGammaSupportImage662)>, DurabilityError>,
) -> Result<(), DurabilityError> {
    let invalid = || DurabilityError::Protocol {
        offset: 0, reason: "PFC3 missing, reordered or mismatched two-root source receipt",
    };
    let mut groups = std::collections::BTreeMap::<[u8; 32], Vec<_>>::new();
    for observation in observations {
        if let Some(receipt) = observation.mixed_count_sum_receipt707 {
            if observation.plan_factor_count_commitment700.is_some()
                || observation.multi_root_count_receipt703.is_some()
                || observation.source_transition_epoch.is_none_or(|epoch| epoch == 0)
                || !observation.intent_prefix.is_empty()
            { return Err(invalid()); }
            groups.entry(receipt.group_commitment).or_default().push((observation, receipt));
        }
    }
    for members in groups.values_mut() {
        if members.len() != 2 { return Err(invalid()); }
        members.sort_by_key(|(_, receipt)| receipt.root_index);
        let (a, first) = members[0];
        let (b, second) = members[1];
        if first.root_index != 0 || second.root_index != 1
            || first.root_count != 2 || second.root_count != 2
            || first.operator_chain != second.operator_chain
            || first.initial_revision != second.initial_revision
            || a.observed_revision != b.observed_revision
            || a.source_transition_epoch != b.source_transition_epoch
        { return Err(invalid()); }
        let queries = [a.query.clone(), b.query.clone()];
        let relations = queries[0].scan_relations().into_iter().collect::<Vec<_>>();
        let images = images_at(a.observed_revision, &relations)?;
        if source_mixed_count_sum_digest707(
            &queries, a.observed_revision, a.source_transition_epoch.ok_or_else(invalid)?,
            first.initial_revision, &first.operator_chain, &images,
        )? != first.group_commitment { return Err(invalid()); }
    }
    Ok(())
}

fn verify_mixed_count_sum_replay707(
    observations: &[kernel_durability::DurableRelationalCausalObservation],
    mut images_at: impl FnMut(RevisionId, &std::collections::BTreeSet<SemanticId>)
        -> Result<Vec<kernel_query::SourceGammaSupportImage662>, DurabilityError>,
    mut deltas_between: impl FnMut(RevisionId, RevisionId,
        &std::collections::BTreeSet<SemanticId>)
        -> Result<std::collections::BTreeMap<RevisionId, std::collections::BTreeMap<SemanticId, kernel_query::RelationDelta>>, DurabilityError>,
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<(), DurabilityError> {
    let invalid = || DurabilityError::Protocol {
        offset: 0, reason: "PFC3 authenticated operator history does not certify receipt",
    };
    for observation in observations {
        let Some(receipt) = observation.mixed_count_sum_receipt707 else { continue; };
        if receipt.root_index != 0 { continue; }
        let second = observations.iter().find(|candidate| candidate.mixed_count_sum_receipt707
            .is_some_and(|proof| proof.group_commitment == receipt.group_commitment
                && proof.root_index == 1)).ok_or_else(invalid)?;
        let roots = [observation.query.clone(), second.query.clone()];
        let relations = observation.query.scan_relations();
        let initial_images = images_at(receipt.initial_revision, &relations)?;
        let deltas = deltas_between(receipt.initial_revision, observation.observed_revision, &relations)?;
        let mut steps = Vec::with_capacity(deltas.len());
        for (revision, delta) in deltas {
            steps.push((revision, delta, images_at(revision, &relations)?));
        }
        if steps.last().map_or(receipt.initial_revision, |item| item.0)
            != observation.observed_revision { return Err(invalid()); }
        let replay = kernel_query::SourceCountExactSumFactorWitness705
            ::certify_authenticated_operator_history1159(
                &roots, receipt.initial_revision, &initial_images, &steps, context, registry,
            ).map_err(|_| invalid())?;
        if replay != (receipt.initial_revision, receipt.operator_chain, observation.source_transition_epoch.unwrap_or(0))
        { return Err(invalid()); }
    }
    Ok(())
}

impl RuntimeRelationalCausalObservation {
    pub fn issue_source_native_mixed1159<R: kernel_revision::RevisionSemanticAuthority>(
        ids: [u32;2], queries: &[RelExpr;2], pinned: &RuntimeRevisionSnapshot<R>,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<[Self;2],DurabilityError> {
        let invalid = || DurabilityError::Protocol {offset:0,reason:"native PFC3 requires complete pinned source authority"};
        if ids[0] >= ids[1] { return Err(invalid()); }
        let revision = pinned.source_revision_id460();
        let reader = pinned.root().admitted_relation_reader409(queries[0].scan_relations()).map_err(|_| invalid())?;
        let forest = Arc::new(kernel_query::RelObservationForest::build_source_native_mixed1159(
            queries,&reader,pinned.root().revision.schema_binding(),registry,revision).map_err(|_| invalid())?);
        let mut images = Vec::new();
        for relation in queries[0].scan_relations() {
            let base = pinned.source_relation_b1_witness475(relation).ok_or_else(invalid)?;
            images.push(kernel_query::SourceGammaSupportImage662::issue(&RelationSupportWitness::Current(base.clone())).map_err(|_| invalid())?);
        }
        let chain = kernel_query::SourceCountExactSumFactorWitness705::certify_native_initial1159(
            queries,revision,&images,&reader,pinned.root().revision.semantic_context(),registry).map_err(|_| invalid())?;
        let epoch = 1;
        let images = images.into_iter().map(|image| (image.relation,image)).collect::<Vec<_>>();
        let seal = native_count_source_seal1157(pinned.root(),&queries[0],&images)?;
        let group_commitment = source_mixed_count_sum_digest707(queries,revision,epoch,revision,&chain,&images)?;
        let make = |root: usize| -> Result<Self,DurabilityError> {
            let capsule = RelCausalCapsule::capture_forest_root(Arc::clone(&forest),root).map_err(|_| invalid())?;
            let receipt = kernel_durability::DurableMixedCountSumReceipt707 { group_commitment,operator_chain:chain,
                initial_revision:revision,root_index:root as u32,root_count:2 };
            Ok(Self {observation_id:ids[root],observed_revision:revision,intent_prefix:kernel_durability::DurableIntentPrefix::empty(),capsule,
                plan_factor_count_proof700:None,multi_root_count_proof703:None,
                mixed_count_sum_proof707:Some(SourceMixedCountSumProof707 {receipt,native_source1159:Some(seal)}),forest_cohort_receipt732:None})
        };
        Ok([make(0)?,make(1)?])
    }

    fn is_native_mixed_root1159(&self,schema:&kernel_schema::Schema) -> bool {
        self.mixed_count_sum_proof707.is_some_and(|p| p.native_source1159.is_some() && p.receipt.root_count == 2
            && p.receipt.root_index < 2 && p.receipt.initial_revision == self.observed_revision)
            && self.intent_prefix.is_empty() && self.capsule.revision() == self.observed_revision
            && self.capsule.source_transition_epoch692() == 1 && !self.capsule.is_plan_origin700()
            && self.capsule.query().is_native_mixed_shape1159(schema)
            && self.plan_factor_count_proof700.is_none() && self.multi_root_count_proof703.is_none() && self.forest_cohort_receipt732.is_none()
    }

    fn admits_native_mixed1159(observations:&[Self],schema:&kernel_schema::Schema) -> bool {
        let [a,b] = observations else { return false; };
        if !a.is_native_mixed_root1159(schema) || !b.is_native_mixed_root1159(schema) { return false; }
        let (pa,pb) = (a.mixed_count_sum_proof707.unwrap(),b.mixed_count_sum_proof707.unwrap());
        let (Some(ra),Some(rb)) = (a.capsule.forest_source_route732(),b.capsule.forest_source_route732()) else {return false;};
        a.observation_id < b.observation_id && a.observed_revision == b.observed_revision
            && pa.native_source1159 == pb.native_source1159 && pa.receipt.group_commitment == pb.receipt.group_commitment
            && pa.receipt.operator_chain == pb.receipt.operator_chain && pa.receipt.root_index == 0 && pb.receipt.root_index == 1
            && ra.0 == rb.0 && ra.1 == 0 && rb.1 == 1 && ra.2 == 2 && rb.2 == 2 && ra.4 == 3 && rb.4 == 3
            && kernel_query::RelObservationForest::admits_source_native_mixed1159(&[a.capsule.query().clone(),b.capsule.query().clone()],schema)
    }

    pub fn with_source_mixed_count_sum_proof707<R: kernel_revision::RevisionSemanticAuthority>(
        mut self,
        witness: &kernel_query::SourceCountExactSumFactorWitness705,
        root_index: usize,
        pinned: &RuntimeRevisionSnapshot<R>,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, DurabilityError> {
        let invalid = || DurabilityError::Protocol {
            offset: 0, reason: "PFC3 issuance requires original pinned source and original Plan root",
        };
        let roots = witness.root_queries707();
        let (revision, epoch) = witness.source_epoch706();
        let (initial_revision, chain) = witness.chain_identity706();
        if self.plan_factor_count_proof700.is_some()
            || self.multi_root_count_proof703.is_some()
            || self.mixed_count_sum_proof707.is_some()
            || !self.intent_prefix.is_empty() || root_index >= roots.len()
            || revision != Some(pinned.source_revision_id460())
            || self.observed_revision != pinned.source_revision_id460()
            || !witness.certifies_original_plan_root707(&self.capsule, root_index, pinned, registry)
        { return Err(invalid()); }
        let mut images = Vec::new();
        for relation in roots[0].scan_relations() {
            let source = pinned.source_relation_b1_witness475(relation).ok_or_else(invalid)?;
            images.push((relation, kernel_query::SourceGammaSupportImage662::issue(
                &RelationSupportWitness::Current(source.clone()),
            ).map_err(|_| invalid())?));
        }
        let receipt = kernel_durability::DurableMixedCountSumReceipt707 {
            group_commitment: source_mixed_count_sum_digest707(
                roots, self.observed_revision, epoch, initial_revision, &chain, &images,
            )?,
            operator_chain: chain, initial_revision,
            root_index: u32::try_from(root_index).map_err(|_| invalid())?,
            root_count: u32::try_from(roots.len()).map_err(|_| invalid())?,
        };
        self.mixed_count_sum_proof707 = Some(SourceMixedCountSumProof707 { receipt, native_source1159: None });
        Ok(self)
    }
}

#[cfg(test)]
mod cont701_pfc1_tests {
    use super::*;
    use kernel_query::{AggregateSpec, SourceGammaSupportImage662, SourceGammaSupportKind662};
    use kernel_semantics::{CanonicalEqKey, encode_canonical_eq_key_tuple};
    use kernel_types::{SchemaRevisionId, SemanticEnvId, StableRowHandle};

    #[test]
    fn cont701_pfc1_source_masses_and_typed_binding_resist_equal_output_mutations() {
        let a = SemanticId::new(70_200);
        let b = SemanticId::new(70_201);
        let revision = RevisionId::new(70_202);
        let query = kernel_query::RelExpr::Group {
            input: Box::new(kernel_query::RelExpr::JoinEq {
                left: Box::new(kernel_query::RelExpr::Scan(a)),
                right: Box::new(kernel_query::RelExpr::Scan(b)),
                left_column: 0, right_column: 0, equivalence: SemanticId::new(101),
            }),
            group_columns: vec![0], group_equivalences: vec![SemanticId::new(101)],
            aggregate: AggregateSpec::Count { result_equivalence: SemanticId::new(101) },
        };
        let key = encode_canonical_eq_key_tuple(&[CanonicalEqKey::I64(10)]);
        let current = |relation, handles: Vec<StableRowHandle>| SourceGammaSupportImage662 {
            revision, relation,
            schema_revision: SchemaRevisionId::new(701),
            environment_revision: SemanticEnvId::new(7),
            support: SourceGammaSupportKind662::Current {
                next_occurrence_slot: 20,
                classes: vec![(key.clone(), handles)],
            },
        };
        let one = StableRowHandle { slot: 1, generation: 0 };
        let two = StableRowHandle { slot: 2, generation: 0 };
        let three = StableRowHandle { slot: 3, generation: 0 };
        let images = vec![(a, current(a, vec![one, two])), (b, current(b, vec![three]))];
        let digest = source_plan_factor_count_digest700(&query, revision, 1, &images).unwrap();
        let historical = images.iter().map(|(relation, image)| {
            let SourceGammaSupportKind662::Current { classes, .. } = &image.support else {
                unreachable!()
            };
            (*relation, SourceGammaSupportImage662 {
                support: SourceGammaSupportKind662::Historical {
                    classes: classes.iter().map(|(key, handles)|
                        (key.clone(), handles.len() as u64)).collect(),
                },
                ..image.clone()
            })
        }).collect::<Vec<_>>();
        assert_eq!(source_plan_factor_count_digest700(&query, revision, 1, &historical).unwrap(), digest);
        let mut unmatched = images.clone();
        if let SourceGammaSupportKind662::Current { classes, .. } = &mut unmatched[0].1.support {
            classes.push((encode_canonical_eq_key_tuple(&[CanonicalEqKey::I64(999)]), vec![
                StableRowHandle { slot: 4, generation: 0 },
            ]));
        }
        assert_ne!(source_plan_factor_count_digest700(&query, revision, 1, &unmatched).unwrap(), digest);
        let mut mass = images.clone();
        mass[0] = (a, current(a, vec![one]));
        assert_ne!(source_plan_factor_count_digest700(&query, revision, 1, &mass).unwrap(), digest);
        let mut schema = images.clone();
        schema[0].1.schema_revision = SchemaRevisionId::new(702);
        assert!(source_plan_factor_count_digest700(&query, revision, 1, &schema).is_err());
        schema[1].1.schema_revision = SchemaRevisionId::new(702);
        assert_ne!(source_plan_factor_count_digest700(&query, revision, 1, &schema).unwrap(), digest);
        let mut environment = images.clone();
        environment[0].1.environment_revision = SemanticEnvId::new(8);
        environment[1].1.environment_revision = SemanticEnvId::new(8);
        assert_ne!(source_plan_factor_count_digest700(&query, revision, 1, &environment).unwrap(), digest);
        assert_ne!(source_plan_factor_count_digest700(&query, RevisionId::new(70_203), 1, &images).unwrap(), digest);
        assert!(source_plan_factor_count_digest700(&query, revision, 2, &images).is_err());
        let mut alternate_query = query.clone();
        if let kernel_query::RelExpr::Group { aggregate, .. } = &mut alternate_query {
            *aggregate = AggregateSpec::Count { result_equivalence: SemanticId::new(102) };
        }
        assert_ne!(source_plan_factor_count_digest700(&alternate_query, revision, 1, &images).unwrap(), digest);
        let mut reversed = images.clone();
        reversed.reverse();
        assert!(source_plan_factor_count_digest700(&query, revision, 1, &reversed).is_err());
        let mut future = images.clone();
        future[0].1.revision = RevisionId::new(revision.raw() + 1);
        assert!(source_plan_factor_count_digest700(&query, revision, 1, &future).is_err());
    }
}

/// Durable source roster, not a page-address checksum: compaction may change
/// layout but must preserve every stable occurrence, class and logical order.
fn native_cohort_source_seal1160<R: kernel_revision::RevisionSemanticAuthority>(
    source: &RuntimeRevisionBundle<R>, relations: &BTreeSet<SemanticId>,
) -> Result<[u8;32], DurabilityError> {
    native_cohort_physical_seal1161(&source.physical, relations)
}

fn native_cohort_physical_seal1161(
    source: &crate::DirectRelationSetRoot, relations: &BTreeSet<SemanticId>,
) -> Result<[u8;32], DurabilityError> {
    let invalid = || DurabilityError::Protocol { offset: 0, reason: "native cohort requires original B1 source roster" };
    let _phase = cfmd_allocator::AllocationPhase::start("cont1160_native_cohort_roster");
    let mut digest = Sha256::new();
    digest.update(b"CFMD-native-cohort-B1-roster-1160-v1");
    digest.update(source.revision().raw().to_le_bytes());
    let semantic = source.semantic_context().revision();
    digest.update(semantic.schema.raw().to_le_bytes());
    digest.update(semantic.environment.raw().to_le_bytes());
    digest.update((relations.len() as u64).to_le_bytes());
    for relation in relations {
        let physical = source.relation(*relation).ok_or_else(invalid)?;
        let witness = physical.occurrence();
        let image = kernel_query::SourceGammaSupportImage662::issue(&witness.support_witness()).map_err(|_| invalid())?;
        if !matches!(&image.support,kernel_query::SourceGammaSupportKind662::Current { .. }) { return Err(invalid()); }
        let bytes = image.encode().map_err(|_| invalid())?;
        digest.update(relation.raw().to_le_bytes());
        digest.update((bytes.len() as u64).to_le_bytes());
        digest.update(bytes);
        let count = physical.logical_row_count();
        digest.update((count as u64).to_le_bytes());
        let mut seen = 0usize;
        for handle in witness.iter_occurrence_handles_in_logical_order() {
            digest.update(u64::try_from(handle.slot).map_err(|_| invalid())?.to_le_bytes());
            digest.update(handle.generation.to_le_bytes());
            seen = seen.checked_add(1).ok_or_else(invalid)?;
        }
        if seen != count { return Err(invalid()); }
    }
    Ok(digest.finalize().into())
}

impl RuntimeRelationalCausalObservation {
    /// Build and seal one ordered Forest from a pinned B1 source, with any
    /// number of supported native aggregate projections and factor owners.
    pub fn issue_source_native_cohort1160<R: kernel_revision::RevisionSemanticAuthority>(
        ids: &[u32], queries: &[RelExpr], pinned: &RuntimeRevisionSnapshot<R>,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Vec<Self>, DurabilityError> {
        let invalid = || DurabilityError::Protocol { offset: 0, reason: "native cohort requires complete ordered factor roots" };
        if ids.is_empty() || ids.len() != queries.len() || ids.windows(2).any(|w| w[0] >= w[1]) { return Err(invalid()); }
        let revision = pinned.source_revision_id460();
        let relations = queries.iter().flat_map(RelExpr::scan_relations).collect::<BTreeSet<_>>();
        let reader = pinned.root().admitted_relation_reader409(relations.iter().copied()).map_err(|_| invalid())?;
        let forest = Arc::new(kernel_query::RelObservationForest::build_source_native_cohort1160(
            queries,&reader,pinned.root().revision.schema_binding(),registry,revision,
        ).map_err(|_| invalid())?);
        let seal = native_cohort_source_seal1160(pinned.root(),&relations)?;
        let mut observations = ids.iter().enumerate().map(|(root,&observation_id)| {
            let capsule = RelCausalCapsule::capture_forest_root(Arc::clone(&forest),root).map_err(|_| invalid())?;
            Ok(Self { observation_id, observed_revision: revision, intent_prefix: kernel_durability::DurableIntentPrefix::empty(), capsule,
                plan_factor_count_proof700: None, multi_root_count_proof703: None, mixed_count_sum_proof707: None, forest_cohort_receipt732: None })
        }).collect::<Result<Vec<_>,DurabilityError>>()?;
        Self::issue_source_forest_cohort732(&mut observations,pinned.source_semantic_context460().revision())?;
        for observation in &mut observations {
            let receipt = observation.forest_cohort_receipt732.as_mut().ok_or_else(invalid)?;
            receipt.group_commitment = kernel_durability::native_forest_cohort_commitment1160(receipt.group_commitment,seal);
            receipt.native_source1160 = Some(seal);
        }
        Ok(observations)
    }

    fn is_native_cohort_root1160(&self, schema: &kernel_schema::Schema) -> bool {
        self.forest_cohort_receipt732.is_some_and(|receipt| receipt.native_source1160.is_some())
            && self.intent_prefix.is_empty() && self.capsule.revision() == self.observed_revision
            && self.capsule.source_transition_epoch692() == 1 && !self.capsule.is_plan_origin700()
            && self.plan_factor_count_proof700.is_none() && self.multi_root_count_proof703.is_none() && self.mixed_count_sum_proof707.is_none()
            && (self.capsule.query().is_native_count_shape1157(schema) || self.capsule.query().is_native_mixed_shape1159(schema))
    }

    fn admits_native_cohort1160(observations: &[&Self], schema: &kernel_schema::Schema) -> bool {
        let Some(first) = observations.first() else { return false; };
        let Some(receipt) = first.forest_cohort_receipt732 else { return false; };
        let Some(route) = first.capsule.forest_source_route732() else { return false; };
        if receipt.root_count as usize != observations.len() || route.2 != observations.len() { return false; }
        observations.iter().enumerate().all(|(index,issued)| {
            issued.is_native_cohort_root1160(schema) && issued.observed_revision == first.observed_revision
                && issued.forest_cohort_receipt732.is_some_and(|r| r.group_commitment == receipt.group_commitment
                    && r.native_source1160 == receipt.native_source1160 && r.semantic_revision == receipt.semantic_revision
                    && r.root_count == receipt.root_count && r.node_count == receipt.node_count && r.root_index as usize == index
                    && issued.capsule.forest_source_route732() == Some((route.0,index,route.2,r.root_node as usize,r.node_count as usize)))
        })
    }
}

fn certify_live_native_cohorts1160(
    issued: &[RuntimeRelationalCausalObservation],
    persisted: &[kernel_durability::DurableRelationalCausalObservation],
    rebuilt: &[(u32,RelCausalCapsule)],
    schema: &kernel_schema::Schema, registry: &kernel_semantics::SemanticRegistry,
) -> bool {
    let mut groups = BTreeMap::<[u8;32],Vec<&RuntimeRelationalCausalObservation>>::new();
    for item in issued {
        if let Some(receipt) = item.forest_cohort_receipt732.filter(|r| r.native_source1160.is_some()) {
            if !persisted.iter().any(|p| p.observation_id == item.observation_id && p.forest_cohort_receipt732 == Some(receipt)
                && p.query == *item.capsule.query() && p.observed_revision == item.observed_revision) { return false; }
            groups.entry(receipt.group_commitment).or_default().push(item);
        }
    }
    if groups.values().map(Vec::len).sum::<usize>() != persisted.iter().filter(|p| p.forest_cohort_receipt732.is_some_and(|r| r.native_source1160.is_some())).count() { return false; }
    for group in groups.values_mut() {
        group.sort_by_key(|item| item.forest_cohort_receipt732.unwrap().root_index);
        if !RuntimeRelationalCausalObservation::admits_native_cohort1160(group,schema) { return false; }
        // Every issued route belongs to the same complete Forest; compare
        // that whole continuation only once rather than once per root.
        let first = group[0];
        let Some((_,candidate)) = rebuilt.iter().find(|(id,_)| *id == first.observation_id) else { return false; };
        if !first.capsule.certifies_exact_shared_continuation691(candidate,registry) { return false; }
    }
    true
}
