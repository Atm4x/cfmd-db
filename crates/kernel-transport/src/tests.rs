use std::collections::{BTreeMap, BTreeSet};

use kernel_identity::IdentityTransport;
use kernel_model::{DatabaseState, FiniteModel};
use kernel_query::{ExactQuery, RelExpr, RelationDelta};
use kernel_schema::SemanticContext;

use kernel_schema::{
    FieldDef, ScalarType, Schema, SemanticEnvironment, Symbol, SymbolKind, TypeExpr,
};
use kernel_semantics::{EquivalenceModule, OrderingModule, SemanticRegistry, TokenizerModule};
use kernel_types::{SchemaRevisionId, SemanticEnvId, SemanticId};

use super::*;

fn set_relation_context(
    env_revision: u64,
    equality_digest: kernel_schema::ModuleDigest,
) -> SemanticContext {
    let relation = SemanticId::new(5000);
    let equality = SemanticId::new(5001);
    let mut schema = Schema::new(SchemaRevisionId::new(5000));
    schema
        .define_relation(kernel_schema::RelationDef {
            id: relation,
            columns: vec![TypeExpr::Scalar(ScalarType::Text)],
            semantics: kernel_schema::RelationSemantics::Set {
                column_equivalences: vec![equality],
            },
        })
        .unwrap();
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(env_revision));
    environment.pin_module(equality, equality_digest);
    SemanticContext {
        schema,
        environment,
    }
}

fn context(
    schema_revision: u64,
    env_revision: u64,
    name: &str,
) -> (SemanticContext, SemanticRegistry) {
    let entity = SemanticId::new(1);
    let field = SemanticId::new(2);
    let equality = SemanticId::new(3);
    let mut registry = SemanticRegistry::default();
    let digest = registry.install_equivalence(EquivalenceModule::TextExact);
    let mut schema = Schema::new(SchemaRevisionId::new(schema_revision));
    schema
        .define(Symbol {
            id: field,
            kind: SymbolKind::Field,
            presentation_name: name.into(),
        })
        .unwrap();
    schema
        .define_field(FieldDef {
            id: field,
            owner: entity,
            value: TypeExpr::Scalar(ScalarType::Text),
        })
        .unwrap();
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(env_revision));
    environment.pin_module(equality, digest);
    (
        SemanticContext {
            schema,
            environment,
        },
        registry,
    )
}

#[test]
fn rename_and_revision_bump_transport_without_data_migration() {
    let (source, registry) = context(1, 1, "name");
    let (target, _) = context(2, 2, "display_name");
    let transport = DefinitionalTransport::verify(&source, &target, &registry).unwrap();
    assert_eq!(
        transport.transport_state(&DatabaseState::default()),
        DatabaseState::default()
    );
}

#[test]
fn semantic_type_change_is_not_definitional_transport() {
    let (source, registry) = context(1, 1, "name");
    let (mut target, _) = context(2, 2, "name");
    target
        .schema
        .define_field(FieldDef {
            id: SemanticId::new(9),
            owner: SemanticId::new(1),
            value: TypeExpr::Scalar(ScalarType::I64),
        })
        .unwrap();
    assert_eq!(
        DefinitionalTransport::verify(&source, &target, &registry),
        Err(TransportError::NotDefinitionallyEquivalent)
    );
}
#[test]
fn typed_field_transport_reuses_exact_query_ir_and_rebuilds_trusted_revision() {
    let entity_type = SemanticId::new(20);
    let source_field = SemanticId::new(21);
    let target_field = SemanticId::new(22);
    let entity = kernel_types::EntityId::new(1);
    let registry = SemanticRegistry::default();

    let mut source_schema = Schema::new(SchemaRevisionId::new(10));
    source_schema
        .define_field(FieldDef {
            id: source_field,
            owner: entity_type,
            value: TypeExpr::Scalar(ScalarType::I64),
        })
        .unwrap();
    let source_context = SemanticContext {
        schema: source_schema,
        environment: SemanticEnvironment::new(SemanticEnvId::new(10)),
    };

    let mut target_schema = Schema::new(SchemaRevisionId::new(11));
    target_schema
        .define_field(FieldDef {
            id: target_field,
            owner: entity_type,
            value: TypeExpr::Scalar(ScalarType::I64),
        })
        .unwrap();
    let target_context = SemanticContext {
        schema: target_schema,
        environment: SemanticEnvironment::new(SemanticEnvId::new(11)),
    };

    let mut state = DatabaseState::default();
    state.lifecycle.entities.insert(entity);
    state.lifecycle.roots.insert(entity);
    state
        .model
        .carriers
        .insert(entity_type, [entity].into_iter().collect());
    state
        .model
        .fields
        .insert((source_field, entity), kernel_model::Value::I64(41));
    let source_revision = kernel_revision::Revision::build(
        kernel_types::RevisionId::new(1),
        &source_context,
        &registry,
        state,
    )
    .unwrap();
    let transform = ExactQuery::new(kernel_query::Expr::AddI64(
        Box::new(kernel_query::Expr::Input),
        Box::new(kernel_query::Expr::Const(kernel_model::Value::I64(1))),
    ));
    let transport = TypedFieldTransport::verify(
        &source_context,
        &target_context,
        &registry,
        vec![FieldRewrite {
            source_field,
            target_field,
            transform,
        }],
    )
    .unwrap();
    let target_revision = transport
        .transport_revision(
            &source_revision,
            kernel_types::RevisionId::new(2),
            &registry,
        )
        .unwrap();
    assert_eq!(
        target_revision
            .state()
            .model
            .fields
            .get(&(target_field, entity)),
        Some(&kernel_model::Value::I64(42))
    );
    assert!(
        !target_revision
            .state()
            .model
            .fields
            .contains_key(&(source_field, entity))
    );
}

#[test]
fn implementation_upgrade_with_same_contract_is_identity_transport() {
    let mut registry = SemanticRegistry::default();
    let old = registry.install_equivalence_revision(EquivalenceModule::TextExact, 1);
    let new = registry.install_equivalence_revision(EquivalenceModule::TextExact, 2);
    let source = set_relation_context(1, old);
    let target = set_relation_context(2, new);

    let transport =
        EquivalentSemanticEnvironmentTransport::verify(&source, &target, &registry).unwrap();
    let source_revision = kernel_revision::Revision::build(
        kernel_types::RevisionId::new(1),
        &source,
        &registry,
        DatabaseState::default(),
    )
    .unwrap();
    let target_revision = transport
        .transport_revision(
            &source_revision,
            kernel_types::RevisionId::new(2),
            &registry,
        )
        .unwrap();

    assert_eq!(source_revision.state(), target_revision.state());
    assert_ne!(source.environment, target.environment);
}

#[test]
fn changed_law_is_not_misclassified_as_implementation_upgrade() {
    let mut registry = SemanticRegistry::default();
    let exact = registry.install_equivalence_revision(EquivalenceModule::TextExact, 1);
    let ci = registry.install_equivalence_revision(EquivalenceModule::TextAsciiCaseInsensitive, 1);
    let source = set_relation_context(1, exact);
    let target = set_relation_context(2, ci);

    assert_eq!(
        EquivalentSemanticEnvironmentTransport::verify(&source, &target, &registry),
        Err(TransportError::SemanticContractChanged(SemanticId::new(
            5001
        )))
    );
    assert!(SemanticLawMigration::verify(&source, &target, &registry).is_ok());
}

#[test]
fn environment_transport_compares_query_visible_modules_even_when_schema_does_not_use_them() {
    let query_equality = SemanticId::new(5050);
    let mut registry = SemanticRegistry::default();
    let exact = registry.install_equivalence(EquivalenceModule::TextExact);
    let ci = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
    let schema = Schema::new(SchemaRevisionId::new(5050));
    let mut source_environment = SemanticEnvironment::new(SemanticEnvId::new(1));
    source_environment.pin_module(query_equality, exact);
    let mut target_environment = SemanticEnvironment::new(SemanticEnvId::new(2));
    target_environment.pin_module(query_equality, ci);
    let source = SemanticContext {
        schema: schema.clone(),
        environment: source_environment,
    };
    let target = SemanticContext {
        schema,
        environment: target_environment,
    };

    assert_eq!(
        EquivalentSemanticEnvironmentTransport::verify(&source, &target, &registry),
        Err(TransportError::SemanticContractChanged(query_equality))
    );
    assert!(SemanticLawMigration::verify(&source, &target, &registry).is_ok());
}

#[test]
fn adding_query_visible_module_is_conservative_but_removing_it_is_not() {
    let extra = SemanticId::new(5060);
    let mut registry = SemanticRegistry::default();
    let exact = registry.install_equivalence(EquivalenceModule::TextExact);
    let schema = Schema::new(SchemaRevisionId::new(5060));
    let source = SemanticContext {
        schema: schema.clone(),
        environment: SemanticEnvironment::new(SemanticEnvId::new(1)),
    };
    let mut target_environment = SemanticEnvironment::new(SemanticEnvId::new(2));
    target_environment.pin_module(extra, exact);
    let target = SemanticContext {
        schema,
        environment: target_environment,
    };

    assert!(ConservativeSemanticEnvironmentExtension::verify(&source, &target, &registry).is_ok());
    assert_eq!(
        ConservativeSemanticEnvironmentExtension::verify(&target, &source, &registry),
        Err(TransportError::NotConservativeSemanticExtension)
    );
}

#[test]
fn relational_impact_is_preserved_by_identity_like_semantic_context_transports() {
    use kernel_change::Change;
    use kernel_model::Value;
    use kernel_query::RelExpr;

    let relation = SemanticId::new(5000);
    let extra_module = SemanticId::new(5070);
    let mut registry = SemanticRegistry::default();
    let exact_v1 = registry.install_equivalence_revision(EquivalenceModule::TextExact, 1);
    let exact_v2 = registry.install_equivalence_revision(EquivalenceModule::TextExact, 2);
    let tokenizer = registry.install_tokenizer(TokenizerModule::AsciiWhitespaceLowercase);

    let source = set_relation_context(1, exact_v1);
    let same_contract = set_relation_context(2, exact_v2);
    let equivalent =
        EquivalentSemanticEnvironmentTransport::verify(&source, &same_contract, &registry).unwrap();

    let mut definitionally_equivalent = source.clone();
    definitionally_equivalent.schema.revision = SchemaRevisionId::new(5001);
    let definitional =
        DefinitionalTransport::verify(&source, &definitionally_equivalent, &registry).unwrap();

    let mut extended = source.clone();
    extended.environment.revision = SemanticEnvId::new(3);
    extended.environment.pin_module(extra_module, tokenizer);
    let conservative =
        ConservativeSemanticEnvironmentExtension::verify(&source, &extended, &registry).unwrap();

    let mut old = FiniteModel::default();
    old.relations
        .insert(relation, vec![vec![Value::Text("A".into())]]);
    let mut next = FiniteModel::default();
    next.relations
        .insert(relation, vec![vec![Value::Text("a".into())]]);
    let change = Change::Replace(next);
    let query = RelExpr::Scan(relation);

    assert!(
        equivalent
            .check_rel_impact_law(&query, &old, &change, &registry)
            .unwrap()
    );
    assert!(
        definitional
            .check_rel_impact_law(&query, &old, &change, &registry)
            .unwrap()
    );
    assert!(
        conservative
            .check_rel_impact_law(&query, &old, &change, &registry)
            .unwrap()
    );
}

#[test]
fn genuine_semantic_law_migration_has_no_generic_relational_impact_invariance() {
    use kernel_change::Change;
    use kernel_model::Value;
    use kernel_query::{Impact, RelExpr, rel_impact_by_recompute};

    let relation = SemanticId::new(5000);
    let mut registry = SemanticRegistry::default();
    let exact = registry.install_equivalence(EquivalenceModule::TextExact);
    let ci = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
    let source = set_relation_context(1, exact);
    let target = set_relation_context(2, ci);
    SemanticLawMigration::verify(&source, &target, &registry).unwrap();

    let mut old = FiniteModel::default();
    old.relations
        .insert(relation, vec![vec![Value::Text("A".into())]]);
    let mut next = FiniteModel::default();
    next.relations
        .insert(relation, vec![vec![Value::Text("a".into())]]);
    let change = Change::Replace(next);
    let query = RelExpr::Scan(relation);

    assert_eq!(
        rel_impact_by_recompute(&query, &old, &change, &source, &registry),
        Impact::Changed
    );
    assert_eq!(
        rel_impact_by_recompute(&query, &old, &change, &target, &registry),
        Impact::Unaffected
    );
}

#[test]
fn law_migration_revalidates_target_instead_of_silently_collapsing_set_rows() {
    let relation = SemanticId::new(5000);
    let mut registry = SemanticRegistry::default();
    let exact = registry.install_equivalence_revision(EquivalenceModule::TextExact, 1);
    let ci = registry.install_equivalence_revision(EquivalenceModule::TextAsciiCaseInsensitive, 1);
    let source = set_relation_context(1, exact);
    let target = set_relation_context(2, ci);
    let migration = SemanticLawMigration::verify(&source, &target, &registry).unwrap();
    let mut state = DatabaseState::default();
    state.model.relations.insert(
        relation,
        vec![
            vec![kernel_model::Value::Text("A".into())],
            vec![kernel_model::Value::Text("a".into())],
        ],
    );
    let source_revision = kernel_revision::Revision::build(
        kernel_types::RevisionId::new(1),
        &source,
        &registry,
        state,
    )
    .unwrap();

    assert!(matches!(
        migration.transport_revision(
            &source_revision,
            kernel_types::RevisionId::new(2),
            &registry,
        ),
        Err(TransportError::InvalidRevision(
            kernel_revision::RevisionError::InvalidTypedModel(
                kernel_validation::ValidationError::Semantic(
                    kernel_semantics::SemanticError::DuplicateRelationRow
                )
            )
        ))
    ));
}

#[test]
fn typed_relation_transport_reuses_relational_query_ir() {
    let source_relation = SemanticId::new(6000);
    let target_relation = SemanticId::new(6001);
    let i64_eq = SemanticId::new(6002);
    let mut registry = SemanticRegistry::default();
    let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(60));
    environment.pin_module(i64_eq, digest);

    let mut source_schema = Schema::new(SchemaRevisionId::new(60));
    source_schema
        .define_relation(kernel_schema::RelationDef {
            id: source_relation,
            columns: vec![TypeExpr::Scalar(ScalarType::I64)],
            semantics: kernel_schema::RelationSemantics::Bag {
                column_equivalences: vec![i64_eq],
            },
        })
        .unwrap();
    let source = SemanticContext {
        schema: source_schema,
        environment: environment.clone(),
    };

    let mut target_schema = Schema::new(SchemaRevisionId::new(61));
    target_schema
        .define_relation(kernel_schema::RelationDef {
            id: target_relation,
            columns: vec![TypeExpr::Scalar(ScalarType::I64)],
            semantics: kernel_schema::RelationSemantics::Bag {
                column_equivalences: vec![i64_eq],
            },
        })
        .unwrap();
    let target = SemanticContext {
        schema: target_schema,
        environment,
    };

    let transport = TypedRelationTransport::verify(
        &source,
        &target,
        &registry,
        vec![RelationRewrite {
            target_relation,
            transform: RelExpr::Project {
                input: Box::new(RelExpr::Scan(source_relation)),
                columns: vec![0],
            },
        }],
    )
    .unwrap();
    let mut state = DatabaseState::default();
    state.model.relations.insert(
        source_relation,
        vec![
            vec![kernel_model::Value::I64(1)],
            vec![kernel_model::Value::I64(2)],
        ],
    );
    let source_revision = kernel_revision::Revision::build(
        kernel_types::RevisionId::new(1),
        &source,
        &registry,
        state,
    )
    .unwrap();
    let target_revision = transport
        .transport_revision(
            &source_revision,
            kernel_types::RevisionId::new(2),
            &registry,
        )
        .unwrap();

    assert_eq!(
        target_revision
            .state()
            .model
            .relations
            .materialize_owned(&target_relation),
        Some(vec![
            vec![kernel_model::Value::I64(1)],
            vec![kernel_model::Value::I64(2)],
        ])
    );
    assert!(
        !target_revision
            .state()
            .model
            .relations
            .contains_key(&source_relation)
    );
}

#[test]
fn typed_relation_transport_checks_full_set_bag_semantics() {
    let source_relation = SemanticId::new(6100);
    let target_relation = SemanticId::new(6101);
    let text_eq = SemanticId::new(6102);
    let mut registry = SemanticRegistry::default();
    let digest = registry.install_equivalence(EquivalenceModule::TextExact);
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(61));
    environment.pin_module(text_eq, digest);

    let mut source_schema = Schema::new(SchemaRevisionId::new(61));
    source_schema
        .define_relation(kernel_schema::RelationDef {
            id: source_relation,
            columns: vec![TypeExpr::Scalar(ScalarType::Text)],
            semantics: kernel_schema::RelationSemantics::Bag {
                column_equivalences: vec![text_eq],
            },
        })
        .unwrap();
    let source = SemanticContext {
        schema: source_schema,
        environment: environment.clone(),
    };
    let mut target_schema = Schema::new(SchemaRevisionId::new(62));
    target_schema
        .define_relation(kernel_schema::RelationDef {
            id: target_relation,
            columns: vec![TypeExpr::Scalar(ScalarType::Text)],
            semantics: kernel_schema::RelationSemantics::Set {
                column_equivalences: vec![text_eq],
            },
        })
        .unwrap();
    let target = SemanticContext {
        schema: target_schema,
        environment,
    };

    assert_eq!(
        TypedRelationTransport::verify(
            &source,
            &target,
            &registry,
            vec![RelationRewrite {
                target_relation,
                transform: RelExpr::Scan(source_relation),
            }],
        ),
        Err(TransportError::RelationTransformType(
            RelQueryError::TypeMismatch
        ))
    );
}

fn identity_transport_context(
    person: SemanticId,
    friend: SemanticId,
    relation: SemanticId,
    env_revision: u64,
    registry: &mut SemanticRegistry,
) -> SemanticContext {
    let live_eq = SemanticId::new(person.raw() + 10_000);
    let historical_eq = SemanticId::new(person.raw() + 20_000);
    let live_digest = registry.install_equivalence(EquivalenceModule::LiveEntityIdExact(person));
    let historical_digest =
        registry.install_equivalence(EquivalenceModule::HistoricalEntityIdExact(person));
    let mut schema = Schema::new(SchemaRevisionId::new(70));
    schema
        .define_field(FieldDef {
            id: friend,
            owner: person,
            value: TypeExpr::Scalar(ScalarType::LiveEntityRef(person)),
        })
        .unwrap();
    schema
        .define_relation(kernel_schema::RelationDef {
            id: relation,
            columns: vec![
                TypeExpr::Scalar(ScalarType::LiveEntityRef(person)),
                TypeExpr::Scalar(ScalarType::HistoricalEntityId(person)),
            ],
            semantics: kernel_schema::RelationSemantics::Bag {
                column_equivalences: vec![live_eq, historical_eq],
            },
        })
        .unwrap();
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(env_revision));
    environment.pin_module(live_eq, live_digest);
    environment.pin_module(historical_eq, historical_digest);
    SemanticContext {
        schema,
        environment,
    }
}

fn identity_transport_state(
    person: SemanticId,
    friend: SemanticId,
    relation: SemanticId,
) -> DatabaseState {
    let mut state = DatabaseState::default();
    state.lifecycle.entities = [
        kernel_types::EntityId::new(1),
        kernel_types::EntityId::new(2),
    ]
    .into_iter()
    .collect();
    state.lifecycle.roots.insert(kernel_types::EntityId::new(1));
    state.lifecycle.keeps_alive.insert(
        kernel_types::EntityId::new(1),
        [kernel_types::EntityId::new(2)].into_iter().collect(),
    );
    state
        .model
        .carriers
        .insert(person, state.lifecycle.entities.clone());
    state.model.fields.insert(
        (friend, kernel_types::EntityId::new(1)),
        kernel_model::Value::LiveEntityRef {
            entity_type: person,
            id: kernel_types::EntityId::new(2),
        },
    );
    state.model.relations.insert(
        relation,
        vec![vec![
            kernel_model::Value::LiveEntityRef {
                entity_type: person,
                id: kernel_types::EntityId::new(1),
            },
            kernel_model::Value::HistoricalEntityId {
                entity_type: person,
                id: kernel_types::EntityId::new(2),
            },
        ]],
    );
    state
}

#[test]
fn bijective_identity_transport_rewrites_lifecycle_carriers_and_nested_references_coherently() {
    let person = SemanticId::new(7000);
    let friend = SemanticId::new(7001);
    let relation = SemanticId::new(7002);
    let mut registry = SemanticRegistry::default();
    let source = identity_transport_context(person, friend, relation, 70, &mut registry);
    let target = identity_transport_context(person, friend, relation, 71, &mut registry);
    let old = BTreeSet::from([
        kernel_types::EntityId::new(1),
        kernel_types::EntityId::new(2),
    ]);
    let new = BTreeSet::from([
        kernel_types::EntityId::new(11),
        kernel_types::EntityId::new(12),
    ]);
    let identity = kernel_identity::IdentityTransport::new(
        &old,
        &new,
        BTreeMap::from([
            (
                kernel_types::EntityId::new(1),
                kernel_types::EntityId::new(11),
            ),
            (
                kernel_types::EntityId::new(2),
                kernel_types::EntityId::new(12),
            ),
        ]),
    )
    .unwrap();
    let inverse = identity.inverse();
    let forward =
        BijectiveIdentityRevisionTransport::verify(&source, &target, &registry, identity).unwrap();
    let backward =
        BijectiveIdentityRevisionTransport::verify(&target, &source, &registry, inverse).unwrap();
    let source_revision = kernel_revision::Revision::build(
        kernel_types::RevisionId::new(1),
        &source,
        &registry,
        identity_transport_state(person, friend, relation),
    )
    .unwrap();
    let mapped = forward
        .transport_revision(
            &source_revision,
            kernel_types::RevisionId::new(2),
            &registry,
        )
        .unwrap();
    assert_eq!(
        mapped.state().lifecycle.entities,
        new.iter().copied().collect()
    );
    assert_eq!(
        mapped
            .state()
            .model
            .fields
            .get(&(friend, kernel_types::EntityId::new(11))),
        Some(&kernel_model::Value::LiveEntityRef {
            entity_type: person,
            id: kernel_types::EntityId::new(12),
        })
    );
    assert!(matches!(
        &mapped.state().model.relations[&relation][0][1],
        kernel_model::Value::HistoricalEntityId { id, .. }
            if *id == kernel_types::EntityId::new(12)
    ));
    let round_trip = backward
        .transport_revision(&mapped, kernel_types::RevisionId::new(3), &registry)
        .unwrap();
    assert_eq!(round_trip.state(), source_revision.state());
}

#[test]
fn typed_field_transport_rejects_rewrite_for_passthrough_authority() {
    let entity_type = SemanticId::new(25);
    let field = SemanticId::new(26);
    let registry = SemanticRegistry::default();
    let mut schema = Schema::new(SchemaRevisionId::new(18));
    schema
        .define_field(FieldDef {
            id: field,
            owner: entity_type,
            value: TypeExpr::Scalar(ScalarType::I64),
        })
        .unwrap();
    let context = SemanticContext {
        schema,
        environment: SemanticEnvironment::new(SemanticEnvId::new(18)),
    };
    assert_eq!(
        TypedFieldTransport::verify(
            &context,
            &context,
            &registry,
            vec![FieldRewrite {
                source_field: field,
                target_field: field,
                transform: ExactQuery::new(kernel_query::Expr::Input),
            }],
        ),
        Err(TransportError::RewriteTargetsPassthroughField(field))
    );
}

#[test]
fn typed_relation_transport_rejects_rewrite_for_passthrough_authority() {
    let relation = SemanticId::new(27);
    let eq = SemanticId::new(28);
    let mut registry = SemanticRegistry::default();
    let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(19));
    environment.pin_module(eq, digest);
    let mut schema = Schema::new(SchemaRevisionId::new(19));
    schema
        .define_relation(kernel_schema::RelationDef {
            id: relation,
            columns: vec![TypeExpr::Scalar(ScalarType::I64)],
            semantics: kernel_schema::RelationSemantics::Bag {
                column_equivalences: vec![eq],
            },
        })
        .unwrap();
    let context = SemanticContext {
        schema,
        environment,
    };
    assert_eq!(
        TypedRelationTransport::verify(
            &context,
            &context,
            &registry,
            vec![RelationRewrite {
                target_relation: relation,
                transform: RelExpr::Scan(relation),
            }],
        ),
        Err(TransportError::RewriteTargetsPassthroughRelation(relation))
    );
}

#[test]
fn typed_transport_rejects_transform_whose_output_type_disagrees_with_target() {
    let entity_type = SemanticId::new(30);
    let source_field = SemanticId::new(31);
    let target_field = SemanticId::new(32);
    let registry = SemanticRegistry::default();
    let mut source_schema = Schema::new(SchemaRevisionId::new(20));
    source_schema
        .define_field(FieldDef {
            id: source_field,
            owner: entity_type,
            value: TypeExpr::Scalar(ScalarType::I64),
        })
        .unwrap();
    let mut target_schema = Schema::new(SchemaRevisionId::new(21));
    target_schema
        .define_field(FieldDef {
            id: target_field,
            owner: entity_type,
            value: TypeExpr::Scalar(ScalarType::Text),
        })
        .unwrap();
    let source = SemanticContext {
        schema: source_schema,
        environment: SemanticEnvironment::new(SemanticEnvId::new(20)),
    };
    let target = SemanticContext {
        schema: target_schema,
        environment: SemanticEnvironment::new(SemanticEnvId::new(21)),
    };
    let error = TypedFieldTransport::verify(
        &source,
        &target,
        &registry,
        vec![FieldRewrite {
            source_field,
            target_field,
            transform: ExactQuery::new(kernel_query::Expr::Input),
        }],
    )
    .unwrap_err();
    assert_eq!(
        error,
        TransportError::TransformType(QueryTypeError::TypeMismatch)
    );
}
#[test]
fn field_transport_cannot_silently_reinterpret_semantic_environment() {
    let entity_type = SemanticId::new(40);
    let field = SemanticId::new(41);
    let eq = SemanticId::new(42);
    let mut registry = SemanticRegistry::default();
    let exact = registry.install_equivalence(EquivalenceModule::TextExact);
    let ci = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
    let mut schema = Schema::new(SchemaRevisionId::new(30));
    schema
        .define_field(FieldDef {
            id: field,
            owner: entity_type,
            value: TypeExpr::Set {
                element: Box::new(TypeExpr::Scalar(ScalarType::Text)),
                equivalence: eq,
            },
        })
        .unwrap();
    let mut source_env = SemanticEnvironment::new(SemanticEnvId::new(30));
    source_env.pin_module(eq, exact);
    let mut target_env = SemanticEnvironment::new(SemanticEnvId::new(31));
    target_env.pin_module(eq, ci);
    let source = SemanticContext {
        schema: schema.clone(),
        environment: source_env,
    };
    let target = SemanticContext {
        schema,
        environment: target_env,
    };
    assert_eq!(
        TypedFieldTransport::verify(&source, &target, &registry, vec![]),
        Err(TransportError::SemanticEnvironmentChangeRequiresTransport)
    );
}
#[test]
fn impact_commutes_with_bijective_identity_transport() {
    use kernel_change::Change;
    use kernel_model::Value;
    use kernel_query::{ExactQuery, Expr};
    use std::collections::BTreeSet;

    let entity_type = SemanticId::new(9900);
    let source_ids = BTreeSet::from([
        kernel_types::EntityId::new(1),
        kernel_types::EntityId::new(2),
    ]);
    let target_ids = BTreeSet::from([
        kernel_types::EntityId::new(11),
        kernel_types::EntityId::new(12),
    ]);
    let identity = IdentityTransport::new(
        &source_ids,
        &target_ids,
        BTreeMap::from([
            (
                kernel_types::EntityId::new(1),
                kernel_types::EntityId::new(11),
            ),
            (
                kernel_types::EntityId::new(2),
                kernel_types::EntityId::new(12),
            ),
        ]),
    )
    .unwrap();
    let old = Value::LiveEntityRef {
        entity_type,
        id: kernel_types::EntityId::new(1),
    };
    let change = Change::Replace(Value::LiveEntityRef {
        entity_type,
        id: kernel_types::EntityId::new(2),
    });
    let query = ExactQuery::new(Expr::Input);

    assert!(check_impact_transport_law(&identity, &query, &old, &change).unwrap());
}

#[test]
fn relational_impact_commutes_with_bijective_identity_transport() {
    use kernel_change::Change;
    use kernel_model::Value;
    use kernel_query::RelExpr;
    use kernel_schema::{RelationDef, RelationSemantics};
    use std::collections::{BTreeMap, BTreeSet};

    let person = SemanticId::new(9910);
    let relation = SemanticId::new(9911);
    let equality = SemanticId::new(9912);
    let mut registry = SemanticRegistry::default();
    let digest = registry.install_equivalence(EquivalenceModule::LiveEntityIdExact(person));
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(9910));
    environment.pin_module(equality, digest);
    let mut schema = Schema::new(SchemaRevisionId::new(9910));
    schema
        .define_relation(RelationDef {
            id: relation,
            columns: vec![TypeExpr::Scalar(ScalarType::LiveEntityRef(person))],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![equality],
            },
        })
        .unwrap();
    let context = SemanticContext {
        schema,
        environment,
    };

    let source_ids = BTreeSet::from([
        kernel_types::EntityId::new(1),
        kernel_types::EntityId::new(2),
    ]);
    let target_ids = BTreeSet::from([
        kernel_types::EntityId::new(11),
        kernel_types::EntityId::new(12),
    ]);
    let identity = IdentityTransport::new(
        &source_ids,
        &target_ids,
        BTreeMap::from([
            (
                kernel_types::EntityId::new(1),
                kernel_types::EntityId::new(11),
            ),
            (
                kernel_types::EntityId::new(2),
                kernel_types::EntityId::new(12),
            ),
        ]),
    )
    .unwrap();

    let mut old = FiniteModel::default();
    old.relations.insert(
        relation,
        vec![vec![Value::LiveEntityRef {
            entity_type: person,
            id: kernel_types::EntityId::new(1),
        }]],
    );
    let mut next = FiniteModel::default();
    next.relations.insert(
        relation,
        vec![vec![Value::LiveEntityRef {
            entity_type: person,
            id: kernel_types::EntityId::new(2),
        }]],
    );
    let change = Change::Replace(next);
    let query = RelExpr::FilterEqConst {
        input: Box::new(RelExpr::Scan(relation)),
        column: 0,
        value: Value::LiveEntityRef {
            entity_type: person,
            id: kernel_types::EntityId::new(1),
        },
        equivalence: equality,
    };

    assert!(
        check_rel_impact_transport_law(&identity, &query, &old, &change, &context, &registry)
            .unwrap()
    );
}

#[test]
fn retention_domain_mapping_does_not_resurrect_non_live_ids() {
    use std::collections::{BTreeMap, BTreeSet};

    let source_ids = BTreeSet::from([
        kernel_types::EntityId::new(1),
        kernel_types::EntityId::new(2),
    ]);
    let target_ids = BTreeSet::from([
        kernel_types::EntityId::new(11),
        kernel_types::EntityId::new(12),
    ]);
    let identity = IdentityTransport::new(
        &source_ids,
        &target_ids,
        BTreeMap::from([
            (
                kernel_types::EntityId::new(1),
                kernel_types::EntityId::new(11),
            ),
            (
                kernel_types::EntityId::new(2),
                kernel_types::EntityId::new(12),
            ),
        ]),
    )
    .unwrap();
    let mut state = DatabaseState::default();
    state
        .lifecycle
        .entities
        .insert(kernel_types::EntityId::new(1));
    state.lifecycle.roots.insert(kernel_types::EntityId::new(1));

    let transported = transport_database_state(&identity, &state).unwrap();
    assert_eq!(
        transported.lifecycle.entities,
        [kernel_types::EntityId::new(11)].into_iter().collect()
    );
    assert!(
        !transported
            .lifecycle
            .entities
            .contains(&kernel_types::EntityId::new(12))
    );
}
#[test]
fn historical_ids_must_be_covered_by_identity_retention_domain() {
    use std::collections::{BTreeMap, BTreeSet};

    let entity_type = SemanticId::new(9950);
    let identity = IdentityTransport::new(
        &BTreeSet::from([kernel_types::EntityId::new(1)]),
        &BTreeSet::from([kernel_types::EntityId::new(11)]),
        BTreeMap::from([(
            kernel_types::EntityId::new(1),
            kernel_types::EntityId::new(11),
        )]),
    )
    .unwrap();
    let historical = kernel_model::Value::HistoricalEntityId {
        entity_type,
        id: kernel_types::EntityId::new(2),
    };
    assert_eq!(
        transport_value(&identity, &historical),
        Err(TransportError::IdentitySourceCoverageMismatch)
    );
}
#[test]
fn semantic_environment_transport_is_generic_across_tokenizer_modules() {
    let tokenizer = SemanticId::new(9960);
    let mut registry = SemanticRegistry::default();
    let v1 = registry.install_tokenizer_revision(TokenizerModule::AsciiWhitespace, 1);
    let v2 = registry.install_tokenizer_revision(TokenizerModule::AsciiWhitespace, 2);
    let changed = registry.install_tokenizer(TokenizerModule::AsciiWhitespaceLowercase);
    let make_context = |revision, digest| {
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(revision));
        environment.pin_module(tokenizer, digest);
        SemanticContext {
            schema: Schema::new(SchemaRevisionId::new(9960)),
            environment,
        }
    };
    let source = make_context(1, v1);
    let same_contract = make_context(2, v2);
    let new_contract = make_context(3, changed);

    assert!(
        EquivalentSemanticEnvironmentTransport::verify(&source, &same_contract, &registry).is_ok()
    );
    assert_eq!(
        EquivalentSemanticEnvironmentTransport::verify(&source, &new_contract, &registry),
        Err(TransportError::SemanticContractChanged(tokenizer))
    );
    assert!(SemanticLawMigration::verify(&source, &new_contract, &registry).is_ok());
}

#[test]
fn semantic_environment_transport_is_generic_across_ordering_modules() {
    let ordering = SemanticId::new(9970);
    let mut registry = SemanticRegistry::default();
    let v1 = registry.install_ordering_revision(OrderingModule::TextBinary, 1);
    let v2 = registry.install_ordering_revision(OrderingModule::TextBinary, 2);
    let changed = registry.install_ordering(OrderingModule::TextAsciiCaseInsensitiveThenBinary);

    let context_with = |revision, digest| {
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(revision));
        environment.pin_module(ordering, digest);
        SemanticContext {
            schema: Schema::new(SchemaRevisionId::new(9970)),
            environment,
        }
    };
    let source = context_with(1, v1);
    let upgraded = context_with(2, v2);
    let changed_law = context_with(3, changed);

    EquivalentSemanticEnvironmentTransport::verify(&source, &upgraded, &registry).unwrap();
    assert_eq!(
        EquivalentSemanticEnvironmentTransport::verify(&source, &changed_law, &registry),
        Err(TransportError::SemanticContractChanged(ordering))
    );
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "Keep the complete operator or protocol case analysis together."
)]
fn schema_migration_transport_supports_merge_split_create_and_drop_in_one_verified_step() {
    use std::collections::BTreeSet;

    let entity_type = SemanticId::new(20_000);
    let old_left = SemanticId::new(20_001);
    let old_right = SemanticId::new(20_002);
    let old_dropped = SemanticId::new(20_006);
    let new_sum = SemanticId::new(20_003);
    let new_copy = SemanticId::new(20_004);
    let new_default = SemanticId::new(20_005);
    let entity = kernel_types::EntityId::new(7);
    let registry = SemanticRegistry::default();

    let mut source_schema = Schema::new(SchemaRevisionId::new(200));
    for field in [old_left, old_right, old_dropped] {
        source_schema
            .define_field(FieldDef {
                id: field,
                owner: entity_type,
                value: TypeExpr::Scalar(ScalarType::I64),
            })
            .unwrap();
    }
    let source = SemanticContext {
        schema: source_schema,
        environment: SemanticEnvironment::new(SemanticEnvId::new(200)),
    };

    let mut target_schema = Schema::new(SchemaRevisionId::new(201));
    for field in [new_sum, new_copy, new_default] {
        target_schema
            .define_field(FieldDef {
                id: field,
                owner: entity_type,
                value: TypeExpr::Scalar(ScalarType::I64),
            })
            .unwrap();
    }
    let target = SemanticContext {
        schema: target_schema,
        environment: SemanticEnvironment::new(SemanticEnvId::new(201)),
    };

    let pick = |field| {
        ExactQuery::new(kernel_query::Expr::ProductField {
            input: Box::new(kernel_query::Expr::Input),
            field,
        })
    };
    let sum = ExactQuery::new(kernel_query::Expr::AddI64(
        Box::new(kernel_query::Expr::ProductField {
            input: Box::new(kernel_query::Expr::Input),
            field: old_left,
        }),
        Box::new(kernel_query::Expr::ProductField {
            input: Box::new(kernel_query::Expr::Input),
            field: old_right,
        }),
    ));
    let default = ExactQuery::new(kernel_query::Expr::TypedConst {
        value: kernel_model::Value::I64(99),
        ty: TypeExpr::Scalar(ScalarType::I64),
    });
    let migration = SchemaMigrationTransport::verify(
        &source,
        &target,
        &registry,
        vec![
            MigrationFieldRewrite {
                source_fields: vec![old_left, old_right],
                target_field: new_sum,
                transform: sum,
            },
            MigrationFieldRewrite {
                source_fields: vec![old_left],
                target_field: new_copy,
                transform: pick(old_left),
            },
            MigrationFieldRewrite {
                source_fields: vec![],
                target_field: new_default,
                transform: default,
            },
        ],
        vec![],
    )
    .unwrap();

    let mut state = DatabaseState::default();
    state.lifecycle.entities.insert(entity);
    state.lifecycle.roots.insert(entity);
    state
        .model
        .carriers
        .insert(entity_type, [entity].into_iter().collect());
    state
        .model
        .fields
        .insert((old_left, entity), kernel_model::Value::I64(4));
    state
        .model
        .fields
        .insert((old_right, entity), kernel_model::Value::I64(6));
    state
        .model
        .fields
        .insert((old_dropped, entity), kernel_model::Value::I64(12));
    let source_revision = kernel_revision::Revision::build(
        kernel_types::RevisionId::new(1),
        &source,
        &registry,
        state,
    )
    .unwrap();
    assert_eq!(
        migration
            .transport_field_dependencies_exact(&BTreeSet::from([old_left]))
            .unwrap(),
        BTreeSet::from([new_sum, new_copy])
    );
    assert_eq!(
        migration
            .transport_field_coordinate_dependencies_exact(&BTreeSet::from([(old_left, entity)]))
            .unwrap(),
        BTreeSet::from([(new_sum, entity), (new_copy, entity)])
    );
    assert_eq!(
        migration.transport_field_dependencies_exact(&BTreeSet::from([old_dropped])),
        Err(TransportError::UnrepresentableSourceFieldDependency(
            old_dropped
        ))
    );
    let unknown_source_field = SemanticId::new(20_099);
    assert_eq!(
        migration.transport_field_dependencies_exact(&BTreeSet::from([unknown_source_field])),
        Err(TransportError::UnknownSourceField(unknown_source_field))
    );
    let (field_updates, implicit_dependencies) = migration
        .transport_field_updates_exact(
            source_revision.state(),
            &[(old_left, entity, Some(kernel_model::Value::I64(5)))],
        )
        .unwrap();
    assert!(field_updates.contains(&(new_sum, entity, Some(kernel_model::Value::I64(11)))));
    assert!(field_updates.contains(&(new_copy, entity, Some(kernel_model::Value::I64(5)))));
    assert_eq!(implicit_dependencies, BTreeSet::from([(old_right, entity)]));

    let migrated = migration
        .transport_revision(
            &source_revision,
            kernel_types::RevisionId::new(2),
            &registry,
        )
        .unwrap();

    let fields = &migrated.state().model.fields;
    assert_eq!(
        fields.get(&(new_sum, entity)),
        Some(&kernel_model::Value::I64(10))
    );
    assert_eq!(
        fields.get(&(new_copy, entity)),
        Some(&kernel_model::Value::I64(4))
    );
    assert_eq!(
        fields.get(&(new_default, entity)),
        Some(&kernel_model::Value::I64(99))
    );
    assert!(!fields.contains_key(&(old_left, entity)));
    assert!(!fields.contains_key(&(old_right, entity)));
    assert_eq!(fields.len(), 3);
    assert_eq!(migrated.semantic_context(), &target);
}

#[test]
#[allow(
    clippy::similar_names,
    reason = "Names distinguish related before and after states."
)]
#[allow(
    clippy::too_many_lines,
    reason = "Keep the complete operator or protocol case analysis together."
)]
fn schema_migration_row_rewrite_changes_relation_column_type_without_host_callback() {
    let relation = SemanticId::new(21_000);
    let eq_i64 = SemanticId::new(21_001);
    let eq_f64 = SemanticId::new(21_002);
    let mut registry = SemanticRegistry::default();
    let i64_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
    let f64_digest = registry.install_equivalence(EquivalenceModule::F64Bitwise);

    let mut source_schema = Schema::new(SchemaRevisionId::new(210));
    source_schema
        .define_relation(kernel_schema::RelationDef {
            id: relation,
            columns: vec![TypeExpr::Scalar(ScalarType::I64)],
            semantics: kernel_schema::RelationSemantics::Set {
                column_equivalences: vec![eq_i64],
            },
        })
        .unwrap();
    let mut source_environment = SemanticEnvironment::new(SemanticEnvId::new(210));
    source_environment.pin_module(eq_i64, i64_digest);
    source_environment.pin_module(eq_f64, f64_digest);
    let source = SemanticContext {
        schema: source_schema,
        environment: source_environment,
    };

    let mut target_schema = Schema::new(SchemaRevisionId::new(211));
    target_schema
        .define_relation(kernel_schema::RelationDef {
            id: relation,
            columns: vec![TypeExpr::Scalar(ScalarType::F64)],
            semantics: kernel_schema::RelationSemantics::Set {
                column_equivalences: vec![eq_f64],
            },
        })
        .unwrap();
    let mut target_environment = SemanticEnvironment::new(SemanticEnvId::new(210));
    target_environment.pin_module(eq_i64, i64_digest);
    target_environment.pin_module(eq_f64, f64_digest);
    let target = SemanticContext {
        schema: target_schema,
        environment: target_environment,
    };

    let input_column = source.schema.relation_column_id(relation, 0).unwrap();
    let target_column = target.schema.relation_column_id(relation, 0).unwrap();
    let migration = SchemaMigrationTransport::verify(
        &source,
        &target,
        &registry,
        vec![],
        vec![MigrationRelationRewrite::Rows(MigrationRowRewrite {
            source_relation: relation,
            target_relation: relation,
            columns: vec![MigrationColumnRewrite {
                source_columns: vec![input_column],
                target_column,
                transform: ExactQuery::new(kernel_query::Expr::I64ToF64(Box::new(
                    kernel_query::Expr::ProductField {
                        input: Box::new(kernel_query::Expr::Input),
                        field: input_column,
                    },
                ))),
            }],
        })],
    )
    .unwrap();

    assert_eq!(
        migration
            .classify_observation_relation_transport_exact(relation)
            .unwrap(),
        ObservationRelationTransport::RowLocalStateTransform {
            target_relation: relation,
        }
    );
    assert_eq!(
        migration
            .transport_observation_relation_identity_exact(relation)
            .unwrap_err(),
        TransportError::UnrepresentableObservationRelation(relation)
    );

    let source_type = RelExpr::Scan(relation)
        .typecheck(&source, &registry)
        .unwrap();
    let transported_delta = migration
        .transport_relation_delta_exact(
            relation,
            &RelationDelta {
                inserted: vec![vec![kernel_model::Value::I64(8)]],
                removed: vec![vec![kernel_model::Value::I64(7)]],
                result_type: source_type,
            },
            &registry,
        )
        .unwrap();
    assert_eq!(transported_delta.len(), 1);
    assert_eq!(
        transported_delta[0].1.inserted,
        vec![vec![kernel_model::Value::F64Bits(8.0_f64.to_bits())]]
    );
    assert_eq!(
        transported_delta[0].1.removed,
        vec![vec![kernel_model::Value::F64Bits(7.0_f64.to_bits())]]
    );

    let mut state = DatabaseState::default();
    state
        .model
        .relations
        .insert(relation, vec![vec![kernel_model::Value::I64(7)]]);
    let source_revision = kernel_revision::Revision::build(
        kernel_types::RevisionId::new(1),
        &source,
        &registry,
        state,
    )
    .unwrap();
    let migrated = migration
        .transport_revision(
            &source_revision,
            kernel_types::RevisionId::new(2),
            &registry,
        )
        .unwrap();
    assert_eq!(
        migrated
            .state()
            .model
            .relations
            .materialize_owned(&relation),
        Some(vec![vec![kernel_model::Value::F64Bits(7.0_f64.to_bits())]])
    );
    let (before, after) = migration
        .transport_row_local_inverse_pair868(
            relation,
            &vec![kernel_model::Value::I64(7)],
            &vec![kernel_model::Value::I64(8)],
        )
        .unwrap();
    assert_eq!(
        before,
        vec![kernel_model::Value::F64Bits(7.0_f64.to_bits())]
    );
    assert_eq!(after, vec![kernel_model::Value::F64Bits(8.0_f64.to_bits())]);
    assert!(
        migration
            .transport_row_local_inverse_pair868(
                relation,
                &vec![kernel_model::Value::I64(9)],
                &vec![kernel_model::Value::I64(9)],
            )
            .is_err()
    );
    assert!(
        migration
            .transport_row_local_inverse_pair868(
                relation,
                &vec![kernel_model::Value::I64(9)],
                &vec![],
            )
            .is_err()
    );
    assert!(
        migration
            .transport_row_local_inverse_pair868(
                relation,
                &vec![kernel_model::Value::I64(9_007_199_254_740_992)],
                &vec![kernel_model::Value::I64(9_007_199_254_740_993)],
            )
            .is_err(),
        "a locally lossy row conversion must be rejected"
    );

    let mut split_schema = Schema::new(SchemaRevisionId::new(212));
    split_schema
        .define_relation(kernel_schema::RelationDef {
            id: relation,
            columns: vec![TypeExpr::Scalar(ScalarType::F64); 2],
            semantics: kernel_schema::RelationSemantics::Set {
                column_equivalences: vec![eq_f64; 2],
            },
        })
        .unwrap();
    let split_target = SemanticContext {
        schema: split_schema,
        environment: target.environment.clone(),
    };
    let split_cols = split_target.schema.relation_column_ids(relation).unwrap();
    let split_rewrites = split_cols
        .iter()
        .map(|column| MigrationColumnRewrite {
            source_columns: vec![input_column],
            target_column: *column,
            transform: ExactQuery::new(kernel_query::Expr::I64ToF64(Box::new(
                kernel_query::Expr::ProductField {
                    input: Box::new(kernel_query::Expr::Input),
                    field: input_column,
                },
            ))),
        })
        .collect();
    let split_migration = SchemaMigrationTransport::verify(
        &source,
        &split_target,
        &registry,
        vec![],
        vec![MigrationRelationRewrite::Rows(MigrationRowRewrite {
            source_relation: relation,
            target_relation: relation,
            columns: split_rewrites,
        })],
    )
    .unwrap();
    assert!(
        split_migration
            .transport_row_local_inverse_pair868(
                relation,
                &vec![kernel_model::Value::I64(7)],
                &vec![kernel_model::Value::I64(8)],
            )
            .is_err(),
        "one physical occurrence cannot be split into two output coordinates"
    );
}

#[test]
#[allow(
    clippy::similar_names,
    reason = "Names distinguish related before and after states."
)]
fn schema_migration_exposes_independent_row_local_physical_slice() {
    let relation = SemanticId::new(22_000);
    let eq_i64 = SemanticId::new(22_001);
    let eq_f64 = SemanticId::new(22_002);
    let mut registry = SemanticRegistry::default();
    let i64_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
    let f64_digest = registry.install_equivalence(EquivalenceModule::F64Bitwise);

    let mut source_schema = Schema::new(SchemaRevisionId::new(220));
    source_schema
        .define_relation(kernel_schema::RelationDef {
            id: relation,
            columns: vec![TypeExpr::Scalar(ScalarType::I64)],
            semantics: kernel_schema::RelationSemantics::Set {
                column_equivalences: vec![eq_i64],
            },
        })
        .unwrap();
    let mut source_environment = SemanticEnvironment::new(SemanticEnvId::new(220));
    source_environment.pin_module(eq_i64, i64_digest);
    source_environment.pin_module(eq_f64, f64_digest);
    let source = SemanticContext {
        schema: source_schema,
        environment: source_environment,
    };

    let mut target_schema = Schema::new(SchemaRevisionId::new(221));
    target_schema
        .define_relation(kernel_schema::RelationDef {
            id: relation,
            columns: vec![TypeExpr::Scalar(ScalarType::F64)],
            semantics: kernel_schema::RelationSemantics::Set {
                column_equivalences: vec![eq_f64],
            },
        })
        .unwrap();
    let mut target_environment = SemanticEnvironment::new(SemanticEnvId::new(220));
    target_environment.pin_module(eq_i64, i64_digest);
    target_environment.pin_module(eq_f64, f64_digest);
    let target = SemanticContext {
        schema: target_schema,
        environment: target_environment,
    };

    let input_column = source.schema.relation_column_id(relation, 0).unwrap();
    let target_column = target.schema.relation_column_id(relation, 0).unwrap();
    let migration = SchemaMigrationTransport::verify(
        &source,
        &target,
        &registry,
        vec![],
        vec![MigrationRelationRewrite::Rows(MigrationRowRewrite {
            source_relation: relation,
            target_relation: relation,
            columns: vec![MigrationColumnRewrite {
                source_columns: vec![input_column],
                target_column,
                transform: ExactQuery::new(kernel_query::Expr::I64ToF64(Box::new(
                    kernel_query::Expr::ProductField {
                        input: Box::new(kernel_query::Expr::Input),
                        field: input_column,
                    },
                ))),
            }],
        })],
    )
    .unwrap();

    assert_eq!(
        migration.relation_slice(relation),
        Some(MigrationRelationSlice::RowLocal {
            source_relation: relation,
            target_relation: relation,
        })
    );

    let mut state = DatabaseState::default();
    state.model.relations.insert(
        relation,
        vec![
            vec![kernel_model::Value::I64(7)],
            vec![kernel_model::Value::I64(11)],
        ],
    );
    assert_eq!(
        migration
            .materialize_relation_slice(&state, relation, &registry)
            .unwrap(),
        vec![
            vec![kernel_model::Value::F64Bits(7.0_f64.to_bits())],
            vec![kernel_model::Value::F64Bits(11.0_f64.to_bits())],
        ]
    );
    assert_eq!(
        migration
            .transform_row_local_slice(relation, &vec![kernel_model::Value::I64(13)])
            .unwrap(),
        vec![kernel_model::Value::F64Bits(13.0_f64.to_bits())]
    );
}

#[test]
fn schema_migration_query_slice_declares_exact_source_dependency_set() {
    let left = SemanticId::new(23_000);
    let right = SemanticId::new(23_001);
    let target_relation = SemanticId::new(23_002);
    let eq = SemanticId::new(23_003);
    let mut registry = SemanticRegistry::default();
    let digest = registry.install_equivalence(EquivalenceModule::I64Exact);

    let relation_def = |id| kernel_schema::RelationDef {
        id,
        columns: vec![TypeExpr::Scalar(ScalarType::I64)],
        semantics: kernel_schema::RelationSemantics::Set {
            column_equivalences: vec![eq],
        },
    };

    let mut source_schema = Schema::new(SchemaRevisionId::new(230));
    source_schema.define_relation(relation_def(left)).unwrap();
    source_schema.define_relation(relation_def(right)).unwrap();
    let mut source_environment = SemanticEnvironment::new(SemanticEnvId::new(230));
    source_environment.pin_module(eq, digest);
    let source = SemanticContext {
        schema: source_schema,
        environment: source_environment,
    };

    let mut target_schema = Schema::new(SchemaRevisionId::new(231));
    target_schema.define_relation(relation_def(left)).unwrap();
    target_schema.define_relation(relation_def(right)).unwrap();
    target_schema
        .define_relation(relation_def(target_relation))
        .unwrap();
    let mut target_environment = SemanticEnvironment::new(SemanticEnvId::new(230));
    target_environment.pin_module(eq, digest);
    let target = SemanticContext {
        schema: target_schema,
        environment: target_environment,
    };

    let migration = SchemaMigrationTransport::verify(
        &source,
        &target,
        &registry,
        vec![],
        vec![MigrationRelationRewrite::Query(RelationRewrite {
            target_relation,
            transform: RelExpr::Union {
                left: Box::new(RelExpr::Scan(left)),
                right: Box::new(RelExpr::Scan(right)),
            },
        })],
    )
    .unwrap();

    assert_eq!(
        migration.relation_slice(target_relation),
        Some(MigrationRelationSlice::Query {
            target_relation,
            source_relations: BTreeSet::from([left, right]),
        })
    );

    let mut state = DatabaseState::default();
    state
        .model
        .relations
        .insert(left, vec![vec![kernel_model::Value::I64(1)]]);
    state.model.relations.insert(
        right,
        vec![
            vec![kernel_model::Value::I64(2)],
            vec![kernel_model::Value::I64(3)],
        ],
    );
    assert_eq!(
        migration
            .materialize_relation_slice(&state, target_relation, &registry)
            .unwrap(),
        vec![
            vec![kernel_model::Value::I64(1)],
            vec![kernel_model::Value::I64(2)],
            vec![kernel_model::Value::I64(3)],
        ]
    );
    assert_eq!(
        migration.transform_row_local_slice(target_relation, &vec![kernel_model::Value::I64(1)]),
        Err(TransportError::MigrationSliceNotRowLocal(target_relation))
    );
}

#[test]
#[allow(
    clippy::similar_names,
    reason = "Names distinguish related before and after states."
)]
fn mixed_migration_source_retention_frontier_is_dependency_exact_and_monotone() {
    let source_a = SemanticId::new(24_000);
    let source_b = SemanticId::new(24_001);
    let target_ab = SemanticId::new(24_002);
    let target_b = SemanticId::new(24_003);
    let eq = SemanticId::new(24_004);
    let mut registry = SemanticRegistry::default();
    let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
    let relation_def = |id| kernel_schema::RelationDef {
        id,
        columns: vec![TypeExpr::Scalar(ScalarType::I64)],
        semantics: kernel_schema::RelationSemantics::Set {
            column_equivalences: vec![eq],
        },
    };

    let mut source_schema = Schema::new(SchemaRevisionId::new(240));
    source_schema
        .define_relation(relation_def(source_a))
        .unwrap();
    source_schema
        .define_relation(relation_def(source_b))
        .unwrap();
    let mut source_environment = SemanticEnvironment::new(SemanticEnvId::new(240));
    source_environment.pin_module(eq, digest);
    let source = SemanticContext {
        schema: source_schema,
        environment: source_environment,
    };

    let mut target_schema = Schema::new(SchemaRevisionId::new(241));
    target_schema
        .define_relation(relation_def(source_a))
        .unwrap();
    target_schema
        .define_relation(relation_def(source_b))
        .unwrap();
    target_schema
        .define_relation(relation_def(target_ab))
        .unwrap();
    target_schema
        .define_relation(relation_def(target_b))
        .unwrap();
    let mut target_environment = SemanticEnvironment::new(SemanticEnvId::new(240));
    target_environment.pin_module(eq, digest);
    let target = SemanticContext {
        schema: target_schema,
        environment: target_environment,
    };

    let migration = SchemaMigrationTransport::verify(
        &source,
        &target,
        &registry,
        vec![],
        vec![
            MigrationRelationRewrite::Query(RelationRewrite {
                target_relation: target_ab,
                transform: RelExpr::Union {
                    left: Box::new(RelExpr::Scan(source_a)),
                    right: Box::new(RelExpr::Scan(source_b)),
                },
            }),
            MigrationRelationRewrite::Query(RelationRewrite {
                target_relation: target_b,
                transform: RelExpr::Scan(source_b),
            }),
        ],
    )
    .unwrap();

    assert_eq!(
        migration
            .required_source_relations(&BTreeSet::new())
            .unwrap(),
        BTreeSet::from([source_a, source_b])
    );
    assert_eq!(
        migration
            .required_source_relations(&BTreeSet::from([source_a, source_b, target_ab]))
            .unwrap(),
        BTreeSet::from([source_b])
    );
    assert_eq!(
        migration
            .required_source_relations(&BTreeSet::from([source_a, source_b, target_ab, target_b,]))
            .unwrap(),
        BTreeSet::new()
    );
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "Keep the complete operator or protocol case analysis together."
)]
fn migration_write_authority_footprint_fans_out_and_fails_closed_for_global_rewrites() {
    let source_relation = SemanticId::new(31_000);
    let target_relation = SemanticId::new(31_001);
    let source_column = SemanticId::new(31_010);
    let target_left = SemanticId::new(31_011);
    let target_right = SemanticId::new(31_012);
    let equality = SemanticId::new(31_020);

    let mut registry = SemanticRegistry::default();
    let equality_digest = registry.install_equivalence(EquivalenceModule::I64Exact);

    let mut source_schema = Schema::new(SchemaRevisionId::new(31_100));
    source_schema
        .define_relation_with_column_ids(
            kernel_schema::RelationDef {
                id: source_relation,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: kernel_schema::RelationSemantics::Set {
                    column_equivalences: vec![equality],
                },
            },
            vec![source_column],
        )
        .unwrap();
    let mut source_environment = SemanticEnvironment::new(SemanticEnvId::new(31_200));
    source_environment.pin_module(equality, equality_digest);
    let source = SemanticContext {
        schema: source_schema,
        environment: source_environment,
    };

    let mut target_schema = Schema::new(SchemaRevisionId::new(31_101));
    target_schema
        .define_relation_with_column_ids(
            kernel_schema::RelationDef {
                id: target_relation,
                columns: vec![
                    TypeExpr::Scalar(ScalarType::I64),
                    TypeExpr::Scalar(ScalarType::I64),
                ],
                semantics: kernel_schema::RelationSemantics::Set {
                    column_equivalences: vec![equality, equality],
                },
            },
            vec![target_left, target_right],
        )
        .unwrap();
    let mut target_environment = SemanticEnvironment::new(SemanticEnvId::new(31_200));
    target_environment.pin_module(equality, equality_digest);
    let target = SemanticContext {
        schema: target_schema,
        environment: target_environment,
    };

    let source_value = || {
        ExactQuery::new(kernel_query::Expr::ProductField {
            input: Box::new(kernel_query::Expr::Input),
            field: source_column,
        })
    };
    let transport = SchemaMigrationTransport::verify(
        &source,
        &target,
        &registry,
        vec![],
        vec![MigrationRelationRewrite::Rows(MigrationRowRewrite {
            source_relation,
            target_relation,
            columns: vec![
                MigrationColumnRewrite {
                    source_columns: vec![source_column],
                    target_column: target_left,
                    transform: source_value(),
                },
                MigrationColumnRewrite {
                    source_columns: vec![source_column],
                    target_column: target_right,
                    transform: source_value(),
                },
            ],
        })],
    )
    .unwrap();

    assert_eq!(
        transport
            .transport_relation_write_footprint_exact(
                source_relation,
                &BTreeSet::from([source_column]),
            )
            .unwrap(),
        vec![MigrationRelationWriteFootprint {
            target_relation,
            target_columns: BTreeSet::from([target_left, target_right]),
        }]
    );
    assert_eq!(
        transport
            .transport_relation_write_targets_exact(source_relation)
            .unwrap(),
        BTreeSet::from([target_relation])
    );

    let global_target = SemanticId::new(31_002);
    let global_column = SemanticId::new(31_013);
    let mut global_schema = Schema::new(SchemaRevisionId::new(31_102));
    global_schema
        .define_relation_with_column_ids(
            kernel_schema::RelationDef {
                id: global_target,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: kernel_schema::RelationSemantics::Set {
                    column_equivalences: vec![equality],
                },
            },
            vec![global_column],
        )
        .unwrap();
    let mut global_environment = SemanticEnvironment::new(SemanticEnvId::new(31_200));
    global_environment.pin_module(equality, equality_digest);
    let global = SemanticContext {
        schema: global_schema,
        environment: global_environment,
    };
    let global_transport = SchemaMigrationTransport::verify(
        &source,
        &global,
        &registry,
        vec![],
        vec![MigrationRelationRewrite::Query(RelationRewrite {
            target_relation: global_target,
            transform: RelExpr::Scan(source_relation),
        })],
    )
    .unwrap();
    assert_eq!(
        global_transport.transport_relation_write_targets_exact(source_relation),
        Err(TransportError::MigrationSliceNotRowLocal(global_target))
    );
    assert_eq!(
        global_transport.transport_relation_write_footprint_exact(
            source_relation,
            &BTreeSet::from([source_column]),
        ),
        Err(TransportError::MigrationSliceNotRowLocal(global_target))
    );
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "Keep the complete bridge read/write proof fixture together."
)]
fn schema_bridge_compiles_row_identity_read_and_exact_relation_intent_to_target_world() {
    let source_relation = SemanticId::new(32_000);
    let target_relation = SemanticId::new(32_001);
    let source_column = SemanticId::new(32_010);
    let target_column = SemanticId::new(32_011);
    let equality = SemanticId::new(32_020);

    let mut registry = SemanticRegistry::default();
    let equality_digest = registry.install_equivalence(EquivalenceModule::I64Exact);

    let mut source_schema = Schema::new(SchemaRevisionId::new(32_100));
    source_schema
        .define_relation_with_column_ids(
            kernel_schema::RelationDef {
                id: source_relation,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: kernel_schema::RelationSemantics::Set {
                    column_equivalences: vec![equality],
                },
            },
            vec![source_column],
        )
        .unwrap();
    let mut source_environment = SemanticEnvironment::new(SemanticEnvId::new(32_200));
    source_environment.pin_module(equality, equality_digest);
    let source = SemanticContext {
        schema: source_schema,
        environment: source_environment,
    };

    let mut target_schema = Schema::new(SchemaRevisionId::new(32_101));
    target_schema
        .define_relation_with_column_ids(
            kernel_schema::RelationDef {
                id: target_relation,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: kernel_schema::RelationSemantics::Set {
                    column_equivalences: vec![equality],
                },
            },
            vec![target_column],
        )
        .unwrap();
    let mut target_environment = SemanticEnvironment::new(SemanticEnvId::new(32_200));
    target_environment.pin_module(equality, equality_digest);
    let target = SemanticContext {
        schema: target_schema,
        environment: target_environment,
    };

    let program = SchemaMigrationProgram::new(
        target.clone(),
        vec![],
        vec![MigrationRelationRewrite::Rows(MigrationRowRewrite {
            source_relation,
            target_relation,
            columns: vec![MigrationColumnRewrite {
                source_columns: vec![source_column],
                target_column,
                transform: ExactQuery::new(kernel_query::Expr::ProductField {
                    input: Box::new(kernel_query::Expr::Input),
                    field: source_column,
                }),
            }],
        })],
    );
    let bridge = SchemaBridge::verify(&program, &source, &registry).unwrap();
    let shared_transport = bridge.shared_verified_transport();
    let cloned_bridge = bridge.clone();
    assert!(std::sync::Arc::ptr_eq(
        &shared_transport,
        &cloned_bridge.shared_verified_transport(),
    ));
    let source_query = RelExpr::FilterEqConst {
        input: Box::new(RelExpr::Scan(source_relation)),
        column: 0,
        value: kernel_model::Value::I64(7),
        equivalence: equality,
    };
    let bridged = bridge.compile_read_exact(&source_query, &registry).unwrap();
    assert_eq!(
        bridged,
        RelExpr::FilterEqConst {
            input: Box::new(RelExpr::Scan(target_relation)),
            column: 0,
            value: kernel_model::Value::I64(7),
            equivalence: equality,
        }
    );

    let source_type = RelExpr::Scan(source_relation)
        .typecheck(&source, &registry)
        .unwrap();
    let transported = bridge
        .transport_relation_delta_exact(
            source_relation,
            &RelationDelta {
                inserted: vec![vec![kernel_model::Value::I64(8)]],
                removed: vec![vec![kernel_model::Value::I64(7)]],
                result_type: source_type,
            },
            &registry,
        )
        .unwrap();
    assert_eq!(transported.len(), 1);
    assert_eq!(transported[0].0, target_relation);
    assert_eq!(
        transported[0].1.inserted,
        vec![vec![kernel_model::Value::I64(8)]]
    );
    assert_eq!(
        transported[0].1.removed,
        vec![vec![kernel_model::Value::I64(7)]]
    );
    assert_eq!(
        bridge
            .transport_relation_write_footprint_exact(
                source_relation,
                &BTreeSet::from([source_column]),
            )
            .unwrap(),
        vec![MigrationRelationWriteFootprint {
            target_relation,
            target_columns: BTreeSet::from([target_column]),
        }]
    );
}

#[test]
fn schema_bridge_transports_owned_relationship_only_with_exact_orphan_policy() {
    let source_relation = SemanticId::new(32_500);
    let target_relation = SemanticId::new(32_501);
    let source_column = SemanticId::new(32_510);
    let target_column = SemanticId::new(32_511);
    let equality = SemanticId::new(32_520);
    let mut registry = SemanticRegistry::default();
    let digest = registry.install_equivalence(EquivalenceModule::I64Exact);

    let context = |revision, relation, column, policy| {
        let mut schema = Schema::new(SchemaRevisionId::new(revision));
        schema
            .define_relation_with_column_ids(
                kernel_schema::RelationDef {
                    id: relation,
                    columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                    semantics: kernel_schema::RelationSemantics::Set {
                        column_equivalences: vec![equality],
                    },
                },
                vec![column],
            )
            .unwrap();
        schema
            .define_owned_relationship(kernel_schema::OwnedRelationshipDef {
                relation,
                target_relation: relation,
                target_column: column,
                orphan_policy: policy,
            })
            .unwrap();
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(32_600));
        environment.pin_module(equality, digest);
        SemanticContext {
            schema,
            environment,
        }
    };
    let source = context(
        32_700,
        source_relation,
        source_column,
        kernel_schema::OrphanPolicyDef::Keep,
    );
    let target = context(
        32_701,
        target_relation,
        target_column,
        kernel_schema::OrphanPolicyDef::Keep,
    );
    let program = SchemaMigrationProgram::new(
        target,
        vec![],
        vec![MigrationRelationRewrite::Rows(MigrationRowRewrite {
            source_relation,
            target_relation,
            columns: vec![MigrationColumnRewrite {
                source_columns: vec![source_column],
                target_column,
                transform: ExactQuery::new(kernel_query::Expr::ProductField {
                    input: Box::new(kernel_query::Expr::Input),
                    field: source_column,
                }),
            }],
        })],
    );
    let bridge = SchemaBridge::verify(&program, &source, &registry).unwrap();
    assert_eq!(
        bridge
            .transport_owned_relationship_exact(source_relation)
            .unwrap()
            .relation,
        target_relation
    );

    let changed = context(
        32_702,
        target_relation,
        target_column,
        kernel_schema::OrphanPolicyDef::DeleteIfUnowned,
    );
    let changed_program =
        SchemaMigrationProgram::new(changed, vec![], program.relation_rewrites().to_vec());
    let changed_bridge = SchemaBridge::verify(&changed_program, &source, &registry).unwrap();
    assert_eq!(
        changed_bridge.transport_owned_relationship_exact(source_relation),
        Err(TransportError::UnrepresentableOwnedRelationship(
            source_relation
        ))
    );
}

#[test]
#[allow(
    clippy::similar_names,
    clippy::too_many_lines,
    reason = "Keep the complete value-changing read/declassification proof fixture together."
)]
fn schema_bridge_rejects_value_changing_read_even_when_exact_delta_transport_exists() {
    let relation = SemanticId::new(33_000);
    let source_column = SemanticId::new(33_010);
    let target_column = SemanticId::new(33_011);
    let eq_i64 = SemanticId::new(33_020);
    let eq_f64 = SemanticId::new(33_021);
    let capability = SemanticId::new(33_030);
    let role = SemanticId::new(33_031);
    let mut registry = SemanticRegistry::default();
    let i64_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
    let f64_digest = registry.install_equivalence(EquivalenceModule::F64Bitwise);

    let mut source_schema = Schema::new(SchemaRevisionId::new(33_100));
    source_schema
        .define_relation_with_column_ids(
            kernel_schema::RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: kernel_schema::RelationSemantics::Set {
                    column_equivalences: vec![eq_i64],
                },
            },
            vec![source_column],
        )
        .unwrap();
    source_schema
        .set_schema_access(kernel_schema::SchemaAccess {
            capabilities: BTreeMap::from([(
                capability,
                kernel_schema::AccessCapabilityDef {
                    id: capability,
                    permissions: BTreeSet::from([
                        kernel_schema::PermissionCoordinate::ReadRelation { relation },
                    ]),
                },
            )]),
            roles: BTreeMap::from([(
                role,
                kernel_schema::AccessRoleDef {
                    id: role,
                    capabilities: BTreeSet::from([capability]),
                    includes: BTreeSet::new(),
                },
            )]),
        })
        .unwrap();
    let mut source_environment = SemanticEnvironment::new(SemanticEnvId::new(33_200));
    source_environment.pin_module(eq_i64, i64_digest);
    source_environment.pin_module(eq_f64, f64_digest);
    let source = SemanticContext {
        schema: source_schema,
        environment: source_environment,
    };

    let mut target_schema = Schema::new(SchemaRevisionId::new(33_101));
    target_schema
        .define_relation_with_column_ids(
            kernel_schema::RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::F64)],
                semantics: kernel_schema::RelationSemantics::Set {
                    column_equivalences: vec![eq_f64],
                },
            },
            vec![target_column],
        )
        .unwrap();
    target_schema
        .set_schema_access(source.schema.schema_access().clone())
        .unwrap();
    let mut target_environment = SemanticEnvironment::new(SemanticEnvId::new(33_200));
    target_environment.pin_module(eq_i64, i64_digest);
    target_environment.pin_module(eq_f64, f64_digest);
    let target = SemanticContext {
        schema: target_schema,
        environment: target_environment,
    };

    let program = SchemaMigrationProgram::new(
        target,
        vec![],
        vec![MigrationRelationRewrite::Rows(MigrationRowRewrite {
            source_relation: relation,
            target_relation: relation,
            columns: vec![MigrationColumnRewrite {
                source_columns: vec![source_column],
                target_column,
                transform: ExactQuery::new(kernel_query::Expr::I64ToF64(Box::new(
                    kernel_query::Expr::ProductField {
                        input: Box::new(kernel_query::Expr::Input),
                        field: source_column,
                    },
                ))),
            }],
        })],
    );
    let transport = program.verify(&source, &registry).unwrap();
    let certification = transport.certify_access_noninterference();
    assert_eq!(certification.declassification_edges().len(), 1);
    assert_eq!(certification.declassification_edges()[0].role(), role);
    assert_eq!(
        certification.declassification_edges()[0].target(),
        kernel_schema::PermissionCoordinate::ReadRelation { relation }
    );
    let bridge = SchemaBridge::verify(&program, &source, &registry).unwrap();
    assert_eq!(
        bridge.compile_read_exact(&RelExpr::Scan(relation), &registry),
        Err(TransportError::UnrepresentableReadRelation(relation))
    );
}

#[test]
fn schema_migration_requires_exact_schema_owned_access_preservation() {
    let relation = SemanticId::new(54_600);
    let equality = SemanticId::new(54_601);
    let capability = SemanticId::new(54_602);
    let role = SemanticId::new(54_603);
    let mut registry = SemanticRegistry::default();
    let equality_digest = registry.install_equivalence(EquivalenceModule::I64Exact);

    let build_context = |revision: u64, write: bool, include_capability: bool| {
        let mut schema = Schema::new(SchemaRevisionId::new(revision));
        schema
            .define_relation(kernel_schema::RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: kernel_schema::RelationSemantics::Set {
                    column_equivalences: vec![equality],
                },
            })
            .unwrap();
        let mut permissions =
            BTreeSet::from([kernel_schema::PermissionCoordinate::ReadRelation { relation }]);
        if write {
            permissions.insert(kernel_schema::PermissionCoordinate::WriteRelation { relation });
        }
        let role_capabilities = if include_capability {
            BTreeSet::from([capability])
        } else {
            BTreeSet::new()
        };
        schema
            .set_schema_access(kernel_schema::SchemaAccess {
                capabilities: BTreeMap::from([(
                    capability,
                    kernel_schema::AccessCapabilityDef {
                        id: capability,
                        permissions,
                    },
                )]),
                roles: BTreeMap::from([(
                    role,
                    kernel_schema::AccessRoleDef {
                        id: role,
                        capabilities: role_capabilities,
                        includes: BTreeSet::new(),
                    },
                )]),
            })
            .unwrap();
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(54_600));
        environment.pin_module(equality, equality_digest);
        SemanticContext {
            schema,
            environment,
        }
    };

    let source = build_context(54_600, false, true);
    let exact_target = build_context(54_601, false, true);
    let exact = SchemaMigrationProgram::new(exact_target, vec![], vec![]);
    let exact_transport = exact.verify(&source, &registry).unwrap();
    assert!(
        exact_transport
            .certify_access_noninterference()
            .is_noninterfering()
    );

    let widened_target = build_context(54_602, true, true);
    let widened = SchemaMigrationProgram::new(widened_target, vec![], vec![]);
    let widened_transport = widened.verify(&source, &registry).unwrap();
    assert_eq!(widened_transport.access_policy_changes().len(), 1);
    assert_eq!(
        widened_transport.access_policy_changes()[0].kind(),
        AccessPolicyChangeKind::CapabilityWidened
    );
    assert_eq!(
        widened_transport.access_policy_changes()[0].affected_roles(),
        &BTreeSet::from([role])
    );
    assert!(
        widened_transport
            .certify_access_noninterference()
            .is_noninterfering(),
        "adding write authority is an access-policy change, not data declassification"
    );

    let changed_role_target = build_context(54_603, false, false);
    let changed_role = SchemaMigrationProgram::new(changed_role_target, vec![], vec![]);
    let role_transport = changed_role.verify(&source, &registry).unwrap();
    assert_eq!(
        role_transport.access_policy_changes()[0].kind(),
        AccessPolicyChangeKind::RoleNarrowed
    );
}

#[test]
fn schema_migration_widens_sum_by_stable_variant_identity_without_rewriting_value() {
    let entity_type = SemanticId::new(9_800);
    let field = SemanticId::new(9_801);
    let idle = SemanticId::new(9_802);
    let running = SemanticId::new(9_803);
    let entity = kernel_types::EntityId::new(77);
    let registry = SemanticRegistry::default();

    let source_variants = BTreeMap::from([(idle, TypeExpr::Scalar(ScalarType::Unit))]);
    let target_variants = BTreeMap::from([
        (idle, TypeExpr::Scalar(ScalarType::Unit)),
        (running, TypeExpr::Scalar(ScalarType::Unit)),
    ]);

    let mut source_schema = Schema::new(SchemaRevisionId::new(9_800));
    source_schema
        .define_field(FieldDef {
            id: field,
            owner: entity_type,
            value: TypeExpr::Sum(source_variants),
        })
        .unwrap();
    let source = SemanticContext {
        schema: source_schema,
        environment: SemanticEnvironment::new(SemanticEnvId::new(9_800)),
    };

    let mut target_schema = Schema::new(SchemaRevisionId::new(9_801));
    target_schema
        .define_field(FieldDef {
            id: field,
            owner: entity_type,
            value: TypeExpr::Sum(target_variants.clone()),
        })
        .unwrap();
    let target = SemanticContext {
        schema: target_schema,
        environment: SemanticEnvironment::new(SemanticEnvId::new(9_800)),
    };

    let transform = ExactQuery::new(kernel_query::Expr::WidenSum {
        input: Box::new(kernel_query::Expr::ProductField {
            input: Box::new(kernel_query::Expr::Input),
            field,
        }),
        target_variants,
    });
    let migration = SchemaMigrationTransport::verify(
        &source,
        &target,
        &registry,
        vec![MigrationFieldRewrite {
            source_fields: vec![field],
            target_field: field,
            transform,
        }],
        vec![],
    )
    .unwrap();

    let value = kernel_model::Value::Variant {
        tag: idle,
        value: kernel_model::PayloadBox::new(kernel_model::Value::Unit),
    };
    let mut state = DatabaseState::default();
    state.lifecycle.entities.insert(entity);
    state.lifecycle.roots.insert(entity);
    state
        .model
        .carriers
        .insert(entity_type, [entity].into_iter().collect());
    state.model.fields.insert((field, entity), value.clone());
    let source_revision = kernel_revision::Revision::build(
        kernel_types::RevisionId::new(9_800),
        &source,
        &registry,
        state,
    )
    .unwrap();
    let target_revision = migration
        .transport_revision(
            &source_revision,
            kernel_types::RevisionId::new(9_801),
            &registry,
        )
        .unwrap();

    assert_eq!(
        target_revision.state().model.fields[&(field, entity)],
        value
    );
}

#[test]
fn cont866_local_inverse_pair_transports_rename_and_conversion_but_refuses_loss() {
    let owner_type = SemanticId::new(866_001);
    let original_field = SemanticId::new(866_002);
    let renamed_field = SemanticId::new(866_003);
    let stable_field = SemanticId::new(866_004);
    let entity = kernel_types::EntityId::new(866_005);
    let registry = SemanticRegistry::default();
    let mut source_schema = Schema::new(SchemaRevisionId::new(866_010));
    for id in [original_field, stable_field] {
        source_schema
            .define_field(FieldDef {
                id,
                owner: owner_type,
                value: TypeExpr::Scalar(ScalarType::I64),
            })
            .unwrap();
    }
    let source = SemanticContext {
        schema: source_schema,
        environment: SemanticEnvironment::new(SemanticEnvId::new(866_012)),
    };
    let mut target_schema = Schema::new(SchemaRevisionId::new(866_011));
    target_schema
        .define_field(FieldDef {
            id: renamed_field,
            owner: owner_type,
            value: TypeExpr::Scalar(ScalarType::F64),
        })
        .unwrap();
    target_schema
        .define_field(FieldDef {
            id: stable_field,
            owner: owner_type,
            value: TypeExpr::Scalar(ScalarType::I64),
        })
        .unwrap();
    let target = SemanticContext {
        schema: target_schema,
        environment: source.environment.clone(),
    };
    let input = kernel_query::Expr::ProductField {
        input: Box::new(kernel_query::Expr::Input),
        field: original_field,
    };
    let rewrite = MigrationFieldRewrite {
        source_fields: vec![original_field],
        target_field: renamed_field,
        transform: ExactQuery::new(kernel_query::Expr::I64ToF64(Box::new(input))),
    };
    let transport = SchemaMigrationTransport::verify(
        &source,
        &target,
        &registry,
        vec![rewrite.clone()],
        vec![],
    )
    .unwrap();
    let mut before = DatabaseState::default();
    before.lifecycle.entities.insert(entity);
    before.lifecycle.roots.insert(entity);
    before
        .model
        .carriers
        .insert(owner_type, [entity].into_iter().collect());
    before
        .model
        .fields
        .insert((original_field, entity), kernel_model::Value::I64(10));
    before
        .model
        .fields
        .insert((stable_field, entity), kernel_model::Value::I64(50));
    let mut after = before.clone();
    after
        .model
        .fields
        .insert((original_field, entity), kernel_model::Value::I64(11));
    let touched = BTreeSet::from([(original_field, entity)]);
    let (transported_post, transported_pre) = transport
        .transport_local_inverse_pair866(
            &after.clone_non_relation_state(),
            &before.clone_non_relation_state(),
            &touched,
        )
        .unwrap();
    let sparse = transport
        .transport_sparse_inverse_fields867(&[(
            original_field,
            entity,
            Some(kernel_model::Value::I64(10)),
            Some(kernel_model::Value::I64(11)),
        )])
        .unwrap();
    assert_eq!(
        sparse,
        vec![(
            renamed_field,
            entity,
            Some(kernel_model::Value::F64Bits((10.0_f64).to_bits())),
            Some(kernel_model::Value::F64Bits((11.0_f64).to_bits())),
        )]
    );
    assert!(
        transport
            .transport_sparse_inverse_fields867(&[(
                original_field,
                entity,
                Some(kernel_model::Value::I64(9_007_199_254_740_992)),
                Some(kernel_model::Value::I64(9_007_199_254_740_993)),
            )])
            .is_err()
    );
    assert_eq!(
        transported_post.view().fields.get(&(renamed_field, entity)),
        Some(&kernel_model::Value::F64Bits((11.0_f64).to_bits()))
    );
    assert_eq!(
        transported_pre.view().fields.get(&(renamed_field, entity)),
        Some(&kernel_model::Value::F64Bits((10.0_f64).to_bits()))
    );
    assert_eq!(
        transported_pre.view().fields.get(&(stable_field, entity)),
        Some(&kernel_model::Value::I64(50))
    );
    assert!(
        transported_pre
            .view()
            .fields
            .get(&(original_field, entity))
            .is_none()
    );
    assert!(
        transport
            .transport_local_inverse_pair866(
                &after.clone_non_relation_state(),
                &before.clone_non_relation_state(),
                &BTreeSet::from([(stable_field, entity)]),
            )
            .is_err(),
        "caller cannot omit the actual changed source coordinate"
    );

    let mut colliding_before = before.clone();
    colliding_before.model.fields.insert(
        (original_field, entity),
        kernel_model::Value::I64(9_007_199_254_740_992),
    );
    let mut colliding_after = colliding_before.clone();
    colliding_after.model.fields.insert(
        (original_field, entity),
        kernel_model::Value::I64(9_007_199_254_740_993),
    );
    assert!(
        transport
            .transport_local_inverse_pair866(
                &colliding_after.clone_non_relation_state(),
                &colliding_before.clone_non_relation_state(),
                &touched,
            )
            .is_err(),
        "i64-to-f64 must reject a witnessed rounding collision"
    );

    let mut dropped_schema = Schema::new(SchemaRevisionId::new(866_013));
    dropped_schema
        .define_field(FieldDef {
            id: stable_field,
            owner: owner_type,
            value: TypeExpr::Scalar(ScalarType::I64),
        })
        .unwrap();
    let dropped = SemanticContext {
        schema: dropped_schema,
        environment: source.environment.clone(),
    };
    let drop_transport =
        SchemaMigrationTransport::verify(&source, &dropped, &registry, vec![], vec![]).unwrap();
    assert!(
        drop_transport
            .transport_local_inverse_pair866(
                &after.clone_non_relation_state(),
                &before.clone_non_relation_state(),
                &touched,
            )
            .is_err(),
        "dropped input cannot be represented by native inverse"
    );

    let extra_target = SemanticId::new(866_006);
    let mut split_schema = target.schema.clone();
    split_schema
        .define_field(FieldDef {
            id: extra_target,
            owner: owner_type,
            value: TypeExpr::Scalar(ScalarType::F64),
        })
        .unwrap();
    let split = SemanticContext {
        schema: split_schema,
        environment: source.environment.clone(),
    };
    let mut duplicate = rewrite;
    duplicate.target_field = extra_target;
    let split_transport = SchemaMigrationTransport::verify(
        &source,
        &split,
        &registry,
        vec![
            MigrationFieldRewrite {
                target_field: renamed_field,
                ..duplicate.clone()
            },
            duplicate,
        ],
        vec![],
    )
    .unwrap();
    assert!(
        split_transport
            .transport_local_inverse_pair866(
                &after.clone_non_relation_state(),
                &before.clone_non_relation_state(),
                &touched,
            )
            .is_err(),
        "fanout requires a separate reversible-product law"
    );
    assert!(
        split_transport
            .transport_sparse_inverse_fields867(&[(
                original_field,
                entity,
                Some(kernel_model::Value::I64(10)),
                Some(kernel_model::Value::I64(11)),
            )])
            .is_err(),
        "indexed lookup must retain the fanout rejection"
    );
    assert!(
        transport
            .transport_sparse_inverse_fields867(&[(
                SemanticId::new(866_999),
                entity,
                Some(kernel_model::Value::I64(10)),
                Some(kernel_model::Value::I64(11)),
            )])
            .is_err(),
        "unknown source dependencies must fail closed"
    );
    let two_fields = transport
        .transport_sparse_inverse_fields867(&[
            (
                stable_field,
                entity,
                Some(kernel_model::Value::I64(50)),
                Some(kernel_model::Value::I64(51)),
            ),
            (
                original_field,
                entity,
                Some(kernel_model::Value::I64(10)),
                Some(kernel_model::Value::I64(11)),
            ),
        ])
        .unwrap();
    assert_eq!(two_fields.len(), 2);
    assert_eq!(two_fields[0].0, stable_field.min(renamed_field));
}

#[test]
fn cont1102_total_bag_historical_transport_preserves_sparse_occurrences() {
    use kernel_model::{Carrier, Value};
    use kernel_types::{RevisionId, StableRowHandle};
    use std::sync::Arc;
    let mut registry = SemanticRegistry::default();
    let eq = SemanticId::new(1_102_001);
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1_102_001));
    environment.pin_module(
        eq,
        registry.install_equivalence(EquivalenceModule::I64Exact),
    );
    let source_relation = SemanticId::new(1_102_002);
    let target_relation = SemanticId::new(1_102_003);
    let context = |relation, rev| {
        let mut schema = Schema::new(SchemaRevisionId::new(rev));
        schema
            .define_relation(kernel_schema::RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: kernel_schema::RelationSemantics::Bag {
                    column_equivalences: vec![eq],
                },
            })
            .unwrap();
        SemanticContext {
            schema,
            environment: environment.clone(),
        }
    };
    let source = context(source_relation, 1_102_001);
    let target = context(target_relation, 1_102_002);
    let handles = [
        StableRowHandle {
            slot: 2,
            generation: 1,
        },
        StableRowHandle {
            slot: 17,
            generation: 3,
        },
    ];
    let mut state = DatabaseState::default();
    assert!(
        state.model.relations.insert_carriers(
            source_relation,
            handles
                .iter()
                .map(|&h| Arc::new(Carrier::new_relation_occurrence(
                    source_relation,
                    Arc::new(vec![Value::I64(7)]),
                    RevisionId::new(1),
                    h,
                    Arc::from([])
                )))
                .collect()
        )
    );
    let revision =
        kernel_revision::Revision::build(RevisionId::new(2), &source, &registry, state).unwrap();
    let program = SchemaMigrationProgram::new(
        target.clone(),
        vec![],
        vec![MigrationRelationRewrite::Query(RelationRewrite {
            target_relation,
            transform: RelExpr::Project {
                input: Box::new(RelExpr::Scan(source_relation)),
                columns: vec![0],
            },
        })],
    );
    let transport = program.verify(&source, &registry).unwrap();
    let successor = transport
        .transport_revision(&revision, RevisionId::new(3), &registry)
        .unwrap();
    let rows = successor
        .state()
        .model
        .relations
        .get(&target_relation)
        .unwrap();
    assert_eq!(rows.len(), handles.len());
    for (rank, &handle) in handles.iter().enumerate() {
        let carrier = rows.carrier_at(rank).unwrap();
        assert_eq!(carrier.occurrence(), handle);
        assert_eq!(carrier.source_revision(), RevisionId::new(3));
    }
}
