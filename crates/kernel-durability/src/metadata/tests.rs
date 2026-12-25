use super::artifact_codec::{decode_physical_artifact_specs, encode_physical_artifact_specs};
use crate::binary_codec::{Cursor, push_len};
use crate::*;
use kernel_change::RevisionEffectId;
use kernel_model::Value;
use kernel_query::{AggregateSpec, OrderDirection, RelExpr};
use kernel_types::{ClientTransactionId, MaterializationId, RevisionId, SemanticId};
use std::collections::{BTreeMap, BTreeSet};

use super::*;

fn current_test_transactions() -> crate::store::RetryTransactionsH0008 {
    [
        (
            DurableTransactionKey::new(IdempotencyEpoch::ZERO, ClientTransactionId::new(11)),
            DurableTransactionIntent::FullRevision {
                target_revision: RevisionId::new(12),
                encoded_target_revision: vec![1, 2, 3],
                materializations: None,
                semantic_modules: Vec::new(),
            },
        ),
        (
            DurableTransactionKey::new(IdempotencyEpoch::ZERO, ClientTransactionId::new(13)),
            DurableTransactionIntent::RelationData {
                source_revision: RevisionId::new(12),
                target_revision: RevisionId::new(14),
                semantic_revision: kernel_types::SemanticRevision::new(
                    kernel_types::SchemaRevisionId::new(3),
                    kernel_types::SemanticEnvId::new(4),
                ),
                relation_mutations: vec![crate::DurableRelationMutation {
                    relation: SemanticId::new(9),
                    inserted: vec![vec![kernel_model::Value::I64(5)]],
                    removed: Vec::new(),
                    object_field_writes: Vec::new(),
                    authorization: crate::DurableRelationAuthorization::default(),
                }]
                .into(),
                client_guard_digest: None,
                causal_observations: Vec::new(),
                causal_observation_groups: Vec::new(),
                relational_causal_observations: vec![crate::DurableRelationalCausalObservation {
                    observation_id: 7,
                    observed_revision: RevisionId::new(12),
                    intent_prefix: DurableIntentPrefix::empty(),
                    source_transition_epoch: None,
                    plan_factor_count_commitment700: None,
                    multi_root_count_receipt703: None,
                    mixed_count_sum_receipt707: None,
                    forest_cohort_receipt732: None,
                    query: kernel_query::RelExpr::Scan(SemanticId::new(9)),
                }],
                semantic_modules: Vec::new(),
                retention805: None,
            },
        ),
    ]
    .into_iter()
    .map(|(key, intent)| {
        let target = intent.target_revision();
        (
            key,
            DurableCommittedTransaction::from_descriptor_intent(target, &intent),
        )
    })
    .collect()
}

#[test]
fn metadata_roundtrip_covers_all_current_query_variants_and_transactions() {
    let eq = SemanticId::new(90);
    let left = RelExpr::FilterEqConst {
        input: Box::new(RelExpr::Scan(SemanticId::new(1))),
        column: 0,
        value: Value::Text("A".into()),
        equivalence: eq,
    };
    let query = RelExpr::TopKWithTies {
        input: Box::new(RelExpr::Group {
            input: Box::new(RelExpr::Distinct {
                input: Box::new(RelExpr::FilterEqColumns {
                    input: Box::new(RelExpr::JoinEq {
                        left: Box::new(RelExpr::Project {
                            input: Box::new(left),
                            columns: vec![0, 1],
                        }),
                        right: Box::new(RelExpr::PromoteToBag(Box::new(RelExpr::Scan(
                            SemanticId::new(2),
                        )))),
                        left_column: 0,
                        right_column: 0,
                        equivalence: eq,
                    }),
                    left_column: 1,
                    right_column: 3,
                    equivalence: eq,
                }),
                column_equivalences: vec![eq, eq],
            }),
            group_columns: vec![0],
            group_equivalences: vec![eq],
            aggregate: AggregateSpec::ExactF64Sum {
                value_column: 1,
                result_equivalence: eq,
            },
        }),
        column: 0,
        ordering: SemanticId::new(91),
        direction: OrderDirection::Descending,
        k: 5,
    };
    let metadata = DurableStoreMetadata {
        external_freshness: None,
        current_idempotency_epoch: IdempotencyEpoch::ZERO,
        minimum_retry_epoch: IdempotencyEpoch::ZERO,
        semantic_compiler_policy: crate::DurableSemanticCompilerPolicy::Legacy,
        materializations: vec![
            DurableMaterializationSpec {
                id: MaterializationId::new(7),
                query,
            },
            DurableMaterializationSpec {
                id: MaterializationId::new(8),
                query: RelExpr::Difference {
                    left: Box::new(RelExpr::Scan(SemanticId::new(3))),
                    right: Box::new(RelExpr::Scan(SemanticId::new(4))),
                },
            },
            DurableMaterializationSpec {
                id: MaterializationId::new(9),
                query: RelExpr::AntiJoin {
                    left: Box::new(RelExpr::Scan(SemanticId::new(5))),
                    right: Box::new(RelExpr::Scan(SemanticId::new(6))),
                    left_column: 0,
                    right_column: 1,
                    equivalence: eq,
                },
            },
        ],
        physical_artifacts: current_physical_artifact_specs(eq),
        migration_complements: Vec::new(),
        historical_epoch_anchors: BTreeMap::new(),
        carrier_history_pins_h0018: Default::default(),
        committed_transactions: current_test_transactions(),
        retired_retry_keys744: Default::default(),
        semantic_modules: Vec::new(),
        ..DurableStoreMetadata::default()
    };
    assert_eq!(decode(&encode(&metadata).unwrap()).unwrap(), metadata);
}

#[test]
fn relation_rewrite_transaction_intent_roundtrips_in_metadata() {
    let transaction_id = ClientTransactionId::new(15);
    let intent = DurableTransactionIntent::RelationRewrite {
        source_revision: RevisionId::new(14),
        target_revision: RevisionId::new(16),
        semantic_revision: kernel_types::SemanticRevision::new(
            kernel_types::SchemaRevisionId::new(3),
            kernel_types::SemanticEnvId::new(4),
        ),
        relation_mutations: vec![crate::DurableRelationMutation {
            relation: SemanticId::new(10),
            inserted: vec![vec![kernel_model::Value::I64(6)]],
            removed: Vec::new(),
            object_field_writes: Vec::new(),
            authorization: crate::DurableRelationAuthorization::default(),
        }]
        .into(),
        rewrite_intents: vec![crate::DurableRelationRewriteIntent {
            relation: SemanticId::new(10),
            rewrite_spec: SemanticId::new(110),
            law_set: SemanticId::new(111),
        }],
        semantic_modules: Vec::new(),
    };
    let metadata = DurableStoreMetadata {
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
            DurableTransactionKey::new(IdempotencyEpoch::ZERO, transaction_id),
            DurableCommittedTransaction::from_descriptor_intent(RevisionId::new(16), &intent),
        )]
        .into_iter()
        .collect(),
        retired_retry_keys744: Default::default(),
        semantic_modules: Vec::new(),
        next_revision_effect_id: 0,
        causal_coverage_root: Some(RevisionId::new(14)),
        revision_effects: [(
            RevisionEffectId(transaction_id.raw()),
            std::sync::Arc::new(DurableRevisionEffectRecord {
                atomic_group1213: None,
                id: RevisionEffectId(transaction_id.raw()),
                prerequisites: BTreeSet::new(),
                transaction_epoch: IdempotencyEpoch::ZERO,
                transaction_id,
                change: crate::DurableRevisionChange::RelationData {
                    semantic_revision: kernel_types::SemanticRevision::new(
                        kernel_types::SchemaRevisionId::new(3),
                        kernel_types::SemanticEnvId::new(4),
                    ),
                    relation_mutations: vec![crate::DurableRelationMutation {
                        relation: SemanticId::new(10),
                        inserted: vec![vec![kernel_model::Value::I64(6)]],
                        removed: Vec::new(),
                        object_field_writes: Vec::new(),
                        authorization: crate::DurableRelationAuthorization::default(),
                    }],
                    carrier_effect: Some(kernel_semantics::CarrierCommitEffect::new(
                        RevisionId::new(14),
                        RevisionId::new(16),
                        vec![kernel_semantics::CarrierMutation::Create {
                            new: std::sync::Arc::new(
                                kernel_model::Carrier::new_relation_occurrence(
                                    SemanticId::new(10),
                                    std::sync::Arc::new(vec![kernel_model::Value::I64(6)]),
                                    RevisionId::new(16),
                                    kernel_types::StableRowHandle {
                                        slot: 0,
                                        generation: 0,
                                    },
                                    std::sync::Arc::from([]),
                                ),
                            ),
                        }],
                    )),
                },
                intent,
                source_revision: RevisionId::new(14),
                target_revision: RevisionId::new(16),
            }),
        )]
        .into_iter()
        .collect(),
        revision_effect_frontiers: [
            (RevisionId::new(14), BTreeSet::new()),
            (
                RevisionId::new(16),
                BTreeSet::from([RevisionEffectId(transaction_id.raw())]),
            ),
        ]
        .into_iter()
        .collect(),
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
    let bytes = encode(&metadata).unwrap();
    let mut expected = metadata.clone();
    let effect = expected
        .revision_effects
        .get_mut(&RevisionEffectId(transaction_id.raw()))
        .expect("rewrite effect");
    let crate::DurableRevisionChange::RelationData {
        relation_mutations,
        carrier_effect: Some(_),
        ..
    } = &mut std::sync::Arc::make_mut(effect).change
    else {
        panic!("expected Carrier-framed relation-data change");
    };
    relation_mutations.clear();
    assert_eq!(decode(&bytes).unwrap(), expected);
}

fn current_physical_artifact_specs(eq: SemanticId) -> Vec<DurablePhysicalArtifactSpec> {
    let mut specs = vec![
        DurablePhysicalArtifactSpec::RelationLayout {
            relation: SemanticId::new(1),
            layout_id: 0x1234,
            kind: DurableRelationLayoutKind::TypedColumnar,
        },
        DurablePhysicalArtifactSpec::I64Index {
            relation: SemanticId::new(1),
            key_column: 0,
            equivalence: eq,
            advisor_managed: false,
        },
        DurablePhysicalArtifactSpec::ObservableAtom {
            relation: SemanticId::new(1),
            key_parts: vec![DurableSemanticKeyPart {
                column: 0,
                equivalence: eq,
            }],
            advisor_managed: true,
        },
        DurablePhysicalArtifactSpec::SemanticQuotientFactor {
            relation: SemanticId::new(2),
            key_parts: vec![DurableSemanticKeyPart {
                column: 1,
                equivalence: eq,
            }],
            advisor_managed: false,
        },
        DurablePhysicalArtifactSpec::SemanticStatistics {
            relation: SemanticId::new(2),
            key_parts: vec![DurableSemanticKeyPart {
                column: 0,
                equivalence: eq,
            }],
            advisor_managed: true,
        },
        DurablePhysicalArtifactSpec::ObservableAtom {
            relation: SemanticId::new(3),
            key_parts: vec![DurableSemanticKeyPart {
                column: 0,
                equivalence: eq,
            }],
            advisor_managed: false,
        },
    ];
    specs.sort();
    specs
}

#[test]
fn pre_release_physical_artifact_recipe_tags_are_rejected() {
    for old_tag in [1_u16, 2_u16] {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&old_tag.to_le_bytes());
        push_len(&mut bytes, 0).unwrap();
        assert_eq!(
            decode_physical_artifact_specs(&mut Cursor::new(&bytes)),
            Err("unsupported physical artifact recipe tag")
        );
    }
}

#[test]
fn physical_artifact_recipe_collapse_preserves_manual_pin() {
    let eq = SemanticId::new(78);
    let mut bytes = Vec::new();
    encode_physical_artifact_specs(
        &mut bytes,
        &[
            DurablePhysicalArtifactSpec::ObservableAtom {
                relation: SemanticId::new(77),
                key_parts: vec![DurableSemanticKeyPart {
                    column: 0,
                    equivalence: eq,
                }],
                advisor_managed: true,
            },
            DurablePhysicalArtifactSpec::ObservableAtom {
                relation: SemanticId::new(77),
                key_parts: vec![DurableSemanticKeyPart {
                    column: 0,
                    equivalence: eq,
                }],
                advisor_managed: false,
            },
        ],
    )
    .unwrap();
    let mut cursor = Cursor::new(&bytes);
    let decoded = decode_physical_artifact_specs(&mut cursor).unwrap();
    cursor.finish().unwrap();
    assert_eq!(
        decoded,
        vec![DurablePhysicalArtifactSpec::ObservableAtom {
            relation: SemanticId::new(77),
            key_parts: vec![DurableSemanticKeyPart {
                column: 0,
                equivalence: eq,
            }],
            advisor_managed: false,
        }]
    );
}

#[test]
fn i64_recipe_collapse_preserves_manual_pin() {
    let relation = SemanticId::new(79);
    let equivalence = SemanticId::new(80);
    let mut bytes = Vec::new();
    encode_physical_artifact_specs(
        &mut bytes,
        &[
            DurablePhysicalArtifactSpec::I64Index {
                relation,
                key_column: 2,
                equivalence,
                advisor_managed: true,
            },
            DurablePhysicalArtifactSpec::I64Index {
                relation,
                key_column: 2,
                equivalence,
                advisor_managed: false,
            },
        ],
    )
    .unwrap();
    let decoded = decode_physical_artifact_specs(&mut Cursor::new(&bytes)).unwrap();
    assert_eq!(
        decoded,
        vec![DurablePhysicalArtifactSpec::I64Index {
            relation,
            key_column: 2,
            equivalence,
            advisor_managed: false,
        }]
    );
}

#[test]
fn pre_release_metadata_v4_is_rejected() {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&4_u16.to_le_bytes());
    encode_materialization_specs(&mut bytes, &[]).unwrap();
    push_len(&mut bytes, 0).unwrap();
    push_len(&mut bytes, 0).unwrap();
    assert_eq!(
        decode(&bytes),
        Err("unsupported pre-release durable metadata format")
    );
}

#[test]
fn pre_release_metadata_v6_is_rejected() {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&6_u16.to_le_bytes());
    encode_materialization_specs(&mut bytes, &[]).unwrap();
    encode_physical_artifact_specs(&mut bytes, &[]).unwrap();
    push_len(&mut bytes, 0).unwrap();
    push_len(&mut bytes, 0).unwrap();
    assert_eq!(
        decode(&bytes),
        Err("unsupported pre-release durable metadata format")
    );
}

#[test]
fn physical_artifact_recipe_tag_is_fail_closed() {
    let mut bytes = Vec::new();
    encode_physical_artifact_specs(&mut bytes, &[]).unwrap();
    bytes[..2].copy_from_slice(&(PHYSICAL_ARTIFACT_RECIPE_TAG + 1).to_le_bytes());
    let mut cursor = Cursor::new(&bytes);
    assert_eq!(
        decode_physical_artifact_specs(&mut cursor),
        Err("unsupported physical artifact recipe tag")
    );
}

#[test]
fn metadata_decoder_accepts_bounded_reader_source_without_slice_materialization() {
    let metadata = DurableStoreMetadata::default();
    let bytes = encode(&metadata).unwrap();
    let mut reader = std::io::Cursor::new(bytes.as_slice());
    let decoded = decode_from_reader(&mut reader, bytes.len() as u64).unwrap();
    assert_eq!(decoded, metadata);
    assert_eq!(reader.position(), bytes.len() as u64);
}

#[test]
fn p498_relational_intent_prefix_codec_is_persistent_linear_chain() {
    use std::sync::Arc;

    let relation = SemanticId::new(49_800);
    let mut prefix = DurableIntentPrefix::empty();
    let mut observations = Vec::new();
    for index in 0..128_u32 {
        prefix = prefix.append(vec![DurableRelationMutation {
            relation,
            inserted: vec![vec![Value::I64(i64::from(index))]],
            removed: Vec::new(),
            object_field_writes: Vec::new(),
            authorization: crate::DurableRelationAuthorization::default(),
        }]);
        observations.push(DurableRelationalCausalObservation {
            observation_id: index,
            observed_revision: RevisionId::new(49_800),
            intent_prefix: prefix.clone(),
            source_transition_epoch: None,
            plan_factor_count_commitment700: None,
            multi_root_count_receipt703: None,
            mixed_count_sum_receipt707: None,
            forest_cohort_receipt732: None,
            query: RelExpr::Scan(relation),
        });
    }

    let intent = DurableTransactionIntent::RelationData {
        source_revision: RevisionId::new(49_800),
        target_revision: RevisionId::new(49_801),
        semantic_revision: kernel_types::SemanticRevision::new(
            kernel_types::SchemaRevisionId::new(498),
            kernel_types::SemanticEnvId::new(1),
        ),
        relation_mutations: Vec::new().into(),
        client_guard_digest: None,
        causal_observations: Vec::new(),
        causal_observation_groups: Vec::new(),
        relational_causal_observations: observations,
        semantic_modules: Vec::new(),
        retention805: None,
    };

    let mut encoded = Vec::new();
    encode_transaction_intent(&mut encoded, &intent).unwrap();
    assert!(
        encoded.len() < 32_000,
        "persistent segment chain must stay linear rather than serializing cumulative prefixes: {} bytes",
        encoded.len()
    );

    let mut cursor = Cursor::new(&encoded);
    let decoded = decode_transaction_intent(&mut cursor).unwrap();
    let decoded = decoded.relational_causal_observations();
    assert_eq!(decoded.len(), 128);
    assert_eq!(
        decoded[127].intent_prefix.segments_oldest_first().len(),
        128
    );
    for pair in decoded.windows(2) {
        let previous = pair[0].intent_prefix.tail().unwrap();
        let current = pair[1].intent_prefix.tail().unwrap();
        let parent = current.parent.as_ref().unwrap();
        assert!(Arc::ptr_eq(previous, parent));
    }
}

#[test]
fn semantic_compiler_policy_is_versioned_and_legacy_metadata_stays_byte_identical() {
    let mut metadata = DurableStoreMetadata::default();
    let legacy_bytes = encode(&metadata).unwrap();
    assert_eq!(
        decode(&legacy_bytes).unwrap().semantic_compiler_policy,
        crate::DurableSemanticCompilerPolicy::Legacy
    );
    assert_eq!(encoded_len(&metadata).unwrap() as usize, legacy_bytes.len());
    metadata.semantic_compiler_policy = crate::DurableSemanticCompilerPolicy::ExactI64V1;
    let compiled_bytes = encode(&metadata).unwrap();
    assert_eq!(compiled_bytes.len(), legacy_bytes.len() + 5);
    assert_eq!(
        &compiled_bytes[..legacy_bytes.len()],
        legacy_bytes.as_slice()
    );
    assert_eq!(decode(&compiled_bytes).unwrap(), metadata);
    assert_eq!(
        encoded_len(&metadata).unwrap() as usize,
        compiled_bytes.len()
    );
    let mut streamed = Vec::new();
    stream(&metadata, &mut |bytes| {
        streamed.extend_from_slice(bytes);
        Ok(())
    })
    .unwrap();
    assert_eq!(streamed, compiled_bytes);

    let mut wrong_version = compiled_bytes.clone();
    let last = wrong_version.len();
    wrong_version[last - 3] = 2;
    assert!(decode(&wrong_version).unwrap_err().contains("version"));
    let mut wrong_selection = compiled_bytes.clone();
    wrong_selection[last - 1] = 0xff;
    assert!(decode(&wrong_selection).unwrap_err().contains("selection"));
    let mut extra_bytes = compiled_bytes;
    extra_bytes.push(0);
    assert!(decode(&extra_bytes).is_err());
}

#[test]
fn cont416_causal_checkpoint_is_bound_to_physical_metadata_and_manifest_input() {
    let id = MaterializationId::new(416);
    let physical = crate::DurablePhysicalCheckpointImage {
        revision: RevisionId::new(7),
        schema_revision: kernel_types::SchemaRevisionId::new(2),
        relations: vec![crate::DurablePhysicalRelationImage {
            next_occurrence_slot: 17,
            relation: SemanticId::new(3),
            bytes: vec![1, 2, 3, 4].into(),
        }],
    };
    let domain = crate::DurableCausalCheckpoint416::domain416(&physical);
    let mut bytes = b"CFCO1123".to_vec();
    bytes.extend_from_slice(&id.raw().to_le_bytes());
    bytes.extend_from_slice(&physical.revision.raw().to_le_bytes());
    bytes.extend_from_slice(&8_u64.to_le_bytes());
    bytes.extend_from_slice(&domain);
    bytes.extend_from_slice(&0_u64.to_le_bytes());
    bytes.extend_from_slice(&[0; 32]);
    let bundle = crate::DurableCausalCheckpoint416 {
        revision: physical.revision,
        schema_revision: physical.schema_revision,
        physical_digest: crate::DurableCausalCheckpoint416::physical_digest416(&physical),
        images: vec![crate::DurableCausalOutputImage416 {
            materialization: id,
            bytes,
        }],
    };
    let specs = vec![crate::DurableMaterializationSpec {
        id,
        query: RelExpr::Scan(SemanticId::new(3)),
    }];
    bundle.validate416(&physical, &specs).unwrap();
    let metadata = DurableStoreMetadata {
        materializations: specs.clone(),
        physical_checkpoint: Some(physical.clone()),
        causal_checkpoint416: Some(bundle.clone()),
        checkpoint_adoptions568: BTreeMap::new(),
        historical_generation_capsule660: None,
        early_source687: None,
        retained_portable_checkpoint817: None,
        fork_birth_parent845: None,
        replay_cut_h0001: None,
        ..DurableStoreMetadata::default()
    };
    let encoded = encode(&metadata).unwrap();
    assert_eq!(decode(&encoded).unwrap(), metadata);

    let mut substituted_physical = physical.clone();
    {
        let mut bytes = substituted_physical.relations[0].bytes.to_vec().unwrap();
        bytes[0] ^= 1;
        substituted_physical.relations[0].bytes = bytes.into();
    }
    assert!(bundle.validate416(&substituted_physical, &specs).is_err());
    let mut substituted_frontier = physical.clone();
    substituted_frontier.relations[0].next_occurrence_slot -= 1;
    assert!(bundle.validate416(&substituted_frontier, &specs).is_err());
    let mut legacy_tag = encoded.clone();
    legacy_tag[..2].copy_from_slice(&0xC469_u16.to_le_bytes());
    assert!(decode(&legacy_tag).is_err());
    let mut wrong_id = bundle.clone();
    wrong_id.images[0].materialization = MaterializationId::new(999);
    assert!(wrong_id.validate416(&physical, &specs).is_err());
    let mut wrong_domain = bundle.clone();
    wrong_domain.images[0].bytes[40] ^= 1;
    assert!(wrong_domain.validate416(&physical, &specs).is_err());
    let mut duplicated = bundle.clone();
    duplicated.images.push(duplicated.images[0].clone());
    assert!(duplicated.validate416(&physical, &specs).is_err());
    let mut metadata_without_root = metadata.clone();
    metadata_without_root.physical_checkpoint = None;
    assert!(encode(&metadata_without_root).is_err());
    let mut damaged = encoded;
    let needle = b"CFCO1123";
    let image_start = damaged
        .windows(needle.len())
        .position(|v| v == needle)
        .unwrap();
    damaged[image_start + 40] ^= 1;
    assert!(decode(&damaged).is_err());
}

#[test]
fn cont568_checkpoint_adoption_metadata_requires_exact_tag_and_unique_nonzero_branch() {
    let remote = RevisionEffectId(0x1000_0000_0000_0001);
    let certificate = super::aggregate::DurableCheckpointAdoption568 {
        branch: crate::replication::ReplicationBranchId::new(42),
        local_effect: RevisionEffectId(17),
        target_revision: RevisionId::new(12),
    };
    let mut metadata = DurableStoreMetadata::default();
    metadata.checkpoint_adoptions568.insert(remote, certificate);
    let bytes = encode(&metadata).unwrap();
    assert_eq!(
        decode(&bytes).unwrap().checkpoint_adoptions568.get(&remote),
        Some(&certificate)
    );
    let mut corrupted = bytes.clone();
    let tag = 0xC568_u16.to_le_bytes();
    let index = corrupted.windows(2).rposition(|pair| pair == tag).unwrap();
    corrupted[index] = 0;
    assert!(decode(&corrupted).is_err());
    metadata
        .checkpoint_adoptions568
        .get_mut(&remote)
        .unwrap()
        .branch = crate::replication::ReplicationBranchId::new(0);
    assert!(decode(&encode(&metadata).unwrap()).is_err());
}

#[test]
fn cont623_migration_client_intent_checkpoint_version_and_fail_closed_legacy() {
    let target = kernel_schema::SemanticContext {
        schema: kernel_schema::Schema::new(kernel_types::SchemaRevisionId::new(6232)),
        environment: kernel_schema::SemanticEnvironment::new(kernel_types::SemanticEnvId::new(1)),
    };
    let program = kernel_transport::SchemaMigrationProgram::new(target, Vec::new(), Vec::new());
    let complement = DurableMigrationComplement::from_capsule(
        kernel_lens::ComplementCapsule {
            source_schema: kernel_types::SchemaRevisionId::new(6231),
            target_schema: kernel_types::SchemaRevisionId::new(6232),
            lens_spec: kernel_lens::LensSpecId(SemanticId::new(6233)),
            semantic_pins: kernel_lens::SemanticManifestId(SemanticId::new(6234)),
            encoding_version: 1,
            complement: Value::Unit,
        },
        kernel_lens::ComplementRetention::Forever,
    );
    let intent = DurableClientIntent::SchemaMigration {
        program: program.clone(),
        migration_complement: Some(complement.clone()),
    };
    let committed = DurableCommittedTransaction::from_client_intent(RevisionId::new(6235), intent);
    let mut encoded = Vec::new();
    super::intent_codec::encode_committed_transaction(&mut encoded, &committed).unwrap();
    assert_eq!(
        &encoded[8..11],
        &[0, 0, 7],
        "ungrouped, unguarded canonical migration checkpoint tag"
    );
    let restored =
        super::intent_codec::decode_committed_transaction(&mut Cursor::new(&encoded)).unwrap();
    assert_eq!(restored, committed);
    let changed = DurableMigrationComplement {
        lens_spec: kernel_lens::LensSpecId(SemanticId::new(9999)),
        ..complement.clone()
    };
    assert_ne!(
        restored.borrowed_client_intent(),
        DurableClientIntentView::SchemaMigration {
            program: &program,
            migration_complement: Some(&changed),
        }
    );
    assert_eq!(
        restored.borrowed_client_intent(),
        DurableClientIntentView::SchemaMigration {
            program: &program,
            migration_complement: Some(&complement),
        }
    );
    let historical = DurableCommittedTransaction::from_client_intent(
        RevisionId::new(6235),
        DurableClientIntent::SchemaMigration {
            program: program.clone(),
            migration_complement: None,
        },
    );
    let mut historical_bytes = Vec::new();
    super::intent_codec::encode_committed_transaction(&mut historical_bytes, &historical).unwrap();
    assert_eq!(
        &historical_bytes[8..11],
        &[0, 0, 6],
        "ungrouped, unguarded migration without complement tag"
    );
    let legacy =
        super::intent_codec::decode_committed_transaction(&mut Cursor::new(&historical_bytes))
            .unwrap();
    assert_eq!(legacy, historical);
    assert_ne!(
        legacy.borrowed_client_intent(),
        committed.borrowed_client_intent(),
        "missing historical complement cannot be certified as matching any exact retry"
    );
    let mut corrupted = encoded;
    let last_count = historical_bytes.len();
    corrupted[last_count..last_count + 4].copy_from_slice(&0_u32.to_le_bytes());
    assert!(
        super::intent_codec::decode_committed_transaction(&mut Cursor::new(&corrupted),).is_err(),
        "new tag requires exactly one complement"
    );
}

#[test]
fn cont660_metadata_extension_is_versioned_and_legacy_bytes_are_unchanged() {
    let mut plain = DurableStoreMetadata::default();
    let legacy_bytes = encode(&plain).unwrap();
    assert_eq!(decode(&legacy_bytes).unwrap(), plain);
    plain.historical_generation_capsule660 = Some(vec![0x47, 0x48, 0x47, 0x31, 9]);
    let new_bytes = encode(&plain).unwrap();
    assert!(new_bytes.starts_with(&legacy_bytes[..legacy_bytes.len() - 1]));
    assert_eq!(decode(&new_bytes).unwrap(), plain);
    assert_ne!(legacy_bytes, new_bytes);
    let mut bad_version = new_bytes.clone();
    let position = bad_version
        .windows(2)
        .position(|pair| pair == [0x60, 0xC6])
        .unwrap();
    bad_version[position + 2] = 2;
    assert!(decode(&bad_version).is_err());
    assert!(decode(&new_bytes[..new_bytes.len() - 1]).is_err());
    let exact = DurableStoreMetadata {
        semantic_compiler_policy: crate::DurableSemanticCompilerPolicy::ExactI64V1,
        ..plain
    };
    assert_eq!(decode(&encode(&exact).unwrap()).unwrap(), exact);
}

#[test]
fn cont692_observational_source_epoch_roundtrips_and_preserves_legacy_intents() {
    let make = |epoch| DurableTransactionIntent::RelationData {
        source_revision: RevisionId::new(69_200),
        target_revision: RevisionId::new(69_201),
        semantic_revision: kernel_types::SemanticRevision::new(
            kernel_types::SchemaRevisionId::new(692),
            kernel_types::SemanticEnvId::new(1),
        ),
        relation_mutations: Vec::new().into(),
        client_guard_digest: None,
        causal_observations: Vec::new(),
        causal_observation_groups: Vec::new(),
        relational_causal_observations: vec![DurableRelationalCausalObservation {
            observation_id: 1,
            observed_revision: RevisionId::new(69_200),
            intent_prefix: DurableIntentPrefix::empty(),
            source_transition_epoch: epoch,
            plan_factor_count_commitment700: None,
            multi_root_count_receipt703: None,
            mixed_count_sum_receipt707: None,
            forest_cohort_receipt732: None,
            query: RelExpr::Scan(SemanticId::new(692)),
        }],
        semantic_modules: Vec::new(),
        retention805: None,
    };
    let mut legacy = Vec::new();
    encode_transaction_intent(&mut legacy, &make(None)).unwrap();
    for epoch in [0_u64, 1, u64::MAX] {
        let mut encoded = Vec::new();
        encode_transaction_intent(&mut encoded, &make(Some(epoch))).unwrap();
        assert_eq!(encoded.len(), legacy.len() + 8);
        let mut cursor = Cursor::new(&encoded);
        assert_eq!(
            decode_transaction_intent(&mut cursor).unwrap(),
            make(Some(epoch))
        );
        assert!(
            decode_transaction_intent(&mut Cursor::new(&encoded[..encoded.len() - 1])).is_err()
        );
    }
    let mut cursor = Cursor::new(&legacy);
    assert_eq!(decode_transaction_intent(&mut cursor).unwrap(), make(None));
}

#[test]
fn cont700_versioned_plan_factor_count_proof_roundtrips_and_legacy_remains_unchanged() {
    let make = |proof, epoch| DurableTransactionIntent::RelationData {
        source_revision: RevisionId::new(70_000),
        target_revision: RevisionId::new(70_001),
        semantic_revision: kernel_types::SemanticRevision::new(
            kernel_types::SchemaRevisionId::new(700),
            kernel_types::SemanticEnvId::new(3),
        ),
        relation_mutations: Vec::new().into(),
        client_guard_digest: None,
        causal_observations: Vec::new(),
        causal_observation_groups: Vec::new(),
        relational_causal_observations: vec![DurableRelationalCausalObservation {
            observation_id: 1,
            observed_revision: RevisionId::new(70_000),
            intent_prefix: DurableIntentPrefix::empty(),
            source_transition_epoch: epoch,
            plan_factor_count_commitment700: proof,
            multi_root_count_receipt703: None,
            mixed_count_sum_receipt707: None,
            forest_cohort_receipt732: None,
            query: RelExpr::Scan(SemanticId::new(700)),
        }],
        semantic_modules: Vec::new(),
        retention805: None,
    };
    let mut legacy = Vec::new();
    encode_transaction_intent(&mut legacy, &make(None, Some(1))).unwrap();
    let mut encoded = Vec::new();
    let proof = [0xA7_u8; 32];
    encode_transaction_intent(&mut encoded, &make(Some(proof), Some(1))).unwrap();
    assert_eq!(encoded.len(), legacy.len() + 32);
    assert_eq!(
        decode_transaction_intent(&mut Cursor::new(&encoded)).unwrap(),
        make(Some(proof), Some(1))
    );
    assert_eq!(
        decode_transaction_intent(&mut Cursor::new(&legacy)).unwrap(),
        make(None, Some(1))
    );
    for truncated in 1..=32 {
        let cutoff = encoded.len() - truncated;
        assert!(decode_transaction_intent(&mut Cursor::new(&encoded[..cutoff])).is_err());
    }
    assert!(encode_transaction_intent(&mut Vec::new(), &make(Some(proof), None)).is_err());
}

#[test]
fn cont703_pfc2_multi_root_codec_requires_complete_ordered_group() {
    let left = SemanticId::new(70_310);
    let right = SemanticId::new(70_311);
    let eq = SemanticId::new(101);
    let join = RelExpr::JoinEq {
        left: Box::new(RelExpr::Scan(left)),
        right: Box::new(RelExpr::Scan(right)),
        left_column: 0,
        right_column: 0,
        equivalence: eq,
    };
    let queries = [
        RelExpr::Group {
            input: Box::new(join.clone()),
            group_columns: vec![],
            group_equivalences: vec![],
            aggregate: AggregateSpec::Count {
                result_equivalence: eq,
            },
        },
        RelExpr::Group {
            input: Box::new(join),
            group_columns: vec![0],
            group_equivalences: vec![eq],
            aggregate: AggregateSpec::Count {
                result_equivalence: eq,
            },
        },
    ];
    let mut observations = queries
        .into_iter()
        .enumerate()
        .map(|(root_index, query)| DurableRelationalCausalObservation {
            forest_cohort_receipt732: None,
            observation_id: root_index as u32 + 1,
            observed_revision: RevisionId::new(70_315),
            intent_prefix: DurableIntentPrefix::empty(),
            source_transition_epoch: Some(6),
            plan_factor_count_commitment700: None,
            multi_root_count_receipt703: Some(DurableMultiRootCountReceipt703 {
                group_commitment: [0x35; 32],
                transition_chain: [0x57; 32],
                initial_revision: RevisionId::new(70_310),
                root_index: root_index as u32,
                root_count: 2,
            }),
            mixed_count_sum_receipt707: None,
            query,
        })
        .collect::<Vec<_>>();
    let make =
        |items: &[DurableRelationalCausalObservation]| DurableTransactionIntent::RelationData {
            source_revision: RevisionId::new(70_315),
            target_revision: RevisionId::new(70_316),
            semantic_revision: kernel_types::SemanticRevision::new(
                kernel_types::SchemaRevisionId::new(1),
                kernel_types::SemanticEnvId::new(1),
            ),
            relation_mutations: Vec::new().into(),
            client_guard_digest: None,
            causal_observations: Vec::new(),
            causal_observation_groups: Vec::new(),
            relational_causal_observations: items.to_vec(),
            semantic_modules: Vec::new(),
            retention805: None,
        };
    let mut encoded = Vec::new();
    encode_transaction_intent(&mut encoded, &make(&observations)).unwrap();
    assert_eq!(
        decode_transaction_intent(&mut Cursor::new(&encoded)).unwrap(),
        make(&observations)
    );
    assert!(encode_transaction_intent(&mut Vec::new(), &make(&observations[..1])).is_err());
    observations[1]
        .multi_root_count_receipt703
        .as_mut()
        .unwrap()
        .root_index = 0;
    assert!(encode_transaction_intent(&mut Vec::new(), &make(&observations)).is_err());
    observations[1]
        .multi_root_count_receipt703
        .as_mut()
        .unwrap()
        .root_index = 1;
    observations[1]
        .multi_root_count_receipt703
        .as_mut()
        .unwrap()
        .transition_chain[0] ^= 1;
    assert!(encode_transaction_intent(&mut Vec::new(), &make(&observations)).is_err());
    observations[1]
        .multi_root_count_receipt703
        .as_mut()
        .unwrap()
        .transition_chain[0] ^= 1;
    observations[0].source_transition_epoch = None;
    assert!(encode_transaction_intent(&mut Vec::new(), &make(&observations)).is_err());
}

#[test]
fn cont707_pfc3_codec_requires_complete_count_sum_pair_and_keeps_pfc2_legacy() {
    let a = SemanticId::new(707_010);
    let b = SemanticId::new(707_011);
    let c = SemanticId::new(707_012);
    let eq = SemanticId::new(101);
    let joined = RelExpr::JoinEq {
        left: Box::new(RelExpr::JoinEq {
            left: Box::new(RelExpr::Scan(a)),
            right: Box::new(RelExpr::Scan(b)),
            left_column: 0,
            right_column: 0,
            equivalence: eq,
        }),
        right: Box::new(RelExpr::Scan(c)),
        left_column: 0,
        right_column: 0,
        equivalence: eq,
    };
    let queries = [
        RelExpr::Group {
            input: Box::new(joined.clone()),
            group_columns: vec![0],
            group_equivalences: vec![eq],
            aggregate: AggregateSpec::Count {
                result_equivalence: eq,
            },
        },
        RelExpr::Group {
            input: Box::new(joined),
            group_columns: vec![0],
            group_equivalences: vec![eq],
            aggregate: AggregateSpec::ExactF64Sum {
                value_column: 2,
                result_equivalence: eq,
            },
        },
    ];
    let observations = queries
        .into_iter()
        .enumerate()
        .map(|(root, query)| DurableRelationalCausalObservation {
            forest_cohort_receipt732: None,
            observation_id: root as u32 + 1,
            observed_revision: RevisionId::new(707_002),
            intent_prefix: DurableIntentPrefix::empty(),
            source_transition_epoch: Some(3),
            plan_factor_count_commitment700: None,
            multi_root_count_receipt703: None,
            mixed_count_sum_receipt707: Some(DurableMixedCountSumReceipt707 {
                group_commitment: [0x31; 32],
                operator_chain: [0x47; 32],
                initial_revision: RevisionId::new(707_000),
                root_index: root as u32,
                root_count: 2,
            }),
            query,
        })
        .collect::<Vec<_>>();
    let make =
        |items: &[DurableRelationalCausalObservation]| DurableTransactionIntent::RelationData {
            source_revision: RevisionId::new(707_002),
            target_revision: RevisionId::new(707_003),
            semantic_revision: kernel_types::SemanticRevision::new(
                kernel_types::SchemaRevisionId::new(1),
                kernel_types::SemanticEnvId::new(1),
            ),
            relation_mutations: Vec::new().into(),
            client_guard_digest: None,
            causal_observations: Vec::new(),
            causal_observation_groups: Vec::new(),
            relational_causal_observations: items.to_vec(),
            semantic_modules: Vec::new(),
            retention805: None,
        };
    let mut bytes = Vec::new();
    encode_transaction_intent(&mut bytes, &make(&observations)).unwrap();
    assert_eq!(
        decode_transaction_intent(&mut Cursor::new(&bytes)).unwrap(),
        make(&observations)
    );
    assert!(encode_transaction_intent(&mut Vec::new(), &make(&observations[..1])).is_err());
    let mut duplicate = observations.clone();
    duplicate[1]
        .mixed_count_sum_receipt707
        .as_mut()
        .unwrap()
        .root_index = 0;
    assert!(encode_transaction_intent(&mut Vec::new(), &make(&duplicate)).is_err());
    let mut wrong_chain = observations.clone();
    wrong_chain[1]
        .mixed_count_sum_receipt707
        .as_mut()
        .unwrap()
        .operator_chain[0] ^= 1;
    assert!(encode_transaction_intent(&mut Vec::new(), &make(&wrong_chain)).is_err());
    let mut conflict = observations.clone();
    conflict[0].plan_factor_count_commitment700 = Some([4; 32]);
    assert!(encode_transaction_intent(&mut Vec::new(), &make(&conflict)).is_err());
    let mut bad_roots = observations.clone();
    bad_roots[1].query = bad_roots[0].query.clone();
    assert!(encode_transaction_intent(&mut Vec::new(), &make(&bad_roots)).is_err());
}

#[test]
fn cont732_forest_cohort_wal_manifest_preserves_independent_order_and_rejects_forgery() {
    let revision = RevisionId::new(732_000);
    let semantic_revision = kernel_types::SemanticRevision::new(
        kernel_types::SchemaRevisionId::new(732),
        kernel_types::SemanticEnvId::new(1),
    );
    let scan = RelExpr::Scan(SemanticId::new(732));
    let filtered = RelExpr::FilterEqConst {
        input: Box::new(scan.clone()),
        column: 0,
        value: Value::I64(5),
        equivalence: SemanticId::new(733),
    };
    let make_group = |first: u32, order: [RelExpr; 2]| {
        let nodes = [
            (first, 0_u32, order[0].clone()),
            (first + 1, 1_u32, order[1].clone()),
        ];
        let commitment =
            crate::canonical_forest_cohort_commitment732(revision, semantic_revision, 7, 3, &nodes)
                .unwrap();
        order
            .into_iter()
            .enumerate()
            .map(|(index, query)| DurableRelationalCausalObservation {
                observation_id: first + index as u32,
                observed_revision: revision,
                intent_prefix: DurableIntentPrefix::empty(),
                source_transition_epoch: Some(7),
                plan_factor_count_commitment700: None,
                multi_root_count_receipt703: None,
                mixed_count_sum_receipt707: None,
                forest_cohort_receipt732: Some(DurableForestCohortReceipt732 {
                    group_commitment: commitment,
                    semantic_revision,
                    native_source1160: None,
                    root_index: index as u32,
                    root_count: 2,
                    root_node: index as u32,
                    node_count: 3,
                }),
                query,
            })
            .collect::<Vec<_>>()
    };
    let mut observations = make_group(1, [scan.clone(), filtered.clone()]);
    observations.extend(make_group(3, [filtered, scan]));
    let make =
        |items: &[DurableRelationalCausalObservation]| DurableTransactionIntent::RelationData {
            source_revision: revision,
            target_revision: RevisionId::new(revision.raw() + 1),
            semantic_revision,
            relation_mutations: Vec::new().into(),
            client_guard_digest: None,
            causal_observations: Vec::new(),
            causal_observation_groups: Vec::new(),
            relational_causal_observations: items.to_vec(),
            semantic_modules: Vec::new(),
            retention805: None,
        };
    let mut bytes = Vec::new();
    encode_transaction_intent(&mut bytes, &make(&observations)).unwrap();
    let restored = decode_transaction_intent(&mut Cursor::new(&bytes)).unwrap();
    assert_eq!(restored, make(&observations));
    assert!(encode_transaction_intent(&mut Vec::new(), &make(&observations[..3])).is_err());
    let mut wrong_root = observations.clone();
    wrong_root[1]
        .forest_cohort_receipt732
        .as_mut()
        .unwrap()
        .root_index = 0;
    assert!(encode_transaction_intent(&mut Vec::new(), &make(&wrong_root)).is_err());
    let mut wrong_digest = observations.clone();
    wrong_digest[1]
        .forest_cohort_receipt732
        .as_mut()
        .unwrap()
        .group_commitment[0] ^= 1;
    assert!(encode_transaction_intent(&mut Vec::new(), &make(&wrong_digest)).is_err());
    let mut wrong_schema = observations.clone();
    wrong_schema[1]
        .forest_cohort_receipt732
        .as_mut()
        .unwrap()
        .semantic_revision = kernel_types::SemanticRevision::new(
        kernel_types::SchemaRevisionId::new(733),
        kernel_types::SemanticEnvId::new(1),
    );
    assert!(encode_transaction_intent(&mut Vec::new(), &make(&wrong_schema)).is_err());
    let mut reversed = observations.clone();
    reversed[2].query = reversed[3].query.clone();
    assert!(encode_transaction_intent(&mut Vec::new(), &make(&reversed)).is_err());
    for count in 1..=40 {
        assert!(
            decode_transaction_intent(&mut Cursor::new(&bytes[..bytes.len() - count])).is_err()
        );
    }
    let legacy = make(&[]);
    let mut legacy_bytes = Vec::new();
    encode_transaction_intent(&mut legacy_bytes, &legacy).unwrap();
    assert_eq!(
        decode_transaction_intent(&mut Cursor::new(&legacy_bytes)).unwrap(),
        legacy
    );
}

#[test]
fn cont743_terminal_causal_frontier_uses_existing_metadata_codec() {
    let boundary = RevisionId::new(5_043);
    let predecessor = RevisionEffectId(5_042);
    let metadata = DurableStoreMetadata {
        causal_coverage_root: Some(boundary),
        revision_effect_frontiers: [(boundary, BTreeSet::from([predecessor]))]
            .into_iter()
            .collect(),
        ..DurableStoreMetadata::default()
    };
    let encoded = encode(&metadata).unwrap();
    let decoded = decode(&encoded).unwrap();
    assert_eq!(decoded, metadata);
    assert_eq!(encode(&decoded).unwrap(), encoded);
    assert!(decoded.revision_effects.is_empty());
    assert_eq!(
        decoded.revision_effect_frontiers[&boundary],
        BTreeSet::from([predecessor])
    );
}

#[test]
fn cont744_retired_retry_keys_share_canonical_checkpoint_with_live_retry() {
    let retained = DurableTransactionKey::new(IdempotencyEpoch::ZERO, ClientTransactionId::new(11));
    let retired = DurableTransactionKey::new(IdempotencyEpoch::ZERO, ClientTransactionId::new(17));
    let mut metadata = DurableStoreMetadata {
        current_idempotency_epoch: IdempotencyEpoch::ZERO,
        minimum_retry_epoch: IdempotencyEpoch::ZERO,
        committed_transactions: current_test_transactions(),
        retired_retry_keys744: [retired].into_iter().collect(),
        ..DurableStoreMetadata::default()
    };
    let encoded = encode(&metadata).unwrap();
    assert_eq!(decode(&encoded).unwrap(), metadata);
    assert!(!encoded.is_empty());

    metadata.retired_retry_keys744.insert(retained);
    assert!(encode(&metadata).is_err());
    metadata.retired_retry_keys744.remove(&retained);
    metadata
        .retired_retry_keys744
        .insert(DurableTransactionKey::new(
            IdempotencyEpoch::new(1),
            ClientTransactionId::new(22),
        ));
    assert!(encode(&metadata).is_err());
    metadata
        .retired_retry_keys744
        .remove(&DurableTransactionKey::new(
            IdempotencyEpoch::new(1),
            ClientTransactionId::new(22),
        ));
    metadata.retired_retry_keys744 = Default::default();
    assert_eq!(decode(&encode(&metadata).unwrap()).unwrap(), metadata);
}

#[test]
fn cont805_relation_retention_is_canonical_wal_and_retry_identity() {
    let legacy = DurableTransactionIntent::RelationData {
        source_revision: RevisionId::new(80_500),
        target_revision: RevisionId::new(80_501),
        semantic_revision: kernel_types::SemanticRevision::new(
            kernel_types::SchemaRevisionId::new(1),
            kernel_types::SemanticEnvId::new(1),
        ),
        relation_mutations: Vec::new().into(),
        client_guard_digest: None,
        causal_observations: Vec::new(),
        causal_observation_groups: Vec::new(),
        relational_causal_observations: Vec::new(),
        semantic_modules: Vec::new(),
        retention805: None,
    };
    let mut legacy_bytes = Vec::new();
    encode_transaction_intent(&mut legacy_bytes, &legacy).unwrap();
    assert_eq!(legacy_bytes[0], 1);
    assert_eq!(
        decode_transaction_intent(&mut Cursor::new(&legacy_bytes)).unwrap(),
        legacy
    );
    assert_eq!(legacy.relation_retention805(), None);

    for policy in [
        RelationDataRetention805::Forever,
        RelationDataRetention805::UntilEpoch(85),
        RelationDataRetention805::UntilRevision(RevisionId::new(80_510)),
    ] {
        let issued = legacy.clone().with_relation_retention805(policy);
        assert_eq!(issued.relation_retention805(), Some(policy));
        let mut wal = Vec::new();
        encode_transaction_intent(&mut wal, &issued).unwrap();
        assert_eq!(wal[0], 7);
        assert_eq!(
            decode_transaction_intent(&mut Cursor::new(&wal)).unwrap(),
            issued
        );
        assert!(decode_transaction_intent(&mut Cursor::new(&wal[..wal.len() - 1])).is_err());

        let committed =
            DurableCommittedTransaction::from_descriptor_intent(RevisionId::new(80_501), &issued);
        assert!(committed.same_client_intent(&issued));
        assert!(!committed.same_client_intent(&legacy));
        let mut retry_bytes = Vec::new();
        encode_committed_transaction(&mut retry_bytes, &committed).unwrap();
        assert_eq!(&retry_bytes[8..11], &[0, 0, 8]);
        let restored = decode_committed_transaction(&mut Cursor::new(&retry_bytes)).unwrap();
        assert_eq!(restored, committed);
        assert!(!restored.same_client_intent(&legacy));
        assert!(
            decode_committed_transaction(&mut Cursor::new(&retry_bytes[..retry_bytes.len() - 1],))
                .is_err()
        );
    }

    let issued = legacy
        .clone()
        .with_relation_retention805(RelationDataRetention805::Forever);
    let mut wal = Vec::new();
    encode_transaction_intent(&mut wal, &issued).unwrap();
    let version_byte = wal.len() - 2;
    wal[version_byte] = 2;
    assert!(decode_transaction_intent(&mut Cursor::new(&wal)).is_err());
    wal[version_byte] = 1;
    wal[version_byte + 1] = 0;
    assert!(decode_transaction_intent(&mut Cursor::new(&wal)).is_err());
    assert!(!RelationDataRetention805::Forever.release_is_due(RevisionId::new(80_900), 1000));
    assert!(!RelationDataRetention805::UntilEpoch(85).release_is_due(RevisionId::new(80_900), 84));
    assert!(RelationDataRetention805::UntilEpoch(85).release_is_due(RevisionId::new(80_900), 85));
    assert!(
        !RelationDataRetention805::UntilRevision(RevisionId::new(80_510))
            .release_is_due(RevisionId::new(80_509), 10)
    );
    assert!(
        RelationDataRetention805::UntilRevision(RevisionId::new(80_510))
            .release_is_due(RevisionId::new(80_510), 10)
    );
}

#[test]
fn cont817_retained_portable_checkpoint_appendix_is_versioned_and_backward_compatible() {
    let legacy = DurableStoreMetadata::default();
    let legacy_bytes = encode(&legacy).unwrap();
    assert_eq!(decode(&legacy_bytes).unwrap(), legacy);
    assert!(
        decode(&legacy_bytes)
            .unwrap()
            .retained_portable_checkpoint817
            .is_none()
    );

    let mut with_cph1 = legacy;
    let cph1 = vec![0x43, 0x50, 0x48, 0x31, 0, 1, 2, 3];
    with_cph1.retained_portable_checkpoint817 = Some(cph1.clone());
    let encoded = encode(&with_cph1).unwrap();
    assert_eq!(decode(&encoded).unwrap(), with_cph1);
    assert_eq!(encoded_len(&with_cph1).unwrap(), encoded.len() as u64);
    assert!(encoded.len() > legacy_bytes.len());

    let marker = 0xC817_u16.to_le_bytes();
    let appendix = encoded.windows(2).rposition(|w| w == marker).unwrap();
    let mut bad_version = encoded.clone();
    bad_version[appendix + 2] ^= 0x01;
    assert!(decode(&bad_version).is_err());
    let mut truncated = encoded.clone();
    truncated.pop();
    assert!(decode(&truncated).is_err());
    let mut corrupted_length = encoded.clone();
    corrupted_length[appendix + 4] = 0xff;
    assert!(decode(&corrupted_length).is_err());
    with_cph1.retained_portable_checkpoint817 = Some(Vec::new());
    assert!(encode(&with_cph1).is_err());
}

#[test]
fn cont1030_checkpoint_byte_frames_are_distinct_from_logical_counts() {
    use crate::binary_codec::{MAX_CANONICAL_PAYLOAD_LEN, MAX_COLLECTION_LEN};
    let id = MaterializationId::new(1030);
    let relation = SemanticId::new(3);
    let physical = crate::DurablePhysicalCheckpointImage {
        revision: RevisionId::new(7),
        schema_revision: kernel_types::SchemaRevisionId::new(2),
        relations: vec![crate::DurablePhysicalRelationImage {
            next_occurrence_slot: 0,
            relation,
            bytes: vec![0x5a; MAX_COLLECTION_LEN + 1].into(),
        }],
    };
    let mut causal = b"CFCO1123".to_vec();
    causal.extend_from_slice(&id.raw().to_le_bytes());
    causal.extend_from_slice(&physical.revision.raw().to_le_bytes());
    causal.extend_from_slice(&0_u64.to_le_bytes());
    causal.extend_from_slice(&crate::DurableCausalCheckpoint416::domain416(&physical));
    causal.resize(MAX_COLLECTION_LEN + 17, 0x6b);
    let metadata = DurableStoreMetadata {
        materializations: vec![crate::DurableMaterializationSpec {
            id,
            query: RelExpr::Scan(relation),
        }],
        causal_checkpoint416: Some(crate::DurableCausalCheckpoint416 {
            revision: physical.revision,
            schema_revision: physical.schema_revision,
            physical_digest: crate::DurableCausalCheckpoint416::physical_digest416(&physical),
            images: vec![crate::DurableCausalOutputImage416 {
                materialization: id,
                bytes: causal,
            }],
        }),
        physical_checkpoint: Some(physical),
        ..DurableStoreMetadata::default()
    };
    let encoded = encode(&metadata).unwrap();
    assert_eq!(decode(&encoded).unwrap(), metadata);
    let mut reader = std::io::Cursor::new(&encoded);
    assert_eq!(
        super::aggregate::decode_from_reader(&mut reader, encoded.len() as u64).unwrap(),
        metadata
    );
    let mut streamed = Vec::new();
    super::aggregate::stream(&metadata, &mut |bytes| {
        streamed.extend_from_slice(bytes);
        Ok(())
    })
    .unwrap();
    assert_eq!(streamed, encoded);
    assert_eq!(
        super::aggregate::encoded_len(&metadata).unwrap(),
        encoded.len() as u64
    );
    assert!(push_len(&mut Vec::new(), MAX_COLLECTION_LEN + 1).is_err());
    let mut huge = encoded.clone();
    let needle = [0x5a; 32];
    let start = huge
        .windows(needle.len())
        .position(|v| v == needle)
        .unwrap();
    assert_eq!(
        &huge[start - 4..start],
        &((MAX_COLLECTION_LEN + 1) as u32).to_le_bytes()
    );
    huge[start - 4..start].copy_from_slice(&((MAX_CANONICAL_PAYLOAD_LEN + 1) as u32).to_le_bytes());
    assert_eq!(decode(&huge).unwrap_err(), "byte frame exceeds bound");
    assert_eq!(
        decode(&encoded[..start + 64]).unwrap_err(),
        "byte frame is truncated"
    );
    let mut reader = std::io::Cursor::new(&encoded[..start + 64]);
    assert_eq!(
        super::aggregate::decode_from_reader(&mut reader, (start + 64) as u64).unwrap_err(),
        "byte frame is truncated"
    );
    let mut invalid = metadata;
    {
        let mut bytes = invalid.physical_checkpoint.as_mut().unwrap().relations[0]
            .bytes
            .to_vec()
            .unwrap();
        bytes.resize(MAX_CANONICAL_PAYLOAD_LEN + 1, 0);
        invalid.physical_checkpoint.as_mut().unwrap().relations[0].bytes = bytes.into();
    }
    assert!(matches!(
        encode(&invalid),
        Err(CodecError::CollectionTooLarge)
    ));
}

#[test]
fn cont1030_borrowed_checkpoint_rows_append_exact_and_rollback_on_error() {
    let rows = vec![
        vec![Value::I64(12), Value::Text("borrowed".into())],
        vec![Value::I64(9), Value::Unit],
    ];
    let expected = crate::encode_checkpoint_rows(&rows).unwrap();
    let mut out = vec![0xab; 17];
    crate::append_checkpoint_rows1030(&mut out, rows.len(), rows.iter().map(Vec::as_slice))
        .unwrap();
    assert_eq!(&out[17..], &expected);
    let before = out.clone();
    assert!(
        crate::append_checkpoint_rows1030(&mut out, 1, rows.iter().map(Vec::as_slice)).is_err()
    );
    assert_eq!(out, before);
    assert!(
        crate::append_checkpoint_rows1030(&mut out, 3, rows.iter().map(Vec::as_slice)).is_err()
    );
    assert_eq!(out, before);
}

#[test]
fn cont1030_historical_capsule_byte_frame_and_typed_rows() {
    use crate::CheckpointCellRef1030 as Cell;
    let metadata = DurableStoreMetadata {
        historical_generation_capsule660: Some(vec![0x31; 1_000_001]),
        ..DurableStoreMetadata::default()
    };
    let bytes = encode(&metadata).unwrap();
    assert_eq!(decode(&bytes).unwrap(), metadata);
    let rows = vec![vec![
        Value::Unit,
        Value::Bool(true),
        Value::I64(-7),
        Value::F64Bits(0x8000000000000000),
        Value::Text("текст".into()),
        Value::Option(Some(kernel_model::PayloadBox::new(Value::I64(5)))),
    ]];
    let cells = [
        Some(Cell::Unit),
        Some(Cell::Bool(true)),
        Some(Cell::I64(-7)),
        Some(Cell::F64Bits(0x8000000000000000)),
        Some(Cell::Text("текст")),
        Some(Cell::Value(&rows[0][5])),
    ];
    let mut encoded = Vec::new();
    crate::append_checkpoint_cells1030(&mut encoded, 1, [(6, cells)]).unwrap();
    assert_eq!(encoded, crate::encode_checkpoint_rows(&rows).unwrap());
    let before = encoded.clone();
    assert!(crate::append_checkpoint_cells1030(&mut encoded, 1, [(5, cells)]).is_err());
    assert_eq!(encoded, before);
    assert!(crate::append_checkpoint_cells1030(&mut encoded, 1, [(1, [None])]).is_err());
    assert_eq!(encoded, before);
}

#[test]
fn cont1080_shared_intent_codec_and_cow_preserve_exact_retry_authority() {
    use super::intent_codec::{decode_transaction_intent, encode_transaction_intent};
    let mut intent = DurableTransactionIntent::RelationData {
        source_revision: RevisionId::new(2),
        target_revision: RevisionId::new(3),
        semantic_revision: kernel_types::SemanticRevision::new(
            kernel_types::SchemaRevisionId::new(1),
            kernel_types::SemanticEnvId::new(1),
        ),
        relation_mutations: vec![DurableRelationMutation {
            relation: SemanticId::new(11),
            inserted: (0..512)
                .map(|i| {
                    vec![
                        Value::I64(i),
                        Value::Text(format!("immutable canonical intent payload {i}").into()),
                    ]
                })
                .collect(),
            removed: vec![],
            object_field_writes: vec![],
            authorization: DurableRelationAuthorization::default(),
        }]
        .into(),
        client_guard_digest: None,
        retention805: None,
        causal_observations: vec![],
        causal_observation_groups: vec![],
        relational_causal_observations: vec![],
        semantic_modules: vec![],
    };
    let mut encoded = Vec::new();
    encode_transaction_intent(&mut encoded, &intent).unwrap();
    let mut cursor = Cursor::new(&encoded);
    let decoded = decode_transaction_intent(&mut cursor).unwrap();
    cursor.finish().unwrap();
    assert_eq!(intent, decoded);
    let clone = intent.clone();
    let client = intent.client_intent_owned();
    if let (
        DurableTransactionIntent::RelationData {
            relation_mutations: a,
            ..
        },
        DurableTransactionIntent::RelationData {
            relation_mutations: b,
            ..
        },
        DurableClientIntent::RelationData {
            relation_mutations: c,
            ..
        },
    ) = (&intent, &clone, &client)
    {
        assert!(a.ptr_eq(b));
        assert!(a.ptr_eq(c));
    } else {
        panic!("wrong variant");
    }
    if let DurableTransactionIntent::RelationData {
        relation_mutations, ..
    } = &mut intent
    {
        relation_mutations[0].inserted.push(vec![Value::I64(-1)]);
    }
    assert_eq!(clone, decoded);
    assert_ne!(intent, clone);
    let mut reencoded = Vec::new();
    encode_transaction_intent(&mut reencoded, &clone).unwrap();
    assert_eq!(encoded, reencoded);
    for cut in [0, 1, 33, encoded.len() / 2, encoded.len() - 1] {
        assert!(decode_transaction_intent(&mut Cursor::new(&encoded[..cut])).is_err());
    }
}

#[test]
fn cont1162_native_cohort_retry_metadata_preserves_original_manifest() {
    let formation = RevisionId::new(11620);
    let semantic_revision = kernel_types::SemanticRevision::new(
        kernel_types::SchemaRevisionId::new(3),
        kernel_types::SemanticEnvId::new(4),
    );
    let query = RelExpr::Scan(SemanticId::new(9));
    let seal = [7; 32];
    let manifest = crate::canonical_forest_cohort_commitment732(
        formation,
        semantic_revision,
        1,
        1,
        &[(7, 0, query.clone())],
    )
    .unwrap();
    let observation = DurableRelationalCausalObservation {
        observation_id: 7,
        observed_revision: formation,
        intent_prefix: DurableIntentPrefix::empty(),
        source_transition_epoch: Some(1),
        plan_factor_count_commitment700: None,
        multi_root_count_receipt703: None,
        mixed_count_sum_receipt707: None,
        forest_cohort_receipt732: Some(DurableForestCohortReceipt732 {
            group_commitment: crate::native_forest_cohort_commitment1160(manifest, seal),
            native_source1160: Some(seal),
            semantic_revision,
            root_index: 0,
            root_count: 1,
            root_node: 0,
            node_count: 1,
        }),
        query,
    };
    let intent = DurableTransactionIntent::RelationData {
        source_revision: RevisionId::new(11621),
        target_revision: RevisionId::new(11622),
        semantic_revision,
        relation_mutations: Vec::new().into(),
        client_guard_digest: None,
        causal_observations: Vec::new(),
        causal_observation_groups: Vec::new(),
        relational_causal_observations: vec![observation.clone()],
        semantic_modules: Vec::new(),
        retention805: None,
    };
    let committed =
        DurableCommittedTransaction::from_descriptor_intent(intent.target_revision(), &intent);
    let retired = DurableCommittedTransaction::from_retired_carrier_h0002(
        intent.target_revision(),
        intent.client_intent_owned(),
        [[1; 32], [2; 32]],
    )
    .with_native_cohort_retry_identity1162(committed.native_cohort_retry_identity1162());
    for identity in [committed, retired] {
        let mut bytes = Vec::new();
        encode_committed_transaction(&mut bytes, &identity).unwrap();
        let restored = decode_committed_transaction(&mut Cursor::new(&bytes)).unwrap();
        assert_eq!(identity, restored);
        assert!(restored.same_client_intent(&intent));
        assert!(
            !restored.same_client_intent(
                &intent
                    .clone()
                    .with_relational_causal_observations(Vec::new())
            )
        );
        assert!(restored.matches_native_cohort_retry1162(std::slice::from_ref(&observation)));
        assert!(!restored.matches_native_cohort_retry1162(&[]));
        let mut forged = observation.clone();
        forged.query = RelExpr::Scan(SemanticId::new(10));
        assert!(!restored.matches_native_cohort_retry1162(&[forged]));
        let mut forged = observation.clone();
        let receipt = forged.forest_cohort_receipt732.as_mut().unwrap();
        receipt.native_source1160 = Some([8; 32]);
        receipt.group_commitment = crate::native_forest_cohort_commitment1160(manifest, [8; 32]);
        assert!(!restored.matches_native_cohort_retry1162(&[forged]));
        assert!(decode_committed_transaction(&mut Cursor::new(&bytes[..bytes.len() - 1])).is_err());
    }
}
