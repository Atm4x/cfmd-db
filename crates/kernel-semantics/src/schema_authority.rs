use std::{ops::Deref, sync::Arc};

use kernel_schema::{ContextError, SemanticContext};
use kernel_types::SemanticRevision;

use crate::{RegistryValidationEpoch, SemanticError, SemanticRegistry};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SchemaAuthorityError {
    InvalidContext(ContextError),
    InvalidRegistry(SemanticError),
}

#[derive(Debug)]
pub struct SchemaAuthority {
    context: Arc<SemanticContext>,
    registry_epoch: RegistryValidationEpoch,
}

#[derive(Debug, Clone)]
pub struct SchemaBinding(Arc<SchemaAuthority>);

#[derive(Debug, Clone, Copy)]
pub struct SchemaProjection<'a> {
    context: &'a SemanticContext,
    registry: &'a SemanticRegistry,
}

impl SchemaAuthority {
    pub fn certify(
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<SchemaBinding, SchemaAuthorityError> {
        context
            .validate()
            .map_err(SchemaAuthorityError::InvalidContext)?;
        registry
            .validate_context(context)
            .map_err(SchemaAuthorityError::InvalidRegistry)?;
        Ok(SchemaBinding(Arc::new(Self {
            context: Arc::new(context.clone()),
            registry_epoch: registry.validation_epoch(),
        })))
    }
}

impl SchemaBinding {
    pub fn certify_source_or_new(
        source: Option<&Self>,
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<Self, SchemaAuthorityError> {
        if let Some(source) = source
            && (std::ptr::eq(source.as_ref(), context) || source.as_ref() == context)
        {
            source
                .project(registry)
                .map_err(SchemaAuthorityError::InvalidRegistry)?;
            if registry.shares_validation_epoch(&source.0.registry_epoch) {
                return Ok(source.clone());
            }
            return Ok(Self(Arc::new(SchemaAuthority {
                context: Arc::clone(&source.0.context),
                registry_epoch: registry.validation_epoch(),
            })));
        }
        SchemaAuthority::certify(context, registry)
    }

    #[must_use]
    pub fn context(&self) -> &SemanticContext {
        self.0.context.as_ref()
    }

    #[must_use]
    pub fn semantic_revision(&self) -> SemanticRevision {
        self.context().revision()
    }

    #[must_use]
    pub fn pinned_context(&self) -> Arc<SemanticContext> {
        Arc::clone(&self.0.context)
    }

    #[must_use]
    pub fn same_authority(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }

    pub fn project<'a>(
        &'a self,
        registry: &'a SemanticRegistry,
    ) -> Result<SchemaProjection<'a>, SemanticError> {
        if !registry.shares_validation_epoch(&self.0.registry_epoch) {
            registry.validate_context(self.context())?;
        }
        Ok(SchemaProjection {
            context: self.context(),
            registry,
        })
    }
}

impl SchemaProjection<'_> {
    #[must_use]
    pub const fn context(&self) -> &SemanticContext {
        self.context
    }

    #[must_use]
    pub const fn registry(&self) -> &SemanticRegistry {
        self.registry
    }
}

impl AsRef<SemanticContext> for SchemaBinding {
    fn as_ref(&self) -> &SemanticContext {
        self.context()
    }
}

impl Deref for SchemaBinding {
    type Target = SemanticContext;

    fn deref(&self) -> &SemanticContext {
        self.context()
    }
}

impl PartialEq for SchemaBinding {
    fn eq(&self, other: &Self) -> bool {
        self.same_authority(other) || self.context() == other.context()
    }
}

impl Eq for SchemaBinding {}

#[cfg(test)]
mod tests {
    use super::*;
    use kernel_schema::{Schema, SemanticEnvironment};
    use kernel_types::{SchemaRevisionId, SemanticEnvId};

    fn context() -> SemanticContext {
        SemanticContext {
            schema: Schema::new(SchemaRevisionId::new(1)),
            environment: SemanticEnvironment::new(SemanticEnvId::new(1)),
        }
    }

    #[test]
    fn validated_binding_reuses_immutable_authority_and_projects_without_rebuilding() {
        let registry = SemanticRegistry::default();
        let context = context();
        let source = SchemaAuthority::certify(&context, &registry).unwrap();
        let successor =
            SchemaBinding::certify_source_or_new(Some(&source), &context, &registry).unwrap();
        assert!(source.same_authority(&successor));
        assert_eq!(successor.project(&registry).unwrap().context(), &context);
        assert!(Arc::ptr_eq(
            &source.pinned_context(),
            &successor.pinned_context()
        ));
    }

    #[test]
    fn changed_registry_requires_new_binding_but_keeps_old_snapshot_pinned() {
        let mut registry = SemanticRegistry::default();
        let context = context();
        let source = SchemaAuthority::certify(&context, &registry).unwrap();
        registry.install_equivalence(crate::EquivalenceModule::I64Exact);
        let target =
            SchemaBinding::certify_source_or_new(Some(&source), &context, &registry).unwrap();
        assert!(!source.same_authority(&target));
        assert!(Arc::ptr_eq(
            &source.pinned_context(),
            &target.pinned_context()
        ));
        assert_eq!(source.project(&registry).unwrap().context(), &context);
    }

    #[test]
    fn different_contexts_with_same_revision_id_get_distinct_epochs() {
        let registry = SemanticRegistry::default();
        let context = context();
        let source = SchemaAuthority::certify(&context, &registry).unwrap();
        let mut changed = context.clone();
        changed
            .schema
            .define_type(
                kernel_types::SemanticId::new(145),
                kernel_schema::TypeExpr::Scalar(kernel_schema::ScalarType::I64),
            )
            .unwrap();
        assert_eq!(context.revision(), changed.revision());
        let target =
            SchemaBinding::certify_source_or_new(Some(&source), &changed, &registry).unwrap();
        assert!(!source.same_authority(&target));
        assert_eq!(source.context(), &context);
        assert_eq!(target.context(), &changed);
    }
}
