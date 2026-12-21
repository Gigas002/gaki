use crate::core::config::LauncherConfig;
use crate::core::models::LaunchInfo;
use crate::core::models::{LibraryGame, UserAppConfig};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

/// What a runner needs to prepare and start a game.
#[derive(Debug, Clone)]
pub struct LaunchContext {
    /// The game.
    pub app: LibraryGame,
    /// The launch entry chosen.
    pub launch_info: LaunchInfo,
    /// gaki's global settings.
    pub launcher_config: LauncherConfig,
    /// The game's launch settings.
    pub user_config: Option<UserAppConfig>,
    /// The Proton build to run under.
    pub proton_path: Option<String>,
    /// The resolved configuration; `None` only in tests that build a context by hand.
    pub settings: Option<crate::settings::LaunchSettings>,
    /// Run with real Steam integration
    pub steam_enabled: bool,
    /// The executable's architecture.
    pub target_architecture: crate::core::models::ExecutableArchitecture,
    /// Where each translated DLL comes from.
    pub dll_resolutions: Vec<crate::launch::dll_provider_resolver::DllResolution>,
    /// Auto-resolved per-game fixups (env + DLL overrides) merged into the launch
    /// environment. Explicit user/per-game settings win over these on conflict.
    pub game_fixups: crate::launch::fixups::GameFixups,
    /// Diagnostics the runner records for the launch; the pipeline copies
    /// them back with [`LaunchContext::take_verification`].
    pub verification: Arc<Mutex<crate::infra::logging::LaunchVerification>>,
}

impl LaunchContext {
    /// `STEAM_COMPAT_DATA_PATH` for this launch.
    pub fn compat_data(&self) -> PathBuf {
        let library_root = std::path::Path::new(&self.launcher_config.steam_library_path);
        match &self.settings {
            Some(settings) => settings.compat_data(library_root),
            None => crate::core::utils::compat_data_dir(library_root, self.app.app_id),
        }
    }

    /// Run `f` on the verification record.
    pub fn with_verification(
        &self,
        f: impl FnOnce(&mut crate::infra::logging::LaunchVerification),
    ) {
        let mut verification = self
            .verification
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        f(&mut verification);
    }

    /// The verification record as the runner left it.
    pub fn take_verification(&self) -> crate::infra::logging::LaunchVerification {
        self.verification
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    /// Resolve install dir, executable, workingdir.
    pub fn game_paths(
        &self,
    ) -> std::result::Result<(PathBuf, PathBuf, PathBuf), crate::launch::pipeline::LaunchError>
    {
        use crate::launch::pipeline::{LaunchError, LaunchErrorKind};
        let install_dir = PathBuf::from(self.app.install_path.clone().ok_or_else(|| {
            LaunchError::new(
                LaunchErrorKind::GameData,
                format!("game {} is not installed", self.app.app_id),
            )
        })?);

        let exe_rel = self.launch_info.executable.replace('\\', "/");
        let executable = if std::path::Path::new(&exe_rel).is_absolute() {
            PathBuf::from(&exe_rel)
        } else {
            install_dir.join(&exe_rel)
        };
        let working_dir = self
            .launch_info
            .workingdir
            .as_deref()
            .filter(|s| !s.is_empty())
            .map(|wd| install_dir.join(wd.replace('\\', "/")))
            .or_else(|| executable.parent().map(|p| p.to_path_buf()))
            .unwrap_or_else(|| install_dir.clone());

        Ok((install_dir, executable, working_dir))
    }
}

/// Point compat install path at trap.
pub fn insert_fake_steam_trap(
    env: &mut HashMap<String, String>,
) -> std::result::Result<PathBuf, crate::launch::pipeline::LaunchError> {
    use crate::launch::pipeline::{LaunchError, LaunchErrorKind};
    let config_dir = crate::core::config::config_dir().map_err(|e| {
        LaunchError::new(LaunchErrorKind::Environment, "failed to get config dir").with_source(e)
    })?;
    let fake_env = crate::core::utils::setup_fake_steam_trap(&config_dir).map_err(|e| {
        LaunchError::new(
            LaunchErrorKind::Permission,
            "failed to setup fake steam trap",
        )
        .with_source(e)
    })?;
    env.insert(
        "STEAM_COMPAT_CLIENT_INSTALL_PATH".to_string(),
        fake_env.to_string_lossy().to_string(),
    );
    Ok(fake_env)
}

/// A command to run: program, arguments, working directory and environment.
#[derive(Debug, Clone, Default)]
pub struct CommandSpec {
    /// The program.
    pub program: PathBuf,
    /// Its arguments.
    pub args: Vec<String>,
    /// Its working directory.
    pub cwd: Option<PathBuf>,
    /// The variables set for it.
    pub env: HashMap<String, String>,
}

/// Runs games under a compatibility layer (Proton, Wine): prepares the prefix and
/// builds and starts the command.
#[async_trait::async_trait]
pub trait Runner: Send + Sync {
    /// The runner's name, for the logs.
    fn name(&self) -> &str;
    /// Create or update the Wine prefix for the launch.
    async fn prepare_prefix(
        &self,
        ctx: &LaunchContext,
    ) -> std::result::Result<(), crate::launch::pipeline::LaunchError>;
    /// The environment the game runs in.
    async fn build_env(
        &self,
        ctx: &LaunchContext,
    ) -> std::result::Result<HashMap<String, String>, crate::launch::pipeline::LaunchError>;
    /// The command that starts the game.
    async fn build_command(
        &self,
        ctx: &LaunchContext,
    ) -> std::result::Result<CommandSpec, crate::launch::pipeline::LaunchError>;
    /// Start `spec`.
    fn launch(
        &self,
        spec: &CommandSpec,
    ) -> std::result::Result<std::process::Child, crate::launch::pipeline::LaunchError>;
}
