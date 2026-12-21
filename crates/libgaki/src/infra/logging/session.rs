use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

/// A launch's ID: its start time in milliseconds and a random suffix. It names the
/// launch's log directory.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct LaunchSessionId(String);

impl LaunchSessionId {
    /// A new ID for a launch starting now.
    pub fn generate() -> Self {
        Self::at(SystemTime::now())
    }

    /// A new ID for a launch starting at `now`.
    pub fn at(now: SystemTime) -> Self {
        // A clock before 1970 counts as 0; the random suffix still tells IDs apart.
        let now = now
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        let random: u32 = rand::random();
        Self(format!("{}-{:08x}", now, random))
    }
}

impl std::fmt::Display for LaunchSessionId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// How a launch went, written to its `summary.toml`.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LaunchSummary {
    /// The launch's ID.
    pub session_id: String,
    /// The game.
    pub app_id: u32,
    /// The game's name, when known.
    pub app_name: Option<String>,
    /// The runner it ran under.
    pub runner_name: Option<String>,
    /// The outcome.
    pub result: LaunchResult,
    /// The stage that failed, if one did.
    pub failing_stage: Option<String>,
    /// The whole launch's duration.
    pub total_duration_ms: u128,
    /// Each stage's duration, by name.
    pub stage_durations_ms: HashMap<String, u128>,
    /// When the launch started (Unix seconds).
    pub timestamp: u64,
    /// What the checks warned about.
    #[serde(default)]
    pub warnings: Vec<crate::launch::pipeline::CompatibilityWarning>,
    /// The graphics layers requested and found.
    #[serde(default)]
    pub graphics_stack: Option<crate::launch::pipeline::GraphicsStackInfo>,
    /// What could be confirmed about the game once it was started.
    #[serde(default)]
    pub verification: LaunchVerification,
}

/// Read back `summary.toml` from `log_dir`.
pub fn load_launch_summary(log_dir: &std::path::Path) -> anyhow::Result<LaunchSummary> {
    let summary_path = log_dir.join("summary.toml");
    crate::core::store::read(&summary_path)?
        .ok_or_else(|| anyhow::anyhow!("no summary at {}", summary_path.display()))
}

/// What the launch could confirm about the started game, from its process, prefix and
/// log.
#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct LaunchVerification {
    /// `verified`, `uncertain`, `failed_after_spawn` or `not_verified`.
    pub status: String,
    /// Why, in a word (`game_executable_not_found`, ...).
    pub detailed_status: Option<String>,
    /// How long the process ran, when it ended during the check.
    pub process_lifetime_ms: Option<u64>,
    /// Its exit code, when it ended.
    pub exit_code: Option<i32>,
    /// Its log grew after the start.
    pub log_growth_observed: bool,
    /// The Windows user name in the prefix.
    pub windows_username: Option<String>,
    /// That user's directory in the prefix.
    pub windows_user_path: Option<String>,
    /// Whether each of the prefix's well-known DLLs and directories exists.
    pub key_paths_detected: HashMap<String, bool>,
    /// The game was told where the Steam client is.
    pub steam_client_exposed: bool,
    /// The furthest start-up step the log showed.
    pub last_successful_startup_milestone: String,
    /// Runtime families (Visual C++, .NET, PhysX, ...) found in the prefix or the log.
    pub dependency_families_detected: Vec<String>,
    /// The log showed the Steam API starting, when it said either way.
    pub steam_api_initialized: Option<bool>,
    /// The log showed Steam confirming ownership, when it said either way.
    pub steam_ownership_confirmed: Option<bool>,
    /// Which Steam client the game used, from the log: `local`, `windows` or `host`.
    pub steam_client_artifact: Option<String>,
    /// The Steam client path the game was given.
    pub steam_client_install_path_exposed_to_game: Option<String>,
    /// Where that path came from: `real` or `fake_trap`.
    pub steam_client_install_path_source: Option<String>,
    /// The log's first lines.
    pub log_head: Vec<String>,
    /// The log's last lines.
    pub log_tail: Vec<String>,
}

/// A launch's outcome.
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
pub enum LaunchResult {
    /// The game started as asked.
    Success,
    /// The game didn't start.
    Failure,
    /// The game started, but not as asked (WineD3D when DXVK was asked for, ...).
    Degraded,
    /// The game started, then ended early, or its log showed too little to say.
    Uncertain,
}

/// The environment a launch ran in, written to `effective_env.toml` with secrets
/// redacted.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EffectiveEnv {
    /// The runner.
    pub runner_name: String,
    /// The profile's ID.
    pub profile_id: Option<String>,
    /// The profile's name.
    pub profile_name: Option<String>,
    /// `WINEDLLOVERRIDES`.
    pub wine_dll_overrides: Option<String>,
    /// Every variable set.
    pub env_vars: HashMap<String, String>,
}

/// Every setting a launch resolved, written to `effective_launch_config.toml`.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EffectiveLaunchConfig {
    /// The launch's ID.
    pub session_id: String,
    /// The game.
    pub app_id: u32,
    /// The game's name, when known.
    pub app_name: Option<String>,
    /// Where the game is.
    pub game: EffectiveGameConfig,
    /// The runner.
    pub runner: EffectiveRunnerConfig,
    /// The graphics settings, asked and resolved.
    pub settings: EffectiveSettingsConfig,
    /// The command run.
    pub command: EffectiveCommandConfig,
    /// Each setting that fell back, with why.
    pub fallbacks: HashMap<String, String>,
}

/// Where a launched game is.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EffectiveGameConfig {
    /// The install directory.
    pub install_dir: Option<PathBuf>,
    /// The executable.
    pub executable_path: Option<PathBuf>,
    /// Whether the executable exists.
    pub executable_exists: bool,
}

/// The runner a game launched under.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EffectiveRunnerConfig {
    /// Its name.
    pub name: Option<String>,
    /// Its directory.
    pub root: Option<PathBuf>,
}

/// The graphics settings a launch asked for, and those it got.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EffectiveSettingsConfig {
    /// The Direct3D 8 to 11 backend asked for.
    pub requested_backend: String,
    /// The backend used.
    pub effective_backend: String,
    /// The Direct3D 12 translation asked for.
    pub requested_d3d12_provider: String,
    /// The translation used.
    pub effective_d3d12_provider: String,
    /// NVAPI asked for.
    pub requested_nvapi: bool,
    /// NVAPI used.
    pub effective_nvapi: bool,
    /// The GPU asked for.
    pub requested_gpu: Option<String>,
    /// The GPU used.
    pub effective_gpu: Option<String>,
    /// The executable's architecture.
    pub target_architecture: crate::core::models::ExecutableArchitecture,
    /// Where each translated DLL came from.
    pub dll_resolutions: Vec<crate::launch::dll_provider_resolver::DllResolution>,
    /// `WINEDLLOVERRIDES`.
    pub wine_dll_overrides: Option<String>,
    /// What the game's log showed about the graphics layers.
    pub runtime_evidence: Option<crate::launch::pipeline::RuntimeEvidence>,
    /// Whether each graphics variable reached the game.
    pub env_propagation: Option<HashMap<String, bool>>,
}

/// The command a launch ran.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EffectiveCommandConfig {
    /// The program.
    pub program: PathBuf,
    /// Its arguments.
    pub args: Vec<String>,
    /// Its working directory.
    pub cwd: Option<PathBuf>,
    /// The variables that pick the GPU and the layers' overlays.
    pub env_subset: HashMap<String, String>,
}

/// One launch's log directory and the files in it.
pub struct LaunchSession {
    /// The launch's ID.
    pub id: LaunchSessionId,
    /// When it started.
    pub created_at: SystemTime,
    /// Its directory, named by the ID.
    pub log_dir: PathBuf,
}

impl LaunchSession {
    /// A launch starting now, logged under `base_log_dir`.
    pub fn new(base_log_dir: &Path) -> Self {
        let id = LaunchSessionId::generate();
        let created_at = SystemTime::now();
        let log_dir = base_log_dir.join(id.to_string());

        Self {
            id,
            created_at,
            log_dir,
        }
    }

    /// `events.toml`: the launch's events.
    pub fn event_log_path(&self) -> PathBuf {
        self.log_dir.join("events.toml")
    }

    /// `summary.toml`: how it went.
    pub fn summary_path(&self) -> PathBuf {
        self.log_dir.join("summary.toml")
    }

    /// `effective_env.toml`: its environment, redacted.
    pub fn effective_env_path(&self) -> PathBuf {
        self.log_dir.join("effective_env.toml")
    }

    /// `effective_env.txt`: its environment as `KEY=value` lines, redacted.
    pub fn effective_env_txt_path(&self) -> PathBuf {
        self.log_dir.join("effective_env.txt")
    }

    /// `command.txt`: the command run.
    pub fn command_path(&self) -> PathBuf {
        self.log_dir.join("command.txt")
    }

    /// `preflight_report.toml`: the checks before the start.
    pub fn preflight_report_path(&self) -> PathBuf {
        self.log_dir.join("preflight_report.toml")
    }

    /// `stdout.log`: the game's output.
    pub fn stdout_path(&self) -> PathBuf {
        self.log_dir.join("stdout.log")
    }

    /// `stderr.log`: the game's errors.
    pub fn stderr_path(&self) -> PathBuf {
        self.log_dir.join("stderr.log")
    }

    /// Write `value` to `path` as TOML. Shared by all the artifact writers.
    fn write_artifact<T: serde::Serialize>(&self, path: &Path, value: &T) -> anyhow::Result<()> {
        crate::core::store::write(path, value)
    }

    /// Write the summary.
    pub fn write_summary(&self, summary: &LaunchSummary) -> anyhow::Result<()> {
        self.write_artifact(&self.summary_path(), summary)
    }

    /// Write the environment, with secrets redacted.
    pub fn write_effective_env(&self, env: &EffectiveEnv) -> anyhow::Result<()> {
        let mut redacted_env = env.clone();
        redacted_env.env_vars = redact_environment(redacted_env.env_vars);
        self.write_artifact(&self.effective_env_path(), &redacted_env)
    }

    /// Write `env` as sorted `KEY=value` lines, with secrets redacted.
    pub fn write_effective_env_txt(&self, env: &HashMap<String, String>) -> anyhow::Result<()> {
        std::fs::create_dir_all(&self.log_dir)?;
        let redacted = redact_environment(env.clone());
        let mut entries: Vec<_> = redacted.iter().collect();
        entries.sort_by(|a, b| a.0.cmp(b.0));

        let mut content = String::new();
        for (key, value) in entries {
            content.push_str(&format!("{}={}\n", key, value));
        }
        std::fs::write(self.effective_env_txt_path(), content)?;
        Ok(())
    }

    /// Write the program, arguments and working directory of `spec`.
    pub fn write_command_artifact(
        &self,
        spec: &crate::infra::runners::CommandSpec,
    ) -> anyhow::Result<()> {
        std::fs::create_dir_all(&self.log_dir)?;
        let mut content = format!("Program: {}\n", spec.program.display());
        content.push_str(&format!("Args   : {}\n", spec.args.join(" ")));
        if let Some(cwd) = &spec.cwd {
            content.push_str(&format!("CWD    : {}\n", cwd.display()));
        }
        std::fs::write(self.command_path(), content)?;
        Ok(())
    }

    /// Write the preflight checks' report.
    pub fn write_preflight_report<T: serde::Serialize>(&self, report: &T) -> anyhow::Result<()> {
        self.write_artifact(&self.preflight_report_path(), report)
    }

    /// Write where each translated DLL came from, to `dll_resolution.toml`.
    pub fn write_dll_resolution_artifact(
        &self,
        resolutions: &[crate::launch::dll_provider_resolver::DllResolution],
    ) -> anyhow::Result<()> {
        /// `[[resolution]]` tables: a TOML file can't be a bare list.
        #[derive(serde::Serialize)]
        struct Resolutions<'a> {
            resolution: &'a [crate::launch::dll_provider_resolver::DllResolution],
        }
        self.write_artifact(
            &self.log_dir.join("dll_resolution.toml"),
            &Resolutions {
                resolution: resolutions,
            },
        )
    }

    /// Write every resolved setting, to `effective_launch_config.toml`.
    pub fn write_effective_launch_config(
        &self,
        config: &EffectiveLaunchConfig,
    ) -> anyhow::Result<()> {
        self.write_artifact(&self.log_dir.join("effective_launch_config.toml"), config)
    }
}

/// `env` with the values of variables whose names hold `TOKEN`, `PASSWORD` or `SECRET`
/// replaced by `[REDACTED]`.
pub fn redact_environment(env: HashMap<String, String>) -> HashMap<String, String> {
    super::redact_sensitive(env)
}

/// Build a `CompatibilityWarning` with the given code, message and context
/// entries. Centralizes the repeated struct construction in the sanity checks.
fn sanity_warning(
    code: &str,
    message: String,
    context: impl IntoIterator<Item = (String, String)>,
) -> crate::launch::pipeline::CompatibilityWarning {
    crate::launch::pipeline::CompatibilityWarning {
        code: code.to_string(),
        message,
        context: context.into_iter().collect(),
    }
}

/// Warnings about `env_vars` for a launch under `runner_name`: DLL overrides the game's
/// graphics settings contradict or miss, layers without their diagnostics, and Proton
/// without its data path.
pub fn check_environment_sanity(
    env_vars: &HashMap<String, String>,
    runner_name: &str,
    user_config: Option<&crate::core::models::UserAppConfig>,
) -> Vec<crate::launch::pipeline::CompatibilityWarning> {
    let mut warnings = Vec::new();

    // 1. Check for forced D3D defaults in WINEDLLOVERRIDES when they shouldn't be there
    if let Some(overrides) = env_vars.get("WINEDLLOVERRIDES") {
        let d3d_dlls = ["d3d9", "d3d11", "dxgi", "d3d12"];
        let is_baseline = user_config
            .map(|c| {
                c.graphics_layers.graphics_backend_policy
                    != crate::core::models::GraphicsBackendPolicy::DXVK
                    && c.graphics_layers.d3d12_policy
                        == crate::core::models::D3D12ProviderPolicy::Auto
                    && !c.graphics_layers.dxvk_enabled
                    && !c.graphics_layers.vkd3d_proton_enabled
                    && !c.graphics_layers.vkd3d_enabled
            })
            .unwrap_or(true);

        if is_baseline {
            for dll in d3d_dlls {
                if overrides.contains(&format!("{}=n", dll)) {
                    warnings.push(sanity_warning(
                        "SANITY_UNEXPECTED_OVERRIDE",
                        format!(
                            "WINEDLLOVERRIDES contains forced native override for '{}' in baseline mode. This may prevent the game from starting.",
                            dll
                        ),
                        [
                            ("dll".to_string(), dll.to_string()),
                            ("overrides".to_string(), overrides.clone()),
                        ],
                    ));
                }
            }
        }
    }

    // 2. Note if DXVK/VKD3D-related vars are absent when profile expects them
    if let Some(config) = user_config {
        if config.graphics_layers.dxvk_enabled {
            if !env_vars.contains_key("DXVK_LOG_LEVEL") && !env_vars.contains_key("DXVK_HUD") {
                warnings.push(sanity_warning(
                    "SANITY_DXVK_NO_DIAGNOSTICS",
                    "DXVK is enabled but no DXVK diagnostic variables (DXVK_LOG_LEVEL, DXVK_HUD) are set. Troubleshooting may be difficult if issues occur.".to_string(),
                    [],
                ));
            }
            if let Some(overrides) = env_vars.get("WINEDLLOVERRIDES") {
                if !overrides.contains("d3d11=n")
                    && !overrides.contains("dxgi=n")
                    && !overrides.contains("d3d9=n")
                    && !overrides.contains("d3d8=n")
                    && !overrides.contains("d3d10core=n")
                {
                    warnings.push(sanity_warning(
                        "SANITY_MISSING_DXVK_OVERRIDE",
                        "DXVK is enabled but WINEDLLOVERRIDES does not appear to contain native overrides for D3D11/DXGI/D3D9/D3D8/D3D10CORE.".to_string(),
                        [("overrides".to_string(), overrides.clone())],
                    ));
                }
            } else {
                warnings.push(sanity_warning(
                    "SANITY_MISSING_OVERRIDES_ENV",
                    "DXVK is enabled but WINEDLLOVERRIDES environment variable is missing."
                        .to_string(),
                    [],
                ));
            }
        }

        if config.graphics_layers.vkd3d_proton_enabled || config.graphics_layers.vkd3d_enabled {
            if !env_vars.contains_key("VKD3D_DEBUG") && !env_vars.contains_key("VKD3D_CONFIG") {
                warnings.push(sanity_warning(
                    "SANITY_VKD3D_NO_DIAGNOSTICS",
                    "VKD3D is enabled but no VKD3D diagnostic variables (VKD3D_DEBUG, VKD3D_CONFIG) are set.".to_string(),
                    [],
                ));
            }
            if let Some(overrides) = env_vars.get("WINEDLLOVERRIDES")
                && !overrides.contains("d3d12=n")
            {
                warnings.push(sanity_warning(
                        "SANITY_MISSING_VKD3D_OVERRIDE",
                        "VKD3D is enabled but WINEDLLOVERRIDES does not appear to contain native overrides for D3D12.".to_string(),
                        [("overrides".to_string(), overrides.clone())],
                    ));
            }
        }
    }

    // 3. Proton specific checks
    if runner_name.to_lowercase().contains("proton")
        && !env_vars.contains_key("STEAM_COMPAT_DATA_PATH")
    {
        warnings.push(sanity_warning(
            "SANITY_MISSING_PROTON_DATA_PATH",
            "Proton runner detected but STEAM_COMPAT_DATA_PATH is missing.".to_string(),
            [],
        ));
    }

    warnings
}
