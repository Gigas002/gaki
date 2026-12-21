/// Checks that the command agrees with the resolved settings.
pub mod invariants;
/// Checks for conflicting DLL overrides.
pub mod overrides;

use crate::launch::pipeline::PipelineContext;

/// A check over the whole launch context before the stages run; it records warnings.
pub trait LaunchValidator: Send + Sync {
    /// The check's name, for the logs.
    fn name(&self) -> &str;
    /// Check `ctx`, adding warnings to it.
    fn validate(&self, ctx: &mut PipelineContext);
}
