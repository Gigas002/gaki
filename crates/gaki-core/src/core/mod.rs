pub mod acf;
/// Where gaki's files are, and the settings and caches in them.
pub mod config;
pub mod error;
/// The types shared across gaki-core: games, downloads, launches, Workshop items.
pub mod models;
#[cfg(feature = "authentication")]
pub mod net;
pub mod steam_urls;
pub mod store;
/// Helpers: runners, graphics components, GPUs, executables, DLL links.
pub mod utils;

/// Steam API language for every store and community request. gaki shows
/// Steam's English metadata only.
pub const STEAM_LANGUAGE: &str = "english";
