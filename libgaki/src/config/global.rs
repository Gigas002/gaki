//! `config.toml`: settings that apply to every game.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::{
    Platform, ShaderCache,
    issue::{Issue, Issues, Subject, ValidationContext},
};
use crate::{core::config::ChatPresence, library::backlog::InstallResume};

/// `config.toml`: gaki's global settings, as written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// The Steam library games install into. `None` is the detected Steam
    /// library.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steam_library: Option<PathBuf>,
    /// Where profiles live. `None` is `<config dir>/profiles`; pointing it at
    /// `~/.config/lootrs/profiles` shares lootrs' profiles.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profiles_dir: Option<PathBuf>,
    /// The profile used when a game names none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_profile: Option<String>,
    /// Experimental: the `proton` profile whose prefix `steam relocate`
    /// makes Steam's games share. A game's own `proton` profile in
    /// `games.toml` wins. `None` leaves Steam's prefixes alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steam_prefix: Option<String>,
    /// The build to install and run when a game has both. `None` installs the
    /// Windows build and runs whichever build is installed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_platform: Option<Platform>,
    /// The Proton build for a Windows launch whose profile names none: an
    /// official build name or a path. `None` is `experimental`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_proton: Option<String>,
    /// Sync Steam Cloud saves around a launch.
    #[serde(default = "default_true")]
    pub cloud_sync: bool,
    /// Steam presence while gaki is signed in.
    #[serde(default)]
    pub presence: ChatPresence,
    /// Proxy URL for all HTTP(S) traffic, e.g. `socks5://127.0.0.1:1080`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proxy: Option<String>,
    /// Comma-separated hosts that bypass the proxy (`NO_PROXY` semantics).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub no_proxy: Option<String>,
    /// Whether the daemon resumes interrupted installs on start.
    #[serde(default)]
    pub install_resume: InstallResume,
    /// Opt-in gate for experimental features.
    #[serde(default)]
    pub experimental: bool,
    /// Lifetime of a cached `info` record in seconds. `None` is 6 hours, `0`
    /// disables the cache.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub info_cache_ttl: Option<u64>,
    /// Seconds the daemon waits with nothing to do before it drops its
    /// session and exits. `None` is 30 minutes, `0` never.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub daemon_idle_timeout: Option<u64>,
    /// Ask for a fresh login before reading account data that concerns money
    /// or items: the inventory, the wallet and the market listings.
    #[serde(default)]
    pub reauth_sensitive: bool,
    /// Before gaki starts the Steam client, run `sruman steam link` so the
    /// client and its games run on sruman's runtimes instead of Steam's own
    /// copies.
    #[serde(default)]
    pub sruman_steam: bool,
    /// Where the session's tokens are kept: `keyring` (the OS keyring) or
    /// `memory` (the running daemon only, for machines without a keyring).
    #[serde(default)]
    pub secret_store: SecretStoreKind,
    /// Where games' compiled shaders go: a directory that gets one
    /// `<app id>/` per game, or `off` to leave it to DXVK, VKD3D-Proton and
    /// the drivers. `None` is `$XDG_CACHE_HOME/gaki/shadercache`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shader_cache: Option<ShaderCache>,
    /// Fetch Steam's pre-built shaders into a game's shader cache after it
    /// installs or updates, and compile them with `fossilize_replay`.
    #[serde(default = "default_true")]
    pub shader_precache: bool,
}

/// The `secret_store` setting.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SecretStoreKind {
    /// The OS keyring (Secret Service).
    #[default]
    Keyring,
    /// The process's memory: gone when it exits.
    Memory,
}

fn default_true() -> bool {
    true
}

impl Default for Config {
    fn default() -> Self {
        Self {
            steam_library: None,
            profiles_dir: None,
            default_profile: None,
            steam_prefix: None,
            default_platform: None,
            default_proton: None,
            cloud_sync: true,
            presence: ChatPresence::default(),
            proxy: None,
            no_proxy: None,
            install_resume: InstallResume::default(),
            experimental: false,
            info_cache_ttl: None,
            daemon_idle_timeout: None,
            reauth_sensitive: false,
            sruman_steam: false,
            secret_store: SecretStoreKind::default(),
            shader_cache: None,
            shader_precache: true,
        }
    }
}

impl Config {
    /// This config as `config.toml` text.
    pub fn to_toml(&self) -> String {
        toml::to_string(self).expect("Config always serializes")
    }

    /// Checks this file on its own; references to profiles are checked by
    /// [`super::Catalog::validate`].
    pub fn validate(&self, ctx: &ValidationContext) -> Vec<Issue> {
        let mut issues = Issues::new(Subject::Config);
        for (field, path) in [
            ("steam_library", &self.steam_library),
            ("profiles_dir", &self.profiles_dir),
        ] {
            if let Some(path) = path {
                issues.absolute(field, path, ctx.home);
            }
        }
        for profile in [&self.default_profile, &self.steam_prefix]
            .into_iter()
            .flatten()
        {
            issues.name(profile);
        }
        if let Some(shader_cache) = &self.shader_cache {
            issues.shader_cache("shader_cache", shader_cache, ctx.home);
        }
        if let Some(proxy) = &self.proxy
            && !proxy.contains("://")
        {
            issues.error(format!(
                "`proxy` must be a URL such as `http://host:8080` or `socks5://host:1080`, got `{proxy}`"
            ));
        }
        issues.finish()
    }
}
