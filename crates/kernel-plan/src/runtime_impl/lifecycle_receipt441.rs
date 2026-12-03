// Source-issued lifecycle / Physical closure certificate.  Its issuer only
// inspects touched entity coordinates and indexed B1 typed positions; it
// never materializes a retained relation row catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SourceLifecycleReceipt441 {
    pub(crate) touched_entities: u32,
    pub(crate) removed_entities: u32,
    pub(crate) digest: [u8; 32],
}

pub(crate) fn source_lifecycle_receipt441(
    schema: &kernel_schema::Schema,
    source: kernel_model::ModelNonRelationView<'_>,
    target: kernel_model::ModelNonRelationView<'_>,
    delta: Option<&DurableModelDelta>,
    target_physical: &crate::DirectRelationSetRoot,
    source_revision: RevisionId,
    ownership_digest: [u8; 32],
) -> Result<SourceLifecycleReceipt441, PhysicalExecutionError> {
    use sha2::{Digest as _, Sha256};
    use kernel_types::EntityId;
    let invalid = || PhysicalExecutionError::InvalidRevisionTransition;
    let mut touched = BTreeSet::<EntityId>::new();
    if let Some(delta) = delta {
        touched.extend(delta.lifecycle_entities_inserted.iter().copied());
        touched.extend(delta.lifecycle_entities_removed.iter().copied());
        touched.extend(delta.lifecycle_roots_inserted.iter().copied());
        touched.extend(delta.lifecycle_roots_removed.iter().copied());
        for edge in &delta.lifecycle_keeps_alive {
            touched.insert(edge.parent);
            touched.extend(edge.inserted.iter().copied());
            touched.extend(edge.removed.iter().copied());
        }
        for carrier in &delta.carriers {
            touched.extend(carrier.inserted.iter().copied());
            touched.extend(carrier.removed.iter().copied());
        }
    }
    let mut hash = Sha256::new();
    hash.update(b"CFMD/CONT441/LIFECYCLE-B1-ROWLESS/V1");
    hash.update(source_revision.raw().to_le_bytes());
    hash.update(ownership_digest);
    hash.update(u64::try_from(touched.len()).map_err(|_| invalid())?.to_le_bytes());
    let mut removed = 0usize;
    for entity in &touched {
        let old_exists = source.lifecycle.entities.contains(entity);
        let new_exists = target.lifecycle.entities.contains(entity);
        let old_root = source.lifecycle.roots.contains(entity);
        let new_root = target.lifecycle.roots.contains(entity);
        if new_root && !new_exists { return Err(invalid()); }
        if old_exists && !new_exists {
            removed += 1;
            if new_root || target.carriers.values().any(|members| members.contains(entity)) {
                return Err(invalid());
            }
            // Independent field values can contain historical/live references
            // under arbitrarily nested constructors. This is a maintained
            // sparse reverse index on ModelFields, not a full field scan.
            if target.fields.contains_entity_reference(*entity) {
                return Err(invalid());
            }
            // No surviving typed object or edge position may reference a
            // lifecycle-deleted identity.  Every lookup is by indexed B1
            // historical identity, not a relation-wide row scan.
            for relation in schema.relations() {
                // CONT442: B1 maintains recursive entity incidence for every
                // column of each occurrence. There is no need to scan rows or
                // to assume references are top-level HistoricalEntityId.
                // In particular this covers Option/Product/Variant/Set/Bag/
                // Seq/Map and live references with one handle per column/id.
                let b1 = target_physical.pin_relation_epoch307(relation.id)?
                    .admitted_b1_source330()?;
                for column in 0..relation.columns.len() {
                    if b1.entity_reference_occurrence_count(column, *entity) != 0 {
                        return Err(invalid());
                    }
                }
            }
        }
        hash.update(entity.raw().to_le_bytes());
        hash.update([u8::from(old_exists), u8::from(new_exists),
            u8::from(old_root), u8::from(new_root)]);
    }
    Ok(SourceLifecycleReceipt441 {
        touched_entities: u32::try_from(touched.len()).map_err(|_| invalid())?,
        removed_entities: u32::try_from(removed).map_err(|_| invalid())?,
        digest: hash.finalize().into(),
    })
}
