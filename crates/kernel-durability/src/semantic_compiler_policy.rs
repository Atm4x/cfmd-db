/// Durable, semantic-only compiler selection. These values are recipes, never
/// serialized executable plans or physical-layout constraints.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum DurableSemanticCompilerPolicy {
    #[default]
    Legacy,
    ExactI64V1,
}
