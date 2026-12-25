use kernel_types::{MaterializationId, RevisionId, SchemaRevisionId};
use sha2::{Digest, Sha256};

use super::{DurableMaterializationSpec, DurablePhysicalCheckpointImage};

const MAX_IMAGE_BYTES: usize = 64 * 1024 * 1024;
const MAX_IMAGES: usize = 100_000;
const KEY_PRODUCT_MAGIC: &[u8; 8] = b"CFJP1136";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DurableCausalOutputImage416 {
    pub materialization: MaterializationId,
    pub bytes: Vec<u8>,
}

impl DurableCausalOutputImage416 {
    #[must_use]
    pub fn is_key_product1136(&self) -> bool {
        self.bytes.starts_with(KEY_PRODUCT_MAGIC)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DurableCausalCheckpoint416 {
    pub revision: RevisionId,
    pub schema_revision: SchemaRevisionId,
    pub physical_digest: [u8; 32],
    pub images: Vec<DurableCausalOutputImage416>,
}

impl DurableCausalCheckpoint416 {
    #[must_use]
    pub fn physical_digest416(physical: &DurablePhysicalCheckpointImage) -> [u8; 32] {
        crate::store::publication_io_h0009::physical_digest1167();
        let mut hash = Sha256::new();
        hash.update(b"CFMD-PHYSICAL-CAUSAL-416-v3");
        hash.update(physical.revision.raw().to_le_bytes());
        hash.update(physical.schema_revision.raw().to_le_bytes());
        hash.update((physical.relations.len() as u64).to_le_bytes());
        for relation in &physical.relations {
            relation.update_commitment1048(&mut hash);
        }
        hash.finalize().into()
    }

    #[must_use]
    pub fn domain416(physical: &DurablePhysicalCheckpointImage) -> [u8; 32] {
        let mut hash = Sha256::new();
        hash.update(b"CFMD-CAUSAL-PUBLICATION-DOMAIN-416");
        hash.update(Self::physical_digest416(physical));
        hash.finalize().into()
    }

    /// The extensional, row-preserving unary fragment over a single Set source.
    /// Typechecking the predicate under pinned Γ remains the issuer's duty.
    /// This recognizes no projection, join, grouping, Bag, or reordering operator:
    /// those operations may own independent causal output images.
    #[must_use]
    pub fn head_owned_set_source416(
        query: &kernel_query::RelExpr,
        context: &kernel_schema::SemanticContext,
    ) -> Option<kernel_types::SemanticId> {
        kernel_query::WorkloadSelectedObservationPlan::head_owned_set_source1177(query, context)
    }

    /// A direct Bag scan has one source-issued B1 occurrence ordering. It may
    /// be rebound across a selective cut only after the caller certifies that
    /// the source and retained head have exactly the same ordered B1 handles
    /// and rows. This is not general Bag/Union chronological reconstruction.
    #[must_use]
    pub fn b1_identity_scan_source761(
        query: &kernel_query::RelExpr,
        context: &kernel_schema::SemanticContext,
    ) -> Option<kernel_types::SemanticId> {
        match query {
            kernel_query::RelExpr::Scan(relation)
                if context
                    .schema
                    .relation(*relation)
                    .is_some_and(|definition| {
                        matches!(
                            definition.semantics,
                            kernel_schema::RelationSemantics::Bag { .. }
                        )
                    }) =>
            {
                Some(*relation)
            }
            _ => None,
        }
    }

    /// This fragment has two distinct Bag leaves, so each source occurrence
    /// has exactly one causal identity in the Union output. The ordering of
    /// those identities is owned by the original 415 image, not by an output
    /// re-evaluation against the current head.
    #[must_use]
    pub fn rowfree_bag_union_sources765(
        query: &kernel_query::RelExpr,
        context: &kernel_schema::SemanticContext,
    ) -> Option<[kernel_types::SemanticId; 2]> {
        let kernel_query::RelExpr::Union { left, right } = query else {
            return None;
        };
        let (kernel_query::RelExpr::Scan(a), kernel_query::RelExpr::Scan(b)) =
            (left.as_ref(), right.as_ref())
        else {
            return None;
        };
        if a == b
            || [*a, *b].iter().any(|id| {
                !context.schema.relation(*id).is_some_and(|definition| {
                    matches!(
                        definition.semantics,
                        kernel_schema::RelationSemantics::Bag { .. }
                    )
                })
            })
        {
            return None;
        }
        Some([*a, *b])
    }

    /// A read-only audit of an original, already-published Bag Union 415 that
    /// carries historical values. A digest authenticates the bytes *relative
    /// to the input image*, not their provenance; callers must never treat
    /// this method or its rebound output as a publication certificate.
    pub fn audit_rowbearing_bag_union766(
        &self,
        physical: &DurablePhysicalCheckpointImage,
        specs: &[DurableMaterializationSpec],
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<usize, &'static str> {
        self.validate416(physical, specs)?;
        if specs.is_empty() || specs.len() != self.images.len() {
            return Err("row-bearing Union materialization coverage differs");
        }
        let mut historical_total = 0usize;
        for (spec, image) in specs.iter().zip(&self.images) {
            let [left, right] = Self::rowfree_bag_union_sources765(&spec.query, context)
                .ok_or("row-bearing candidate is not a distinct-source Bag Union")?;
            if image.materialization != spec.id || image.bytes.len() < 112 {
                return Err("row-bearing Union image has an invalid ID or size");
            }
            let result_type = spec
                .query
                .typecheck(context, registry)
                .map_err(|_| "row-bearing Union query cannot typecheck")?;
            if !matches!(
                result_type.semantics,
                kernel_schema::RelationSemantics::Bag { .. }
            ) {
                return Err("row-bearing Union output is not a Bag");
            }
            let canonicalizer = kernel_query::RelationRowCanonicalizer::compile(
                result_type.clone(),
                context,
                registry,
            )
            .map_err(|_| "row-bearing Union Γ cannot certify rows")?;
            let bytes = &image.bytes;
            let body_end = bytes.len() - 32;
            let count = usize::try_from(u64::from_le_bytes(
                bytes[72..80]
                    .try_into()
                    .map_err(|_| "bad 415 event count")?,
            ))
            .map_err(|_| "415 event count overflow")?;
            if count > (body_end - 80) / 49 {
                return Err("415 event count exceeds encoded body");
            }
            let next_event =
                u64::from_le_bytes(bytes[32..40].try_into().map_err(|_| "bad 415 next event")?);
            let binding = format!("{:?}", (&spec.query, &result_type));
            let mut integrity = Sha256::new();
            integrity.update(b"CFMD/causal-order-checkpoint/1123/v1");
            integrity.update(Self::domain416(physical));
            integrity.update(spec.id.raw().to_le_bytes());
            integrity.update(self.revision.raw().to_le_bytes());
            integrity.update(next_event.to_le_bytes());
            integrity.update((binding.len() as u64).to_le_bytes());
            integrity.update(binding.as_bytes());
            integrity.update((count as u64).to_le_bytes());
            let mut offset = 80usize;
            let mut previous = None;
            let mut seen = std::collections::BTreeSet::new();
            for _ in 0..count {
                let event_start = offset;
                let event = bytes
                    .get(offset..offset.checked_add(49).ok_or("415 offset overflow")?)
                    .filter(|_| offset + 49 <= body_end)
                    .ok_or("415 event is truncated")?;
                let sequence = u64::from_le_bytes(
                    event[0..8]
                        .try_into()
                        .map_err(|_| "bad 415 event sequence")?,
                );
                let relation =
                    u128::from_le_bytes(event[8..24].try_into().map_err(|_| "bad 415 relation")?);
                let epoch = u64::from_le_bytes(
                    event[24..32]
                        .try_into()
                        .map_err(|_| "bad 415 source revision")?,
                );
                let slot = usize::try_from(u64::from_le_bytes(
                    event[32..40].try_into().map_err(|_| "bad 415 slot")?,
                ))
                .map_err(|_| "415 slot overflow")?;
                let generation =
                    u64::from_le_bytes(event[40..48].try_into().map_err(|_| "bad 415 generation")?);
                let flag = event[48];
                if previous.is_some_and(|prev| prev >= sequence)
                    || sequence >= next_event
                    || (relation != left.raw() && relation != right.raw())
                    || !seen.insert((relation, epoch, slot, generation))
                {
                    return Err("415 historical event chronology or identity is invalid");
                }
                previous = Some(sequence);
                offset += 49;
                match flag {
                    0 if epoch == self.revision.raw() => {}
                    1 if epoch < self.revision.raw() => {
                        let size_bytes = bytes
                            .get(
                                offset
                                    ..offset
                                        .checked_add(8)
                                        .ok_or("415 payload length offset overflow")?,
                            )
                            .filter(|_| offset + 8 <= body_end)
                            .ok_or("415 historical payload length missing")?;
                        let size = usize::try_from(u64::from_le_bytes(
                            size_bytes
                                .try_into()
                                .map_err(|_| "bad 415 historical payload length")?,
                        ))
                        .map_err(|_| "415 historical payload length overflow")?;
                        offset += 8;
                        let payload_end = offset
                            .checked_add(size)
                            .ok_or("415 historical payload end overflow")?;
                        if payload_end > body_end {
                            return Err("415 historical payload is truncated");
                        }
                        let payload = &bytes[offset..payload_end];
                        let rows = crate::decode_checkpoint_rows(payload)
                            .map_err(|_| "415 historical row cannot decode")?;
                        if rows.len() != 1
                            || canonicalizer.certify_row(&rows[0]).is_err()
                            || crate::encode_checkpoint_rows(&rows)
                                .map_err(|_| "415 historical row cannot encode")?
                                .as_slice()
                                != payload
                        {
                            return Err("415 historical row is not canonical under pinned Γ");
                        }
                        historical_total += 1;
                        offset = payload_end;
                    }
                    _ => return Err("415 historical and live source epochs are inconsistent"),
                }
                integrity.update(&bytes[event_start..offset]);
            }
            if offset != body_end || integrity.finalize().as_slice() != &bytes[body_end..] {
                return Err("415 historical body length or SHA-256 differs");
            }
        }
        if historical_total == 0 {
            return Err("415 has no historical row capsules");
        }
        Ok(historical_total)
    }

    /// Necessary first-issuance check for historical Bag Union rows whose
    /// birth epoch is the still-retained full logical checkpoint base. Every
    /// such capsule consumes one exact row of the original relation's Bag;
    /// duplicates cannot claim the same source row more often than it existed.
    /// This does NOT authenticate occurrence handles or births from another
    /// epoch, and is not sufficient to admit row-bearing selective retention.
    pub fn certify_initial_base_rows774(
        &self,
        physical: &DurablePhysicalCheckpointImage,
        specs: &[DurableMaterializationSpec],
        base: &kernel_revision::Revision,
        target: &kernel_revision::Revision,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<usize, &'static str> {
        self.certify_base_rows_with_first_issuance_policy775(
            physical, specs, base, target, registry, false,
        )
    }

    /// First publication has no previously authenticated causal checkpoint.
    /// Historical capsules outside the retained full base have no independent
    /// native source here and must not be admitted as base-certified births.
    pub(crate) fn certify_first_base_rows775(
        &self,
        physical: &DurablePhysicalCheckpointImage,
        specs: &[DurableMaterializationSpec],
        base: &kernel_revision::Revision,
        target: &kernel_revision::Revision,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<usize, &'static str> {
        self.certify_base_rows_with_first_issuance_policy775(
            physical, specs, base, target, registry, true,
        )
    }

    fn certify_base_rows_with_first_issuance_policy775(
        &self,
        physical: &DurablePhysicalCheckpointImage,
        specs: &[DurableMaterializationSpec],
        base: &kernel_revision::Revision,
        target: &kernel_revision::Revision,
        registry: &kernel_semantics::SemanticRegistry,
        first_issuance: bool,
    ) -> Result<usize, &'static str> {
        if self.revision != target.id() {
            return Err("historical base proof revision differs from target");
        }
        if self.revision <= base.id() {
            return Ok(0);
        }
        if base.semantic_context() != target.semantic_context()
            && !base
                .semantic_context()
                .definitionally_equivalent(target.semantic_context())
        {
            if first_issuance {
                self.validate416(physical, specs)?;
                for spec in specs {
                    if Self::rowfree_bag_union_sources765(&spec.query, target.semantic_context())
                        .is_none()
                    {
                        continue;
                    }
                    let image = self
                        .images
                        .iter()
                        .find(|image| image.materialization == spec.id)
                        .ok_or("first changed-Γ Bag Union lacks its source-issued 415")?;
                    let isolated = Self {
                        revision: self.revision,
                        schema_revision: self.schema_revision,
                        physical_digest: self.physical_digest,
                        images: vec![image.clone()],
                    };
                    isolated
                        .certify_rowfree_bag_union765(
                            physical,
                            std::slice::from_ref(spec),
                            target.semantic_context(),
                            registry,
                        )
                        .map_err(
                            |_| "first changed-Γ Bag Union lacks native historical birth proof",
                        )?;
                }
            }
            return Ok(0);
        }
        self.validate416(physical, specs)?;
        let context = base.semantic_context();
        let mut available = std::collections::BTreeMap::<(u128, Vec<u8>), usize>::new();
        let mut checked = 0usize;
        for spec in specs {
            available.clear();
            let Some([left, right]) = Self::rowfree_bag_union_sources765(&spec.query, context)
            else {
                continue;
            };
            let Some(image) = self
                .images
                .iter()
                .find(|image| image.materialization == spec.id)
            else {
                continue;
            };
            let singleton = [spec.clone()];
            let isolated = Self {
                revision: self.revision,
                schema_revision: self.schema_revision,
                physical_digest: self.physical_digest,
                images: vec![image.clone()],
            };
            if isolated
                .audit_rowbearing_bag_union766(physical, &singleton, context, registry)
                .is_err()
            {
                if isolated
                    .certify_rowfree_bag_union765(physical, &singleton, context, registry)
                    .is_ok()
                {
                    continue;
                }
                return Err(
                    "first Bag Union image is neither valid historical nor row-free chronology",
                );
            }
            for relation in [left, right] {
                if let Some(rows) = base.state().model.relations.get_shared(&relation) {
                    for row in rows.iter() {
                        let payload = crate::encode_checkpoint_rows(&[row.to_vec()])
                            .map_err(|_| "base Bag row has no canonical encoding")?;
                        *available.entry((relation.raw(), payload)).or_default() += 1;
                    }
                }
            }
            let bytes = &image.bytes;
            let count = usize::try_from(u64::from_le_bytes(
                bytes[72..80]
                    .try_into()
                    .map_err(|_| "invalid historical count")?,
            ))
            .map_err(|_| "historical count overflow")?;
            let mut position = 80usize;
            let end = bytes.len() - 32;
            for _ in 0..count {
                let event = &bytes[position..position + 49];
                position += 49;
                if event[48] == 1 {
                    let birth_revision = u64::from_le_bytes(
                        event[24..32]
                            .try_into()
                            .map_err(|_| "invalid historical birth revision")?,
                    );
                    if first_issuance && birth_revision != base.id().raw() {
                        return Err(
                            "first historical birth is outside independently retained base",
                        );
                    }
                    let size = usize::try_from(u64::from_le_bytes(
                        bytes[position..position + 8]
                            .try_into()
                            .map_err(|_| "invalid capsule size")?,
                    ))
                    .map_err(|_| "capsule size overflow")?;
                    position += 8;
                    let row_end = position
                        .checked_add(size)
                        .ok_or("capsule offset overflow")?;
                    if birth_revision == base.id().raw() {
                        let relation = u128::from_le_bytes(
                            event[8..24]
                                .try_into()
                                .map_err(|_| "invalid birth relation")?,
                        );
                        let base_relation = if relation == left.raw() { left } else { right };
                        if let Some(rows) = base.state().model.relations.get_shared(&base_relation)
                            && rows.is_carrier_owned()
                        {
                            let handle = kernel_types::StableRowHandle {
                                slot: usize::try_from(u64::from_le_bytes(
                                    event[32..40].try_into().map_err(|_| "invalid birth slot")?,
                                ))
                                .map_err(|_| "birth slot overflow")?,
                                generation: u64::from_le_bytes(
                                    event[40..48]
                                        .try_into()
                                        .map_err(|_| "invalid birth generation")?,
                                ),
                            };
                            let rank = rows
                                .carrier_rank_in_order(handle)
                                .ok_or("historical handle is absent from committed base Carrier")?;
                            let carrier = rows
                                .carrier_at(rank)
                                .ok_or("historical Carrier rank is absent from committed base")?;
                            if carrier.owner()
                                != kernel_model::CarrierOwner::Relation(base_relation)
                                || carrier.source_revision() != base.id()
                                || carrier.occurrence() != handle
                                || carrier.relation_row().is_none_or(|row| {
                                    crate::encode_checkpoint_rows(&[row.clone()])
                                        .map_or(true, |encoded| {
                                            encoded.as_slice() != &bytes[position..row_end]
                                        })
                                })
                            {
                                return Err(
                                    "historical occurrence differs from committed base Carrier",
                                );
                            }
                        }
                        let remaining = available
                            .get_mut(&(relation, bytes[position..row_end].to_vec()))
                            .ok_or("historical capsule is absent from committed base Bag")?;
                        if *remaining == 0 {
                            return Err(
                                "historical capsule exceeds committed base Bag multiplicity",
                            );
                        }
                        *remaining -= 1;
                        checked += 1;
                    }
                    position = row_end;
                }
            }
            if position != end {
                return Err("historical capsule cursor differs");
            }
        }
        Ok(checked)
    }

    /// A rowless base has no independently readable original semantic birth
    /// owner at the first causal publication. Require a fully row-free 415
    /// for each distinct-source Bag Union. This format check is necessary
    /// admission, not proof of live B1 issuance.
    pub(crate) fn certify_first_rowless_bag_unions777(
        &self,
        physical: &DurablePhysicalCheckpointImage,
        specs: &[DurableMaterializationSpec],
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), &'static str> {
        for spec in specs {
            if Self::rowfree_bag_union_sources765(&spec.query, context).is_none() {
                continue;
            }
            let image = self
                .images
                .iter()
                .find(|image| image.materialization == spec.id)
                .ok_or("rowless first Bag Union lacks its original 415 image")?;
            let isolated = Self {
                revision: self.revision,
                schema_revision: self.schema_revision,
                physical_digest: self.physical_digest,
                images: vec![image.clone()],
            };
            isolated
                .certify_rowfree_bag_union765(
                    physical,
                    std::slice::from_ref(spec),
                    context,
                    registry,
                )
                .map_err(|_| "rowless first Bag Union lacks historical B1 birth provenance")?;
        }
        Ok(())
    }

    /// A persisted historical capsule that survives with the same causal
    /// identity must retain its exact original bytes, even after a revision
    /// and publication-domain change. This checks continuity, not first issuance.
    pub fn certify_shared_historical_union_capsules768(
        &self,
        next: &Self,
        source_physical: &DurablePhysicalCheckpointImage,
        next_physical: &DurablePhysicalCheckpointImage,
        specs: &[DurableMaterializationSpec],
        source_context: &kernel_schema::SemanticContext,
        next_context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<usize, &'static str> {
        if source_context.environment != next_context.environment
            || specs.is_empty()
            || self
                .audit_rowbearing_bag_union766(source_physical, specs, source_context, registry)
                .is_err()
            || next
                .audit_rowbearing_bag_union766(next_physical, specs, next_context, registry)
                .is_err()
        {
            return Err("historical capsule continuity requires valid stable-Γ Bag Union images");
        }
        fn capsules<'a>(
            bytes: &'a [u8],
        ) -> Result<std::collections::BTreeMap<(u64, u128, u64, u64, u64), &'a [u8]>, &'static str>
        {
            let mut result = std::collections::BTreeMap::new();
            let end = bytes.len().checked_sub(32).ok_or("invalid causal image")?;
            let count = usize::try_from(u64::from_le_bytes(
                bytes
                    .get(72..80)
                    .ok_or("missing event count")?
                    .try_into()
                    .map_err(|_| "invalid count")?,
            ))
            .map_err(|_| "event count overflow")?;
            let mut offset = 80usize;
            for _ in 0..count {
                let event = bytes
                    .get(offset..offset.checked_add(49).ok_or("event overflow")?)
                    .filter(|_| offset + 49 <= end)
                    .ok_or("truncated event")?;
                let num = |start: usize| {
                    u64::from_le_bytes(
                        event[start..start + 8]
                            .try_into()
                            .expect("checked event length"),
                    )
                };
                let key = (
                    num(0),
                    u128::from_le_bytes(event[8..24].try_into().map_err(|_| "relation")?),
                    num(24),
                    num(32),
                    num(40),
                );
                offset += 49;
                if event[48] == 1 {
                    let len = usize::try_from(u64::from_le_bytes(
                        bytes
                            .get(offset..offset + 8)
                            .ok_or("payload length")?
                            .try_into()
                            .map_err(|_| "payload length")?,
                    ))
                    .map_err(|_| "payload overflow")?;
                    offset += 8;
                    let payload = bytes
                        .get(offset..offset.checked_add(len).ok_or("payload overflow")?)
                        .filter(|_| offset + len <= end)
                        .ok_or("payload truncated")?;
                    if result.insert(key, payload).is_some() {
                        return Err("duplicate historical capsule identity");
                    }
                    offset += len;
                }
            }
            if offset != end {
                return Err("unexpected causal image tail");
            }
            Ok(result)
        }
        let mut shared = 0usize;
        for (old, new) in self.images.iter().zip(&next.images) {
            if old.materialization != new.materialization {
                return Err("historical capsule materialization changed");
            }
            let previous = capsules(&old.bytes)?;
            for (identity, payload) in capsules(&new.bytes)? {
                if let Some(original) = previous.get(&identity) {
                    if *original != payload {
                        return Err("historical capsule changed across publication domains");
                    }
                    shared += 1;
                }
            }
        }
        Ok(shared)
    }

    /// For a new checkpoint whose two distinct Bag sources have *identical*
    /// native Physical bytes and Γ, the complete chronological 415 body is
    /// invariant. Publication-domain and live source-epoch headers may change;
    /// event identity, rank, historical source epoch and exact payload may not.
    /// This closes the rekey/omission gap in shared-event-only continuity, but
    /// does not authenticate an initial untrusted historical issuer.
    pub fn certify_unchanged_union_history769(
        &self,
        next: &Self,
        source_physical: &DurablePhysicalCheckpointImage,
        next_physical: &DurablePhysicalCheckpointImage,
        specs: &[DurableMaterializationSpec],
        source_context: &kernel_schema::SemanticContext,
        next_context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<usize, &'static str> {
        if source_physical.revision > next_physical.revision
            || source_context != next_context
            || self
                .audit_rowbearing_bag_union766(source_physical, specs, source_context, registry)
                .is_err()
            || next
                .audit_rowbearing_bag_union766(next_physical, specs, next_context, registry)
                .is_err()
        {
            return Err("unchanged Union chronology requires valid equal-Γ 415 images");
        }
        for spec in specs {
            for relation in Self::rowfree_bag_union_sources765(&spec.query, source_context)
                .ok_or("unchanged Union chronology needs distinct Bag sources")?
            {
                let source = source_physical
                    .relations
                    .iter()
                    .find(|entry| entry.relation == relation)
                    .ok_or("old Union Physical relation is missing")?;
                let head = next_physical
                    .relations
                    .iter()
                    .find(|entry| entry.relation == relation)
                    .ok_or("new Union Physical relation is missing")?;
                if source.bytes != head.bytes {
                    return Err("unchanged Union chronology has changed native Physical bytes");
                }
            }
        }
        struct Cursor<'a> {
            bytes: &'a [u8],
            offset: usize,
            end: usize,
            remaining: usize,
        }
        impl<'a> Cursor<'a> {
            fn new(bytes: &'a [u8]) -> Result<Self, &'static str> {
                let end = bytes.len().checked_sub(32).ok_or("missing 415 digest")?;
                let count = usize::try_from(u64::from_le_bytes(
                    bytes
                        .get(72..80)
                        .ok_or("missing 415 count")?
                        .try_into()
                        .map_err(|_| "bad 415 count")?,
                ))
                .map_err(|_| "415 count overflow")?;
                Ok(Self {
                    bytes,
                    offset: 80,
                    end,
                    remaining: count,
                })
            }
            fn next(&mut self) -> Result<Option<(&'a [u8], Option<&'a [u8]>)>, &'static str> {
                if self.remaining == 0 {
                    return Ok(None);
                }
                self.remaining -= 1;
                let stop = self
                    .offset
                    .checked_add(49)
                    .ok_or("415 event offset overflow")?;
                let event = self
                    .bytes
                    .get(self.offset..stop)
                    .filter(|_| stop <= self.end)
                    .ok_or("415 event is truncated")?;
                self.offset = stop;
                let row = if event[48] == 1 {
                    let length_end = self.offset.checked_add(8).ok_or("415 length overflow")?;
                    let length = usize::try_from(u64::from_le_bytes(
                        self.bytes
                            .get(self.offset..length_end)
                            .filter(|_| length_end <= self.end)
                            .ok_or("415 historical size missing")?
                            .try_into()
                            .map_err(|_| "bad historical size")?,
                    ))
                    .map_err(|_| "415 historical size overflow")?;
                    self.offset = length_end;
                    let row_end = self
                        .offset
                        .checked_add(length)
                        .ok_or("415 payload overflow")?;
                    let row = self
                        .bytes
                        .get(self.offset..row_end)
                        .filter(|_| row_end <= self.end)
                        .ok_or("415 historical row is truncated")?;
                    self.offset = row_end;
                    Some(row)
                } else {
                    None
                };
                Ok(Some((event, row)))
            }
            fn finished(&self) -> bool {
                self.remaining == 0 && self.offset == self.end
            }
        }
        let mut certified = 0usize;
        for (old, new) in self.images.iter().zip(&next.images) {
            if old.materialization != new.materialization
                || old.bytes.get(32..40) != new.bytes.get(32..40)
            {
                return Err("unchanged Union next-event counter or ID changed");
            }
            let mut before = Cursor::new(&old.bytes)?;
            let mut after = Cursor::new(&new.bytes)?;
            loop {
                match (before.next()?, after.next()?) {
                    (Some((source, old_row)), Some((head, new_row))) => {
                        if source[0..24] != head[0..24]
                            || source[32..49] != head[32..49]
                            || old_row != new_row
                        {
                            return Err(
                                "unchanged Union event identity or historical payload changed",
                            );
                        }
                        if source[48] == 1 {
                            if source[24..32] != head[24..32] {
                                return Err("historical Union source epoch was rewritten");
                            }
                        } else if source[24..32] != source_physical.revision.raw().to_le_bytes()
                            || head[24..32] != next_physical.revision.raw().to_le_bytes()
                        {
                            return Err("live Union event was not lifted to the new epoch");
                        }
                        certified += 1;
                    }
                    (None, None) => break,
                    _ => return Err("unchanged Union dropped or invented causal events"),
                }
            }
            if !before.finished() || !after.finished() {
                return Err("415 event body has an unexpected tail");
            }
        }
        Ok(certified)
    }

    /// Preserve an already published Bag Union when unrelated materialization
    /// registrations change. Identity is the unchanged (id, query) pair; a
    /// whole-spec-vector comparison would let an unrelated add/remove bypass
    /// the unchanged-native chronology certificate.
    ///
    /// This does not authenticate first issuance or a deliberate replacement
    /// of the materialization identity. Changed source Physical is outside the
    /// complete-history invariant and remains governed by separate proofs.
    pub fn certify_retained_union_history771(
        &self,
        next: &Self,
        source_physical: &DurablePhysicalCheckpointImage,
        next_physical: &DurablePhysicalCheckpointImage,
        source_specs: &[DurableMaterializationSpec],
        next_specs: &[DurableMaterializationSpec],
        source_context: &kernel_schema::SemanticContext,
        next_context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<usize, &'static str> {
        let mut covered = 0usize;
        for old_spec in source_specs {
            let Some(new_spec) = next_specs.iter().find(|spec| spec.id == old_spec.id) else {
                continue;
            };
            let Some(sources) = Self::rowfree_bag_union_sources765(&old_spec.query, source_context)
            else {
                continue;
            };
            let Some(old_image) = self
                .images
                .iter()
                .find(|image| image.materialization == old_spec.id)
            else {
                continue;
            };
            let old = Self {
                revision: self.revision,
                schema_revision: self.schema_revision,
                physical_digest: self.physical_digest,
                images: vec![old_image.clone()],
            };
            let singleton = std::slice::from_ref(old_spec);
            if old
                .audit_rowbearing_bag_union766(source_physical, singleton, source_context, registry)
                .is_err()
            {
                continue;
            }
            if new_spec.query != old_spec.query || source_context != next_context {
                return Err(
                    "retained historical Union identity changed without a native causal reissuance proof",
                );
            }
            let unchanged_native = sources.iter().all(|relation| {
                source_physical
                    .relations
                    .iter()
                    .find(|image| image.relation == *relation)
                    .is_some_and(|image| {
                        next_physical
                            .relations
                            .iter()
                            .find(|candidate| candidate.relation == *relation)
                            .is_some_and(|candidate| candidate.bytes == image.bytes)
                    })
            });
            let Some(new_image) = next
                .images
                .iter()
                .find(|image| image.materialization == old_spec.id)
            else {
                return Err("retained historical Union lost its causal output image");
            };
            let new = Self {
                revision: next.revision,
                schema_revision: next.schema_revision,
                physical_digest: next.physical_digest,
                images: vec![new_image.clone()],
            };
            if unchanged_native {
                covered += old.certify_unchanged_union_history769(
                    &new,
                    source_physical,
                    next_physical,
                    singleton,
                    source_context,
                    next_context,
                    registry,
                )?;
            } else {
                new.audit_rowbearing_bag_union766(next_physical, singleton, next_context, registry)
                    .map_err(|_| "retained historical Union lost its row-bearing causal source")?;
                covered += old.certify_shared_historical_union_capsules768(
                    &new,
                    source_physical,
                    next_physical,
                    singleton,
                    source_context,
                    next_context,
                    registry,
                )?;
            }
        }
        Ok(covered)
    }

    /// Rebinds only the *read-only candidate* of an original row-bearing
    /// Union checkpoint. Historical event revisions and payloads remain exact.
    /// No generation or trusted native owner is changed by this method.
    pub fn candidate_rebind_rowbearing_bag_union766(
        &self,
        original: &DurablePhysicalCheckpointImage,
        head: &DurablePhysicalCheckpointImage,
        specs: &[DurableMaterializationSpec],
        source_context: &kernel_schema::SemanticContext,
        head_context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, &'static str> {
        let old_count =
            self.audit_rowbearing_bag_union766(original, specs, source_context, registry)?;
        head.validate()?;
        if head.revision <= original.revision
            || source_context.environment != head_context.environment
            || original.schema_revision != source_context.schema.revision
            || head.schema_revision != head_context.schema.revision
        {
            return Err("row-bearing Union rebind changes Γ or checkpoint chronology");
        }
        for spec in specs {
            for relation in Self::rowfree_bag_union_sources765(&spec.query, source_context)
                .ok_or("unsupported row-bearing Union query")?
            {
                if source_context.schema.relation(relation)
                    != head_context.schema.relation(relation)
                    || original
                        .relations
                        .iter()
                        .find(|r| r.relation == relation)
                        .is_none_or(|r| {
                            head.relations.iter().find(|h| h.relation == relation) != Some(r)
                        })
                {
                    return Err("row-bearing Union scanned Physical owner changed");
                }
            }
            spec.query
                .typecheck(head_context, registry)
                .map_err(|_| "row-bearing Union head query fails typecheck")?;
        }
        let domain = Self::domain416(head);
        let mut rebound = Self {
            revision: head.revision,
            schema_revision: head.schema_revision,
            physical_digest: Self::physical_digest416(head),
            images: self.images.clone(),
        };
        for (spec, image) in specs.iter().zip(&mut rebound.images) {
            let bytes = &mut image.bytes;
            bytes[24..32].copy_from_slice(&head.revision.raw().to_le_bytes());
            bytes[40..72].copy_from_slice(&domain);
            let count = usize::try_from(u64::from_le_bytes(
                bytes[72..80]
                    .try_into()
                    .map_err(|_| "bad 415 candidate count")?,
            ))
            .map_err(|_| "415 candidate count overflow")?;
            let mut offset = 80usize;
            let body_end = bytes.len() - 32;
            for _ in 0..count {
                if offset.checked_add(49).is_none_or(|end| end > body_end) {
                    return Err("415 rebound event truncated");
                }
                let flag = bytes[offset + 48];
                if flag == 0 {
                    bytes[offset + 24..offset + 32]
                        .copy_from_slice(&head.revision.raw().to_le_bytes());
                }
                offset += 49;
                if flag == 1 {
                    if offset.checked_add(8).is_none_or(|end| end > body_end) {
                        return Err("415 rebound row length missing");
                    }
                    let size = usize::try_from(u64::from_le_bytes(
                        bytes[offset..offset + 8]
                            .try_into()
                            .map_err(|_| "bad rebound row size")?,
                    ))
                    .map_err(|_| "rebound row size overflow")?;
                    offset = offset
                        .checked_add(8)
                        .and_then(|at| at.checked_add(size))
                        .filter(|end| *end <= body_end)
                        .ok_or("415 rebound row truncated")?;
                }
            }
            if offset != body_end {
                return Err("415 rebound body size differs");
            }
            let result_type = spec
                .query
                .typecheck(head_context, registry)
                .map_err(|_| "row-bearing Union rebound query type invalid")?;
            let binding = format!("{:?}", (&spec.query, &result_type));
            let mut hash = Sha256::new();
            hash.update(b"CFMD/causal-order-checkpoint/1123/v1");
            hash.update(domain);
            hash.update(spec.id.raw().to_le_bytes());
            hash.update(head.revision.raw().to_le_bytes());
            hash.update(&bytes[32..40]);
            hash.update((binding.len() as u64).to_le_bytes());
            hash.update(binding.as_bytes());
            hash.update(&bytes[72..80]);
            hash.update(&bytes[80..body_end]);
            bytes[body_end..].copy_from_slice(&hash.finalize());
        }
        if rebound.audit_rowbearing_bag_union766(head, specs, head_context, registry)? != old_count
        {
            return Err("415 rebind lost historical source rows");
        }
        Ok(rebound)
    }

    /// Verify a historical, row-free Union 415 image at the *original* 416
    /// domain. This validates syntax, order, full SHA-256 and source epochs,
    /// but is NOT an admission certificate: a native issuer still has to
    /// independently prove each event's B1 membership and completeness.
    pub fn certify_rowfree_bag_union765(
        &self,
        physical: &DurablePhysicalCheckpointImage,
        specs: &[DurableMaterializationSpec],
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), &'static str> {
        self.validate416(physical, specs)?;
        if specs.is_empty() || specs.len() != self.images.len() {
            return Err("row-free Union image coverage is incomplete");
        }
        for (spec, image) in specs.iter().zip(&self.images) {
            let [left, right] = Self::rowfree_bag_union_sources765(&spec.query, context)
                .ok_or("not a distinct-source Bag Union")?;
            let result_type = spec
                .query
                .typecheck(context, registry)
                .map_err(|_| "Bag Union cannot typecheck under pinned context")?;
            if !matches!(
                result_type.semantics,
                kernel_schema::RelationSemantics::Bag { .. }
            ) || spec.id != image.materialization
                || image.bytes.len() < 112
            {
                return Err("Bag Union source image has invalid type or ID");
            }
            let bytes = &image.bytes;
            let count = usize::try_from(u64::from_le_bytes(
                bytes[72..80]
                    .try_into()
                    .map_err(|_| "bad Union event count")?,
            ))
            .map_err(|_| "Union event count overflow")?;
            if count.checked_mul(49).and_then(|n| n.checked_add(112)) != Some(bytes.len()) {
                return Err("Union image contains historical rows or truncated events");
            }
            let next_event = u64::from_le_bytes(
                bytes[32..40]
                    .try_into()
                    .map_err(|_| "bad Union next event")?,
            );
            let query_binding = format!("{:?}", (&spec.query, &result_type));
            let mut integrity = Sha256::new();
            integrity.update(b"CFMD/causal-order-checkpoint/1123/v1");
            integrity.update(Self::domain416(physical));
            integrity.update(spec.id.raw().to_le_bytes());
            integrity.update(self.revision.raw().to_le_bytes());
            integrity.update(next_event.to_le_bytes());
            integrity.update((query_binding.len() as u64).to_le_bytes());
            integrity.update(query_binding.as_bytes());
            integrity.update((count as u64).to_le_bytes());
            let mut previous = None;
            let mut unique = std::collections::BTreeSet::new();
            for event in bytes[80..bytes.len() - 32].chunks_exact(49) {
                let seq =
                    u64::from_le_bytes(event[0..8].try_into().map_err(|_| "bad Union sequence")?);
                let source =
                    u128::from_le_bytes(event[8..24].try_into().map_err(|_| "bad Union source")?);
                let revision = u64::from_le_bytes(
                    event[24..32]
                        .try_into()
                        .map_err(|_| "bad Union source revision")?,
                );
                let slot =
                    u64::from_le_bytes(event[32..40].try_into().map_err(|_| "bad Union slot")?);
                let generation = u64::from_le_bytes(
                    event[40..48]
                        .try_into()
                        .map_err(|_| "bad Union generation")?,
                );
                if previous.is_some_and(|old| old >= seq)
                    || seq >= next_event
                    || (source != left.raw() && source != right.raw())
                    || revision != self.revision.raw()
                    || event[48] != 0
                    || !unique.insert((source, slot, generation))
                {
                    return Err("Union has an inadmissible chronological event");
                }
                previous = Some(seq);
                integrity.update(event);
            }
            if integrity.finalize().as_slice() != &bytes[bytes.len() - 32..] {
                return Err("Union 415 integrity mismatch");
            }
        }
        Ok(())
    }

    /// Only a transport of an already-certified 415 chronology: no new event
    /// sequence is issued and no historical row is materialized. It remains
    /// a read-only candidate until a separate native B1 occurrence oracle
    /// authenticates all source and head handles at publication admission.
    pub fn candidate_rebind_rowfree_bag_union765(
        &self,
        original: &DurablePhysicalCheckpointImage,
        head: &DurablePhysicalCheckpointImage,
        specs: &[DurableMaterializationSpec],
        source_context: &kernel_schema::SemanticContext,
        head_context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, &'static str> {
        self.certify_rowfree_bag_union765(original, specs, source_context, registry)?;
        head.validate()?;
        if head.revision <= original.revision
            || original.schema_revision != source_context.schema.revision
            || head.schema_revision != head_context.schema.revision
        {
            return Err("Union rebind requires increasing canonical source/head revisions");
        }
        if source_context.environment != head_context.environment {
            return Err("Union semantic environment drifted");
        }
        for spec in specs {
            for relation in Self::rowfree_bag_union_sources765(&spec.query, source_context)
                .ok_or("unsupported Union input")?
            {
                if source_context.schema.relation(relation)
                    != head_context.schema.relation(relation)
                    || original
                        .relations
                        .iter()
                        .find(|image| image.relation == relation)
                        .is_none_or(|image| {
                            head.relations
                                .iter()
                                .find(|other| other.relation == relation)
                                != Some(image)
                        })
                {
                    return Err("Union native source was not physically preserved");
                }
            }
            spec.query
                .typecheck(head_context, registry)
                .map_err(|_| "Union does not typecheck at head")?;
        }
        let domain = Self::domain416(head);
        let mut rebound = Self {
            revision: head.revision,
            schema_revision: head.schema_revision,
            physical_digest: Self::physical_digest416(head),
            images: self.images.clone(),
        };
        for (spec, image) in specs.iter().zip(&mut rebound.images) {
            let bytes = &mut image.bytes;
            bytes[24..32].copy_from_slice(&head.revision.raw().to_le_bytes());
            bytes[40..72].copy_from_slice(&domain);
            let count = (bytes.len() - 112) / 49;
            let body_end = bytes.len() - 32;
            for event in bytes[80..body_end].chunks_exact_mut(49) {
                event[24..32].copy_from_slice(&head.revision.raw().to_le_bytes());
            }
            let result_type = spec
                .query
                .typecheck(head_context, registry)
                .map_err(|_| "Union head type is invalid")?;
            let query_binding = format!("{:?}", (&spec.query, &result_type));
            let mut integrity = Sha256::new();
            integrity.update(b"CFMD/causal-order-checkpoint/1123/v1");
            integrity.update(domain);
            integrity.update(spec.id.raw().to_le_bytes());
            integrity.update(head.revision.raw().to_le_bytes());
            integrity.update(&bytes[32..40]);
            integrity.update((query_binding.len() as u64).to_le_bytes());
            integrity.update(query_binding.as_bytes());
            integrity.update((count as u64).to_le_bytes());
            integrity.update(&bytes[80..bytes.len() - 32]);
            let digest: [u8; 32] = integrity.finalize().into();
            let end = bytes.len();
            bytes[end - 32..].copy_from_slice(&digest);
        }
        rebound.certify_rowfree_bag_union765(head, specs, head_context, registry)?;
        Ok(rebound)
    }

    /// Compare every original chronological Union event with independently
    /// issued source/head B1 occurrences. Each input handle must appear once;
    /// chronological event order is deliberately NOT inferred from head rows.
    /// Only the kernel-plan caller can establish the readers' native ownership.
    #[allow(clippy::too_many_arguments)]
    pub fn certify_native_rowfree_bag_union765(
        &self,
        source_physical: &DurablePhysicalCheckpointImage,
        head_physical: &DurablePhysicalCheckpointImage,
        specs: &[DurableMaterializationSpec],
        source_revision: &kernel_revision::Revision,
        head_revision: &kernel_revision::Revision,
        registry: &kernel_semantics::SemanticRegistry,
        source_b1: &dyn crate::SourceIssuedCheckpointRows,
        head_b1: &dyn crate::SourceIssuedCheckpointRows,
    ) -> Result<Self, &'static str> {
        let invalid = "Union native B1 chronology, rows or issuer differ";
        let candidate = self.candidate_rebind_rowfree_bag_union765(
            source_physical,
            head_physical,
            specs,
            source_revision.semantic_context(),
            head_revision.semantic_context(),
            registry,
        )?;
        if source_revision.id() != self.revision
            || head_revision.id() != candidate.revision
            || source_b1.source_revision() != source_revision.id()
            || head_b1.source_revision() != head_revision.id()
            || source_b1.semantic_context() != source_revision.semantic_context()
            || head_b1.semantic_context() != head_revision.semantic_context()
            || source_b1
                .certify_physical_image762(source_physical)
                .is_err()
            || head_b1.certify_physical_image762(head_physical).is_err()
        {
            return Err(invalid);
        }
        for (spec, image) in specs.iter().zip(&self.images) {
            let relations =
                Self::rowfree_bag_union_sources765(&spec.query, source_revision.semantic_context())
                    .ok_or(invalid)?;
            let mut expected = std::collections::BTreeSet::new();
            for relation in relations {
                let source_rows = source_revision
                    .state()
                    .model
                    .relations
                    .get_shared(&relation)
                    .ok_or(invalid)?;
                let head_rows = head_revision
                    .state()
                    .model
                    .relations
                    .get_shared(&relation)
                    .ok_or(invalid)?;
                if source_rows != head_rows {
                    return Err(invalid);
                }
                let mut first_order = Vec::new();
                for reader in [source_b1, head_b1] {
                    let mut count = 0usize;
                    let mut order = Vec::new();
                    reader
                        .visit_occurrences(relation, &mut |handle, row| {
                            if source_rows
                                .get(count)
                                .is_none_or(|value| value.as_slice() != row)
                            {
                                return Err(crate::runtime::DurabilityError::Protocol {
                                    offset: 0,
                                    reason: "Union B1 native row mismatch",
                                });
                            }
                            order.push(handle);
                            count += 1;
                            Ok(())
                        })
                        .map_err(|_| invalid)?;
                    if count != source_rows.len() {
                        return Err(invalid);
                    }
                    let mut handle_index = 0usize;
                    reader
                        .visit_handles(relation, &mut |handle| {
                            if order.get(handle_index) != Some(&handle) {
                                return Err(crate::runtime::DurabilityError::Protocol {
                                    offset: 0,
                                    reason: "Union B1 separate handle traversal mismatch",
                                });
                            }
                            handle_index += 1;
                            Ok(())
                        })
                        .map_err(|_| invalid)?;
                    if handle_index != count {
                        return Err(invalid);
                    }
                    if first_order.is_empty() {
                        first_order = order;
                    } else if first_order != order {
                        return Err(invalid);
                    }
                }
                for handle in first_order {
                    if !expected.insert((relation.raw(), handle.slot, handle.generation)) {
                        return Err(invalid);
                    }
                }
            }
            for event in image.bytes[80..image.bytes.len() - 32].chunks_exact(49) {
                let relation = u128::from_le_bytes(event[8..24].try_into().map_err(|_| invalid)?);
                let slot = usize::try_from(u64::from_le_bytes(
                    event[32..40].try_into().map_err(|_| invalid)?,
                ))
                .map_err(|_| invalid)?;
                let generation = u64::from_le_bytes(event[40..48].try_into().map_err(|_| invalid)?);
                if !expected.remove(&(relation, slot, generation)) {
                    return Err(invalid);
                }
            }
            if !expected.is_empty() {
                return Err(invalid);
            }
        }
        Ok(candidate)
    }

    /// An identity Bag scan issued from B1 carries no historical raw row:
    /// every event is an ordered current B1 handle at the archived checkpoint.
    /// A higher layer must independently compare exact source/head B1 owners
    /// before using this as a selective retention admission certificate.
    pub fn certify_b1_identity_checkpoint761(
        &self,
        physical: &DurablePhysicalCheckpointImage,
        specs: &[DurableMaterializationSpec],
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), &'static str> {
        self.validate416(physical, specs)?;
        if specs.len() != self.images.len() || specs.is_empty() {
            return Err("B1 identity coverage must be complete");
        }
        for (spec, image) in specs.iter().zip(&self.images) {
            let relation = Self::b1_identity_scan_source761(&spec.query, context)
                .ok_or("not an identity Bag scan")?;
            if spec.id != image.materialization || image.bytes.len() < 112 {
                return Err("B1 identity issuer does not match its registered scan");
            }
            let bytes = &image.bytes;
            let count =
                u64::from_le_bytes(bytes[72..80].try_into().map_err(|_| "bad image count")?);
            let count = usize::try_from(count).map_err(|_| "image count overflow")?;
            if count.checked_mul(49).and_then(|n| n.checked_add(112)) != Some(bytes.len())
                || u64::from_le_bytes(bytes[32..40].try_into().map_err(|_| "bad next event")?)
                    != count as u64
            {
                return Err("B1 issuer contains historical payload or missing events");
            }
            let result_type = spec
                .query
                .typecheck(context, registry)
                .map_err(|_| "B1 identity scan does not typecheck under pinned context")?;
            let query_binding = format!("{:?}", (&spec.query, &result_type));
            let mut integrity = Sha256::new();
            integrity.update(b"CFMD/causal-order-checkpoint/1123/v1");
            integrity.update(Self::domain416(physical));
            integrity.update(spec.id.raw().to_le_bytes());
            integrity.update(self.revision.raw().to_le_bytes());
            integrity.update((count as u64).to_le_bytes());
            integrity.update((query_binding.len() as u64).to_le_bytes());
            integrity.update(query_binding.as_bytes());
            integrity.update((count as u64).to_le_bytes());
            for (index, event) in bytes[80..bytes.len() - 32].chunks_exact(49).enumerate() {
                if u64::from_le_bytes(event[0..8].try_into().map_err(|_| "bad sequence")?)
                    != index as u64
                    || u128::from_le_bytes(
                        event[8..24].try_into().map_err(|_| "bad source relation")?,
                    ) != relation.raw()
                    || u64::from_le_bytes(event[24..32].try_into().map_err(|_| "bad source epoch")?)
                        != self.revision.raw()
                    || event[48] != 0
                {
                    return Err("B1 identity image has noncurrent or historical events");
                }
                integrity.update(event);
            }
            if &integrity.finalize()[..] != &bytes[bytes.len() - 32..] {
                return Err("B1 identity causal output integrity mismatch");
            }
        }
        Ok(())
    }

    #[must_use]
    pub fn requires_output_image_for_query416(
        query: &kernel_query::RelExpr,
        context: &kernel_schema::SemanticContext,
    ) -> bool {
        Self::head_owned_set_source416(query, context).is_none()
    }

    pub fn certify_required_coverage416(
        &self,
        physical: &DurablePhysicalCheckpointImage,
        specs: &[DurableMaterializationSpec],
        context: &kernel_schema::SemanticContext,
    ) -> Result<(), &'static str> {
        self.validate_typed1177(physical, specs, context)?;
        let required = specs
            .iter()
            .filter(|spec| Self::requires_output_image_for_query416(&spec.query, context))
            .collect::<Vec<_>>();
        if self.images.len() != required.len()
            || required.iter().any(|spec| {
                !self
                    .images
                    .iter()
                    .any(|image| image.materialization == spec.id)
            })
        {
            return Err("causal checkpoint has incomplete or extraneous materialization coverage");
        }
        Ok(())
    }

    pub fn validate_typed1177(
        &self,
        physical: &DurablePhysicalCheckpointImage,
        specs: &[DurableMaterializationSpec],
        context: &kernel_schema::SemanticContext,
    ) -> Result<(), &'static str> {
        self.validate416(physical, specs)?;
        if physical.schema_revision != context.schema.revision {
            return Err("causal checkpoint semantic context mismatch");
        }
        for image in &self.images {
            if image.bytes.starts_with(b"CFSF1121") {
                let spec = specs
                    .iter()
                    .find(|spec| spec.id == image.materialization)
                    .ok_or("typed Factor Set image has no query")?;
                Self::certify_set_result1177(&spec.query, context)?;
            } else if image.is_key_product1136() {
                let spec = specs
                    .iter()
                    .find(|spec| spec.id == image.materialization)
                    .ok_or("typed key product image has no query")?;
                Self::certify_key_product1187(&spec.query, context)?;
            }
        }
        Ok(())
    }

    /// A typed, source-relative Γ/Anti image. It is deliberately not a Bag
    /// event stream: the importer must independently recompile the shared
    /// physical Γ frame and compare the entire encoding before admission.
    pub fn issue_gamma_pair_image799(
        physical: &DurablePhysicalCheckpointImage,
        materialization: MaterializationId,
        query: &kernel_query::RelExpr,
        peer: MaterializationId,
        is_anti: bool,
        anti_count: usize,
        gamma_count: u128,
    ) -> Result<DurableCausalOutputImage416, &'static str> {
        let anti = u64::try_from(anti_count).map_err(|_| "Γ Anti count overflows u64")?;
        let mut bytes = Vec::with_capacity(145);
        bytes.extend_from_slice(b"CFGP7991");
        bytes.extend_from_slice(&materialization.raw().to_le_bytes());
        bytes.extend_from_slice(&physical.revision.raw().to_le_bytes());
        bytes.extend_from_slice(&0_u64.to_le_bytes());
        bytes.extend_from_slice(&Self::domain416(physical));
        bytes.extend_from_slice(&peer.raw().to_le_bytes());
        bytes.extend_from_slice(&anti.to_le_bytes());
        bytes.extend_from_slice(&gamma_count.to_le_bytes());
        bytes.push(u8::from(is_anti));
        let mut hash = Sha256::new();
        hash.update(b"CFMD/typed-gamma-pair/799/v1");
        hash.update(&bytes);
        hash.update(format!("{query:?}").as_bytes());
        bytes.extend_from_slice(&hash.finalize());
        Ok(DurableCausalOutputImage416 {
            materialization,
            bytes,
        })
    }

    /// A retained global Count over an admitted join tree or direct AntiJoin
    /// has no chronological event stream.
    /// The importer compares the retained sufficient statistic with this
    /// source-bound certificate after independent native producer admission.
    pub fn issue_global_join_count_image1118(
        physical: &DurablePhysicalCheckpointImage,
        materialization: MaterializationId,
        query: &kernel_query::RelExpr,
        count: i64,
    ) -> Result<DurableCausalOutputImage416, &'static str> {
        use kernel_query::{AggregateSpec, RelExpr};
        fn join_tree(input: &RelExpr) -> bool {
            match input {
                RelExpr::Scan(_) => true,
                RelExpr::JoinEq { left, right, .. } => join_tree(left) && join_tree(right),
                _ => false,
            }
        }
        let input_supported = |input: &RelExpr| match input {
            RelExpr::JoinEq { .. } => join_tree(input),
            RelExpr::AntiJoin { left, right, .. } => matches!(
                (left.as_ref(), right.as_ref()),
                (RelExpr::Scan(_), RelExpr::Scan(_))
            ),
            _ => false,
        };
        if count < 0
            || !matches!(query, RelExpr::Group { input, group_columns, group_equivalences, aggregate: AggregateSpec::Count { .. } }
            if group_columns.is_empty() && group_equivalences.is_empty() && input_supported(input))
        {
            return Err("typed global Count has invalid query or value");
        }
        let mut bytes = Vec::with_capacity(112);
        bytes.extend_from_slice(b"CFGC1118");
        bytes.extend_from_slice(&materialization.raw().to_le_bytes());
        bytes.extend_from_slice(&physical.revision.raw().to_le_bytes());
        bytes.extend_from_slice(&0_u64.to_le_bytes());
        bytes.extend_from_slice(&Self::domain416(physical));
        bytes.extend_from_slice(&count.to_le_bytes());
        let mut hash = Sha256::new();
        hash.update(b"CFMD/typed-global-join-count/1118/v1");
        hash.update(&bytes);
        hash.update(format!("{query:?}").as_bytes());
        bytes.extend_from_slice(&hash.finalize());
        Ok(DurableCausalOutputImage416 {
            materialization,
            bytes,
        })
    }

    /// Recovery independently seeds the selected producer and compares this image.
    pub fn issue_factor_set_image1121(
        physical: &DurablePhysicalCheckpointImage,
        materialization: MaterializationId,
        query: &kernel_query::RelExpr,
        context: &kernel_schema::SemanticContext,
        digest: [u8; 32],
    ) -> Result<DurableCausalOutputImage416, &'static str> {
        if physical.schema_revision != context.schema.revision {
            return Err("Factor Set semantic context mismatch");
        }
        Self::certify_set_result1177(query, context)?;
        Self::encode_set_image1177(physical, materialization, query, digest)
    }

    fn certify_set_result1177(
        query: &kernel_query::RelExpr,
        context: &kernel_schema::SemanticContext,
    ) -> Result<(), &'static str> {
        if kernel_query::WorkloadSelectedObservationPlan::set_result1177(query, context)
            != Some(true)
            || Self::head_owned_set_source416(query, context).is_some()
        {
            return Err("typed Factor Set has invalid result or HEAD owner");
        }
        Ok(())
    }

    fn encode_set_image1177(
        physical: &DurablePhysicalCheckpointImage,
        materialization: MaterializationId,
        query: &kernel_query::RelExpr,
        digest: [u8; 32],
    ) -> Result<DurableCausalOutputImage416, &'static str> {
        let mut bytes = Vec::with_capacity(136);
        bytes.extend_from_slice(b"CFSF1121");
        bytes.extend_from_slice(&materialization.raw().to_le_bytes());
        bytes.extend_from_slice(&physical.revision.raw().to_le_bytes());
        bytes.extend_from_slice(&0_u64.to_le_bytes());
        bytes.extend_from_slice(&Self::domain416(physical));
        bytes.extend_from_slice(&digest);
        let mut hash = Sha256::new();
        hash.update(b"CFMD/typed-factor-set/1121/v1");
        hash.update(&bytes);
        hash.update(format!("{query:?}").as_bytes());
        bytes.extend_from_slice(&hash.finalize());
        Ok(DurableCausalOutputImage416 {
            materialization,
            bytes,
        })
    }

    /// A pristine AntiJoin/Difference B1 baseline has no historical event records.
    /// The runtime must independently prove both pinned source orders and the
    /// absence of retired/event ranges before issuing or admitting this image.
    pub fn issue_pristine_bag_baseline1125(
        physical: &DurablePhysicalCheckpointImage,
        materialization: MaterializationId,
        query: &kernel_query::RelExpr,
        frontier: u64,
        order_digest: [u8; 32],
    ) -> Result<DurableCausalOutputImage416, &'static str> {
        use kernel_query::RelExpr;
        let (left, right) = match query {
            RelExpr::AntiJoin { left, right, .. } | RelExpr::Difference { left, right } => {
                (left, right)
            }
            _ => return Err("invalid pristine Bag query"),
        };
        if !matches!(
            (left.as_ref(), right.as_ref()),
            (RelExpr::Scan(_), RelExpr::Scan(_))
        ) {
            return Err("pristine Bag baseline requires direct sources");
        }
        let mut bytes = Vec::with_capacity(136);
        bytes.extend_from_slice(b"CFBL1125");
        bytes.extend_from_slice(&materialization.raw().to_le_bytes());
        bytes.extend_from_slice(&physical.revision.raw().to_le_bytes());
        bytes.extend_from_slice(&frontier.to_le_bytes());
        bytes.extend_from_slice(&Self::domain416(physical));
        bytes.extend_from_slice(&order_digest);
        let mut hash = Sha256::new();
        hash.update(b"CFMD/pristine-bag-baseline/1125/v1");
        hash.update(&bytes);
        hash.update(format!("{query:?}").as_bytes());
        bytes.extend_from_slice(&hash.finalize());
        Ok(DurableCausalOutputImage416 {
            materialization,
            bytes,
        })
    }

    /// A single-key Bag product: the runtime certifies leaf provenance,
    /// geometry and historical source authority against the typed query.
    pub fn issue_key_product1187(
        physical: &DurablePhysicalCheckpointImage,
        materialization: MaterializationId,
        query: &kernel_query::RelExpr,
        context: &kernel_schema::SemanticContext,
        frontier: u64,
        payload: &[u8],
    ) -> Result<DurableCausalOutputImage416, &'static str> {
        if physical.schema_revision != context.schema.revision {
            return Err("key product semantic context mismatch");
        }
        Self::certify_key_product1187(query, context)?;
        Self::encode_key_product1187(physical, materialization, query, frontier, payload)
    }

    fn certify_key_product1187(
        query: &kernel_query::RelExpr,
        context: &kernel_schema::SemanticContext,
    ) -> Result<(), &'static str> {
        if kernel_query::WorkloadSelectedObservationPlan::set_result1177(query, context)
            != Some(false)
            || kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(query, context)
                .is_none()
        {
            return Err("typed key product has invalid result or producer");
        }
        Ok(())
    }

    /// Format encoder only. Semantic admission is performed against the pinned
    /// context and the independent runtime reconstruction, not this checksum.
    pub fn encode_key_product1187(
        physical: &DurablePhysicalCheckpointImage,
        materialization: MaterializationId,
        query: &kernel_query::RelExpr,
        frontier: u64,
        payload: &[u8],
    ) -> Result<DurableCausalOutputImage416, &'static str> {
        if payload.len() < 16
            || payload
                .len()
                .checked_add(104)
                .is_none_or(|size| size > MAX_IMAGE_BYTES)
        {
            return Err("invalid key product Bag payload");
        }
        let mut bytes = Vec::with_capacity(104 + payload.len());
        bytes.extend_from_slice(KEY_PRODUCT_MAGIC);
        bytes.extend_from_slice(&materialization.raw().to_le_bytes());
        bytes.extend_from_slice(&physical.revision.raw().to_le_bytes());
        bytes.extend_from_slice(&frontier.to_le_bytes());
        bytes.extend_from_slice(&Self::domain416(physical));
        bytes.extend_from_slice(payload);
        let mut hash = Sha256::new();
        hash.update(b"CFMD/key-product-bag/1136/v1");
        hash.update(&bytes);
        hash.update(format!("{query:?}").as_bytes());
        bytes.extend_from_slice(&hash.finalize());
        Ok(DurableCausalOutputImage416 {
            materialization,
            bytes,
        })
    }

    pub fn validate416(
        &self,
        physical: &DurablePhysicalCheckpointImage,
        specs: &[DurableMaterializationSpec],
    ) -> Result<(), &'static str> {
        crate::store::publication_io_h0009::causal_validation1167();
        physical.validate()?;
        if self.revision != physical.revision
            || self.schema_revision != physical.schema_revision
            || self.physical_digest != Self::physical_digest416(physical)
        {
            return Err("causal checkpoint is not bound to the exact physical checkpoint image");
        }
        if self.images.len() > MAX_IMAGES {
            return Err("causal checkpoint materialization count exceeds bound");
        }
        let mut previous = None;
        let domain = Self::domain416(physical);
        for image in &self.images {
            if previous.is_some_and(|id| id >= image.materialization) {
                return Err("causal checkpoint materialization IDs are not sorted and unique");
            }
            previous = Some(image.materialization);
            if !specs.iter().any(|spec| spec.id == image.materialization) {
                return Err("causal checkpoint references an unregistered materialization");
            }
            if image.bytes.len() < 72
                || image.bytes.len() > MAX_IMAGE_BYTES
                || image.bytes[8..24] != image.materialization.raw().to_le_bytes()
                || image.bytes[24..32] != self.revision.raw().to_le_bytes()
                || image.bytes[40..72] != domain
            {
                return Err("causal checkpoint image has invalid source-bound header or domain");
            }
            if &image.bytes[..8] == b"CFGP7991" {
                let spec = specs
                    .iter()
                    .find(|spec| spec.id == image.materialization)
                    .ok_or("typed Γ image has no registered query")?;
                if image.bytes.len() != 145 || image.bytes[32..40] != [0; 8] || image.bytes[112] > 1
                {
                    return Err("typed Γ image has invalid version, kind or length");
                }
                let matching_kind = match (&spec.query, image.bytes[112]) {
                    (kernel_query::RelExpr::AntiJoin { .. }, 1) => true,
                    (
                        kernel_query::RelExpr::Group {
                            input,
                            aggregate: kernel_query::AggregateSpec::Count { .. },
                            ..
                        },
                        0,
                    ) if matches!(input.as_ref(), kernel_query::RelExpr::JoinEq { .. }) => true,
                    _ => false,
                };
                if !matching_kind {
                    return Err("typed Γ output does not correspond to an Anti/Group query");
                }
                let peer = u128::from_le_bytes(
                    image.bytes[72..88]
                        .try_into()
                        .map_err(|_| "typed Γ peer truncated")?,
                );
                let anti = u64::from_le_bytes(
                    image.bytes[88..96]
                        .try_into()
                        .map_err(|_| "typed Γ anti truncated")?,
                );
                let gamma = u128::from_le_bytes(
                    image.bytes[96..112]
                        .try_into()
                        .map_err(|_| "typed Γ count truncated")?,
                );
                let expected = Self::issue_gamma_pair_image799(
                    physical,
                    image.materialization,
                    &spec.query,
                    MaterializationId::new(peer),
                    image.bytes[112] == 1,
                    usize::try_from(anti).map_err(|_| "typed Γ count overflows usize")?,
                    gamma,
                )?;
                if expected.bytes != image.bytes {
                    return Err("typed Γ image checksum or query binding invalid");
                }
                continue;
            }
            if &image.bytes[..8] == b"CFGC1118" {
                let spec = specs
                    .iter()
                    .find(|spec| spec.id == image.materialization)
                    .ok_or("typed Count image has no registered query")?;
                if image.bytes.len() != 112 || image.bytes[32..40] != [0; 8] {
                    return Err("typed Count image has invalid version or length");
                }
                let count = i64::from_le_bytes(
                    image.bytes[72..80]
                        .try_into()
                        .map_err(|_| "typed Count truncated")?,
                );
                if Self::issue_global_join_count_image1118(
                    physical,
                    image.materialization,
                    &spec.query,
                    count,
                )? != *image
                {
                    return Err("typed Count image checksum or query binding invalid");
                }
                continue;
            }
            if &image.bytes[..8] == b"CFSF1121" {
                let spec = specs
                    .iter()
                    .find(|spec| spec.id == image.materialization)
                    .ok_or("typed Factor Set image has no registered query")?;
                if image.bytes.len() != 136 || image.bytes[32..40] != [0; 8] {
                    return Err("typed Factor Set image has invalid length or version");
                }
                let digest = image.bytes[72..104]
                    .try_into()
                    .map_err(|_| "typed Factor Set digest truncated")?;
                if Self::encode_set_image1177(physical, image.materialization, &spec.query, digest)?
                    != *image
                {
                    return Err("typed Factor Set checksum or query binding invalid");
                }
                continue;
            }
            if &image.bytes[..8] == b"CFBL1125" {
                let spec = specs
                    .iter()
                    .find(|spec| spec.id == image.materialization)
                    .ok_or("pristine Bag has no query")?;
                if image.bytes.len() != 136 {
                    return Err("pristine Bag length invalid");
                }
                let frontier = u64::from_le_bytes(
                    image.bytes[32..40]
                        .try_into()
                        .map_err(|_| "pristine Bag frontier truncated")?,
                );
                let digest = image.bytes[72..104]
                    .try_into()
                    .map_err(|_| "pristine Bag order truncated")?;
                if Self::issue_pristine_bag_baseline1125(
                    physical,
                    image.materialization,
                    &spec.query,
                    frontier,
                    digest,
                )? != *image
                {
                    return Err("pristine Bag checksum or query binding invalid");
                }
                continue;
            }
            if image.is_key_product1136() {
                let spec = specs
                    .iter()
                    .find(|spec| spec.id == image.materialization)
                    .ok_or("direct Join Bag has no query")?;
                if image.bytes.len() < 120 {
                    return Err("direct Join Bag length invalid");
                }
                let frontier = u64::from_le_bytes(
                    image.bytes[32..40]
                        .try_into()
                        .map_err(|_| "direct Join Bag frontier truncated")?,
                );
                let payload = &image.bytes[72..image.bytes.len() - 32];
                if Self::encode_key_product1187(
                    physical,
                    image.materialization,
                    &spec.query,
                    frontier,
                    payload,
                )? != *image
                {
                    return Err("direct Join Bag checksum or query binding invalid");
                }
                continue;
            }
            if &image.bytes[..8] != b"CFCO1123" {
                return Err("causal checkpoint has an unknown output image kind");
            }
        }
        for image in &self.images {
            if image.bytes.starts_with(b"CFGP7991") {
                let peer_id = MaterializationId::new(u128::from_le_bytes(
                    image.bytes[72..88].try_into().map_err(|_| "bad Γ peer")?,
                ));
                let peer = self
                    .images
                    .iter()
                    .find(|other| other.materialization == peer_id)
                    .ok_or("typed Γ image has no reciprocal peer")?;
                if peer_id == image.materialization
                    || !peer.bytes.starts_with(b"CFGP7991")
                    || peer.bytes[72..88] != image.materialization.raw().to_le_bytes()
                    || peer.bytes[88..112] != image.bytes[88..112]
                    || peer.bytes[112] == image.bytes[112]
                {
                    return Err("typed Γ pair does not share one reciprocal physical frame");
                }
            }
        }
        Ok(())
    }
}
