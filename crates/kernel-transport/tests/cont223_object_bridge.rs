use kernel_schema::{
    AccessCapabilityDef, AccessRoleDef, OrphanPolicyDef, PermissionCoordinate, ScalarType, Schema,
    SchemaAccess, SemanticContext, SemanticEnvironment, TypeExpr,
};
use kernel_semantics::{EquivalenceModule, SemanticRegistry};
use kernel_transport::{SchemaBridge, SchemaMigrationProgram, TransportError};
use kernel_types::{SchemaRevisionId, SemanticEnvId, SemanticId};
use std::collections::{BTreeMap, BTreeSet};

fn object_context(
    registry: &mut SemanticRegistry,
    revision: u64,
    retain_owner: bool,
    policy: OrphanPolicyDef,
) -> SemanticContext {
    let owner_kind = SemanticId::new(62_000);
    let child_kind = SemanticId::new(62_001);
    let owner_relation = SemanticId::new(62_010);
    let child_relation = SemanticId::new(62_011);
    let edge_relation = SemanticId::new(62_012);
    let owner_eq = SemanticId::new(62_020);
    let child_eq = SemanticId::new(62_021);
    let owner_live_eq = SemanticId::new(62_022);
    let child_live_eq = SemanticId::new(62_023);
    let modules = [
        (
            owner_eq,
            EquivalenceModule::HistoricalEntityIdExact(owner_kind),
        ),
        (
            child_eq,
            EquivalenceModule::HistoricalEntityIdExact(child_kind),
        ),
        (
            owner_live_eq,
            EquivalenceModule::LiveEntityIdExact(owner_kind),
        ),
        (
            child_live_eq,
            EquivalenceModule::LiveEntityIdExact(child_kind),
        ),
    ];
    let pins = modules.map(|(id, module)| (id, registry.install_equivalence(module)));
    let mut schema = Schema::new(SchemaRevisionId::new(revision));
    for (relation, kind, eq, column) in [
        (
            owner_relation,
            owner_kind,
            owner_eq,
            SemanticId::new(62_030),
        ),
        (
            child_relation,
            child_kind,
            child_eq,
            SemanticId::new(62_031),
        ),
    ] {
        schema
            .define_relation_with_column_ids(
                kernel_schema::RelationDef {
                    id: relation,
                    columns: vec![TypeExpr::Scalar(ScalarType::HistoricalEntityId(kind))],
                    semantics: kernel_schema::RelationSemantics::Set {
                        column_equivalences: vec![eq],
                    },
                },
                vec![column],
            )
            .unwrap();
        if relation != owner_relation || retain_owner {
            schema
                .define_object(kernel_schema::ObjectDef {
                    relation,
                    entity_type: kind,
                    identity_column: column,
                })
                .unwrap();
        }
    }
    schema
        .define_relation_with_column_ids(
            kernel_schema::RelationDef {
                id: edge_relation,
                columns: vec![
                    TypeExpr::Scalar(ScalarType::HistoricalEntityId(owner_kind)),
                    TypeExpr::Scalar(ScalarType::HistoricalEntityId(child_kind)),
                    TypeExpr::Scalar(ScalarType::LiveEntityRef(owner_kind)),
                    TypeExpr::Scalar(ScalarType::LiveEntityRef(child_kind)),
                ],
                semantics: kernel_schema::RelationSemantics::Set {
                    column_equivalences: vec![owner_eq, child_eq, owner_live_eq, child_live_eq],
                },
            },
            (62_040..62_044).map(SemanticId::new).collect(),
        )
        .unwrap();
    schema
        .define_owned_relationship(kernel_schema::OwnedRelationshipDef {
            relation: edge_relation,
            target_relation: child_relation,
            target_column: SemanticId::new(62_041),
            orphan_policy: policy,
        })
        .unwrap();
    let cap = SemanticId::new(62_060);
    let role = SemanticId::new(62_061);
    schema
        .set_schema_access(SchemaAccess {
            capabilities: BTreeMap::from([(
                cap,
                AccessCapabilityDef {
                    id: cap,
                    permissions: lifecycle_permissions().into_iter().collect(),
                },
            )]),
            roles: BTreeMap::from([(
                role,
                AccessRoleDef {
                    id: role,
                    capabilities: BTreeSet::from([cap]),
                    includes: BTreeSet::new(),
                },
            )]),
        })
        .unwrap();
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(62_050));
    for (id, digest) in pins {
        environment.pin_module(id, digest);
    }
    SemanticContext {
        schema,
        environment,
    }
}

#[test]
fn object_ownership_bridge_requires_exact_source_owner_identity() {
    let owner_relation = SemanticId::new(62_010);
    let edge_relation = SemanticId::new(62_012);
    let mut registry = SemanticRegistry::default();
    let source = object_context(
        &mut registry,
        62_100,
        true,
        OrphanPolicyDef::DeleteIfUnowned,
    );
    let preserved = object_context(
        &mut registry,
        62_101,
        true,
        OrphanPolicyDef::DeleteIfUnowned,
    );
    let lost_owner = object_context(
        &mut registry,
        62_102,
        false,
        OrphanPolicyDef::DeleteIfUnowned,
    );
    let exact = SchemaBridge::verify(
        &SchemaMigrationProgram::new(preserved, vec![], vec![]),
        &source,
        &registry,
    )
    .unwrap();
    assert!(exact.transport_object_exact(owner_relation).is_ok());
    assert!(
        exact
            .transport_owned_relationship_exact(edge_relation)
            .is_ok()
    );
    let broken = SchemaBridge::verify(
        &SchemaMigrationProgram::new(lost_owner, vec![], vec![]),
        &source,
        &registry,
    )
    .unwrap();
    assert_eq!(
        broken.transport_owned_relationship_exact(edge_relation),
        Err(TransportError::UnrepresentableObject(owner_relation)),
    );
}

fn lifecycle_permissions() -> [PermissionCoordinate; 5] {
    use PermissionCoordinate as P;
    let owner = SemanticId::new(62_010);
    let edge = SemanticId::new(62_012);
    [
        P::CreateObject { relation: owner },
        P::DeleteObject { relation: owner },
        P::AttachRelationship { relation: edge },
        P::DetachRelationship { relation: edge },
        P::MoveRelationship { relation: edge },
    ]
}

#[test]
fn lifecycle_capabilities_require_exact_contract_at_every_bridge_hop() {
    let owner = SemanticId::new(62_010);
    let edge = SemanticId::new(62_012);
    let mut registry = SemanticRegistry::default();
    let source = object_context(
        &mut registry,
        62_110,
        true,
        OrphanPolicyDef::DeleteIfUnowned,
    );
    let middle = object_context(
        &mut registry,
        62_111,
        true,
        OrphanPolicyDef::DeleteIfUnowned,
    );
    let target = object_context(
        &mut registry,
        62_112,
        true,
        OrphanPolicyDef::DeleteIfUnowned,
    );
    let first = SchemaBridge::verify(
        &SchemaMigrationProgram::new(middle.clone(), vec![], vec![]),
        &source,
        &registry,
    )
    .unwrap();
    let second = SchemaBridge::verify(
        &SchemaMigrationProgram::new(target.clone(), vec![], vec![]),
        &middle,
        &registry,
    )
    .unwrap();
    assert!(
        first
            .shared_verified_transport()
            .access_policy_changes()
            .is_empty()
    );
    assert!(
        second
            .shared_verified_transport()
            .access_policy_changes()
            .is_empty()
    );
    for permission in lifecycle_permissions() {
        let middle_permission = first.transport_access_permission_exact(permission).unwrap();
        assert_eq!(
            second.transport_access_permission_exact(middle_permission),
            Ok(permission)
        );
    }

    let missing_middle = object_context(
        &mut registry,
        62_113,
        false,
        OrphanPolicyDef::DeleteIfUnowned,
    );
    let broken_first = SchemaBridge::verify(
        &SchemaMigrationProgram::new(missing_middle.clone(), vec![], vec![]),
        &source,
        &registry,
    )
    .unwrap();
    let restored = SchemaBridge::verify(
        &SchemaMigrationProgram::new(target.clone(), vec![], vec![]),
        &missing_middle,
        &registry,
    )
    .unwrap();
    assert_eq!(
        broken_first.transport_access_permission_exact(lifecycle_permissions()[0]),
        Err(TransportError::UnrepresentableObject(owner))
    );
    assert_eq!(
        broken_first.transport_access_permission_exact(lifecycle_permissions()[2]),
        Err(TransportError::UnrepresentableObject(owner))
    );
    assert!(
        broken_first
            .shared_verified_transport()
            .access_policy_changes()
            .iter()
            .any(|change| matches!(
                change.kind(),
                kernel_transport::AccessPolicyChangeKind::CapabilityAuthorityShapeChanged
            ))
    );
    assert!(restored.transport_object_exact(owner).is_err());
    assert_eq!(
        target.schema.object(owner).is_some(),
        source.schema.object(owner).is_some()
    );

    let changed_middle = object_context(&mut registry, 62_114, true, OrphanPolicyDef::Keep);
    let changed = SchemaBridge::verify(
        &SchemaMigrationProgram::new(changed_middle, vec![], vec![]),
        &source,
        &registry,
    )
    .unwrap();
    assert_eq!(
        changed.transport_access_permission_exact(lifecycle_permissions()[4]),
        Err(TransportError::UnrepresentableOwnedRelationship(edge))
    );
}
