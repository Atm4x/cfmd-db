mod aggregate;
mod artifact_codec;
pub(crate) mod cascade_origin_codec;
mod intent_codec;
mod migration_program_codec;
mod model_delta_codec;
pub(crate) mod query_codec;
mod revision_change_codec;

pub(crate) use aggregate::{
    DurableCheckpointAdoption568, DurableCheckpointRealizationBinding, DurableStoreMetadata,
    decode, decode_directory_reader1033, decode_from_reader, encoded_len, stream,
};
pub(crate) use aggregate::{encode, encode_into};
#[cfg(test)]
pub(crate) use artifact_codec::encode_materialization_specs;
#[cfg(test)]
pub(crate) use intent_codec::encode_semantic_module_specs;
pub(crate) use intent_codec::{
    decode_committed_transaction, decode_relation_mutations, decode_transaction_intent,
    encode_committed_transaction, encode_relation_mutations, encode_transaction_intent,
};
pub(crate) use migration_program_codec::encode_schema_migration_program;
pub(crate) use model_delta_codec::{decode_model_delta, encode_model_delta};
pub(crate) use revision_change_codec::{
    carrier_retry_digest_h0002, decode_revision_change, encode_carrier, encode_revision_change,
};

#[cfg(test)]
mod tests;

pub(crate) use intent_codec::{
    canonical_relation_mutations_identity, native_cohort_retry_identity1162,
};

#[cfg(feature = "test-crash697")]
pub(crate) use aggregate::encode_hostile_replay_fixture_h0003;
