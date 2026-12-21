//! Steam's content delivery network: discover the CDN servers, read an app's depots,
//! fetch and decrypt depot manifests, and download a depot's files chunk by chunk.

// Based on steam-cdn (Apache-2.0), modified by Aurelia and gaki; see README.md.
mod cdn;
mod crypto;
mod error;
mod utils;
/// Steam Web API calls the CDN client needs.
pub mod web_api;

pub use cdn::CDNClient;
pub use cdn::CONCURRENCY;
pub use cdn::manifest::DepotManifest;
pub use cdn::manifest::file::{
    FLAG_DIRECTORY, FLAG_EXECUTABLE, FLAG_SYMLINK, ManifestFile, ProgressFn,
};
pub use cdn::paths::entry_path;
pub use error::Error;
