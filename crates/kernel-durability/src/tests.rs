use std::collections::BTreeMap;
use std::fs::OpenOptions;
use std::io::Write;

use super::*;
use crate::binary_codec::{
    Cursor, MAX_COLLECTION_LEN, encode_rows, push_len, push_u16, push_u32, push_u64, push_u128,
};
use crate::wal_frame::{RecordKind, encode_frame};
use crate::wal_payload::{decode_prepare_payload, encode_prepare_payload};
use kernel_lens::{ComplementCapsule, ComplementRetention, LensSpecId, SemanticManifestId};
use kernel_model::{DatabaseState, Value};
use kernel_schema::{Schema, SemanticContext, SemanticEnvironment};
use kernel_semantics::SemanticRegistry;
use kernel_types::{
    ClientTransactionId, EntityId, RevisionId, SchemaRevisionId, SemanticEnvId, SemanticId,
};

fn descriptor(source: u64, target: u64, value: Value) -> DurableRevisionDescriptor {
    let registry = SemanticRegistry::default();
    let context = SemanticContext {
        schema: Schema::new(SchemaRevisionId::new(7)),
        environment: SemanticEnvironment::new(SemanticEnvId::new(9)),
    };
    let target_revision = kernel_revision::Revision::build(
        RevisionId::new(target),
        &context,
        &registry,
        DatabaseState::default(),
    )
    .unwrap();
    DurableRevisionDescriptor::relation_data(
        ClientTransactionId::new(u128::from(target)),
        RevisionId::new(source),
        &target_revision,
        target_revision.semantic_revision(),
        vec![DurableRelationMutation {
            relation: SemanticId::new(11),
            inserted: vec![vec![value]],
            removed: Vec::new(),
            object_field_writes: Vec::new(),
            authorization: crate::DurableRelationAuthorization::default(),
        }],
        &registry,
    )
    .unwrap()
}

#[test]
fn released_format_matrix_is_v1_read_write_only() {
    assert_eq!(FORMAT_VERSION, 1);
    assert_eq!(
        FORMAT_COMPATIBILITY,
        [DurableFormatCompatibility {
            version: 1,
            readable: true,
            writable: true,
        }]
    );
    assert_eq!(durable_format_support(1), DurableFormatSupport::ReadWrite);
    assert_eq!(
        durable_format_support(0),
        DurableFormatSupport::UnsupportedOlder
    );
    assert_eq!(
        durable_format_support(2),
        DurableFormatSupport::UnsupportedNewer
    );
}

#[test]
fn pre_release_checkpoint_codec_versions_are_not_compatibility_surface() {
    let registry = SemanticRegistry::default();
    let context = SemanticContext {
        schema: Schema::new(SchemaRevisionId::new(70)),
        environment: SemanticEnvironment::new(SemanticEnvId::new(90)),
    };
    let revision = kernel_revision::Revision::build(
        RevisionId::new(1),
        &context,
        &registry,
        DatabaseState::default(),
    )
    .unwrap();
    let mut bytes = crate::checkpoint::encode_revision(&revision).unwrap();
    bytes[..2].copy_from_slice(&6_u16.to_le_bytes());
    assert!(matches!(
        crate::checkpoint::decode_revision(&bytes, &registry),
        Err(DurabilityError::Corruption {
            reason: "unsupported checkpoint codec version",
            ..
        })
    ));
}

#[test]
fn client_intent_identity_survives_revision_recertification() {
    let first = descriptor(1, 2, Value::I64(7));
    let rebased = descriptor(9, 10, Value::I64(7));
    let different = descriptor(9, 10, Value::I64(8));

    assert_ne!(first.intent, rebased.intent);
    assert!(first.intent.same_client_intent(&rebased.intent));
    assert!(!first.intent.same_client_intent(&different.intent));
}

#[test]
fn borrowed_retry_projection_matches_owned_oracle_across_exact_variants() {
    let first = descriptor(1, 2, Value::I64(7)).intent;
    let rebased = descriptor(9, 10, Value::I64(7)).intent;
    let different = descriptor(9, 10, Value::I64(8)).intent;
    let mut guarded = first.clone();
    if let DurableTransactionIntent::RelationData {
        client_guard_digest,
        ..
    } = &mut guarded
    {
        *client_guard_digest = Some(crate::ClientIntentGuardDigest([7; 32]));
    }
    let semantic_revision = match &first {
        DurableTransactionIntent::RelationData {
            semantic_revision, ..
        } => *semantic_revision,
        _ => unreachable!(),
    };
    let mutations = match &first {
        DurableTransactionIntent::RelationData {
            relation_mutations, ..
        } => relation_mutations.clone(),
        _ => unreachable!(),
    };
    let mixed = DurableTransactionIntent::MixedRevision {
        source_revision: RevisionId::new(1),
        target_revision: RevisionId::new(2),
        semantic_revision,
        relation_mutations: mutations.clone(),
        model_delta: crate::DurableModelDelta::default(),
        client_guard_digest: None,
        causal_observations: Vec::new(),
        causal_observation_groups: Vec::new(),
        relational_causal_observations: Vec::new(),
        semantic_modules: Vec::new(),
    };
    let rewrite = DurableTransactionIntent::RelationRewrite {
        source_revision: RevisionId::new(1),
        target_revision: RevisionId::new(2),
        semantic_revision,
        relation_mutations: mutations.clone(),
        rewrite_intents: Vec::new(),
        semantic_modules: Vec::new(),
    };
    let resolution = DurableTransactionIntent::RelationResolution {
        source_revision: RevisionId::new(1),
        target_revision: RevisionId::new(2),
        semantic_revision,
        relation_mutations: mutations,
        rewrite_intents: Vec::new(),
        causal_parents: vec![RevisionId::new(1)],
        semantic_modules: Vec::new(),
    };
    let full = DurableTransactionIntent::FullRevision {
        target_revision: RevisionId::new(2),
        encoded_target_revision: vec![1, 2, 3],
        materializations: None,
        semantic_modules: Vec::new(),
    };
    let all = [
        first, rebased, different, guarded, mixed, rewrite, resolution, full,
    ];
    for lhs in &all {
        let committed =
            DurableCommittedTransaction::from_descriptor_intent(lhs.target_revision(), lhs);
        for rhs in &all {
            let expected = lhs.client_intent_owned() == rhs.client_intent_owned();
            assert_eq!(lhs.same_client_intent(rhs), expected);
            assert_eq!(committed.same_client_intent(rhs), expected);
        }
    }
}

#[test]
fn crc32c_known_vector() {
    assert_eq!(crc32c(b"123456789"), 0xE306_9283);
}

#[test]
fn hostile_declared_collection_length_does_not_drive_preallocation_past_payload() {
    let mut bytes = Vec::new();
    push_u32(&mut bytes, u32::try_from(MAX_COLLECTION_LEN).unwrap());
    bytes.push(0);
    let mut cursor = Cursor::new(&bytes);
    let count = cursor.len().unwrap();
    assert_eq!(count, MAX_COLLECTION_LEN);
    assert_eq!(cursor.bounded_capacity(count), 1);
}

#[test]
fn value_codec_roundtrips_all_shapes() {
    let values = vec![
        Value::Unit,
        Value::Bool(true),
        Value::I64(-7),
        Value::F64Bits(f64::NAN.to_bits()),
        Value::Text("Aßz".into()),
        Value::LiveEntityRef {
            entity_type: SemanticId::new(2),
            id: EntityId::new(3),
        },
        Value::HistoricalEntityId {
            entity_type: SemanticId::new(4),
            id: EntityId::new(5),
        },
        Value::Product(
            BTreeMap::from([(
                SemanticId::new(6),
                Value::Option(Some(kernel_model::PayloadBox::new(Value::I64(8)))),
            )])
            .into(),
        ),
        Value::Variant {
            tag: SemanticId::new(9),
            value: kernel_model::PayloadBox::new(Value::Seq(vec![Value::Bool(false)].into())),
        },
        Value::Set {
            equivalence: SemanticId::new(10),
            elements: vec![Value::Text("x".into())].into(),
        },
        Value::Bag {
            equivalence: SemanticId::new(12),
            entries: vec![(Value::I64(4), 3)].into(),
        },
        Value::Map {
            key_equivalence: SemanticId::new(13),
            entries: vec![(Value::Text("k".into()), Value::I64(1))].into(),
        },
    ];
    for value in values {
        let descriptor = descriptor(1, 2, value);
        let payload = encode_prepare_payload(&descriptor).unwrap();
        assert_eq!(
            decode_prepare_payload(RevisionId::new(2), &payload).unwrap(),
            descriptor
        );
    }
}

#[test]
fn cont391_full_revision_uses_single_canonical_target_payload() {
    let registry = SemanticRegistry::default();
    let context = SemanticContext {
        schema: Schema::new(SchemaRevisionId::new(391)),
        environment: SemanticEnvironment::new(SemanticEnvId::new(1)),
    };
    let mut state = DatabaseState::default();
    for raw in 1..=512_u128 {
        let entity = EntityId::new(raw);
        state.lifecycle.entities.insert(entity);
        state.lifecycle.roots.insert(entity);
    }
    let target =
        kernel_revision::Revision::build(RevisionId::new(2), &context, &registry, state).unwrap();
    let encoded = checkpoint::encode_revision(&target).unwrap();
    let simple = DurableRevisionDescriptor::full_revision(
        ClientTransactionId::new(391),
        RevisionId::new(1),
        &target,
        &registry,
    )
    .unwrap();
    let spec = DurableMaterializationSpec {
        id: kernel_types::MaterializationId::new(17),
        query: kernel_query::RelExpr::Scan(SemanticId::new(33)),
    };
    let combined = DurableRevisionDescriptor::full_revision_and_materializations(
        ClientTransactionId::new(392),
        RevisionId::new(1),
        &target,
        &[spec],
        &registry,
    )
    .unwrap();
    for descriptor in [&simple, &combined] {
        let bytes = encode_prepare_payload(descriptor).unwrap();
        eprintln!(
            "CONT391_WIRE_SIZE|full_target_bytes={}|prepare_bytes={}|change={:?}",
            encoded.len(),
            bytes.len(),
            descriptor.change
        );
        let occurrences = bytes
            .windows(encoded.len())
            .filter(|window| *window == encoded)
            .count();
        assert_eq!(
            occurrences, 1,
            "full target must occur exactly once in PREPARE"
        );
        assert!(bytes.len() < encoded.len() + 256);
        let recovered = decode_prepare_payload(target.id(), &bytes).unwrap();
        assert_eq!(recovered, *descriptor);
        assert_eq!(
            recovered.decode_full_revision(&registry).unwrap().unwrap(),
            target
        );
        let mut corrupt = bytes;
        assert_eq!(*corrupt.last().unwrap(), 0);
        let change_tag = corrupt.len() - 2;
        assert!(corrupt[change_tag] == 10 || corrupt[change_tag] == 11);
        for invalid_family in [3, 4, 5, 12] {
            corrupt[change_tag] = invalid_family;
            assert!(decode_prepare_payload(target.id(), &corrupt).is_err());
        }
    }
    let mut wrong = simple.clone();
    wrong.change = DurableRevisionChange::FullRevisionAndMaterializations;
    assert!(encode_prepare_payload(&wrong).is_err());
    assert!(wrong.decode_full_revision(&registry).is_err());
    let mut causal = DurableRevisionEffectRecord {
        atomic_group1213: None,
        id: kernel_change::RevisionEffectId(391),
        prerequisites: Default::default(),
        transaction_epoch: IdempotencyEpoch::ZERO,
        transaction_id: simple.transaction_id,
        intent: simple.intent.clone(),
        change: wrong.change,
        source_revision: simple.source_revision,
        target_revision: simple.target_revision,
    };
    assert!(causal.validate_identity().is_err());
    causal.change = simple.change;
    assert!(causal.validate_identity().is_ok());
}

#[test]
fn cont391_schema_migration_marker_cannot_be_reinterpreted_as_full_revision() {
    let registry = SemanticRegistry::default();
    let context = SemanticContext {
        schema: Schema::new(SchemaRevisionId::new(392)),
        environment: SemanticEnvironment::new(SemanticEnvId::new(1)),
    };
    let target = kernel_revision::Revision::build(
        RevisionId::new(2),
        &context,
        &registry,
        DatabaseState::default(),
    )
    .unwrap();
    let program = kernel_transport::SchemaMigrationProgram::new(context, Vec::new(), Vec::new());
    let complement = DurableMigrationComplement::from_capsule(
        ComplementCapsule {
            source_schema: SchemaRevisionId::new(391),
            target_schema: SchemaRevisionId::new(392),
            lens_spec: LensSpecId(SemanticId::new(1)),
            semantic_pins: SemanticManifestId(SemanticId::new(2)),
            encoding_version: 1,
            complement: Value::Unit,
        },
        ComplementRetention::Forget,
    );
    let descriptor = DurableRevisionDescriptor::schema_migration_program(
        ClientTransactionId::new(393),
        RevisionId::new(1),
        target.id(),
        program,
        complement,
        &registry,
    )
    .unwrap();
    let wire = encode_prepare_payload(&descriptor).unwrap();
    let DurableTransactionIntent::SchemaMigration { program, .. } = &descriptor.intent else {
        unreachable!();
    };
    let mut program_bytes = Vec::new();
    crate::metadata::encode_schema_migration_program(&mut program_bytes, program).unwrap();
    assert_eq!(
        wire.windows(program_bytes.len())
            .filter(|part| *part == program_bytes)
            .count(),
        1
    );
    assert_eq!(wire.last(), Some(&0));
    assert_eq!(wire[wire.len() - 2], 12);
    assert_eq!(
        decode_prepare_payload(target.id(), &wire).unwrap(),
        descriptor
    );
    let mut wrong = descriptor.clone();
    wrong.change = DurableRevisionChange::FullRevision;
    assert!(encode_prepare_payload(&wrong).is_err());
    let mut corrupt = wire;
    let position = corrupt.len() - 2;
    for invalid_family in [3, 4, 5, 10, 11] {
        corrupt[position] = invalid_family;
        assert!(decode_prepare_payload(target.id(), &corrupt).is_err());
    }
    let mut causal = DurableRevisionEffectRecord {
        atomic_group1213: None,
        id: kernel_change::RevisionEffectId(392),
        prerequisites: Default::default(),
        transaction_epoch: IdempotencyEpoch::ZERO,
        transaction_id: descriptor.transaction_id,
        intent: descriptor.intent.clone(),
        change: wrong.change,
        source_revision: descriptor.source_revision,
        target_revision: descriptor.target_revision,
    };
    assert!(causal.validate_identity().is_err());
    causal.change = descriptor.change;
    assert!(causal.validate_identity().is_ok());
}

#[test]
fn relation_data_intent_and_prepare_scale_with_delta_not_target_snapshot() {
    let registry = SemanticRegistry::default();
    let context = SemanticContext {
        schema: Schema::new(SchemaRevisionId::new(70)),
        environment: SemanticEnvironment::new(SemanticEnvId::new(80)),
    };
    let mut state = DatabaseState::default();
    for raw in 1..=5_000_u128 {
        let entity = EntityId::new(raw);
        state.lifecycle.entities.insert(entity);
        state.lifecycle.roots.insert(entity);
    }
    let target =
        kernel_revision::Revision::build(RevisionId::new(2), &context, &registry, state).unwrap();
    let descriptor = DurableRevisionDescriptor::relation_data(
        ClientTransactionId::new(0x700),
        RevisionId::new(1),
        &target,
        target.semantic_revision(),
        vec![DurableRelationMutation {
            relation: SemanticId::new(11),
            inserted: vec![vec![Value::I64(7)]],
            removed: Vec::new(),
            object_field_writes: Vec::new(),
            authorization: crate::DurableRelationAuthorization::default(),
        }],
        &registry,
    )
    .unwrap();
    let full_revision = checkpoint::encode_revision(&target).unwrap();
    let prepare = encode_prepare_payload(&descriptor).unwrap();
    let metadata_bytes = metadata::encode(&metadata::DurableStoreMetadata {
        external_freshness: None,
        current_idempotency_epoch: IdempotencyEpoch::ZERO,
        minimum_retry_epoch: IdempotencyEpoch::ZERO,
        semantic_compiler_policy: crate::DurableSemanticCompilerPolicy::Legacy,
        materializations: Vec::new(),
        physical_artifacts: Vec::new(),
        artifact_cores: Vec::new(),
        migration_complements: Vec::new(),
        historical_epoch_anchors: BTreeMap::new(),
        carrier_history_pins_h0018: Default::default(),
        committed_transactions: [(
            DurableTransactionKey::new(IdempotencyEpoch::ZERO, descriptor.transaction_id),
            DurableCommittedTransaction::from_descriptor_intent(
                descriptor.target_revision,
                &descriptor.intent,
            ),
        )]
        .into_iter()
        .collect(),
        retired_retry_keys744: Default::default(),
        semantic_modules: Vec::new(),
        next_revision_effect_id: 0,
        causal_coverage_root: None,
        revision_effects: Default::default(),
        revision_effect_frontiers: Default::default(),
        checkpoint_realization: None,
        physical_checkpoint: None,
        causal_checkpoint416: None,
        checkpoint_adoptions568: BTreeMap::new(),
        historical_generation_capsule660: None,
        early_source687: None,
        retained_portable_checkpoint817: None,
        fork_birth_parent845: None,
        replay_cut_h0001: None,
    })
    .unwrap();

    assert!(matches!(
        descriptor.intent,
        DurableTransactionIntent::RelationData { .. }
    ));
    assert!(
        prepare.len() * 100 < full_revision.len(),
        "delta prepare={} full revision={}",
        prepare.len(),
        full_revision.len()
    );
    assert!(
        metadata_bytes.len() * 100 < full_revision.len(),
        "delta ledger={} full revision={}",
        metadata_bytes.len(),
        full_revision.len()
    );
}

#[test]
fn schema_migration_prepare_carries_program_not_target_snapshot() {
    let registry = SemanticRegistry::default();
    let target_context = SemanticContext {
        schema: Schema::new(SchemaRevisionId::new(381)),
        environment: SemanticEnvironment::new(SemanticEnvId::new(1)),
    };
    let mut state = DatabaseState::default();
    for raw in 1..=5_000_u128 {
        let entity = EntityId::new(raw);
        state.lifecycle.entities.insert(entity);
        state.lifecycle.roots.insert(entity);
    }
    let target =
        kernel_revision::Revision::build(RevisionId::new(2), &target_context, &registry, state)
            .unwrap();
    let program =
        kernel_transport::SchemaMigrationProgram::new(target_context, Vec::new(), Vec::new());
    let complement = DurableMigrationComplement::from_capsule(
        ComplementCapsule {
            source_schema: SchemaRevisionId::new(380),
            target_schema: SchemaRevisionId::new(381),
            lens_spec: LensSpecId(SemanticId::new(380_381)),
            semantic_pins: SemanticManifestId(SemanticId::new(0xCF_4D38_0381)),
            encoding_version: 1,
            complement: Value::Unit,
        },
        ComplementRetention::Forget,
    );
    let descriptor = DurableRevisionDescriptor::schema_migration_program(
        ClientTransactionId::new(0x380_381),
        RevisionId::new(1),
        target.id(),
        program,
        complement,
        &registry,
    )
    .unwrap();
    let prepare = encode_prepare_payload(&descriptor).unwrap();
    let full_revision = checkpoint::encode_revision(&target).unwrap();
    let decoded = decode_prepare_payload(target.id(), &prepare).unwrap();

    assert_eq!(decoded, descriptor);
    assert!(matches!(
        descriptor.change,
        DurableRevisionChange::SchemaMigration
    ));
    assert!(
        prepare.len() * 100 < full_revision.len(),
        "migration program prepare={} full target={}",
        prepare.len(),
        full_revision.len()
    );
}

#[test]
fn ordered_model_delta_union_preserves_presence_and_canonical_coordinates() {
    let mut source = DatabaseState::default();
    let mut target = DatabaseState::default();
    let field = kernel_types::SemanticId::new(501);
    let carrier = kernel_types::SemanticId::new(502);
    let absent = kernel_types::SemanticId::new(503);
    let parent_only_old = EntityId::new(701);
    let parent_only_new = EntityId::new(702);
    let shared_parent = EntityId::new(703);
    let old = EntityId::new(801);
    let new = EntityId::new(802);

    source
        .model
        .fields
        .insert((field, old), kernel_model::Value::I64(7));
    source
        .model
        .fields
        .insert((field, new), kernel_model::Value::I64(8));
    target
        .model
        .fields
        .insert((field, new), kernel_model::Value::I64(9));
    target
        .model
        .fields
        .insert((field, EntityId::new(803)), kernel_model::Value::I64(10));
    source
        .model
        .carriers
        .insert(carrier, [old].into_iter().collect());
    target
        .model
        .carriers
        .insert(carrier, [new].into_iter().collect());
    source.model.carriers.insert(absent, Default::default());
    target
        .model
        .carriers
        .insert(kernel_types::SemanticId::new(504), Default::default());

    source
        .lifecycle
        .keeps_alive
        .insert(parent_only_old, [old].into_iter().collect());
    target
        .lifecycle
        .keeps_alive
        .insert(parent_only_new, [new].into_iter().collect());
    source
        .lifecycle
        .keeps_alive
        .insert(shared_parent, [old, new].into_iter().collect());
    target
        .lifecycle
        .keeps_alive
        .insert(shared_parent, [new].into_iter().collect());

    let delta = DurableModelDelta::between(&source, &target);
    assert_eq!(delta.fields.len(), 3);
    assert_eq!(delta.fields[0].owner, old);
    assert_eq!(delta.fields[0].value, None);
    assert_eq!(delta.fields[1].owner, new);
    assert_eq!(delta.fields[1].value, Some(kernel_model::Value::I64(9)));
    assert_eq!(delta.fields[2].owner, EntityId::new(803));
    assert_eq!(delta.carriers.len(), 3);
    assert_eq!(delta.carriers[0].inserted.as_slice(), &[new]);
    assert_eq!(delta.carriers[0].removed.as_slice(), &[old]);
    assert!(!delta.carriers[1].target_present);
    assert!(delta.carriers[2].target_present);
    assert_eq!(delta.lifecycle_keeps_alive.len(), 3);
    assert!(!delta.lifecycle_keeps_alive[0].target_present);
    assert!(delta.lifecycle_keeps_alive[1].target_present);
    assert_eq!(delta.lifecycle_keeps_alive[2].removed, vec![old]);

    let mut replay = source.clone();
    delta.apply_to(&mut replay);
    assert_eq!(replay, target);
    let inverse = delta.complement_from_source(&source);
    inverse.apply_to(&mut replay);
    assert_eq!(replay, source);
}

#[test]
fn shared_base_sparse_model_delta_is_exact_and_reversible() {
    let field = SemanticId::new(9001);
    let mut source = DatabaseState::default();
    for n in 1..=4096_u128 {
        source.model.fields.insert(
            (field, EntityId::new(n)),
            Value::I64(i64::try_from(n).expect("bounded fixture")),
        );
    }
    let mut target = source.clone();
    assert!(source.model.fields.shares_base_with(&target.model.fields));
    target.model.fields.remove(&(field, EntityId::new(100)));
    target
        .model
        .fields
        .insert((field, EntityId::new(2048)), Value::I64(-17));
    target
        .model
        .fields
        .insert((field, EntityId::new(5000)), Value::I64(9));
    assert_eq!(target.model.fields.changed_coordinate_count(), 3);
    let forward = DurableModelDelta::between(&source, &target);
    assert_eq!(forward.fields.len(), 3);
    assert!(forward.fields.iter().map(|patch| patch.owner).is_sorted());
    let reverse = DurableModelDelta::between(&target, &source);
    assert_eq!(forward.complement_from_source(&source), reverse);
    let mut replay = source.clone();
    forward.apply_to(&mut replay);
    assert_eq!(replay, target);
    reverse.apply_to(&mut replay);
    assert_eq!(replay, source);
    assert_eq!(DurableModelDelta::between(&source, &replay).fields.len(), 0);
}

#[test]
fn cont363_nonrelation_view_is_independent_of_unrelated_bag_payload_and_reversible() {
    let relation = SemanticId::new(92001);
    let field = SemanticId::new(92002);
    let owner = EntityId::new(17);
    let mut source = DatabaseState::default();
    source.model.relations.insert(
        relation,
        vec![
            vec![Value::I64(2)],
            vec![Value::I64(2)],
            vec![Value::I64(1)],
        ],
    );
    source.model.fields.insert((field, owner), Value::I64(10));
    source.lifecycle.entities.insert(owner);
    source.lifecycle.roots.insert(owner);
    let mut target = source.clone();
    target.model.relations.insert(
        relation,
        vec![
            vec![Value::I64(1)],
            vec![Value::I64(2)],
            vec![Value::I64(3)],
        ],
    );
    target.model.fields.insert((field, owner), Value::I64(11));
    let compact = DurableModelDelta::between_nonrelation(
        source.non_relation_view(),
        target.non_relation_view(),
    );
    assert_eq!(compact, DurableModelDelta::between(&source, &target));
    assert_eq!(compact.fields.len(), 1);
    let inverse = compact.complement_from_nonrelation(source.non_relation_view());
    assert_eq!(inverse, compact.complement_from_source(&source));
    let mut replay = source.clone();
    compact.apply_to_nonrelation(replay.non_relation_mut());
    assert_eq!(replay.model.relations, source.model.relations);
    assert_eq!(replay.model.fields, target.model.fields);
    inverse.apply_to_nonrelation(replay.non_relation_mut());
    assert_eq!(replay, source);
    let mut changed_only_rows = source.clone();
    changed_only_rows
        .model
        .relations
        .insert(relation, vec![vec![Value::I64(99)]]);
    assert!(
        DurableModelDelta::between_nonrelation(
            source.non_relation_view(),
            changed_only_rows.non_relation_view()
        )
        .is_empty()
    );
}

#[test]
fn mixed_revision_intent_roundtrips_compactly_and_reconstructs_exact_target() {
    let registry = SemanticRegistry::default();
    let context = SemanticContext {
        schema: Schema::new(SchemaRevisionId::new(170)),
        environment: SemanticEnvironment::new(SemanticEnvId::new(180)),
    };
    let mut source_state = DatabaseState::default();
    for raw in 1..=5_000_u128 {
        let entity = EntityId::new(raw);
        source_state.lifecycle.entities.insert(entity);
        source_state.lifecycle.roots.insert(entity);
    }
    let source =
        kernel_revision::Revision::build(RevisionId::new(1), &context, &registry, source_state)
            .unwrap();
    let mut target_state = source.state().clone();
    let added = EntityId::new(5_001);
    target_state.lifecycle.entities.insert(added);
    target_state.lifecycle.roots.insert(added);
    let target =
        kernel_revision::Revision::build(RevisionId::new(2), &context, &registry, target_state)
            .unwrap();

    let model_delta = DurableModelDelta::between(source.state(), target.state());
    let model_complement = DurableModelDelta::between(target.state(), source.state());
    assert_eq!(
        model_delta.complement_from_source(source.state()),
        model_complement,
        "sparse source-relative complement must equal the full reverse extensional diff"
    );
    let descriptor = DurableRevisionDescriptor::mixed_revision(
        ClientTransactionId::new(0x1700),
        source.id(),
        &target,
        target.semantic_revision(),
        Vec::new(),
        model_delta.clone(),
        model_complement,
        &registry,
    )
    .unwrap();
    let prepare = encode_prepare_payload(&descriptor).unwrap();
    assert_eq!(
        decode_prepare_payload(target.id(), &prepare).unwrap(),
        descriptor
    );

    let mut reconstructed_state = source.state().clone();
    model_delta.apply_to(&mut reconstructed_state);
    let reconstructed = kernel_revision::Revision::build(
        target.id(),
        source.semantic_context(),
        &registry,
        reconstructed_state,
    )
    .unwrap();
    assert_eq!(reconstructed, target);

    let full_revision = checkpoint::encode_revision(&target).unwrap();
    assert!(
        prepare.len() * 50 < full_revision.len(),
        "mixed prepare={} full revision={}",
        prepare.len(),
        full_revision.len()
    );

    let metadata_value = metadata::DurableStoreMetadata {
        external_freshness: None,
        current_idempotency_epoch: IdempotencyEpoch::ZERO,
        minimum_retry_epoch: IdempotencyEpoch::ZERO,
        semantic_compiler_policy: crate::DurableSemanticCompilerPolicy::Legacy,
        materializations: Vec::new(),
        physical_artifacts: Vec::new(),
        artifact_cores: Vec::new(),
        migration_complements: Vec::new(),
        historical_epoch_anchors: BTreeMap::new(),
        carrier_history_pins_h0018: Default::default(),
        committed_transactions: [(
            DurableTransactionKey::new(IdempotencyEpoch::ZERO, descriptor.transaction_id),
            DurableCommittedTransaction::from_descriptor_intent(
                descriptor.target_revision,
                &descriptor.intent,
            ),
        )]
        .into_iter()
        .collect(),
        retired_retry_keys744: Default::default(),
        semantic_modules: Vec::new(),
        next_revision_effect_id: 0,
        causal_coverage_root: None,
        revision_effects: Default::default(),
        revision_effect_frontiers: Default::default(),
        checkpoint_realization: None,
        physical_checkpoint: None,
        causal_checkpoint416: None,
        checkpoint_adoptions568: BTreeMap::new(),
        historical_generation_capsule660: None,
        early_source687: None,
        retained_portable_checkpoint817: None,
        fork_birth_parent845: None,
        replay_cut_h0001: None,
    };
    let encoded_metadata = metadata::encode(&metadata_value).unwrap();
    assert_eq!(metadata::decode(&encoded_metadata).unwrap(), metadata_value);
}

#[test]
fn relation_rewrite_prepare_roundtrips_and_old_relation_data_format_is_rejected() {
    let registry = SemanticRegistry::default();
    let context = SemanticContext {
        schema: Schema::new(SchemaRevisionId::new(71)),
        environment: SemanticEnvironment::new(SemanticEnvId::new(81)),
    };
    let target = kernel_revision::Revision::build(
        RevisionId::new(2),
        &context,
        &registry,
        DatabaseState::default(),
    )
    .unwrap();
    let mutation = DurableRelationMutation {
        relation: SemanticId::new(11),
        inserted: vec![vec![Value::I64(7)]],
        removed: Vec::new(),
        object_field_writes: Vec::new(),
        authorization: crate::DurableRelationAuthorization::default(),
    };
    let rewrite = DurableRevisionDescriptor::relation_rewrites(
        ClientTransactionId::new(0x701),
        RevisionId::new(1),
        &target,
        target.semantic_revision(),
        vec![mutation.clone()],
        vec![DurableRelationRewriteIntent {
            relation: mutation.relation,
            rewrite_spec: SemanticId::new(0xAA),
            law_set: SemanticId::new(0xBB),
        }],
        &registry,
    )
    .unwrap();
    let payload = encode_prepare_payload(&rewrite).unwrap();
    assert_eq!(
        decode_prepare_payload(target.id(), &payload).unwrap(),
        rewrite
    );

    let resolution = DurableRevisionDescriptor::relation_resolution(
        ClientTransactionId::new(0x703),
        RevisionId::new(1),
        &target,
        target.semantic_revision(),
        DurableRelationResolution {
            relation_mutations: vec![DurableRelationMutation {
                relation: SemanticId::new(11),
                inserted: vec![vec![Value::I64(8)]],
                removed: Vec::new(),
                object_field_writes: Vec::new(),
                authorization: crate::DurableRelationAuthorization::default(),
            }],
            rewrite_intents: vec![DurableRelationRewriteIntent {
                relation: SemanticId::new(11),
                rewrite_spec: SemanticId::new(0xCC),
                law_set: SemanticId::new(0xDD),
            }],
            causal_parents: vec![RevisionId::new(1), RevisionId::new(7)],
        },
        &registry,
    )
    .unwrap();
    let payload = encode_prepare_payload(&resolution).unwrap();
    assert_eq!(
        decode_prepare_payload(target.id(), &payload).unwrap(),
        resolution
    );
}

#[test]
fn full_revision_prepare_payload_roundtrips_and_revalidates_target() {
    let registry = SemanticRegistry::default();
    let context = SemanticContext {
        schema: Schema::new(SchemaRevisionId::new(50)),
        environment: SemanticEnvironment::new(SemanticEnvId::new(60)),
    };
    let target = kernel_revision::Revision::build(
        RevisionId::new(2),
        &context,
        &registry,
        DatabaseState::default(),
    )
    .unwrap();
    let descriptor = DurableRevisionDescriptor::full_revision(
        ClientTransactionId::new(900),
        RevisionId::new(1),
        &target,
        &registry,
    )
    .unwrap();
    let payload = encode_prepare_payload(&descriptor).unwrap();
    let decoded = decode_prepare_payload(RevisionId::new(2), &payload).unwrap();
    assert_eq!(decoded, descriptor);
    assert_eq!(
        decoded.decode_full_revision(&registry).unwrap(),
        Some(target)
    );
}

#[test]
fn pre_release_mutation_format_v2_is_rejected() {
    let expected = descriptor(7, 8, Value::I64(9));
    let DurableRevisionChange::RelationData {
        semantic_revision,
        relation_mutations,
        ..
    } = &expected.change
    else {
        unreachable!();
    };
    let mut payload = Vec::new();
    push_u16(&mut payload, 2);
    push_u128(&mut payload, expected.transaction_id.raw());
    push_u64(&mut payload, expected.source_revision.raw());
    push_u64(&mut payload, semantic_revision.schema.raw());
    push_u64(&mut payload, semantic_revision.environment.raw());
    push_len(&mut payload, relation_mutations.len()).unwrap();
    for mutation in relation_mutations {
        push_u128(&mut payload, mutation.relation.raw());
        encode_rows(&mut payload, &mutation.inserted).unwrap();
        encode_rows(&mut payload, &mutation.removed).unwrap();
    }
    assert_eq!(
        decode_prepare_payload(expected.target_revision, &payload),
        Err("unsupported pre-release mutation payload format")
    );
}

#[test]
fn every_prefix_exposes_only_durable_commits() {
    let mut wal = SimulatedRevisionWal::new();
    let d1 = descriptor(10, 20, Value::I64(1));
    let p1 = wal.durably_prepare(&d1).unwrap();
    wal.durably_commit(p1).unwrap();
    let first_end = wal.crash_image().len();
    let d2 = descriptor(20, 30, Value::I64(2));
    let p2 = wal.durably_prepare(&d2).unwrap();
    wal.durably_commit(p2).unwrap();
    let second_end = wal.crash_image().len();
    let bytes = wal.crash_image().to_vec();
    for cut in 0..=bytes.len() {
        let scan = scan_wal(&bytes[..cut], RevisionId::new(10)).unwrap();
        let expected = if cut >= second_end {
            RevisionId::new(30)
        } else if cut >= first_end {
            RevisionId::new(20)
        } else {
            RevisionId::new(10)
        };
        assert_eq!(scan.durable_revision(), expected, "cut={cut}");
    }
}

#[test]
fn durable_prepare_without_commit_is_not_visible() {
    let mut wal = SimulatedRevisionWal::new();
    wal.durably_prepare(&descriptor(1, 2, Value::I64(4)))
        .unwrap();
    let scan = scan_wal(wal.crash_image(), RevisionId::new(1)).unwrap();
    assert_eq!(scan.durable_revision(), RevisionId::new(1));
}

#[test]
fn every_single_bit_corruption_of_committed_stream_is_rejected() {
    let mut wal = SimulatedRevisionWal::new();
    let prepared = wal
        .durably_prepare(&descriptor(1, 2, Value::Text("payload".into())))
        .unwrap();
    wal.durably_commit(prepared).unwrap();
    let bytes = wal.crash_image();
    for byte in 0..bytes.len() {
        for bit in 0..8 {
            let mut damaged = bytes.to_vec();
            damaged[byte] ^= 1_u8 << bit;
            assert!(
                scan_wal(&damaged, RevisionId::new(1)).is_err(),
                "accepted byte={byte} bit={bit}"
            );
        }
    }
}

#[test]
fn scanner_rejects_commit_whose_source_is_not_durable_head() {
    let mut wal = SimulatedRevisionWal::new();
    let prepared = wal
        .durably_prepare(&descriptor(99, 100, Value::I64(1)))
        .unwrap();
    wal.durably_commit(prepared).unwrap();
    assert!(matches!(
        scan_wal(wal.crash_image(), RevisionId::new(1)),
        Err(DurabilityError::Protocol { .. })
    ));
}

#[test]
fn duplicate_identical_prepare_and_commit_are_idempotent() {
    let mut wal = SimulatedRevisionWal::new();
    let descriptor = descriptor(1, 2, Value::I64(7));
    let first = wal.durably_prepare(&descriptor).unwrap();
    let _duplicate_prepare = wal.durably_prepare(&descriptor).unwrap();
    wal.durably_commit(first).unwrap();
    wal.durably_commit(first).unwrap();

    let scan = scan_wal(wal.crash_image(), RevisionId::new(1)).unwrap();
    assert_eq!(scan.durable_revision(), RevisionId::new(2));
    assert_eq!(scan.committed().len(), 1);
}

#[test]
fn scanner_rejects_same_target_transaction_reuse_with_different_delta() {
    let mut wal = SimulatedRevisionWal::new();
    let first = descriptor(1, 2, Value::I64(7));
    let mut second = descriptor(1, 2, Value::I64(8));
    second.transaction_id = first.transaction_id;
    let prepared = wal.durably_prepare(&first).unwrap();
    wal.durably_commit(prepared).unwrap();
    wal.durably_prepare(&second).unwrap();

    assert!(matches!(
        scan_wal(wal.crash_image(), RevisionId::new(1)),
        Err(DurabilityError::Protocol {
            reason: "transaction id already committed to another exact intent",
            ..
        })
    ));
}

#[test]
fn scanner_rejects_transaction_id_reuse_for_different_prepare() {
    let mut wal = SimulatedRevisionWal::new();
    let first = descriptor(1, 2, Value::I64(7));
    let mut second = descriptor(1, 3, Value::I64(8));
    second.transaction_id = first.transaction_id;
    wal.durably_prepare(&first).unwrap();
    wal.durably_prepare(&second).unwrap();

    assert!(matches!(
        scan_wal(wal.crash_image(), RevisionId::new(1)),
        Err(DurabilityError::Protocol {
            reason: "transaction id reused by conflicting prepare",
            ..
        })
    ));
}

#[test]
fn scanner_rejects_conflicting_duplicate_prepare() {
    let mut wal = SimulatedRevisionWal::new();
    wal.durably_prepare(&descriptor(1, 2, Value::I64(7)))
        .unwrap();
    wal.durably_prepare(&descriptor(1, 2, Value::I64(8)))
        .unwrap();

    assert!(matches!(
        scan_wal(wal.crash_image(), RevisionId::new(1)),
        Err(DurabilityError::Protocol {
            reason: "conflicting duplicate prepare",
            ..
        })
    ));
}

#[test]
fn scanner_rejects_conflicting_duplicate_commit() {
    let mut wal = SimulatedRevisionWal::new();
    let descriptor = descriptor(1, 2, Value::I64(7));
    let first = wal.durably_prepare(&descriptor).unwrap();
    let second = wal.durably_prepare(&descriptor).unwrap();
    wal.durably_commit(first).unwrap();
    wal.durably_commit(second).unwrap();

    assert!(matches!(
        scan_wal(wal.crash_image(), RevisionId::new(1)),
        Err(DurabilityError::Protocol {
            reason: "conflicting duplicate commit",
            ..
        })
    ));
}

#[test]
fn scanner_distinguishes_short_garbage_tail_from_hidden_full_frame() {
    let mut wal = SimulatedRevisionWal::new();
    let prepared = wal
        .durably_prepare(&descriptor(1, 2, Value::I64(7)))
        .unwrap();
    wal.durably_commit(prepared).unwrap();

    let mut short_garbage = wal.crash_image().to_vec();
    short_garbage.extend_from_slice(b"junk");
    let scan = scan_wal(&short_garbage, RevisionId::new(1)).unwrap();
    assert_eq!(scan.durable_revision(), RevisionId::new(2));
    assert!(matches!(scan.tail_status(), TailStatus::Garbage { .. }));

    let mut full_garbage = wal.crash_image().to_vec();
    full_garbage.extend(std::iter::repeat_n(0xA5, HEADER_LEN));
    assert!(matches!(
        scan_wal(&full_garbage, RevisionId::new(1)),
        Err(DurabilityError::Corruption {
            reason: "non-frame bytes large enough to hide a complete frame",
            ..
        })
    ));
}

#[test]
fn scanner_rejects_non_monotone_lsn_even_with_valid_checksums() {
    let descriptor = descriptor(1, 2, Value::I64(7));
    let payload = encode_prepare_payload(&descriptor).unwrap();
    let frame = encode_frame(
        2,
        RecordKind::PrepareRevision,
        descriptor.target_revision,
        &payload,
    )
    .unwrap();

    assert!(matches!(
        scan_wal(&frame.bytes, RevisionId::new(1)),
        Err(DurabilityError::Protocol {
            reason: "non-monotone or gapped LSN",
            ..
        })
    ));
}

#[cfg(test)]
mod historical_lens_registry_tests {
    use super::*;
    use std::collections::BTreeMap;

    fn step(
        source: u64,
        target: u64,
        lens: u128,
        manifest: u128,
        complement: Value,
    ) -> DurableMigrationComplement {
        DurableMigrationComplement::from_capsule(
            ComplementCapsule {
                source_schema: kernel_types::SchemaRevisionId::new(source),
                target_schema: kernel_types::SchemaRevisionId::new(target),
                lens_spec: LensSpecId(SemanticId::new(lens)),
                semantic_pins: SemanticManifestId(SemanticId::new(manifest)),
                encoding_version: 1,
                complement,
            },
            ComplementRetention::Forever,
        )
    }

    #[test]
    fn historical_value_restore_runs_exact_lens_chain_in_reverse() {
        let outer = SemanticId::new(81_001);
        let inner = SemanticId::new(81_002);
        let mut chain = LocalHistoricalComplementChain::default();
        chain.push(step(
            1,
            2,
            81_101,
            81_201,
            Value::Product(BTreeMap::from([(outer, Value::I64(10))]).into()),
        ));
        chain.push(step(
            2,
            3,
            81_102,
            81_202,
            Value::Product(BTreeMap::from([(inner, Value::I64(20))]).into()),
        ));
        let mut registry = HistoricalLensRegistry::default();
        registry
            .register(
                HistoricalLensImplementationKey {
                    lens_spec: LensSpecId(SemanticId::new(81_101)),
                    semantic_pins: SemanticManifestId(SemanticId::new(81_201)),
                    encoding_version: 1,
                },
                HistoricalLensImplementation::ProductField {
                    field: SemanticId::new(81_011),
                },
            )
            .unwrap();
        registry
            .register(
                HistoricalLensImplementationKey {
                    lens_spec: LensSpecId(SemanticId::new(81_102)),
                    semantic_pins: SemanticManifestId(SemanticId::new(81_202)),
                    encoding_version: 1,
                },
                HistoricalLensImplementation::ProductField {
                    field: SemanticId::new(81_012),
                },
            )
            .unwrap();

        let restored = chain.restore_value(&Value::I64(99), &registry).unwrap();
        let Value::Product(first) = restored else {
            panic!("first migration must reconstruct product")
        };
        assert_eq!(first[&outer], Value::I64(10));
        let Value::Product(second) = &first[&SemanticId::new(81_011)] else {
            panic!("second migration must reconstruct nested product")
        };
        assert_eq!(second[&inner], Value::I64(20));
        assert_eq!(second[&SemanticId::new(81_012)], Value::I64(99));
    }

    #[test]
    fn historical_restore_requires_exact_manifest_and_encoding_binding() {
        let mut chain = LocalHistoricalComplementChain::default();
        chain.push(step(1, 2, 81_301, 81_401, Value::Unit));
        let mut registry = HistoricalLensRegistry::default();
        registry
            .register(
                HistoricalLensImplementationKey {
                    lens_spec: LensSpecId(SemanticId::new(81_301)),
                    semantic_pins: SemanticManifestId(SemanticId::new(81_999)),
                    encoding_version: 1,
                },
                HistoricalLensImplementation::Identity,
            )
            .unwrap();
        assert!(matches!(
            chain.restore_value(&Value::I64(1), &registry),
            Err(HistoricalRestoreError::MissingImplementation(_))
        ));
    }
}

#[test]
fn cont820_original_physical_root_tag17_roundtrips_and_rejects_mixed_issuers() {
    let mut prepare = descriptor(82_000, 82_001, Value::I64(5))
        .with_relation_retention805(crate::RelationDataRetention805::Forever);
    prepare.physical_transition = Some(DurablePhysicalTransitionImage {
        incremental: true,
        source_revision: RevisionId::new(82_000),
        target_revision: RevisionId::new(82_001),
        target_schema_revision: SchemaRevisionId::new(7),
        relations: std::sync::Arc::new(Vec::new()),
        transition_receipt438: None,
        source_issued_finite656: false,
        source_issued_query722: false,
        original_target_physical_digest819: None,
        row_local_preimages718: Default::default(),
    });
    let legacy = encode_prepare_payload(&prepare).unwrap();
    assert_eq!(
        decode_prepare_payload(RevisionId::new(82_001), &legacy).unwrap(),
        prepare
    );
    prepare
        .physical_transition
        .as_mut()
        .unwrap()
        .original_target_physical_digest819 = Some([0x82; 32]);
    let encoded = encode_prepare_payload(&prepare).unwrap();
    assert_eq!(encoded.len(), legacy.len() + 32);
    assert_ne!(encoded, legacy);
    assert_eq!(
        decode_prepare_payload(RevisionId::new(82_001), &encoded).unwrap(),
        prepare
    );
    assert_eq!(
        encode_prepare_payload(&decode_prepare_payload(RevisionId::new(82_001), &encoded).unwrap())
            .unwrap(),
        encoded
    );
    assert!(decode_prepare_payload(RevisionId::new(82_002), &encoded).is_err());
    let mut corrupted = encoded.clone();
    let at = corrupted.len() - 48;
    corrupted[at] ^= 0x01;
    assert!(decode_prepare_payload(RevisionId::new(82_001), &corrupted).is_err());
    let mut mixed = prepare.clone();
    mixed
        .physical_transition
        .as_mut()
        .unwrap()
        .source_issued_finite656 = true;
    assert!(encode_prepare_payload(&mixed).is_err());
    let mut mixed = prepare.clone();
    mixed
        .physical_transition
        .as_mut()
        .unwrap()
        .source_issued_query722 = true;
    assert!(encode_prepare_payload(&mixed).is_err());
    let mut mixed = prepare.clone();
    std::sync::Arc::make_mut(&mut mixed.physical_transition.as_mut().unwrap().relations).push(
        DurablePhysicalRelationImage {
            next_occurrence_slot: 0,
            relation: SemanticId::new(11),
            bytes: vec![5].into(),
        },
    );
    assert!(encode_prepare_payload(&mixed).is_err());
    let mut mixed = prepare;
    mixed.physical_transition.as_mut().unwrap().incremental = false;
    assert!(encode_prepare_payload(&mixed).is_err());
}

#[test]
fn cont187_physical_prepare_authority_is_revision_bound_and_tamper_evident() {
    let mut prepare = descriptor(33, 34, Value::I64(7));
    prepare.physical_transition = Some(DurablePhysicalTransitionImage {
        incremental: false,
        source_revision: RevisionId::new(33),
        target_revision: RevisionId::new(34),
        target_schema_revision: SchemaRevisionId::new(7),
        relations: std::sync::Arc::new(vec![DurablePhysicalRelationImage {
            next_occurrence_slot: 21,
            relation: SemanticId::new(11),
            bytes: vec![0x01, 0x07, 0xAB, 0xCD].into(),
        }]),
        transition_receipt438: None,
        row_local_preimages718: Default::default(),
        source_issued_finite656: false,
        source_issued_query722: false,
        original_target_physical_digest819: None,
    });
    let bytes = encode_prepare_payload(&prepare).unwrap();
    let decoded = decode_prepare_payload(RevisionId::new(34), &bytes).unwrap();
    assert_eq!(decoded, prepare);
    let mut old = bytes.clone();
    old[..2].copy_from_slice(&0xC471_u16.to_le_bytes());
    assert!(decode_prepare_payload(RevisionId::new(34), &old).is_err());
    let mut corrupted = bytes.clone();
    let at = corrupted.len() - 33;
    corrupted[at] ^= 0x40;
    assert!(decode_prepare_payload(RevisionId::new(34), &corrupted).is_err());
    assert!(decode_prepare_payload(RevisionId::new(35), &bytes).is_err());
    let mut wrong_source = prepare.clone();
    wrong_source
        .physical_transition
        .as_mut()
        .unwrap()
        .source_revision = RevisionId::new(32);
    assert!(encode_prepare_payload(&wrong_source).is_err());
    let mut duplicate = prepare;
    std::sync::Arc::make_mut(&mut duplicate.physical_transition.as_mut().unwrap().relations).push(
        DurablePhysicalRelationImage {
            next_occurrence_slot: 0,
            relation: SemanticId::new(11),
            bytes: vec![1].into(),
        },
    );
    assert!(encode_prepare_payload(&duplicate).is_err());
}

#[test]
fn rnd114_physical_schema_binding_rejects_wrong_target_even_with_recomputed_digest() {
    let mut prepare = descriptor(33, 34, Value::I64(7));
    prepare.physical_transition = Some(DurablePhysicalTransitionImage {
        incremental: false,
        source_revision: RevisionId::new(33),
        target_revision: RevisionId::new(34),
        target_schema_revision: SchemaRevisionId::new(7),
        relations: std::sync::Arc::new(vec![DurablePhysicalRelationImage {
            next_occurrence_slot: 0,
            relation: SemanticId::new(11),
            bytes: vec![1, 2, 3].into(),
        }]),
        transition_receipt438: None,
        row_local_preimages718: Default::default(),
        source_issued_finite656: false,
        source_issued_query722: false,
        original_target_physical_digest819: None,
    });
    let valid = encode_prepare_payload(&prepare).unwrap();
    assert_eq!(
        decode_prepare_payload(RevisionId::new(34), &valid).unwrap(),
        prepare
    );
    prepare
        .physical_transition
        .as_mut()
        .unwrap()
        .target_schema_revision = SchemaRevisionId::new(999);
    assert!(encode_prepare_payload(&prepare).is_err());
    let mut forged = valid;
    let physical_schema_bytes = 7_u64.to_le_bytes();
    let schema_offset = forged
        .windows(8)
        .rposition(|window| window == physical_schema_bytes)
        .expect("physical schema coordinate must exist in canonical WAL fixture");
    forged[schema_offset..schema_offset + 8].copy_from_slice(&999_u64.to_le_bytes());
    let checksum_offset = forged.len() - 32;
    use sha2::{Digest, Sha256};
    let digest = Sha256::digest(&forged[..checksum_offset]);
    forged[checksum_offset..].copy_from_slice(&digest);
    assert!(matches!(
        decode_prepare_payload(RevisionId::new(34), &forged),
        Err("physical transition schema is not bound to realized change")
    ));
}

#[test]
fn cont198_sparse_lifecycle_delta_preserves_untouched_parent_forests() {
    let mut source = DatabaseState::default();
    for i in 1..=12_000_u128 {
        source.lifecycle.keeps_alive.insert(
            EntityId::new(i),
            [EntityId::new(i + 100_000)].into_iter().collect(),
        );
    }
    let mut target = source.clone();
    target
        .lifecycle
        .keeps_alive
        .get_mut(&EntityId::new(7_000))
        .unwrap()
        .insert(EntityId::new(700_000));
    let parent = EntityId::new(12_001);
    target
        .lifecycle
        .keeps_alive
        .insert(parent, [EntityId::new(700_001)].into_iter().collect());
    let forward = DurableModelDelta::between(&source, &target);
    assert_eq!(forward.lifecycle_keeps_alive.len(), 2);
    assert_eq!(
        forward.lifecycle_keeps_alive[0].parent,
        EntityId::new(7_000)
    );
    assert_eq!(
        forward.lifecycle_keeps_alive[0].inserted,
        vec![EntityId::new(700_000)]
    );
    assert!(forward.lifecycle_keeps_alive[0].removed.is_empty());
    assert_eq!(forward.lifecycle_keeps_alive[1].parent, parent);
    let mut replay = source.clone();
    forward.apply_to(&mut replay);
    assert_eq!(replay, target);
    let inverse = forward.complement_from_source(&source);
    inverse.apply_to(&mut replay);
    assert_eq!(replay, source);
}

#[test]
fn cont438_single_persisted_transition_receipt_is_wal_bound_and_fail_closed() {
    let mut prepare = descriptor(71, 72, Value::I64(17));
    let relation_proof = DurableRelationProof438 {
        relation: SemanticId::new(11),
        source_page_digest: [1; 32],
        target_page_digest: [2; 32],
        p08_handle_digest: [3; 32],
        removed_count: 0,
        inserted_count: 1,
    };
    prepare.physical_transition = Some(DurablePhysicalTransitionImage {
        incremental: true,
        source_revision: RevisionId::new(71),
        target_revision: RevisionId::new(72),
        target_schema_revision: SchemaRevisionId::new(7),
        relations: std::sync::Arc::new(Vec::new()),
        transition_receipt438: Some(DurableTransitionReceipt438 {
            cascade_origin453: None,
            lifecycle_proof441: None,
            ownership_proof439: None,
            relations: vec![relation_proof],
            field_patches: 0,
            lifecycle_changes: 0,
            ownership_changes: 0,
            causal_observations: 0,
            relational_causal_observations: 0,
        }),
        row_local_preimages718: Default::default(),
        source_issued_finite656: false,
        source_issued_query722: false,
        original_target_physical_digest819: None,
    });
    prepare
        .physical_transition
        .as_mut()
        .unwrap()
        .transition_receipt438
        .as_mut()
        .unwrap()
        .ownership_proof439 = Some(crate::DurableOwnershipProof439 {
        affected_targets: 2,
        orphan_deletions: 1,
        digest: [0x5a; 32],
    });
    // Old CONT439 wire frames remain readable; the new lifecycle section
    // uses its own tag rather than reinterpreting the old ownership payload.
    let bytes = encode_prepare_payload(&prepare).unwrap();
    assert_eq!(
        decode_prepare_payload(RevisionId::new(72), &bytes).unwrap(),
        prepare
    );
    prepare
        .physical_transition
        .as_mut()
        .unwrap()
        .transition_receipt438
        .as_mut()
        .unwrap()
        .lifecycle_proof441 = Some(crate::DurableLifecycleProof441 {
        touched_entities: 2,
        removed_entities: 1,
        digest: [0x7b; 32],
    });
    let extended = encode_prepare_payload(&prepare).unwrap();
    assert_ne!(bytes, extended);
    assert_eq!(
        decode_prepare_payload(RevisionId::new(72), &extended).unwrap(),
        prepare
    );
    let mut corrupt_lifecycle = extended.clone();
    corrupt_lifecycle[extended.len() - 34] ^= 0x80;
    assert!(decode_prepare_payload(RevisionId::new(72), &corrupt_lifecycle).is_err());
    let mut malformed_lifecycle = prepare.clone();
    malformed_lifecycle
        .physical_transition
        .as_mut()
        .unwrap()
        .transition_receipt438
        .as_mut()
        .unwrap()
        .lifecycle_proof441
        .as_mut()
        .unwrap()
        .removed_entities = 3;
    assert!(encode_prepare_payload(&malformed_lifecycle).is_err());
    let mut corrupted = bytes.clone();
    // The receipt is included in the same authenticated PREPARE payload.
    let offset = corrupted.len() - 45;
    corrupted[offset] ^= 0x80;
    assert!(decode_prepare_payload(RevisionId::new(72), &corrupted).is_err());
    let mut forged = prepare.clone();
    forged
        .physical_transition
        .as_mut()
        .unwrap()
        .transition_receipt438
        .as_mut()
        .unwrap()
        .field_patches = 1;
    assert!(encode_prepare_payload(&forged).is_err());
    let mut malformed_owner = prepare.clone();
    malformed_owner
        .physical_transition
        .as_mut()
        .unwrap()
        .transition_receipt438
        .as_mut()
        .unwrap()
        .ownership_proof439
        .as_mut()
        .unwrap()
        .orphan_deletions = 3;
    assert!(encode_prepare_payload(&malformed_owner).is_err());
    let mut forged = prepare;
    forged
        .physical_transition
        .as_mut()
        .unwrap()
        .transition_receipt438
        .as_mut()
        .unwrap()
        .relations[0]
        .inserted_count = 2;
    assert!(encode_prepare_payload(&forged).is_err());
}

#[test]
fn cont454_carrier_only_cascade_origin_validates_wal_without_second_row_payload() {
    use kernel_model::Carrier;
    use kernel_semantics::{CarrierCommitEffect, CarrierMutation, SourceOccurrenceHandle};
    use kernel_types::StableRowHandle;
    use std::sync::Arc;

    let source = RevisionId::new(81);
    let target = RevisionId::new(82);
    let relation = SemanticId::new(11);
    let generated_relation = SemanticId::new(12);
    let semantic_revision =
        kernel_types::SemanticRevision::new(SchemaRevisionId::new(7), SemanticEnvId::new(9));
    let raw_row = vec![Value::I64(10)];
    let generated_row = vec![Value::I64(20)];
    let origin = DurableCascadeOrigin {
        source_revision: source,
        semantic_revision,
        relations: vec![DurableCascadeRelationOrigin {
            relation,
            removed_prefix: 1,
            inserted_prefix: 0,
        }],
        model: DurableCascadeModelOrigin::default(),
    };
    let mut prepare = descriptor(81, 82, Value::I64(10));
    prepare.intent = DurableTransactionIntent::MixedRevision {
        source_revision: source,
        target_revision: target,
        semantic_revision,
        relation_mutations: vec![DurableRelationMutation {
            relation,
            inserted: Vec::new(),
            removed: vec![raw_row.clone()],
            object_field_writes: Vec::new(),
            authorization: DurableRelationAuthorization::default(),
        }]
        .into(),
        model_delta: DurableModelDelta::default(),
        client_guard_digest: None,
        causal_observations: Vec::new(),
        causal_observation_groups: Vec::new(),
        relational_causal_observations: Vec::new(),
        semantic_modules: Vec::new(),
    };
    let carrier_delete = |relation, slot, row: Vec<Value>| {
        let occurrence = StableRowHandle {
            slot,
            generation: 0,
        };
        CarrierMutation::Delete {
            source: SourceOccurrenceHandle::new(
                source,
                kernel_model::CarrierOwner::Relation(relation),
                occurrence,
            ),
            old: Arc::new(Carrier::new_relation_occurrence(
                relation,
                Arc::new(row),
                source,
                occurrence,
                Arc::from([]),
            )),
        }
    };
    let mutations = vec![
        carrier_delete(relation, 1, raw_row.clone()),
        carrier_delete(relation, 2, raw_row.clone()),
        carrier_delete(generated_relation, 3, generated_row),
    ];
    prepare.change = DurableRevisionChange::MixedRevision {
        semantic_revision,
        relation_mutations: Vec::new(),
        model_delta: DurableModelDelta::from_parts(crate::DurableModelDeltaFields {
            lifecycle_entities_removed: (vec![EntityId::new(31)]).into(),
            ..Default::default()
        }),
        model_complement: None,
        carrier_effect: Some(CarrierCommitEffect::new(source, target, mutations)),
    };
    let make_proof = |relation, removed_count| DurableRelationProof438 {
        relation,
        source_page_digest: [1; 32],
        target_page_digest: [2; 32],
        p08_handle_digest: [3; 32],
        removed_count,
        inserted_count: 0,
    };
    prepare.physical_transition = Some(DurablePhysicalTransitionImage {
        incremental: true,
        source_revision: source,
        target_revision: target,
        target_schema_revision: SchemaRevisionId::new(7),
        relations: std::sync::Arc::new(Vec::new()),
        transition_receipt438: Some(DurableTransitionReceipt438 {
            cascade_origin453: Some(origin),
            ownership_proof439: Some(DurableOwnershipProof439 {
                affected_targets: 1,
                orphan_deletions: 1,
                digest: [5; 32],
            }),
            lifecycle_proof441: Some(DurableLifecycleProof441 {
                touched_entities: 1,
                removed_entities: 1,
                digest: [6; 32],
            }),
            relations: vec![make_proof(relation, 2), make_proof(generated_relation, 1)],
            field_patches: 0,
            lifecycle_changes: 1,
            ownership_changes: 0,
            causal_observations: 0,
            relational_causal_observations: 0,
        }),
        row_local_preimages718: Default::default(),
        source_issued_finite656: false,
        source_issued_query722: false,
        original_target_physical_digest819: None,
    });
    assert!(prepare.change.matches_canonical_intent(&prepare.intent));
    let receipt = prepare
        .physical_transition
        .as_ref()
        .unwrap()
        .transition_receipt438
        .as_ref()
        .unwrap();
    assert_eq!(receipt.validate_intent(&prepare.intent), Ok(()));
    assert_eq!(
        receipt.validate_realized_cascade454(&prepare.change),
        Ok(())
    );
    assert_eq!(
        receipt
            .cascade_origin453
            .as_ref()
            .unwrap()
            .validate_against(source, &prepare.intent, &prepare.change),
        Ok(())
    );
    let payload = encode_prepare_payload(&prepare).unwrap();
    assert_eq!(decode_prepare_payload(target, &payload).unwrap(), prepare);
    let mut mixed = prepare.clone();
    let inserted_row = vec![Value::I64(77)];
    if let DurableTransactionIntent::MixedRevision {
        relation_mutations, ..
    } = &mut mixed.intent
    {
        relation_mutations[0].inserted.push(inserted_row.clone());
    }
    mixed
        .physical_transition
        .as_mut()
        .unwrap()
        .transition_receipt438
        .as_mut()
        .unwrap()
        .cascade_origin453
        .as_mut()
        .unwrap()
        .relations[0]
        .inserted_prefix = 1;
    mixed
        .physical_transition
        .as_mut()
        .unwrap()
        .transition_receipt438
        .as_mut()
        .unwrap()
        .relations[0]
        .inserted_count = 1;
    if let DurableRevisionChange::MixedRevision { carrier_effect, .. } = &mut mixed.change {
        let mut edits = carrier_effect.take().unwrap().mutations().to_vec();
        edits.push(CarrierMutation::Create {
            new: Arc::new(Carrier::new_relation_occurrence(
                relation,
                Arc::new(inserted_row),
                target,
                StableRowHandle {
                    slot: 5,
                    generation: 0,
                },
                Arc::from([]),
            )),
        });
        *carrier_effect = Some(CarrierCommitEffect::new(source, target, edits));
    }
    let mixed_bytes = encode_prepare_payload(&mixed).unwrap();
    assert_eq!(decode_prepare_payload(target, &mixed_bytes).unwrap(), mixed);
    let mut tampered_create = mixed;
    if let DurableRevisionChange::MixedRevision { carrier_effect, .. } = &mut tampered_create.change
    {
        let mut edits = carrier_effect.take().unwrap().mutations().to_vec();
        *edits.last_mut().unwrap() = CarrierMutation::Create {
            new: Arc::new(Carrier::new_relation_occurrence(
                relation,
                Arc::new(vec![Value::I64(78)]),
                target,
                StableRowHandle {
                    slot: 5,
                    generation: 0,
                },
                Arc::from([]),
            )),
        };
        *carrier_effect = Some(CarrierCommitEffect::new(source, target, edits));
    }
    assert!(encode_prepare_payload(&tampered_create).is_err());
    let mut missing_generated = prepare.clone();
    missing_generated
        .physical_transition
        .as_mut()
        .unwrap()
        .transition_receipt438
        .as_mut()
        .unwrap()
        .relations
        .pop();
    assert!(encode_prepare_payload(&missing_generated).is_err());
    let mut wrong_count = prepare.clone();
    wrong_count
        .physical_transition
        .as_mut()
        .unwrap()
        .transition_receipt438
        .as_mut()
        .unwrap()
        .relations[0]
        .removed_count = 1;
    assert!(encode_prepare_payload(&wrong_count).is_err());
    let mut wrong_model = prepare.clone();
    wrong_model
        .physical_transition
        .as_mut()
        .unwrap()
        .transition_receipt438
        .as_mut()
        .unwrap()
        .lifecycle_changes = 0;
    assert!(encode_prepare_payload(&wrong_model).is_err());
    let mut wrong_prefix = prepare.clone();
    if let DurableRevisionChange::MixedRevision { carrier_effect, .. } = &mut wrong_prefix.change {
        let mut edits = carrier_effect.take().unwrap().mutations().to_vec();
        edits[0] = carrier_delete(relation, 4, vec![Value::I64(999)]);
        *carrier_effect = Some(CarrierCommitEffect::new(source, target, edits));
    }
    assert!(encode_prepare_payload(&wrong_prefix).is_err());
    let mut repeated_handle = prepare.clone();
    if let DurableRevisionChange::MixedRevision { carrier_effect, .. } = &mut repeated_handle.change
    {
        let mut edits = carrier_effect.take().unwrap().mutations().to_vec();
        edits[1] = edits[0].clone();
        *carrier_effect = Some(CarrierCommitEffect::new(source, target, edits));
    }
    assert!(encode_prepare_payload(&repeated_handle).is_err());
    let mut wrong_source = prepare.clone();
    if let DurableRevisionChange::MixedRevision { carrier_effect, .. } = &mut wrong_source.change {
        let mut edits = carrier_effect.take().unwrap().mutations().to_vec();
        if let CarrierMutation::Delete { source: handle, .. } = &mut edits[0] {
            handle.revision = RevisionId::new(80);
        }
        *carrier_effect = Some(CarrierCommitEffect::new(source, target, edits));
    }
    assert!(encode_prepare_payload(&wrong_source).is_err());
    let mut missing_original = prepare;
    if let DurableTransactionIntent::MixedRevision {
        relation_mutations, ..
    } = &mut missing_original.intent
    {
        relation_mutations[0].removed[0] = vec![Value::I64(123)];
    }
    assert!(encode_prepare_payload(&missing_original).is_err());
}

#[test]
fn cont453_cascade_origin_is_wal_bound_to_original_bag_intent_and_realized_delta() {
    let mut prepare = descriptor(71, 72, Value::I64(10));
    let semantic_revision =
        kernel_types::SemanticRevision::new(SchemaRevisionId::new(7), SemanticEnvId::new(9));
    let relation = SemanticId::new(11);
    let row = vec![Value::I64(10)];
    let original = DurableRelationMutation {
        relation,
        removed: vec![row.clone()],
        inserted: Vec::new(),
        object_field_writes: Vec::new(),
        authorization: DurableRelationAuthorization::default(),
    };
    let mut realized = original.clone();
    realized.removed.push(row);
    let raw_model = DurableModelDelta::default();
    let realized_model = DurableModelDelta::from_parts(crate::DurableModelDeltaFields {
        lifecycle_entities_removed: (vec![EntityId::new(31)]).into(),
        ..Default::default()
    });
    prepare.intent = DurableTransactionIntent::MixedRevision {
        source_revision: RevisionId::new(71),
        target_revision: RevisionId::new(72),
        semantic_revision,
        relation_mutations: vec![original.clone()].into(),
        model_delta: raw_model,
        client_guard_digest: None,
        causal_observations: Vec::new(),
        causal_observation_groups: Vec::new(),
        relational_causal_observations: Vec::new(),
        semantic_modules: Vec::new(),
    };
    prepare.change = DurableRevisionChange::MixedRevision {
        semantic_revision,
        relation_mutations: vec![realized.clone()],
        model_delta: realized_model.clone(),
        model_complement: None,
        carrier_effect: None,
    };
    let origin = DurableCascadeOrigin {
        source_revision: RevisionId::new(71),
        semantic_revision,
        relations: vec![DurableCascadeRelationOrigin {
            relation,
            removed_prefix: 1,
            inserted_prefix: 0,
        }],
        model: DurableCascadeModelOrigin::default(),
    };
    let origin_bytes = origin.encode_canonical().unwrap();
    assert_eq!(
        DurableCascadeOrigin::decode_canonical(&origin_bytes).unwrap(),
        origin
    );
    assert!(
        DurableCascadeOrigin::decode_canonical(&origin_bytes[..origin_bytes.len() - 1]).is_err()
    );
    let mut trailing = origin_bytes.clone();
    trailing.push(0);
    assert!(DurableCascadeOrigin::decode_canonical(&trailing).is_err());
    let mut malformed = origin_bytes.clone();
    malformed[0] = 2;
    assert!(DurableCascadeOrigin::decode_canonical(&malformed).is_err());
    prepare.physical_transition = Some(DurablePhysicalTransitionImage {
        incremental: true,
        source_revision: RevisionId::new(71),
        target_revision: RevisionId::new(72),
        target_schema_revision: SchemaRevisionId::new(7),
        relations: std::sync::Arc::new(Vec::new()),
        transition_receipt438: Some(DurableTransitionReceipt438 {
            cascade_origin453: Some(origin.clone()),
            lifecycle_proof441: Some(DurableLifecycleProof441 {
                touched_entities: 1,
                removed_entities: 1,
                digest: [0x53; 32],
            }),
            ownership_proof439: Some(DurableOwnershipProof439 {
                affected_targets: 1,
                orphan_deletions: 1,
                digest: [0x45; 32],
            }),
            relations: vec![DurableRelationProof438 {
                relation,
                source_page_digest: [1; 32],
                target_page_digest: [2; 32],
                p08_handle_digest: [3; 32],
                removed_count: 2,
                inserted_count: 0,
            }],
            field_patches: 0,
            lifecycle_changes: 1,
            ownership_changes: 0,
            causal_observations: 0,
            relational_causal_observations: 0,
        }),
        row_local_preimages718: Default::default(),
        source_issued_finite656: false,
        source_issued_query722: false,
        original_target_physical_digest819: None,
    });
    let bytes = encode_prepare_payload(&prepare).unwrap();
    assert_eq!(
        decode_prepare_payload(RevisionId::new(72), &bytes).unwrap(),
        prepare
    );
    let mut corrupted = bytes.clone();
    corrupted[bytes.len() - 33] ^= 1;
    assert!(decode_prepare_payload(RevisionId::new(72), &corrupted).is_err());
    let mut wrong_prefix = prepare.clone();
    wrong_prefix
        .physical_transition
        .as_mut()
        .unwrap()
        .transition_receipt438
        .as_mut()
        .unwrap()
        .cascade_origin453
        .as_mut()
        .unwrap()
        .relations[0]
        .removed_prefix = 2;
    assert!(encode_prepare_payload(&wrong_prefix).is_err());
    let mut wrong_source = prepare.clone();
    wrong_source
        .physical_transition
        .as_mut()
        .unwrap()
        .transition_receipt438
        .as_mut()
        .unwrap()
        .cascade_origin453
        .as_mut()
        .unwrap()
        .source_revision = RevisionId::new(70);
    assert!(encode_prepare_payload(&wrong_source).is_err());
    let mut wrong_model = prepare.clone();
    wrong_model
        .physical_transition
        .as_mut()
        .unwrap()
        .transition_receipt438
        .as_mut()
        .unwrap()
        .cascade_origin453
        .as_mut()
        .unwrap()
        .model
        .lifecycle_entities_removed
        .push(0);
    assert!(encode_prepare_payload(&wrong_model).is_err());
    let mut wrong_bag = prepare.clone();
    if let DurableTransactionIntent::MixedRevision {
        relation_mutations, ..
    } = &mut wrong_bag.intent
    {
        relation_mutations[0].removed.push(vec![Value::I64(10)]);
    }
    assert!(encode_prepare_payload(&wrong_bag).is_err());
    let mut no_ownership = prepare;
    no_ownership
        .physical_transition
        .as_mut()
        .unwrap()
        .transition_receipt438
        .as_mut()
        .unwrap()
        .ownership_proof439 = None;
    assert!(encode_prepare_payload(&no_ownership).is_err());
}

#[test]
fn cont566_wal_remote_adoption_is_one_canonical_prepare_identity() {
    let mut base = descriptor(1, 2, Value::I64(17));
    let vanilla = encode_prepare_payload(&base).unwrap();
    assert_eq!(
        decode_prepare_payload(RevisionId::new(2), &vanilla).unwrap(),
        base
    );

    let remote =
        crate::replication::replicated_effect_id(crate::replication::ReplicaId::new(8), 23);
    base.remote_adoption566 = Some(DurableRemoteAdoption566 {
        remote_effect: remote,
        branch: crate::replication::ReplicationBranchId::new(901),
    });
    let encoded = encode_prepare_payload(&base).unwrap();
    assert_eq!(
        decode_prepare_payload(RevisionId::new(2), &encoded).unwrap(),
        base
    );
    assert_ne!(encoded, vanilla);
    assert_eq!(encoded.len(), vanilla.len() + 33);

    let mut local_namespace = base.clone();
    local_namespace
        .remote_adoption566
        .as_mut()
        .unwrap()
        .remote_effect = kernel_change::RevisionEffectId(19);
    assert!(encode_prepare_payload(&local_namespace).is_err());
    let mut empty_branch = base.clone();
    empty_branch.remote_adoption566.as_mut().unwrap().branch =
        crate::replication::ReplicationBranchId::new(0);
    assert!(encode_prepare_payload(&empty_branch).is_err());

    let mut forged_namespace = encoded.clone();
    let start = forged_namespace.len() - 32;
    forged_namespace[start..start + 16].copy_from_slice(&19u128.to_le_bytes());
    assert!(decode_prepare_payload(RevisionId::new(2), &forged_namespace).is_err());
    let mut forged_branch = encoded.clone();
    let start = forged_branch.len() - 16;
    forged_branch[start..].fill(0);
    assert!(decode_prepare_payload(RevisionId::new(2), &forged_branch).is_err());
    let mut trailing = encoded;
    trailing.push(0);
    assert!(decode_prepare_payload(RevisionId::new(2), &trailing).is_err());
}

#[test]
fn cont656_finite_issuer_mode_refuses_forged_non_carrier_and_historical_envelope() {
    let mut prepare = descriptor(73, 74, Value::I64(9));
    prepare.physical_transition = Some(DurablePhysicalTransitionImage {
        incremental: true,
        source_revision: RevisionId::new(73),
        target_revision: RevisionId::new(74),
        target_schema_revision: SchemaRevisionId::new(7),
        relations: std::sync::Arc::new(Vec::new()),
        transition_receipt438: None,
        row_local_preimages718: Default::default(),
        source_issued_finite656: false,
        source_issued_query722: false,
        original_target_physical_digest819: None,
    });
    let historical = encode_prepare_payload(&prepare).unwrap();
    let decoded = decode_prepare_payload(RevisionId::new(74), &historical).unwrap();
    assert!(!decoded.physical_transition.unwrap().source_issued_finite656);
    prepare
        .physical_transition
        .as_mut()
        .unwrap()
        .source_issued_finite656 = true;
    assert!(encode_prepare_payload(&prepare).is_err());
    prepare
        .physical_transition
        .as_mut()
        .unwrap()
        .source_issued_finite656 = false;
    prepare
        .physical_transition
        .as_mut()
        .unwrap()
        .source_issued_query722 = true;
    assert!(
        encode_prepare_payload(&prepare).is_err(),
        "non-migration WAL cannot claim native Query provenance"
    );
}

#[test]
fn cont718_row_local_preimage_codec_requires_forward_archive_authority() {
    let registry = SemanticRegistry::default();
    let source_revision = RevisionId::new(718);
    let target_revision = RevisionId::new(719);
    let relation = SemanticId::new(718);
    let context = SemanticContext {
        schema: Schema::new(SchemaRevisionId::new(719)),
        environment: SemanticEnvironment::new(SemanticEnvId::new(1)),
    };
    let program = kernel_transport::SchemaMigrationProgram::new(
        context,
        Vec::new(),
        vec![kernel_transport::MigrationRelationRewrite::Rows(
            kernel_transport::MigrationRowRewrite {
                source_relation: relation,
                target_relation: relation,
                columns: Vec::new(),
            },
        )],
    );
    let capsule = ComplementCapsule {
        source_schema: SchemaRevisionId::new(718),
        target_schema: SchemaRevisionId::new(719),
        lens_spec: LensSpecId(SemanticId::new(17)),
        semantic_pins: SemanticManifestId(SemanticId::new(18)),
        encoding_version: 1,
        complement: Value::Unit,
    };
    let image = DurablePhysicalTransitionImage {
        incremental: false,
        source_revision,
        target_revision,
        target_schema_revision: SchemaRevisionId::new(719),
        relations: std::sync::Arc::new(vec![DurablePhysicalRelationImage {
            next_occurrence_slot: 0,
            relation,
            bytes: vec![1, 2, 3].into(),
        }]),
        transition_receipt438: None,
        source_issued_finite656: false,
        source_issued_query722: false,
        original_target_physical_digest819: None,
        row_local_preimages718: vec![DurableRowLocalPreimage718 {
            source_revision,
            target_revision,
            source_relation: relation,
            target_relation: relation,
            source_next_occurrence_slot719: Some(7),
            old_occurrences: crate::RowLocalPreimages1095::from_ordered([(
                kernel_types::StableRowHandle {
                    slot: 3,
                    generation: 2,
                },
                vec![Value::I64((1_i64 << 53) + 1)],
            )])
            .unwrap(),
        }]
        .into(),
    };
    let descriptor = |retention| {
        let mut descriptor = DurableRevisionDescriptor::schema_migration_program(
            ClientTransactionId::new(718),
            source_revision,
            target_revision,
            program.clone(),
            DurableMigrationComplement::from_capsule(capsule.clone(), retention),
            &registry,
        )
        .unwrap();
        descriptor.physical_transition = Some(image.clone());
        descriptor
    };
    let forever = descriptor(ComplementRetention::Forever);
    let encoded = encode_prepare_payload(&forever).unwrap();
    assert_eq!(
        decode_prepare_payload(target_revision, &encoded).unwrap(),
        forever
    );
    let mut legacy = forever.clone();
    legacy
        .physical_transition
        .as_mut()
        .unwrap()
        .row_local_preimages718
        .edit1601()[0]
        .source_next_occurrence_slot719 = None;
    let old_encoded = encode_prepare_payload(&legacy).unwrap();
    assert_eq!(
        decode_prepare_payload(target_revision, &old_encoded).unwrap(),
        legacy,
        "existing CONT718 mode 13 must survive decoding and re-encoding"
    );
    assert_eq!(
        encode_prepare_payload(&decode_prepare_payload(target_revision, &old_encoded).unwrap())
            .unwrap(),
        old_encoded
    );
    assert_ne!(
        encoded, old_encoded,
        "frontier mode must use a distinct WAL tag"
    );
    let mut wrong = forever.clone();
    wrong
        .physical_transition
        .as_mut()
        .unwrap()
        .row_local_preimages718
        .edit1601()[0]
        .source_next_occurrence_slot719 = Some(3);
    assert!(
        encode_prepare_payload(&wrong).is_err(),
        "frontier must exceed the last live slot"
    );
    let first = forever
        .physical_transition
        .as_ref()
        .unwrap()
        .row_local_preimages718[0]
        .old_occurrences
        .iter()
        .next()
        .unwrap()
        .clone();
    assert!(
        crate::RowLocalPreimages1095::from_ordered([
            first.clone(),
            (
                kernel_types::StableRowHandle {
                    slot: 3,
                    generation: 3
                },
                vec![Value::I64(14)]
            )
        ])
        .is_err(),
        "B1 must not reuse slot even across generations"
    );
    let mut wrong = forever.clone();
    wrong
        .physical_transition
        .as_mut()
        .unwrap()
        .row_local_preimages718
        .edit1601()
        .clear();
    assert!(
        encode_prepare_payload(&wrong).is_ok(),
        "existing full-revision migration paths must remain compatible without RowLocal proof"
    );
    let mut wrong = forever.clone();
    wrong
        .physical_transition
        .as_mut()
        .unwrap()
        .row_local_preimages718
        .edit1601()[0]
        .source_relation = SemanticId::new(999);
    assert!(encode_prepare_payload(&wrong).is_err(), "unbound relation");
    assert!(
        crate::RowLocalPreimages1095::from_ordered([first.clone(), first]).is_err(),
        "reused old handle"
    );
    // CONT1042's normative Forget contract retains required native forward
    // replay archives but discards local inverse complement authority.
    let forgotten = descriptor(ComplementRetention::Forget);
    let crate::DurableTransactionIntent::SchemaMigration {
        migration_complement,
        ..
    } = &forgotten.intent
    else {
        panic!("migration intent required")
    };
    assert!(migration_complement.allows_native_forward_archive1042());
    assert!(!migration_complement.retains_permanent_source_preimage718());
    let encoded = encode_prepare_payload(&forgotten).unwrap();
    assert_eq!(
        decode_prepare_payload(target_revision, &encoded).unwrap(),
        forgotten
    );
    for retention in [
        ComplementRetention::UntilRevision(RevisionId::new(720)),
        ComplementRetention::UntilEpoch(720),
    ] {
        let mut scoped = descriptor(retention);
        assert!(
            encode_prepare_payload(&scoped).is_err(),
            "retention-scoped policy must not permit indefinitely persisted old raw"
        );
        scoped
            .physical_transition
            .as_mut()
            .unwrap()
            .row_local_preimages718
            .edit1601()
            .clear();
        let encoded = encode_prepare_payload(&scoped).unwrap();
        assert_eq!(
            decode_prepare_payload(target_revision, &encoded).unwrap(),
            scoped
        );
    }
}

#[test]
fn cont723_joint_query_rowlocal_mode16_requires_complete_forward_witness() {
    let registry = SemanticRegistry::default();
    let source_revision = RevisionId::new(723);
    let target_revision = RevisionId::new(724);
    let rows_target = SemanticId::new(7231);
    let query_target = SemanticId::new(7232);
    let source_query = SemanticId::new(7233);
    let context = SemanticContext {
        schema: Schema::new(SchemaRevisionId::new(724)),
        environment: SemanticEnvironment::new(SemanticEnvId::new(724)),
    };
    let program = kernel_transport::SchemaMigrationProgram::new(
        context,
        Vec::new(),
        vec![
            kernel_transport::MigrationRelationRewrite::Rows(
                kernel_transport::MigrationRowRewrite {
                    source_relation: rows_target,
                    target_relation: rows_target,
                    columns: Vec::new(),
                },
            ),
            kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite {
                target_relation: query_target,
                transform: kernel_query::RelExpr::Scan(source_query),
            }),
        ],
    );
    let capsule = ComplementCapsule {
        source_schema: SchemaRevisionId::new(723),
        target_schema: SchemaRevisionId::new(724),
        lens_spec: LensSpecId(SemanticId::new(725)),
        semantic_pins: SemanticManifestId(SemanticId::new(726)),
        encoding_version: 1,
        complement: Value::Unit,
    };
    let descriptor = |retention| {
        let mut descriptor = DurableRevisionDescriptor::schema_migration_program(
            ClientTransactionId::new(723),
            source_revision,
            target_revision,
            program.clone(),
            DurableMigrationComplement::from_capsule(capsule.clone(), retention),
            &registry,
        )
        .unwrap();
        descriptor.physical_transition = Some(DurablePhysicalTransitionImage {
            incremental: false,
            source_revision,
            target_revision,
            target_schema_revision: SchemaRevisionId::new(724),
            relations: std::sync::Arc::new(vec![
                DurablePhysicalRelationImage {
                    next_occurrence_slot: 0,
                    relation: rows_target,
                    bytes: vec![1].into(),
                },
                DurablePhysicalRelationImage {
                    next_occurrence_slot: 0,
                    relation: query_target,
                    bytes: vec![2].into(),
                },
            ]),
            transition_receipt438: None,
            row_local_preimages718: vec![DurableRowLocalPreimage718 {
                source_revision,
                target_revision,
                source_relation: rows_target,
                target_relation: rows_target,
                source_next_occurrence_slot719: Some(4),
                old_occurrences: crate::RowLocalPreimages1095::from_ordered([
                    (
                        kernel_types::StableRowHandle {
                            slot: 0,
                            generation: 0,
                        },
                        vec![Value::I64(1)],
                    ),
                    (
                        kernel_types::StableRowHandle {
                            slot: 2,
                            generation: 0,
                        },
                        vec![Value::I64(3)],
                    ),
                ])
                .unwrap(),
            }]
            .into(),
            source_issued_finite656: false,
            source_issued_query722: true,
            original_target_physical_digest819: None,
        });
        descriptor
    };
    let valid = descriptor(ComplementRetention::Forever);
    let encoded = encode_prepare_payload(&valid).unwrap();
    assert_eq!(
        decode_prepare_payload(target_revision, &encoded).unwrap(),
        valid
    );
    assert_eq!(
        encode_prepare_payload(&decode_prepare_payload(target_revision, &encoded).unwrap())
            .unwrap(),
        encoded
    );
    let mut forged = valid.clone();
    forged
        .physical_transition
        .as_mut()
        .unwrap()
        .row_local_preimages718
        .edit1601()
        .clear();
    assert!(
        encode_prepare_payload(&forged).is_err(),
        "a mixed Query issuer cannot omit the RowLocal source preimage"
    );
    let mut forged = valid.clone();
    forged
        .physical_transition
        .as_mut()
        .unwrap()
        .row_local_preimages718
        .edit1601()[0]
        .source_next_occurrence_slot719 = None;
    assert!(
        encode_prepare_payload(&forged).is_err(),
        "mixed provenance must never downgrade to an unfrontiered WAL mode"
    );
    let mut forged = valid.clone();
    forged
        .physical_transition
        .as_mut()
        .unwrap()
        .row_local_preimages718
        .edit1601()[0]
        .source_relation = SemanticId::new(999);
    assert!(encode_prepare_payload(&forged).is_err());
    let mut forged = valid.clone();
    std::sync::Arc::make_mut(&mut forged.physical_transition.as_mut().unwrap().relations).pop();
    assert!(
        encode_prepare_payload(&forged).is_err(),
        "a mixed issuer without a query target physical image is incomplete"
    );
    let forgotten = descriptor(ComplementRetention::Forget);
    let crate::DurableTransactionIntent::SchemaMigration {
        migration_complement,
        ..
    } = &forgotten.intent
    else {
        panic!("migration intent required")
    };
    assert!(migration_complement.allows_native_forward_archive1042());
    assert!(!migration_complement.retains_permanent_source_preimage718());
    let encoded = encode_prepare_payload(&forgotten).unwrap();
    assert_eq!(
        decode_prepare_payload(target_revision, &encoded).unwrap(),
        forgotten
    );
    let mut incomplete = forgotten;
    incomplete
        .physical_transition
        .as_mut()
        .unwrap()
        .row_local_preimages718
        .edit1601()
        .clear();
    assert!(encode_prepare_payload(&incomplete).is_err());
    for retention in [
        ComplementRetention::UntilRevision(RevisionId::new(725)),
        ComplementRetention::UntilEpoch(725),
    ] {
        assert!(
            encode_prepare_payload(&descriptor(retention)).is_err(),
            "retention-scoped source raw cannot be embedded in mode 16"
        );
    }
}
