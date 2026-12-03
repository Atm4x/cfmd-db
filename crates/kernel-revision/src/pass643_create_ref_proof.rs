use kernel_model::{DatabaseState, SharedRelationRows, Value};
use kernel_schema::{
    FieldDef, RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext,
    SemanticEnvironment, TypeExpr,
};
use kernel_semantics::{EquivalenceModule, SemanticRegistry};
use kernel_types::{EntityId, RevisionId, SchemaRevisionId, SemanticEnvId, SemanticId};

use crate::Revision;

const PERSON: SemanticId = SemanticId::new(9301);
const TASK: SemanticId = SemanticId::new(9302);
const OWNER: SemanticId = SemanticId::new(9303);
const EVENT: SemanticId = SemanticId::new(9304);
const CASEFOLD: SemanticId = SemanticId::new(9305);

fn world() -> (SemanticContext, SemanticRegistry, Revision) {
    let mut context = SemanticContext {
        schema: Schema::new(SchemaRevisionId::new(1)),
        environment: SemanticEnvironment::new(SemanticEnvId::new(1)),
    };
    let mut registry = SemanticRegistry::default();
    let digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
    context.environment.pin_module(CASEFOLD, digest);
    context
        .schema
        .define_field(FieldDef {
            id: OWNER,
            owner: TASK,
            value: TypeExpr::Scalar(ScalarType::LiveEntityRef(PERSON)),
        })
        .unwrap();
    context
        .schema
        .define_relation(RelationDef {
            id: EVENT,
            columns: vec![TypeExpr::Scalar(ScalarType::Text)],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![CASEFOLD],
            },
        })
        .unwrap();
    let mut state = DatabaseState::default();
    state
        .model
        .carriers
        .entry(PERSON)
        .or_default()
        .insert(EntityId::new(100));
    state.lifecycle.entities.insert(EntityId::new(100));
    state.lifecycle.roots.insert(EntityId::new(100));
    state.model.relations.insert(
        EVENT,
        vec![vec![Value::Text("a".into())], vec![Value::Text("A".into())]],
    );
    let first = Revision::build(RevisionId::new(1), &context, &registry, state).unwrap();
    (context, registry, first)
}

fn append_task(source: &Revision, next_id: u64, reference: u64, text: &str) -> DatabaseState {
    let mut state = source.state().clone();
    let entity = EntityId::new(u128::from(next_id));
    state.model.carriers.entry(TASK).or_default().insert(entity);
    state.lifecycle.entities.insert(entity);
    state.lifecycle.roots.insert(entity);
    state.model.fields.insert(
        (OWNER, entity),
        Value::LiveEntityRef {
            entity_type: PERSON,
            id: EntityId::new(u128::from(reference)),
        },
    );
    state
        .model
        .relations
        .append_persistent(EVENT, vec![vec![Value::Text(text.into())]]);
    state
}

#[test]
fn certified_source_relative_create_ref_preserves_full_world_and_ordered_gamma_at_every_prefix() {
    let (context, registry, mut source) = world();
    for (ordinal, (new_id, representative)) in
        [(50, "a"), (200, "B"), (1, "A")].into_iter().enumerate()
    {
        let state = append_task(&source, new_id, 100, representative);
        let revision = RevisionId::new(u64::try_from(ordinal + 2).unwrap());
        let normalized =
            Revision::build_monotone_object_successor(revision, &source, &registry, state.clone())
                .unwrap();
        let from_scratch = Revision::build(revision, &context, &registry, state).unwrap();
        assert_eq!(normalized, from_scratch);
        assert_eq!(
            normalized.dense_entity_ids(),
            from_scratch.dense_entity_ids()
        );
        assert_eq!(
            normalized.state().model.fields,
            from_scratch.state().model.fields
        );

        let old_rows = source.state().model.relations.get(&EVENT).unwrap();
        let new_rows = normalized.state().model.relations.get(&EVENT).unwrap();
        let result_type = kernel_query::RelExpr::Scan(EVENT)
            .typecheck(&context, &registry)
            .unwrap();
        let oracle = kernel_query::RelationDelta::between_rows(
            old_rows.iter(),
            new_rows.iter(),
            result_type,
            &context,
            &registry,
        )
        .unwrap();
        assert_eq!(oracle.removed, Vec::<Vec<Value>>::new());
        assert_eq!(
            oracle.inserted,
            vec![vec![Value::Text(representative.into())]]
        );
        if let Some(suffix) = new_rows.certified_appended_suffix_from(old_rows) {
            assert_eq!(suffix, oracle.inserted);
        }
        source = normalized;
    }
    assert_eq!(
        source.dense_entity_ids().external_at(0),
        Some(EntityId::new(1))
    );
    assert_eq!(
        source.dense_entity_ids().external_at(1),
        Some(EntityId::new(50))
    );
}

#[test]
fn reference_errors_agree_with_fully_rebuilt_normalizer_at_the_same_prefix() {
    let (context, registry, source) = world();
    let invalid = append_task(&source, 50, 999, "b");
    let from_source = Revision::build_monotone_object_successor(
        RevisionId::new(2),
        &source,
        &registry,
        invalid.clone(),
    );
    let from_scratch = Revision::build(RevisionId::new(2), &context, &registry, invalid);
    assert_eq!(from_source, from_scratch);

    let mut wrong_type = append_task(&source, 1, 100, "B");
    wrong_type
        .model
        .fields
        .insert((OWNER, EntityId::new(1)), Value::Text("not a ref".into()));
    let from_source = Revision::build_monotone_object_successor(
        RevisionId::new(3),
        &source,
        &registry,
        wrong_type.clone(),
    );
    let from_scratch = Revision::build(RevisionId::new(3), &context, &registry, wrong_type);
    assert_eq!(from_source, from_scratch);
    assert!(from_source.is_err());
}

#[test]
fn deletion_of_a_gamma_equivalent_physical_representative_is_not_an_append_event() {
    let (_, _, source) = world();
    let old = source.state().model.relations.get(&EVENT).unwrap();
    let deleted = old.patch_persistent(&[0], Vec::new()).unwrap();
    assert!(deleted.certified_appended_suffix_from(old).is_none());
    let reordered = SharedRelationRows::from(vec![
        vec![Value::Text("A".into())],
        vec![Value::Text("a".into())],
    ]);
    assert!(reordered.certified_appended_suffix_from(old).is_none());
}
