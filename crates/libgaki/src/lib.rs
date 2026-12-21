//! gaki's logic: Steam session, library, install, cloud, launch and the
//! config/profile model. Each capability is a Cargo feature (see
//! `docs/FEATURES.md`); without any, the crate still covers config, profiles,
//! Proton discovery, the local library scan and the launch pipeline.

#[cfg(feature = "authentication")]
pub mod auth;
/// Proton runtimes and the games gaki has running.
pub mod compat;
pub mod config;
/// Files, settings, caches, shared types and helpers.
pub mod core;
/// Launch logs and runners.
pub mod infra;
/// Launching a game: the pipeline and its stages.
pub mod launch;
/// The local library: installs, collections, cloud saves, prefixes.
pub mod library;
pub mod settings;
/// The Steam connection and what gaki asks Steam for.
#[cfg(feature = "authentication")]
pub mod steam_client;
/// Steam's web endpoints: the store, reviews, news, sign-in.
#[cfg(feature = "authentication")]
pub mod web;
