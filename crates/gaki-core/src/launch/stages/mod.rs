pub mod apply_settings;
/// Has the runner build the command.
pub mod build_command;
/// The last stage.
pub mod finalize;
/// Checks the command, executable and runner before the start.
pub mod preflight;
/// Has the runner prepare the Wine prefix.
pub mod prepare_prefix;
/// Picks the runner and finds its graphics components.
pub mod resolve_components;
/// Picks where each translated DLL comes from.
pub mod resolve_dll_providers;
/// Finds the game's install directory and executable.
pub mod resolve_game;
/// Finds the game's fixups.
pub mod resolve_game_fixups;
/// Resolves the game's settings.
pub mod resolve_profile;
/// Starts the game.
pub mod spawn_process;
