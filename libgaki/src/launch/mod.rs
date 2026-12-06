/// Which provider each translated DLL is taken from.
pub mod dll_provider_resolver;
pub mod fixups;
pub mod game_env;
/// The launch pipeline: its context, stages, errors and reports.
pub mod pipeline;
/// The pipeline's stages.
pub mod stages;
/// The checks run before the stages.
pub mod validators;

#[cfg(test)]
mod tests;
