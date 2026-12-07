/// The [`Runner`] trait and what it works with.
pub mod r#trait;
/// The runner for Proton and Wine builds.
pub mod wine_tkg;

pub use r#trait::*;
pub use wine_tkg::*;

#[cfg(test)]
mod tests;
