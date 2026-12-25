use kernel_semantics::{
    BuiltinSemanticModuleSpec, EquivalenceModule, OrderingModule, TokenizerModule,
};
use kernel_types::{RevisionId, SemanticId, SemanticRevision};
use std::collections::BTreeMap;

use crate::binary_codec::{BinarySource, encode_rows, push_bytes, push_len, push_u64, push_u128};
use crate::domain::DurableClientIntentView;
use crate::domain::{
    ClientIntentGuardDigest, DurableCausalObservationCoordinate, DurableCausalObservationGroup,
    DurableClientIntent, DurableCommittedTransaction, DurableIntentPrefix, DurableObservedScalar,
    DurableRelationMutation, DurableRelationRewriteIntent, DurableRelationalCausalObservation,
    DurableTransactionIntent, RelationDataRetention805,
};
use crate::runtime::CodecError;

use super::artifact_codec::{
    decode_materialization_specs, decode_migration_complements, encode_materialization_specs,
    encode_migration_complements,
};

fn encode_relation_retention805(
    out: &mut impl crate::binary_codec::BinarySink,
    retention: RelationDataRetention805,
) {
    out.push(1); // canonical relation-retention version
    match retention {
        RelationDataRetention805::Forever => out.push(1),
        RelationDataRetention805::UntilEpoch(epoch) => {
            out.push(2);
            push_u64(out, epoch);
        }
        RelationDataRetention805::UntilRevision(revision) => {
            out.push(3);
            push_u64(out, revision.raw());
        }
    }
}

fn decode_relation_retention805(
    cursor: &mut impl BinarySource,
) -> Result<RelationDataRetention805, &'static str> {
    if cursor.u8()? != 1 {
        return Err("unsupported original RelationData retention policy version");
    }
    match cursor.u8()? {
        1 => Ok(RelationDataRetention805::Forever),
        2 => Ok(RelationDataRetention805::UntilEpoch(cursor.u64()?)),
        3 => Ok(RelationDataRetention805::UntilRevision(RevisionId::new(
            cursor.u64()?,
        ))),
        _ => Err("invalid original RelationData retention policy tag"),
    }
}

pub(crate) fn native_cohort_retry_identity1162(
    observations: &[DurableRelationalCausalObservation],
) -> Result<Option<[u8; 32]>, CodecError> {
    if !observations.iter().any(|item| {
        item.forest_cohort_receipt732
            .is_some_and(|receipt| receipt.native_source1160.is_some())
    }) {
        return Ok(None);
    }
    use sha2::{Digest, Sha256};
    let mut ordered = observations.to_vec();
    ordered.sort_by_key(|item| item.observation_id);
    if ordered
        .windows(2)
        .any(|pair| pair[0].observation_id == pair[1].observation_id)
    {
        return Err(CodecError::CollectionTooLarge);
    }
    let mut bytes = b"cfmd.native-cohort-retry.v1\0".to_vec();
    encode_relational_causal_observations(&mut bytes, &ordered)?;
    Ok(Some(Sha256::digest(&bytes).into()))
}

pub(crate) fn encode_committed_transaction(
    out: &mut impl crate::binary_codec::BinarySink,
    committed: &DurableCommittedTransaction,
) -> Result<(), CodecError> {
    push_u64(out, committed.target_revision.raw());
    let group = committed.atomic_group_retry1213();
    crate::native_causal_codec::encode_atomic_group1213(out, group.map(|(group, _)| group));
    if let Some((_, source)) = group {
        push_u64(out, source.raw());
    }
    if let Some(identity) = committed.guarded_group_retry1219() {
        out.push(1);
        push_u64(out, identity.source().raw());
        encode_causal_observations(out, identity.scalar())?;
        encode_causal_observation_groups(out, identity.joint())?;
        encode_relational_causal_observations(out, identity.relational())?;
    } else {
        out.push(0);
    }
    let native = committed.native_cohort_retry_identity1162()?;
    match committed.borrowed_client_intent() {
        DurableClientIntentView::RelationData {
            semantic_revision,
            mutations,
            guard,
            retention805,
        } => {
            let identity = committed.retired_carrier_identity_h0002();
            out.push(
                match (identity.is_some(), retention805.is_some(), native.is_some()) {
                    (false, false, false) => 1,
                    (false, true, false) => 8,
                    (true, false, false) => 9,
                    (true, true, false) => 10,
                    (false, false, true) => 11,
                    (false, true, true) => 12,
                    (true, false, true) => 13,
                    (true, true, true) => 14,
                },
            );
            push_u64(out, semantic_revision.schema.raw());
            push_u64(out, semantic_revision.environment.raw());
            encode_relation_mutations(out, mutations)?;
            encode_optional_guard_digest(out, guard);
            if let Some(retention) = retention805 {
                encode_relation_retention805(out, retention);
            }
            if let Some(identity) = identity {
                for digest in identity {
                    out.extend_from_slice(&digest);
                }
            }
            if let Some(native) = native {
                out.extend_from_slice(&native);
            }
        }
        DurableClientIntentView::MixedRevision {
            semantic_revision,
            mutations,
            delta,
            guard,
        } => {
            out.push(if native.is_some() { 15 } else { 2 });
            push_u64(out, semantic_revision.schema.raw());
            push_u64(out, semantic_revision.environment.raw());
            encode_relation_mutations(out, mutations)?;
            super::model_delta_codec::encode_model_delta(out, delta)?;
            encode_optional_guard_digest(out, guard);
            if let Some(native) = native {
                out.extend_from_slice(&native);
            }
        }
        DurableClientIntentView::RelationRewrite {
            semantic_revision,
            mutations,
            rewrites,
        } => {
            out.push(3);
            push_u64(out, semantic_revision.schema.raw());
            push_u64(out, semantic_revision.environment.raw());
            encode_relation_mutations(out, mutations)?;
            encode_relation_rewrite_intents(out, rewrites)?;
        }
        DurableClientIntentView::RelationResolution {
            semantic_revision,
            mutations,
            rewrites,
            parents,
        } => {
            out.push(4);
            push_u64(out, semantic_revision.schema.raw());
            push_u64(out, semantic_revision.environment.raw());
            encode_relation_mutations(out, mutations)?;
            encode_relation_rewrite_intents(out, rewrites)?;
            push_len(out, parents.len())?;
            for parent in parents {
                push_u64(out, parent.raw());
            }
        }
        DurableClientIntentView::FullRevision {
            target,
            materializations,
        } => {
            out.push(5);
            push_bytes(out, target)?;
            match materializations {
                None => out.push(0),
                Some(specs) => {
                    out.push(1);
                    encode_materialization_specs(out, specs)?;
                }
            }
        }
        DurableClientIntentView::SchemaMigration {
            program,
            migration_complement,
        } => {
            match migration_complement {
                None => out.push(6),
                Some(_) => out.push(7),
            }
            super::migration_program_codec::encode_schema_migration_program(out, program)?;
            if let Some(complement) = migration_complement {
                encode_migration_complements(out, std::slice::from_ref(complement))?;
            }
        }
    }
    Ok(())
}

pub(crate) fn decode_committed_transaction(
    cursor: &mut impl BinarySource,
) -> Result<DurableCommittedTransaction, &'static str> {
    let target_revision = RevisionId::new(cursor.u64()?);
    let group = match crate::native_causal_codec::decode_atomic_group1213(cursor)? {
        Some(group) => Some((group, RevisionId::new(cursor.u64()?))),
        None => None,
    };
    let guarded = match cursor.u8()? {
        0 => None,
        1 => {
            let source = RevisionId::new(cursor.u64()?);
            let scalar = decode_causal_observations(cursor)?;
            let joint = decode_causal_observation_groups(cursor)?;
            let relational = decode_relational_causal_observations(cursor)?;
            Some(std::sync::Arc::new(
                crate::DurableGroupObservationIdentity1219::new(source, scalar, joint, relational)
                    .ok_or("invalid guarded group observation identity")?,
            ))
        }
        _ => return Err("invalid guarded group observation tag"),
    };
    let mut retired_carrier = None;
    let mut native = None;
    let intent = match cursor.u8()? {
        tag @ (1 | 8 | 9 | 10 | 11 | 12 | 13 | 14) => {
            let semantic_revision = decode_semantic_revision(cursor)?;
            let relation_mutations = decode_shared_relation_mutations1080(cursor)?;
            let guard_digest = decode_optional_guard_digest(cursor)?;
            let retention805 = if matches!(tag, 8 | 10 | 12 | 14) {
                Some(decode_relation_retention805(cursor)?)
            } else {
                None
            };
            if matches!(tag, 9 | 10 | 13 | 14) {
                retired_carrier = Some([
                    cursor
                        .take_owned(32)?
                        .try_into()
                        .map_err(|_| "invalid retired Carrier identity")?,
                    cursor
                        .take_owned(32)?
                        .try_into()
                        .map_err(|_| "invalid retired Carrier order identity")?,
                ]);
            }
            if matches!(tag, 11..=14) {
                native = Some(
                    cursor
                        .take_owned(32)?
                        .try_into()
                        .map_err(|_| "invalid native cohort retry identity")?,
                );
            }
            DurableClientIntent::RelationData {
                semantic_revision,
                relation_mutations,
                guard_digest,
                retention805,
            }
        }
        tag @ (2 | 15) => {
            let intent = DurableClientIntent::MixedRevision {
                semantic_revision: decode_semantic_revision(cursor)?,
                relation_mutations: decode_shared_relation_mutations1080(cursor)?,
                model_delta: super::model_delta_codec::decode_model_delta(cursor)?,
                guard_digest: decode_optional_guard_digest(cursor)?,
            };
            if tag == 15 {
                native = Some(
                    cursor
                        .take_owned(32)?
                        .try_into()
                        .map_err(|_| "invalid native cohort retry identity")?,
                );
            }
            intent
        }
        3 => DurableClientIntent::RelationRewrite {
            semantic_revision: decode_semantic_revision(cursor)?,
            relation_mutations: decode_shared_relation_mutations1080(cursor)?,
            rewrite_intents: decode_relation_rewrite_intents(cursor)?,
        },
        4 => {
            let semantic_revision = decode_semantic_revision(cursor)?;
            let relation_mutations = decode_shared_relation_mutations1080(cursor)?;
            let rewrite_intents = decode_relation_rewrite_intents(cursor)?;
            let count = cursor.len()?;
            let mut causal_parents = Vec::with_capacity(cursor.bounded_capacity(count));
            let mut previous = None;
            for _ in 0..count {
                let parent = RevisionId::new(cursor.u64()?);
                if previous.is_some_and(|prior| prior >= parent) {
                    return Err("committed resolution parents are not strictly sorted");
                }
                previous = Some(parent);
                causal_parents.push(parent);
            }
            DurableClientIntent::RelationResolution {
                semantic_revision,
                relation_mutations,
                rewrite_intents,
                causal_parents,
            }
        }
        5 => {
            let len = cursor.len()?;
            let encoded_target_revision = cursor.take_owned(len)?;
            let materializations = match cursor.u8()? {
                0 => None,
                1 => Some(decode_materialization_specs(cursor)?),
                _ => return Err("invalid committed full-revision materialization tag"),
            };
            DurableClientIntent::FullRevision {
                encoded_target_revision,
                materializations,
            }
        }
        6 => DurableClientIntent::SchemaMigration {
            program: super::migration_program_codec::decode_schema_migration_program(cursor)?,
            migration_complement: None,
        },
        7 => {
            let program = super::migration_program_codec::decode_schema_migration_program(cursor)?;
            let mut complements = decode_migration_complements(cursor)?;
            if complements.len() != 1 {
                return Err("committed migration intent must have exactly one complement");
            }
            DurableClientIntent::SchemaMigration {
                program,
                migration_complement: Some(complements.remove(0)),
            }
        }
        _ => return Err("invalid committed client intent tag"),
    };
    Ok((match retired_carrier {
        Some(identity) => DurableCommittedTransaction::from_retired_carrier_h0002(
            target_revision,
            intent,
            identity,
        ),
        None => DurableCommittedTransaction::from_client_intent(target_revision, intent),
    })
    .with_native_cohort_retry_identity1162(Ok(native))
    .with_atomic_group_retry1213(group)
    .with_guarded_group_retry1219(guarded))
}

fn decode_semantic_revision(
    cursor: &mut impl BinarySource,
) -> Result<SemanticRevision, &'static str> {
    Ok(SemanticRevision::new(
        kernel_types::SchemaRevisionId::new(cursor.u64()?),
        kernel_types::SemanticEnvId::new(cursor.u64()?),
    ))
}

fn encode_optional_guard_digest(
    out: &mut impl crate::binary_codec::BinarySink,
    digest: Option<ClientIntentGuardDigest>,
) {
    match digest {
        Some(digest) => {
            out.push(1);
            out.extend_from_slice(&digest.0);
        }
        None => out.push(0),
    }
}

fn decode_optional_guard_digest(
    cursor: &mut impl BinarySource,
) -> Result<Option<ClientIntentGuardDigest>, &'static str> {
    match cursor.u8()? {
        0 => Ok(None),
        1 => Ok(Some(decode_guard_digest(cursor)?)),
        _ => Err("invalid committed guard digest tag"),
    }
}

#[allow(clippy::too_many_lines)]
pub(crate) fn encode_transaction_intent(
    out: &mut impl crate::binary_codec::BinarySink,
    intent: &DurableTransactionIntent,
) -> Result<(), CodecError> {
    if !validate_forest_intent_binding732(intent) {
        return Err(CodecError::CollectionTooLarge);
    }
    match intent {
        DurableTransactionIntent::RelationData {
            source_revision,
            target_revision,
            semantic_revision,
            relation_mutations,
            client_guard_digest,
            causal_observations,
            causal_observation_groups,
            relational_causal_observations,
            semantic_modules,
            retention805,
        } => {
            out.push(if retention805.is_some() { 7 } else { 1 });
            push_u64(out, source_revision.raw());
            push_u64(out, target_revision.raw());
            push_u64(out, semantic_revision.schema.raw());
            push_u64(out, semantic_revision.environment.raw());
            encode_relation_mutations(out, relation_mutations)?;
            encode_optional_guard_digest(out, *client_guard_digest);
            encode_causal_observations(out, causal_observations)?;
            encode_causal_observation_groups(out, causal_observation_groups)?;
            encode_relational_causal_observations(out, relational_causal_observations)?;
            encode_semantic_module_specs(out, semantic_modules)?;
            if let Some(retention) = retention805 {
                encode_relation_retention805(out, *retention);
            }
        }
        DurableTransactionIntent::RelationRewrite {
            source_revision,
            target_revision,
            semantic_revision,
            relation_mutations,
            rewrite_intents,
            semantic_modules,
        } => {
            out.push(2);
            push_u64(out, source_revision.raw());
            push_u64(out, target_revision.raw());
            push_u64(out, semantic_revision.schema.raw());
            push_u64(out, semantic_revision.environment.raw());
            encode_relation_mutations(out, relation_mutations)?;
            encode_relation_rewrite_intents(out, rewrite_intents)?;
            encode_semantic_module_specs(out, semantic_modules)?;
        }
        DurableTransactionIntent::RelationResolution {
            source_revision,
            target_revision,
            semantic_revision,
            relation_mutations,
            rewrite_intents,
            causal_parents,
            semantic_modules,
        } => {
            out.push(3);
            push_u64(out, source_revision.raw());
            push_u64(out, target_revision.raw());
            push_u64(out, semantic_revision.schema.raw());
            push_u64(out, semantic_revision.environment.raw());
            encode_relation_mutations(out, relation_mutations)?;
            encode_relation_rewrite_intents(out, rewrite_intents)?;
            push_len(out, causal_parents.len())?;
            for parent in causal_parents {
                push_u64(out, parent.raw());
            }
            encode_semantic_module_specs(out, semantic_modules)?;
        }
        DurableTransactionIntent::MixedRevision {
            source_revision,
            target_revision,
            semantic_revision,
            relation_mutations,
            model_delta,
            client_guard_digest,
            causal_observations,
            causal_observation_groups,
            relational_causal_observations,
            semantic_modules,
        } => {
            out.push(4);
            push_u64(out, source_revision.raw());
            push_u64(out, target_revision.raw());
            push_u64(out, semantic_revision.schema.raw());
            push_u64(out, semantic_revision.environment.raw());
            encode_relation_mutations(out, relation_mutations)?;
            super::model_delta_codec::encode_model_delta(out, model_delta)?;
            encode_optional_guard_digest(out, *client_guard_digest);
            encode_causal_observations(out, causal_observations)?;
            encode_causal_observation_groups(out, causal_observation_groups)?;
            encode_relational_causal_observations(out, relational_causal_observations)?;
            encode_semantic_module_specs(out, semantic_modules)?;
        }
        DurableTransactionIntent::FullRevision {
            target_revision,
            encoded_target_revision,
            materializations,
            semantic_modules,
        } => {
            out.push(5);
            push_u64(out, target_revision.raw());
            push_bytes(out, encoded_target_revision)?;
            match materializations {
                None => out.push(0),
                Some(specs) => {
                    out.push(1);
                    encode_materialization_specs(out, specs)?;
                }
            }
            encode_semantic_module_specs(out, semantic_modules)?;
        }
        DurableTransactionIntent::SchemaMigration {
            source_revision,
            target_revision,
            program,
            migration_complement,
            semantic_modules,
        } => {
            out.push(6);
            push_u64(out, source_revision.raw());
            push_u64(out, target_revision.raw());
            super::migration_program_codec::encode_schema_migration_program(out, program)?;
            encode_migration_complements(out, std::slice::from_ref(migration_complement))?;
            encode_semantic_module_specs(out, semantic_modules)?;
        }
    }
    Ok(())
}

pub(crate) fn decode_transaction_intent(
    cursor: &mut impl BinarySource,
) -> Result<DurableTransactionIntent, &'static str> {
    let tag = cursor.u8()?;
    let intent = match tag {
        tag @ (1 | 7) => {
            let source_revision = RevisionId::new(cursor.u64()?);
            let target_revision = RevisionId::new(cursor.u64()?);
            let semantic_revision = SemanticRevision::new(
                kernel_types::SchemaRevisionId::new(cursor.u64()?),
                kernel_types::SemanticEnvId::new(cursor.u64()?),
            );
            let relation_mutations = decode_shared_relation_mutations1080(cursor)?;
            let client_guard_digest = decode_optional_guard_digest(cursor)?;
            let causal_observations = decode_causal_observations(cursor)?;
            let causal_observation_groups = decode_causal_observation_groups(cursor)?;
            let relational_causal_observations = decode_relational_causal_observations(cursor)?;
            let semantic_modules = decode_semantic_module_specs(cursor)?;
            let retention805 = if tag == 7 {
                Some(decode_relation_retention805(cursor)?)
            } else {
                None
            };
            Ok(DurableTransactionIntent::RelationData {
                source_revision,
                target_revision,
                semantic_revision,
                relation_mutations,
                client_guard_digest,
                causal_observations,
                causal_observation_groups,
                relational_causal_observations,
                semantic_modules,
                retention805,
            })
        }
        2 => {
            let source_revision = RevisionId::new(cursor.u64()?);
            let target_revision = RevisionId::new(cursor.u64()?);
            let semantic_revision = SemanticRevision::new(
                kernel_types::SchemaRevisionId::new(cursor.u64()?),
                kernel_types::SemanticEnvId::new(cursor.u64()?),
            );
            let relation_mutations = decode_shared_relation_mutations1080(cursor)?;
            let rewrite_intents = decode_relation_rewrite_intents(cursor)?;
            if relation_mutations.len() != rewrite_intents.len()
                || relation_mutations
                    .iter()
                    .zip(&rewrite_intents)
                    .any(|(m, i)| m.relation != i.relation)
            {
                return Err("relation rewrite intents do not match relation mutations");
            }
            Ok(DurableTransactionIntent::RelationRewrite {
                source_revision,
                target_revision,
                semantic_revision,
                relation_mutations,
                rewrite_intents,
                semantic_modules: decode_semantic_module_specs(cursor)?,
            })
        }
        3 => decode_relation_resolution_intent(cursor),
        4 => Ok(DurableTransactionIntent::MixedRevision {
            source_revision: RevisionId::new(cursor.u64()?),
            target_revision: RevisionId::new(cursor.u64()?),
            semantic_revision: SemanticRevision::new(
                kernel_types::SchemaRevisionId::new(cursor.u64()?),
                kernel_types::SemanticEnvId::new(cursor.u64()?),
            ),
            relation_mutations: decode_shared_relation_mutations1080(cursor)?,
            model_delta: super::model_delta_codec::decode_model_delta(cursor)?,
            client_guard_digest: decode_optional_guard_digest(cursor)?,
            causal_observations: decode_causal_observations(cursor)?,
            causal_observation_groups: decode_causal_observation_groups(cursor)?,
            relational_causal_observations: decode_relational_causal_observations(cursor)?,
            semantic_modules: decode_semantic_module_specs(cursor)?,
        }),
        5 => {
            let target_revision = RevisionId::new(cursor.u64()?);
            let len = cursor.len()?;
            let encoded_target_revision = cursor.take_owned(len)?;
            let materializations = match cursor.u8()? {
                0 => None,
                1 => Some(decode_materialization_specs(cursor)?),
                _ => return Err("invalid transaction intent materialization tag"),
            };
            Ok(DurableTransactionIntent::FullRevision {
                target_revision,
                encoded_target_revision,
                materializations,
                semantic_modules: decode_semantic_module_specs(cursor)?,
            })
        }
        6 => {
            let source_revision = RevisionId::new(cursor.u64()?);
            let target_revision = RevisionId::new(cursor.u64()?);
            let program = super::migration_program_codec::decode_schema_migration_program(cursor)?;
            let mut complements = decode_migration_complements(cursor)?;
            if complements.len() != 1 {
                return Err("schema migration intent must carry exactly one complement");
            }
            Ok(DurableTransactionIntent::SchemaMigration {
                source_revision,
                target_revision,
                program,
                migration_complement: complements.remove(0),
                semantic_modules: std::sync::Arc::new(decode_semantic_module_specs(cursor)?),
            })
        }
        _ => Err("unsupported pre-release transaction intent tag"),
    }?;
    if !validate_forest_intent_binding732(&intent) {
        return Err("forest cohort manifest is not bound to the transaction schema and source");
    }
    Ok(intent)
}

fn validate_forest_intent_binding732(intent: &DurableTransactionIntent) -> bool {
    let (source, semantic, observations) = match intent {
        DurableTransactionIntent::RelationData {
            source_revision,
            semantic_revision,
            relational_causal_observations,
            ..
        }
        | DurableTransactionIntent::MixedRevision {
            source_revision,
            semantic_revision,
            relational_causal_observations,
            ..
        } => (
            *source_revision,
            *semantic_revision,
            relational_causal_observations.as_slice(),
        ),
        _ => return true,
    };
    observations.iter().all(|observation| {
        observation.forest_cohort_receipt732.is_none_or(|receipt| {
            receipt.semantic_revision == semantic
                && if receipt.native_source1160.is_some() {
                    observation.observed_revision <= source
                } else {
                    observation.observed_revision == source
                }
        })
    })
}

pub(crate) fn canonical_relation_mutations_identity(
    mutations: &[DurableRelationMutation],
) -> Result<Vec<u8>, CodecError> {
    let mut out = Vec::new();
    encode_relation_mutations(&mut out, mutations)?;
    Ok(out)
}

fn validate_mixed_count_sum_groups707(observations: &[DurableRelationalCausalObservation]) -> bool {
    let mut groups = BTreeMap::<[u8; 32], Vec<&DurableRelationalCausalObservation>>::new();
    for observation in observations {
        if let Some(receipt) = observation.mixed_count_sum_receipt707 {
            if observation.plan_factor_count_commitment700.is_some()
                || observation.multi_root_count_receipt703.is_some()
                || observation
                    .source_transition_epoch
                    .is_none_or(|epoch| epoch == 0)
                || !observation.intent_prefix.is_empty()
                || receipt.root_count != 2
                || receipt.root_index >= 2
                || receipt.initial_revision > observation.observed_revision
            {
                return false;
            }
            groups
                .entry(receipt.group_commitment)
                .or_default()
                .push(observation);
        }
    }
    for members in groups.values() {
        if members.len() != 2 {
            return false;
        }
        let mut roots = members.clone();
        roots.sort_by_key(|o| o.mixed_count_sum_receipt707.unwrap().root_index);
        let first = roots[0].mixed_count_sum_receipt707.unwrap();
        let second = roots[1].mixed_count_sum_receipt707.unwrap();
        if first.root_index != 0
            || second.root_index != 1
            || first.operator_chain != second.operator_chain
            || first.initial_revision != second.initial_revision
            || roots[0].observed_revision != roots[1].observed_revision
            || roots[0].source_transition_epoch != roots[1].source_transition_epoch
            || !kernel_query::SourceCountExactSumFactorWitness705::admits_mixed_count_sum_roots707(
                &[roots[0].query.clone(), roots[1].query.clone()],
            )
        {
            return false;
        }
    }
    true
}

fn validate_multi_root_groups703(observations: &[DurableRelationalCausalObservation]) -> bool {
    let mut groups = BTreeMap::<[u8; 32], Vec<&DurableRelationalCausalObservation>>::new();
    for observation in observations {
        if let Some(proof) = observation.multi_root_count_receipt703 {
            groups
                .entry(proof.group_commitment)
                .or_default()
                .push(observation);
        }
    }
    for members in groups.values() {
        if members.len() != 2 {
            return false;
        }
        let mut roots = members.clone();
        roots
            .sort_by_key(|observation| observation.multi_root_count_receipt703.unwrap().root_index);
        let Some(first) = roots[0].multi_root_count_receipt703 else {
            return false;
        };
        let Some(second) = roots[1].multi_root_count_receipt703 else {
            return false;
        };
        if first.root_index != 0
            || second.root_index != 1
            || first.root_count != 2
            || second.root_count != 2
            || first.transition_chain != second.transition_chain
            || first.initial_revision != second.initial_revision
            || roots[0].observed_revision != roots[1].observed_revision
            || roots[0].source_transition_epoch != roots[1].source_transition_epoch
            || !kernel_query::SourceMultiRootFactorCountWitness702::admits_count_roots703(&[
                roots[0].query.clone(),
                roots[1].query.clone(),
            ])
        {
            return false;
        }
    }
    true
}

fn validate_forest_cohorts732(observations: &[DurableRelationalCausalObservation]) -> bool {
    let mut groups = BTreeMap::<[u8; 32], Vec<&DurableRelationalCausalObservation>>::new();
    for observation in observations {
        if let Some(receipt) = observation.forest_cohort_receipt732 {
            if observation.plan_factor_count_commitment700.is_some()
                || observation.multi_root_count_receipt703.is_some()
                || observation.mixed_count_sum_receipt707.is_some()
                || observation
                    .source_transition_epoch
                    .is_none_or(|epoch| epoch == 0)
                || !observation.intent_prefix.is_empty()
                || (receipt.native_source1160.is_some()
                    && observation.source_transition_epoch != Some(1))
                || receipt.root_count == 0
                || receipt.node_count == 0
                || receipt.root_index >= receipt.root_count
                || receipt.root_node >= receipt.node_count
            {
                return false;
            }
            groups
                .entry(receipt.group_commitment)
                .or_default()
                .push(observation);
        }
    }
    for (commitment, members) in groups {
        let Some(first) = members[0].forest_cohort_receipt732 else {
            return false;
        };
        if members.len() != first.root_count as usize {
            return false;
        }
        let mut roots = members;
        roots.sort_by_key(|observation| observation.forest_cohort_receipt732.unwrap().root_index);
        let mut root_manifest = Vec::with_capacity(roots.len());
        for (index, observation) in roots.iter().enumerate() {
            let receipt = observation.forest_cohort_receipt732.unwrap();
            if receipt.group_commitment != commitment
                || receipt.root_index != index as u32
                || receipt.root_count != first.root_count
                || receipt.node_count != first.node_count
                || receipt.semantic_revision != first.semantic_revision
                || receipt.native_source1160 != first.native_source1160
                || observation.observed_revision != roots[0].observed_revision
                || observation.source_transition_epoch != roots[0].source_transition_epoch
            {
                return false;
            }
            root_manifest.push((
                observation.observation_id,
                receipt.root_node,
                observation.query.clone(),
            ));
        }
        let Ok(manifest) = crate::canonical_forest_cohort_commitment732(
            roots[0].observed_revision,
            first.semantic_revision,
            roots[0].source_transition_epoch.unwrap(),
            first.node_count,
            &root_manifest,
        ) else {
            return false;
        };
        let expected = first.native_source1160.map_or(manifest, |source| {
            crate::native_forest_cohort_commitment1160(manifest, source)
        });
        if expected != commitment {
            return false;
        }
    }
    true
}

fn encode_relational_causal_observations(
    out: &mut impl crate::binary_codec::BinarySink,
    observations: &[DurableRelationalCausalObservation],
) -> Result<(), CodecError> {
    if !validate_multi_root_groups703(observations)
        || !validate_mixed_count_sum_groups707(observations)
        || !validate_forest_cohorts732(observations)
    {
        return Err(CodecError::CollectionTooLarge);
    }
    let mut node_by_key = BTreeMap::<(u64, Vec<u8>), u64>::new();
    let mut nodes = Vec::<(u64, Vec<DurableRelationMutation>)>::new();
    let mut observation_prefix_refs = Vec::with_capacity(observations.len());
    for observation in observations {
        let mut parent_ref = 0_u64;
        for segment in observation.intent_prefix.segments_oldest_first() {
            if segment.is_empty() {
                continue;
            }
            let mut encoded = Vec::new();
            encode_relation_mutations(&mut encoded, segment)?;
            let key = (parent_ref, encoded);
            parent_ref = if let Some(existing) = node_by_key.get(&key) {
                *existing
            } else {
                let id =
                    u64::try_from(nodes.len() + 1).map_err(|_| CodecError::CollectionTooLarge)?;
                node_by_key.insert(key, id);
                nodes.push((parent_ref, segment.to_vec()));
                id
            };
        }
        observation_prefix_refs.push(parent_ref);
    }
    push_len(out, nodes.len())?;
    for (parent_ref, segment) in &nodes {
        push_u64(out, *parent_ref);
        encode_relation_mutations(out, segment)?;
    }
    push_len(out, observations.len())?;
    for (observation, prefix_ref) in observations.iter().zip(observation_prefix_refs) {
        out.extend_from_slice(&observation.observation_id.to_le_bytes());
        push_u64(out, observation.observed_revision.raw());
        if prefix_ref & (63_u64 << 58) != 0 {
            return Err(CodecError::CollectionTooLarge);
        }
        let tagged_prefix = prefix_ref
            | if observation.source_transition_epoch.is_some() {
                1_u64 << 63
            } else {
                0
            }
            | if observation.plan_factor_count_commitment700.is_some() {
                1_u64 << 62
            } else {
                0
            }
            | if observation.multi_root_count_receipt703.is_some() {
                1_u64 << 61
            } else {
                0
            }
            | if observation.mixed_count_sum_receipt707.is_some() {
                1_u64 << 60
            } else {
                0
            }
            | if observation.forest_cohort_receipt732.is_some() {
                1_u64 << 59
            } else {
                0
            }
            | if observation
                .forest_cohort_receipt732
                .is_some_and(|r| r.native_source1160.is_some())
            {
                1_u64 << 58
            } else {
                0
            };
        push_u64(out, tagged_prefix);
        if let Some(epoch) = observation.source_transition_epoch {
            push_u64(out, epoch);
        }
        if let Some(commitment) = observation.plan_factor_count_commitment700 {
            if observation.source_transition_epoch.is_none() {
                return Err(CodecError::CollectionTooLarge);
            }
            out.extend_from_slice(&commitment);
        }
        if let Some(proof) = observation.multi_root_count_receipt703 {
            if observation.plan_factor_count_commitment700.is_some()
                || observation
                    .source_transition_epoch
                    .is_none_or(|epoch| epoch == 0)
                || proof.root_count != 2
                || proof.root_index >= proof.root_count
                || proof.initial_revision > observation.observed_revision
                || !observation.intent_prefix.is_empty()
            {
                return Err(CodecError::CollectionTooLarge);
            }
            out.extend_from_slice(&proof.group_commitment);
            out.extend_from_slice(&proof.transition_chain);
            push_u64(out, proof.initial_revision.raw());
            push_u64(out, u64::from(proof.root_index));
            push_u64(out, u64::from(proof.root_count));
        }
        if let Some(proof) = observation.mixed_count_sum_receipt707 {
            if observation.plan_factor_count_commitment700.is_some()
                || observation.multi_root_count_receipt703.is_some()
                || observation
                    .source_transition_epoch
                    .is_none_or(|epoch| epoch == 0)
                || proof.root_count != 2
                || proof.root_index >= proof.root_count
                || proof.initial_revision > observation.observed_revision
                || !observation.intent_prefix.is_empty()
            {
                return Err(CodecError::CollectionTooLarge);
            }
            out.extend_from_slice(&proof.group_commitment);
            out.extend_from_slice(&proof.operator_chain);
            push_u64(out, proof.initial_revision.raw());
            push_u64(out, u64::from(proof.root_index));
            push_u64(out, u64::from(proof.root_count));
        }
        if let Some(receipt) = observation.forest_cohort_receipt732 {
            out.extend_from_slice(&receipt.group_commitment);
            push_u64(out, receipt.semantic_revision.schema.raw());
            push_u64(out, receipt.semantic_revision.environment.raw());
            push_u64(out, u64::from(receipt.root_index));
            push_u64(out, u64::from(receipt.root_count));
            push_u64(out, u64::from(receipt.root_node));
            push_u64(out, u64::from(receipt.node_count));
            if let Some(source) = receipt.native_source1160 {
                out.extend_from_slice(&source);
            }
        }
        super::query_codec::encode_rel_expr(out, &observation.query, 0)?;
    }
    Ok(())
}

fn decode_relational_causal_observations(
    cursor: &mut impl BinarySource,
) -> Result<Vec<DurableRelationalCausalObservation>, &'static str> {
    let node_count = cursor.len()?;
    let mut prefixes =
        Vec::<DurableIntentPrefix>::with_capacity(cursor.bounded_capacity(node_count));
    for node_index in 0..node_count {
        let parent_ref = cursor.u64()?;
        if usize::try_from(parent_ref).map_err(|_| "invalid relational intent prefix parent")?
            > node_index
        {
            return Err("relational intent prefix parent must precede child");
        }
        let segment = decode_relation_mutations(cursor)?;
        if segment.is_empty() {
            return Err("relational intent prefix segment must not be empty");
        }
        let parent = if parent_ref == 0 {
            DurableIntentPrefix::empty()
        } else {
            prefixes
                .get(
                    usize::try_from(parent_ref - 1)
                        .map_err(|_| "invalid relational intent prefix parent")?,
                )
                .cloned()
                .ok_or("invalid relational intent prefix parent")?
        };
        prefixes.push(parent.append(segment));
    }
    let count = cursor.len()?;
    let mut observations = Vec::with_capacity(cursor.bounded_capacity(count));
    let mut previous = None;
    for _ in 0..count {
        let observation_id = cursor.u32()?;
        if previous.is_some_and(|prior| prior >= observation_id) {
            return Err("relational causal observations are not strictly sorted by id");
        }
        previous = Some(observation_id);
        let observed_revision = RevisionId::new(cursor.u64()?);
        let tagged_prefix_ref = cursor.u64()?;
        let source_transition_epoch = if tagged_prefix_ref & (1_u64 << 63) != 0 {
            Some(cursor.u64()?)
        } else {
            None
        };
        let plan_factor_count_commitment700 = if tagged_prefix_ref & (1_u64 << 62) != 0 {
            if source_transition_epoch.is_none() {
                return Err("Plan/Factor bridge commitment requires a source-issued epoch");
            }
            Some(
                cursor
                    .take_owned(32)?
                    .try_into()
                    .map_err(|_| "invalid Plan/Factor bridge commitment")?,
            )
        } else {
            None
        };
        let multi_root_count_receipt703 = if tagged_prefix_ref & (1_u64 << 61) != 0 {
            if plan_factor_count_commitment700.is_some()
                || source_transition_epoch.is_none_or(|epoch| epoch == 0)
            {
                return Err("multi-root proof conflicts with PFC1 or lacks epoch");
            }
            let group_commitment = cursor
                .take_owned(32)?
                .try_into()
                .map_err(|_| "invalid multi-root group commitment")?;
            let transition_chain = cursor
                .take_owned(32)?
                .try_into()
                .map_err(|_| "invalid multi-root transition chain")?;
            let initial_revision = RevisionId::new(cursor.u64()?);
            let root_index =
                u32::try_from(cursor.u64()?).map_err(|_| "invalid multi-root index")?;
            let root_count =
                u32::try_from(cursor.u64()?).map_err(|_| "invalid multi-root count")?;
            if root_count != 2 || root_index >= root_count || initial_revision > observed_revision {
                return Err("invalid multi-root receipt coordinates");
            }
            Some(super::super::domain::DurableMultiRootCountReceipt703 {
                group_commitment,
                transition_chain,
                initial_revision,
                root_index,
                root_count,
            })
        } else {
            None
        };
        let mixed_count_sum_receipt707 = if tagged_prefix_ref & (1_u64 << 60) != 0 {
            if plan_factor_count_commitment700.is_some()
                || multi_root_count_receipt703.is_some()
                || source_transition_epoch.is_none_or(|epoch| epoch == 0)
            {
                return Err("PFC3 conflicts with PFC1/PFC2 or lacks epoch");
            }
            let group_commitment = cursor
                .take_owned(32)?
                .try_into()
                .map_err(|_| "invalid PFC3 group commitment")?;
            let operator_chain = cursor
                .take_owned(32)?
                .try_into()
                .map_err(|_| "invalid PFC3 operator chain")?;
            let initial_revision = RevisionId::new(cursor.u64()?);
            let root_index = u32::try_from(cursor.u64()?).map_err(|_| "invalid PFC3 root index")?;
            let root_count = u32::try_from(cursor.u64()?).map_err(|_| "invalid PFC3 root count")?;
            if root_count != 2 || root_index >= root_count || initial_revision > observed_revision {
                return Err("invalid PFC3 receipt coordinates");
            }
            Some(super::super::domain::DurableMixedCountSumReceipt707 {
                group_commitment,
                operator_chain,
                initial_revision,
                root_index,
                root_count,
            })
        } else {
            None
        };
        let forest_cohort_receipt732 = if tagged_prefix_ref & (1_u64 << 59) != 0 {
            let group_commitment = cursor
                .take_owned(32)?
                .try_into()
                .map_err(|_| "invalid forest cohort digest")?;
            let semantic_revision = kernel_types::SemanticRevision::new(
                kernel_types::SchemaRevisionId::new(cursor.u64()?),
                kernel_types::SemanticEnvId::new(cursor.u64()?),
            );
            let root_index =
                u32::try_from(cursor.u64()?).map_err(|_| "invalid forest root index")?;
            let root_count =
                u32::try_from(cursor.u64()?).map_err(|_| "invalid forest root count")?;
            let root_node = u32::try_from(cursor.u64()?).map_err(|_| "invalid forest root node")?;
            let node_count =
                u32::try_from(cursor.u64()?).map_err(|_| "invalid forest node count")?;
            let native_source1160 = if tagged_prefix_ref & (1_u64 << 58) != 0 {
                Some(
                    cursor
                        .take_owned(32)?
                        .try_into()
                        .map_err(|_| "invalid native cohort source seal")?,
                )
            } else {
                None
            };
            Some(crate::DurableForestCohortReceipt732 {
                group_commitment,
                semantic_revision,
                root_index,
                root_count,
                root_node,
                node_count,
                native_source1160,
            })
        } else {
            if tagged_prefix_ref & (1_u64 << 58) != 0 {
                return Err("native cohort source seal requires manifest");
            }
            None
        };
        let prefix_ref = tagged_prefix_ref & !(63_u64 << 58);
        let intent_prefix = if prefix_ref == 0 {
            DurableIntentPrefix::empty()
        } else {
            let index = usize::try_from(prefix_ref - 1)
                .map_err(|_| "invalid relational intent prefix reference")?;
            prefixes
                .get(index)
                .cloned()
                .ok_or("invalid relational intent prefix reference")?
        };
        if (multi_root_count_receipt703.is_some() || mixed_count_sum_receipt707.is_some())
            && !intent_prefix.is_empty()
        {
            return Err("multi-root proof cannot contain a candidate intent prefix");
        }
        observations.push(DurableRelationalCausalObservation {
            observation_id,
            observed_revision,
            intent_prefix,
            source_transition_epoch,
            plan_factor_count_commitment700,
            multi_root_count_receipt703,
            mixed_count_sum_receipt707,
            forest_cohort_receipt732,
            query: super::query_codec::decode_rel_expr(cursor, 0)?,
        });
    }
    if !validate_multi_root_groups703(&observations)
        || !validate_mixed_count_sum_groups707(&observations)
        || !validate_forest_cohorts732(&observations)
    {
        return Err("incomplete or inconsistent multi-root proof group");
    }
    Ok(observations)
}

fn encode_causal_observation_groups(
    out: &mut impl crate::binary_codec::BinarySink,
    groups: &[DurableCausalObservationGroup],
) -> Result<(), CodecError> {
    push_len(out, groups.len())?;
    for group in groups {
        out.extend_from_slice(&group.group_id.to_le_bytes());
        push_u128(out, group.relation.raw());
        push_u128(out, group.owner.raw());
        push_len(out, group.observed_fields.len())?;
        for (field, value) in &group.observed_fields {
            push_u128(out, field.raw());
            encode_observed_scalar(out, value)?;
        }
        crate::checkpoint::encode_semantic_rule_expr(out, &group.predicate, 0)?;
    }
    Ok(())
}

#[allow(
    clippy::too_many_lines,
    reason = "Keep the complete operator or protocol case analysis together."
)]
fn decode_causal_observation_groups(
    cursor: &mut impl BinarySource,
) -> Result<Vec<DurableCausalObservationGroup>, &'static str> {
    let count = cursor.len()?;
    let mut groups = Vec::with_capacity(cursor.bounded_capacity(count));
    let mut previous = None;
    for _ in 0..count {
        let group_id = cursor.u32()?;
        if previous.is_some_and(|prior| prior >= group_id) {
            return Err("causal observation groups are not strictly sorted by id");
        }
        previous = Some(group_id);
        let relation = SemanticId::new(cursor.u128()?);
        let owner = kernel_types::EntityId::new(cursor.u128()?);
        let field_count = cursor.len()?;
        let mut observed_fields = Vec::with_capacity(cursor.bounded_capacity(field_count));
        let mut previous_field = None;
        for _ in 0..field_count {
            let field = SemanticId::new(cursor.u128()?);
            if previous_field.is_some_and(|prior| prior >= field) {
                return Err("causal observation group fields are not strictly sorted");
            }
            previous_field = Some(field);
            observed_fields.push((field, decode_observed_scalar(cursor)?));
        }
        let predicate = crate::checkpoint::decode_semantic_rule_expr(cursor, 0)
            .map_err(|_| "invalid causal observation group predicate")?;
        groups.push(DurableCausalObservationGroup {
            group_id,
            relation,
            owner,
            observed_fields,
            predicate,
        });
    }
    Ok(groups)
}

#[allow(
    clippy::too_many_lines,
    reason = "Keep the complete operator or protocol case analysis together."
)]
fn encode_causal_observations(
    out: &mut impl crate::binary_codec::BinarySink,
    observations: &[DurableCausalObservationCoordinate],
) -> Result<(), CodecError> {
    push_len(out, observations.len())?;
    for observation in observations {
        match observation {
            DurableCausalObservationCoordinate::RelationClass {
                relation,
                canonical_key,
            } => {
                out.push(1);
                push_u128(out, relation.raw());
                push_bytes(out, canonical_key)?;
            }
            DurableCausalObservationCoordinate::CarrierPresence { carrier } => {
                out.push(2);
                push_u128(out, carrier.raw());
            }
            DurableCausalObservationCoordinate::CarrierMember { carrier, entity } => {
                out.push(3);
                push_u128(out, carrier.raw());
                push_u128(out, entity.raw());
            }
            DurableCausalObservationCoordinate::Field { field, owner } => {
                out.push(4);
                push_u128(out, field.raw());
                push_u128(out, owner.raw());
            }
            DurableCausalObservationCoordinate::ObjectField {
                relation,
                owner,
                field,
            } => {
                out.push(5);
                push_u128(out, relation.raw());
                push_u128(out, owner.raw());
                push_u128(out, field.raw());
            }
            DurableCausalObservationCoordinate::LifecycleEntity { entity } => {
                out.push(6);
                push_u128(out, entity.raw());
            }
            DurableCausalObservationCoordinate::LifecycleRoot { entity } => {
                out.push(7);
                push_u128(out, entity.raw());
            }
            DurableCausalObservationCoordinate::KeepsAlivePresence { parent } => {
                out.push(8);
                push_u128(out, parent.raw());
            }
            DurableCausalObservationCoordinate::KeepsAliveEdge { parent, child } => {
                out.push(9);
                push_u128(out, parent.raw());
                push_u128(out, child.raw());
            }
            DurableCausalObservationCoordinate::ObjectFieldExact {
                relation,
                owner,
                field,
                value,
            } => {
                out.push(10);
                push_u128(out, relation.raw());
                push_u128(out, owner.raw());
                push_u128(out, field.raw());
                encode_observed_scalar(out, value)?;
            }
            DurableCausalObservationCoordinate::ObjectFieldPredicate {
                relation,
                owner,
                field,
                value,
                predicate,
            } => {
                out.push(11);
                push_u128(out, relation.raw());
                push_u128(out, owner.raw());
                push_u128(out, field.raw());
                encode_observed_scalar(out, value)?;
                crate::checkpoint::encode_semantic_rule_expr(out, predicate, 0)?;
            }
            DurableCausalObservationCoordinate::FieldExact {
                field,
                owner,
                value,
            } => {
                out.push(12);
                push_u128(out, field.raw());
                push_u128(out, owner.raw());
                encode_observed_scalar(out, value)?;
            }
            DurableCausalObservationCoordinate::FieldPredicate {
                field,
                owner,
                value,
                predicate,
            } => {
                out.push(13);
                push_u128(out, field.raw());
                push_u128(out, owner.raw());
                encode_observed_scalar(out, value)?;
                crate::checkpoint::encode_semantic_rule_expr(out, predicate, 0)?;
            }
        }
    }
    Ok(())
}

fn decode_causal_observations(
    cursor: &mut impl BinarySource,
) -> Result<Vec<DurableCausalObservationCoordinate>, &'static str> {
    let count = cursor.len()?;
    let mut observations = Vec::with_capacity(cursor.bounded_capacity(count));
    for _ in 0..count {
        observations.push(match cursor.u8()? {
            1 => {
                let relation = SemanticId::new(cursor.u128()?);
                let len = cursor.len()?;
                let canonical_key = cursor.take_owned(len)?.into_boxed_slice();
                DurableCausalObservationCoordinate::RelationClass {
                    relation,
                    canonical_key,
                }
            }
            2 => DurableCausalObservationCoordinate::CarrierPresence {
                carrier: SemanticId::new(cursor.u128()?),
            },
            3 => DurableCausalObservationCoordinate::CarrierMember {
                carrier: SemanticId::new(cursor.u128()?),
                entity: kernel_types::EntityId::new(cursor.u128()?),
            },
            4 => DurableCausalObservationCoordinate::Field {
                field: SemanticId::new(cursor.u128()?),
                owner: kernel_types::EntityId::new(cursor.u128()?),
            },
            5 => DurableCausalObservationCoordinate::ObjectField {
                relation: SemanticId::new(cursor.u128()?),
                owner: kernel_types::EntityId::new(cursor.u128()?),
                field: SemanticId::new(cursor.u128()?),
            },
            6 => DurableCausalObservationCoordinate::LifecycleEntity {
                entity: kernel_types::EntityId::new(cursor.u128()?),
            },
            7 => DurableCausalObservationCoordinate::LifecycleRoot {
                entity: kernel_types::EntityId::new(cursor.u128()?),
            },
            8 => DurableCausalObservationCoordinate::KeepsAlivePresence {
                parent: kernel_types::EntityId::new(cursor.u128()?),
            },
            9 => DurableCausalObservationCoordinate::KeepsAliveEdge {
                parent: kernel_types::EntityId::new(cursor.u128()?),
                child: kernel_types::EntityId::new(cursor.u128()?),
            },
            10 => DurableCausalObservationCoordinate::ObjectFieldExact {
                relation: SemanticId::new(cursor.u128()?),
                owner: kernel_types::EntityId::new(cursor.u128()?),
                field: SemanticId::new(cursor.u128()?),
                value: decode_observed_scalar(cursor)?,
            },
            11 => DurableCausalObservationCoordinate::ObjectFieldPredicate {
                relation: SemanticId::new(cursor.u128()?),
                owner: kernel_types::EntityId::new(cursor.u128()?),
                field: SemanticId::new(cursor.u128()?),
                value: decode_observed_scalar(cursor)?,
                predicate: crate::checkpoint::decode_semantic_rule_expr(cursor, 0)
                    .map_err(|_| "invalid causal observation predicate")?,
            },
            12 => DurableCausalObservationCoordinate::FieldExact {
                field: SemanticId::new(cursor.u128()?),
                owner: kernel_types::EntityId::new(cursor.u128()?),
                value: decode_observed_scalar(cursor)?,
            },
            13 => DurableCausalObservationCoordinate::FieldPredicate {
                field: SemanticId::new(cursor.u128()?),
                owner: kernel_types::EntityId::new(cursor.u128()?),
                value: decode_observed_scalar(cursor)?,
                predicate: crate::checkpoint::decode_semantic_rule_expr(cursor, 0)
                    .map_err(|_| "invalid causal observation predicate")?,
            },
            _ => return Err("invalid causal observation coordinate tag"),
        });
    }
    if observations.windows(2).any(|pair| pair[0] >= pair[1]) {
        return Err("causal observation coordinates are not strictly sorted");
    }
    Ok(observations)
}

fn encode_observed_scalar(
    out: &mut impl crate::binary_codec::BinarySink,
    value: &DurableObservedScalar,
) -> Result<(), CodecError> {
    match value {
        DurableObservedScalar::Unit => out.push(0),
        DurableObservedScalar::Bool(value) => {
            out.push(1);
            out.push(u8::from(*value));
        }
        DurableObservedScalar::I64(value) => {
            out.push(2);
            out.extend_from_slice(&value.to_le_bytes());
        }
        DurableObservedScalar::F64Bits(value) => {
            out.push(3);
            push_u64(out, *value);
        }
        DurableObservedScalar::Text(value) => {
            out.push(4);
            push_bytes(out, value.as_bytes())?;
        }
        DurableObservedScalar::LiveEntityRef { entity_type, id } => {
            out.push(5);
            push_u128(out, entity_type.raw());
            push_u128(out, id.raw());
        }
        DurableObservedScalar::HistoricalEntityId { entity_type, id } => {
            out.push(6);
            push_u128(out, entity_type.raw());
            push_u128(out, id.raw());
        }
    }
    Ok(())
}

fn decode_observed_scalar(
    cursor: &mut impl BinarySource,
) -> Result<DurableObservedScalar, &'static str> {
    Ok(match cursor.u8()? {
        0 => DurableObservedScalar::Unit,
        1 => match cursor.u8()? {
            0 => DurableObservedScalar::Bool(false),
            1 => DurableObservedScalar::Bool(true),
            _ => return Err("invalid observed bool"),
        },
        2 => {
            let mut bytes = [0_u8; 8];
            cursor.read_exact_into(&mut bytes)?;
            DurableObservedScalar::I64(i64::from_le_bytes(bytes))
        }
        3 => DurableObservedScalar::F64Bits(cursor.u64()?),
        4 => DurableObservedScalar::Text(cursor.string()?.into()),
        5 => DurableObservedScalar::LiveEntityRef {
            entity_type: SemanticId::new(cursor.u128()?),
            id: kernel_types::EntityId::new(cursor.u128()?),
        },
        6 => DurableObservedScalar::HistoricalEntityId {
            entity_type: SemanticId::new(cursor.u128()?),
            id: kernel_types::EntityId::new(cursor.u128()?),
        },
        _ => return Err("invalid observed scalar tag"),
    })
}

fn decode_guard_digest(
    cursor: &mut impl BinarySource,
) -> Result<ClientIntentGuardDigest, &'static str> {
    let mut bytes = [0_u8; 32];
    cursor.read_exact_into(&mut bytes)?;
    Ok(ClientIntentGuardDigest(bytes))
}

fn decode_relation_resolution_intent(
    cursor: &mut impl BinarySource,
) -> Result<DurableTransactionIntent, &'static str> {
    let source_revision = RevisionId::new(cursor.u64()?);
    let target_revision = RevisionId::new(cursor.u64()?);
    let semantic_revision = SemanticRevision::new(
        kernel_types::SchemaRevisionId::new(cursor.u64()?),
        kernel_types::SemanticEnvId::new(cursor.u64()?),
    );
    let relation_mutations = decode_shared_relation_mutations1080(cursor)?;
    let rewrite_intents = decode_relation_rewrite_intents(cursor)?;
    if relation_mutations.len() != rewrite_intents.len()
        || relation_mutations
            .iter()
            .zip(&rewrite_intents)
            .any(|(mutation, intent)| mutation.relation != intent.relation)
    {
        return Err("relation resolution intents do not match relation mutations");
    }
    let count = cursor.len()?;
    if count < 2 {
        return Err("relation resolution must have at least two causal parents");
    }
    let mut causal_parents = Vec::with_capacity(cursor.bounded_capacity(count));
    let mut previous = None;
    for _ in 0..count {
        let parent = RevisionId::new(cursor.u64()?);
        if previous.is_some_and(|prior| prior >= parent) {
            return Err("relation resolution causal parents are not strictly sorted");
        }
        previous = Some(parent);
        causal_parents.push(parent);
    }
    if causal_parents.binary_search(&source_revision).is_err() {
        return Err("relation resolution causal parents omit source revision");
    }
    Ok(DurableTransactionIntent::RelationResolution {
        source_revision,
        target_revision,
        semantic_revision,
        relation_mutations,
        rewrite_intents,
        causal_parents,
        semantic_modules: decode_semantic_module_specs(cursor)?,
    })
}

pub(crate) fn encode_semantic_module_specs(
    out: &mut impl crate::binary_codec::BinarySink,
    specs: &[BuiltinSemanticModuleSpec],
) -> Result<(), CodecError> {
    // SchemaMigration's immutable seed and the canonical decoder both
    // already provide strict digest order. Do not copy or sort that roster.
    let mut reordered;
    let specs = if specs
        .windows(2)
        .all(|pair| pair[0].digest() < pair[1].digest())
    {
        specs
    } else {
        reordered = specs.to_vec();
        reordered.sort_by_key(|spec| spec.digest());
        reordered.dedup_by_key(|spec| spec.digest());
        &reordered
    };
    push_len(out, specs.len())?;
    for &spec in specs {
        encode_semantic_module_spec(out, spec);
        out.check_budget1369()?;
    }
    Ok(())
}

pub(crate) fn decode_semantic_module_specs(
    cursor: &mut impl BinarySource,
) -> Result<Vec<BuiltinSemanticModuleSpec>, &'static str> {
    let count = cursor.len()?;
    let mut modules = Vec::with_capacity(cursor.bounded_capacity(count));
    let mut previous = None;
    for _ in 0..count {
        let spec = decode_semantic_module_spec(cursor)?;
        let digest = spec.digest();
        if previous.is_some_and(|prior| prior >= digest) {
            return Err("semantic module digests are not strictly sorted and unique");
        }
        previous = Some(digest);
        modules.push(spec);
    }
    Ok(modules)
}

pub(super) fn encode_semantic_module_spec(
    out: &mut impl crate::binary_codec::BinarySink,
    spec: BuiltinSemanticModuleSpec,
) {
    match spec {
        BuiltinSemanticModuleSpec::Equivalence {
            module,
            implementation_revision,
        } => {
            out.push(0);
            encode_equivalence_module(out, module);
            push_u64(out, implementation_revision);
        }
        BuiltinSemanticModuleSpec::Tokenizer {
            module,
            implementation_revision,
        } => {
            out.push(1);
            out.push(match module {
                TokenizerModule::AsciiWhitespace => 0,
                TokenizerModule::AsciiWhitespaceLowercase => 1,
            });
            push_u64(out, implementation_revision);
        }
        BuiltinSemanticModuleSpec::Ordering {
            module,
            implementation_revision,
        } => {
            out.push(2);
            encode_ordering_module(out, module);
            push_u64(out, implementation_revision);
        }
    }
}

pub(super) fn decode_semantic_module_spec(
    cursor: &mut impl BinarySource,
) -> Result<BuiltinSemanticModuleSpec, &'static str> {
    match cursor.u8()? {
        0 => Ok(BuiltinSemanticModuleSpec::Equivalence {
            module: decode_equivalence_module(cursor)?,
            implementation_revision: cursor.u64()?,
        }),
        1 => Ok(BuiltinSemanticModuleSpec::Tokenizer {
            module: match cursor.u8()? {
                0 => TokenizerModule::AsciiWhitespace,
                1 => TokenizerModule::AsciiWhitespaceLowercase,
                _ => return Err("invalid builtin tokenizer module tag"),
            },
            implementation_revision: cursor.u64()?,
        }),
        2 => Ok(BuiltinSemanticModuleSpec::Ordering {
            module: decode_ordering_module(cursor)?,
            implementation_revision: cursor.u64()?,
        }),
        _ => Err("invalid builtin semantic module kind"),
    }
}

fn encode_ordering_module(out: &mut impl crate::binary_codec::BinarySink, module: OrderingModule) {
    match module {
        OrderingModule::I64Ascending => out.push(0),
        OrderingModule::F64Total => out.push(1),
        OrderingModule::TextBinary => out.push(2),
        OrderingModule::TextAsciiCaseInsensitive => out.push(3),
        OrderingModule::TextAsciiCaseInsensitiveThenBinary => out.push(4),
        OrderingModule::UnitExact => out.push(5),
        OrderingModule::BoolAscending => out.push(6),
        OrderingModule::LiveEntityIdAscending(entity_type) => {
            out.push(7);
            push_u128(out, entity_type.raw());
        }
        OrderingModule::HistoricalEntityIdAscending(entity_type) => {
            out.push(8);
            push_u128(out, entity_type.raw());
        }
    }
}

fn decode_ordering_module(cursor: &mut impl BinarySource) -> Result<OrderingModule, &'static str> {
    match cursor.u8()? {
        0 => Ok(OrderingModule::I64Ascending),
        1 => Ok(OrderingModule::F64Total),
        2 => Ok(OrderingModule::TextBinary),
        3 => Ok(OrderingModule::TextAsciiCaseInsensitive),
        4 => Ok(OrderingModule::TextAsciiCaseInsensitiveThenBinary),
        5 => Ok(OrderingModule::UnitExact),
        6 => Ok(OrderingModule::BoolAscending),
        7 => Ok(OrderingModule::LiveEntityIdAscending(SemanticId::new(
            cursor.u128()?,
        ))),
        8 => Ok(OrderingModule::HistoricalEntityIdAscending(
            SemanticId::new(cursor.u128()?),
        )),
        _ => Err("invalid builtin ordering module tag"),
    }
}

fn encode_equivalence_module(
    out: &mut impl crate::binary_codec::BinarySink,
    module: EquivalenceModule,
) {
    match module {
        EquivalenceModule::UnitExact => out.push(0),
        EquivalenceModule::BoolExact => out.push(1),
        EquivalenceModule::I64Exact => out.push(2),
        EquivalenceModule::F64Bitwise => out.push(3),
        EquivalenceModule::TextExact => out.push(4),
        EquivalenceModule::TextAsciiCaseInsensitive => out.push(5),
        EquivalenceModule::LiveEntityIdExact(entity_type) => {
            out.push(6);
            push_u128(out, entity_type.raw());
        }
        EquivalenceModule::HistoricalEntityIdExact(entity_type) => {
            out.push(7);
            push_u128(out, entity_type.raw());
        }
    }
}

fn decode_equivalence_module(
    cursor: &mut impl BinarySource,
) -> Result<EquivalenceModule, &'static str> {
    match cursor.u8()? {
        0 => Ok(EquivalenceModule::UnitExact),
        1 => Ok(EquivalenceModule::BoolExact),
        2 => Ok(EquivalenceModule::I64Exact),
        3 => Ok(EquivalenceModule::F64Bitwise),
        4 => Ok(EquivalenceModule::TextExact),
        5 => Ok(EquivalenceModule::TextAsciiCaseInsensitive),
        6 => Ok(EquivalenceModule::LiveEntityIdExact(SemanticId::new(
            cursor.u128()?,
        ))),
        7 => Ok(EquivalenceModule::HistoricalEntityIdExact(SemanticId::new(
            cursor.u128()?,
        ))),
        _ => Err("invalid builtin equivalence module tag"),
    }
}

pub(crate) fn encode_relation_mutations(
    out: &mut impl crate::binary_codec::BinarySink,
    relation_mutations: &[DurableRelationMutation],
) -> Result<(), CodecError> {
    push_len(out, relation_mutations.len())?;
    let mut previous = None;
    for mutation in relation_mutations {
        if previous.is_some_and(|id: SemanticId| id >= mutation.relation) {
            return Err(CodecError::CollectionTooLarge);
        }
        previous = Some(mutation.relation);
        push_u128(out, mutation.relation.raw());
        encode_rows(out, &mutation.inserted)?;
        encode_rows(out, &mutation.removed)?;
        push_len(out, mutation.object_field_writes.len())?;
        let mut previous_field = None;
        for write in &mutation.object_field_writes {
            let key = (write.owner, write.field);
            if previous_field.is_some_and(|previous| previous >= key) {
                return Err(CodecError::CollectionTooLarge);
            }
            previous_field = Some(key);
            push_u128(out, write.owner.raw());
            push_u128(out, write.field.raw());
            encode_rows(out, &[vec![write.value.clone()]])?;
        }
        let authorization = mutation.authorization;
        out.push(
            u8::from(authorization.relation_write)
                | (u8::from(authorization.object_create) << 1)
                | (u8::from(authorization.object_delete) << 2)
                | (u8::from(authorization.relationship_attach) << 3)
                | (u8::from(authorization.relationship_detach) << 4)
                | (u8::from(authorization.relationship_move) << 5),
        );
    }
    Ok(())
}

pub(crate) fn encode_relation_rewrite_intents(
    out: &mut impl crate::binary_codec::BinarySink,
    rewrite_intents: &[DurableRelationRewriteIntent],
) -> Result<(), CodecError> {
    push_len(out, rewrite_intents.len())?;
    let mut previous = None;
    for intent in rewrite_intents {
        if previous.is_some_and(|relation: SemanticId| relation >= intent.relation) {
            return Err(CodecError::CollectionTooLarge);
        }
        previous = Some(intent.relation);
        push_u128(out, intent.relation.raw());
        push_u128(out, intent.rewrite_spec.raw());
        push_u128(out, intent.law_set.raw());
    }
    Ok(())
}

pub(crate) fn decode_relation_rewrite_intents(
    cursor: &mut impl BinarySource,
) -> Result<Vec<DurableRelationRewriteIntent>, &'static str> {
    let count = cursor.len()?;
    let mut rewrite_intents = Vec::with_capacity(cursor.bounded_capacity(count));
    let mut previous = None;
    for _ in 0..count {
        let relation = SemanticId::new(cursor.u128()?);
        if previous.is_some_and(|id: SemanticId| id >= relation) {
            return Err("relation rewrite intents are not strictly sorted and unique");
        }
        previous = Some(relation);
        rewrite_intents.push(DurableRelationRewriteIntent {
            relation,
            rewrite_spec: SemanticId::new(cursor.u128()?),
            law_set: SemanticId::new(cursor.u128()?),
        });
    }
    Ok(rewrite_intents)
}

pub(crate) fn decode_relation_mutations(
    cursor: &mut impl BinarySource,
) -> Result<Vec<DurableRelationMutation>, &'static str> {
    decode_mutations_into1080(cursor, Vec::with_capacity, Vec::push)
}

fn decode_shared_relation_mutations1080(
    cursor: &mut impl BinarySource,
) -> Result<cfmd_allocator::PayloadVec<DurableRelationMutation>, &'static str> {
    decode_mutations_into1080(
        cursor,
        cfmd_allocator::PayloadVec::with_capacity,
        cfmd_allocator::PayloadVec::push,
    )
}

fn decode_mutations_into1080<C>(
    cursor: &mut impl BinarySource,
    allocate: impl FnOnce(usize) -> C,
    push: impl Fn(&mut C, DurableRelationMutation),
) -> Result<C, &'static str> {
    let count = cursor.len()?;
    let mut relation_mutations = allocate(cursor.bounded_capacity(count));
    let mut previous = None;
    for _ in 0..count {
        let relation = SemanticId::new(cursor.u128()?);
        if previous.is_some_and(|id: SemanticId| id >= relation) {
            return Err("relation mutations are not strictly sorted and unique");
        }
        previous = Some(relation);
        let inserted = cursor.rows(0)?;
        let removed = cursor.rows(0)?;
        let field_count = cursor.len()?;
        let mut object_field_writes = Vec::with_capacity(cursor.bounded_capacity(field_count));
        let mut previous_field = None;
        for _ in 0..field_count {
            let owner = kernel_types::EntityId::new(cursor.u128()?);
            let field = SemanticId::new(cursor.u128()?);
            let rows = cursor.rows(1)?;
            if rows.len() != 1 || rows[0].len() != 1 {
                return Err("invalid object field write value");
            }
            let value = rows[0][0].clone();
            let key = (owner, field);
            if previous_field.is_some_and(|previous| previous >= key) {
                return Err("object field writes are not strictly sorted and unique");
            }
            previous_field = Some(key);
            object_field_writes.push(crate::DurableObjectFieldWrite {
                owner,
                field,
                value,
            });
        }
        let authorization_bits = cursor.u8()?;
        if authorization_bits & !0b00_111111 != 0 {
            return Err("invalid relation authorization bits");
        }
        let authorization = crate::DurableRelationAuthorization {
            relation_write: authorization_bits & (1 << 0) != 0,
            object_create: authorization_bits & (1 << 1) != 0,
            object_delete: authorization_bits & (1 << 2) != 0,
            relationship_attach: authorization_bits & (1 << 3) != 0,
            relationship_detach: authorization_bits & (1 << 4) != 0,
            relationship_move: authorization_bits & (1 << 5) != 0,
        };
        push(
            &mut relation_mutations,
            DurableRelationMutation {
                relation,
                inserted,
                removed,
                object_field_writes,
                authorization,
            },
        );
    }
    Ok(relation_mutations)
}
