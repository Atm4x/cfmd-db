use core::fmt;

macro_rules! semantic_id {
    ($name:ident, $inner:ty) => {
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
        pub struct $name(pub $inner);

        impl $name {
            #[must_use]
            pub const fn new(raw: $inner) -> Self {
                Self(raw)
            }

            #[must_use]
            pub const fn raw(self) -> $inner {
                self.0
            }
        }

        impl fmt::Debug for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}({})", stringify!($name), self.0)
            }
        }
    };
}

semantic_id!(EntityId, u128);
semantic_id!(SemanticId, u128);
semantic_id!(SchemaRevisionId, u64);
semantic_id!(SemanticEnvId, u64);
semantic_id!(RevisionId, u64);
semantic_id!(RevisionObservableId, u128);
semantic_id!(EqClassId, u128);
semantic_id!(MaterializationId, u128);
semantic_id!(ClientTransactionId, u128);

/// Stable semantic embedding from a typed historical object coordinate to its
/// lifecycle identity. This is the unique cfmd.object.lifecycle-id.v1 domain;
/// both object ingress and rowless B1 certification must use the same map.
/// It is an identity encoding, not a security or collision-resistance proof.
#[must_use]
pub fn canonical_object_lifecycle_id(entity_type: SemanticId, historical_id: EntityId) -> EntityId {
    const OFFSET: u128 = 144_066_263_297_769_815_596_495_629_667_062_367_629;
    const PRIME: u128 = 309_485_009_821_345_068_724_781_371;
    let mut hash = OFFSET;
    for byte in b"cfmd.object.lifecycle-id.v1\0"
        .iter()
        .chain(entity_type.raw().to_le_bytes().iter())
        .chain(historical_id.raw().to_le_bytes().iter())
    {
        hash ^= u128::from(*byte);
        hash = hash.wrapping_mul(PRIME);
    }
    EntityId::new(hash)
}

/// Stable storage identity for one physical row slot.
///
/// The slot may be reused after deletion, while `generation` prevents stale
/// handles from aliasing a later occupant of the same slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StableRowHandle {
    pub slot: usize,
    pub generation: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SemanticRevision {
    pub schema: SchemaRevisionId,
    pub environment: SemanticEnvId,
}

impl SemanticRevision {
    #[must_use]
    pub const fn new(schema: SchemaRevisionId, environment: SemanticEnvId) -> Self {
        Self {
            schema,
            environment,
        }
    }
}
