#[cfg(feature = "authentication")]
use secrecy::SecretString;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

/// `true`, for serde's `default` on flags that are on unless the file says otherwise.
pub fn default_true() -> bool {
    true
}

/// How Direct3D 8 to 11 is translated.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub enum GraphicsBackendPolicy {
    /// Wine's default: DXVK only when enabled by hand.
    #[default]
    Auto,
    /// Always WineD3D, Wine's own translation to OpenGL.
    WineD3D,
    /// Always DXVK, translation to Vulkan.
    DXVK,
}

/// Which Direct3D 12 translation a game gets.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub enum D3D12ProviderPolicy {
    /// Pick one from what is installed.
    #[default]
    Auto,
    /// VKD3D-Proton.
    Vkd3dProton,
    /// Wine's own VKD3D.
    Vkd3dWine,
}

/// Which graphics translation layers a game runs with, and where they come from.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphicsLayerConfig {
    /// DXVK is on, whatever the policy says.
    #[serde(default)]
    pub dxvk_enabled: bool,
    /// VKD3D-Proton is on.
    #[serde(default)]
    pub vkd3d_proton_enabled: bool,
    /// Wine's VKD3D is on.
    #[serde(default)]
    pub vkd3d_enabled: bool,
    /// NVAPI is on, when it is available.
    #[serde(default = "default_true")]
    pub nvapi_enabled: bool,
    /// The Direct3D 8 to 11 policy.
    #[serde(default)]
    pub graphics_backend_policy: GraphicsBackendPolicy,
    /// The Direct3D 12 policy.
    #[serde(default)]
    pub d3d12_policy: D3D12ProviderPolicy,
    /// Link the layers' DLLs into the prefix instead of copying them.
    #[serde(default)]
    pub use_symlinks_in_prefix: bool,
    /// A DXVK build to use instead of the runner's.
    #[serde(default)]
    pub custom_dxvk_path: Option<PathBuf>,
    /// A VKD3D build to use instead of the runner's.
    #[serde(default)]
    pub custom_vkd3d_path: Option<PathBuf>,
    /// A VKD3D-Proton build to use instead of the runner's.
    #[serde(default)]
    pub custom_vkd3d_proton_path: Option<PathBuf>,
}

impl Default for GraphicsLayerConfig {
    fn default() -> Self {
        Self {
            dxvk_enabled: false,
            vkd3d_proton_enabled: false,
            vkd3d_enabled: false,
            nvapi_enabled: true,
            graphics_backend_policy: GraphicsBackendPolicy::Auto,
            d3d12_policy: D3D12ProviderPolicy::Auto,
            use_symlinks_in_prefix: false,
            custom_dxvk_path: None,
            custom_vkd3d_path: None,
            custom_vkd3d_proton_path: None,
        }
    }
}

/// One game's launch settings, as the runners read them.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UserAppConfig {
    /// Arguments added to the game's command line, like `-novid -console`.
    pub launch_options: String,
    /// Environment variables set for the game, like `MANGOHUD=1`.
    pub env_variables: HashMap<String, String>,
    /// The graphics layers.
    #[serde(default)]
    pub graphics_layers: GraphicsLayerConfig,
    /// The GPU to run on, by name; `None` leaves the choice to the system.
    #[serde(default)]
    pub gpu_preference: Option<String>,
    /// Reserved for hiding the game; not read yet.
    pub hidden: bool,
    /// Reserved for marking the game a favourite; not read yet.
    pub favorite: bool,
}

/// The signed-in account and its tokens. The tokens are [`SecretString`]s:
/// redacted in `Debug`, zeroed when dropped, and never serialized (they are
/// stored only through [`crate::auth::store`]).
#[cfg(feature = "authentication")]
#[derive(Debug, Clone, Default)]
pub struct SessionState {
    /// The account name.
    pub account_name: Option<String>,
    /// Public display (persona) name, for messages.
    pub persona_name: Option<String>,
    /// The account's Steam ID.
    pub steam_id: Option<u64>,
    /// The token that renews the session without the password.
    pub refresh_token: Option<SecretString>,
    /// The client instance this session was made from.
    pub client_instance_id: Option<u64>,
    /// Web-scoped access token pasted from the browser (`login --web-token`).
    /// Enables the web-surface commands (inventory/wallet/listings) without a
    /// CM session; short-lived (expiry is inside the JWT). Not a refresh token.
    pub web_token: Option<SecretString>,
}

/// A game the account owns, from Steam's owned-games list.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OwnedGame {
    /// The app ID.
    pub app_id: u32,
    /// The game's name.
    pub name: String,
    /// Total minutes played.
    pub playtime_forever_minutes: u32,
    /// Minutes played in the last two weeks.
    #[serde(default)]
    pub playtime_2weeks_minutes: u32,
    /// When the account last played the game (Unix seconds); `None` if never.
    #[serde(default)]
    pub last_played: Option<u64>,
    /// The installed manifest of each depot, by depot ID.
    #[serde(default)]
    pub local_manifest_ids: HashMap<u64, u64>,
    /// Steam has a newer build than the one installed.
    #[serde(default)]
    pub update_available: bool,
}

fn default_branch() -> String {
    "public".to_string()
}

/// A game in the library: owned, family-shared or installed.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LibraryGame {
    /// The app ID.
    pub app_id: u32,
    /// The game's name.
    pub name: String,
    /// Total minutes played; `None` for games not licensed to this account.
    pub playtime_forever_minutes: Option<u32>,
    /// Minutes played in the last two weeks; `None` like the total.
    #[serde(default)]
    pub playtime_2weeks_minutes: Option<u32>,
    /// When the account last played the game (Unix seconds); `None` if never
    /// or unknown.
    #[serde(default)]
    pub last_played: Option<u64>,
    /// Whether it is installed here.
    pub is_installed: bool,
    /// Where it is installed.
    pub install_path: Option<String>,
    /// The installed manifest of each depot, by depot ID.
    #[serde(default)]
    pub local_manifest_ids: HashMap<u64, u64>,
    /// Steam has a newer build than the one installed.
    #[serde(default)]
    pub update_available: bool,
    /// An update is queued.
    #[serde(default)]
    pub update_queued: bool,
    /// The branch installed (`public` unless another was picked).
    #[serde(default = "default_branch")]
    pub active_branch: String,
    /// Whether the logged-in account holds a license for this game (it appears in
    /// the account's owned-games list). `false` means the game is accessible only
    /// via Family Sharing. Defaults to `true` for backwards compatibility.
    #[serde(default = "default_true")]
    pub is_owned: bool,
    /// Whether the game is installed locally but licensed to a different account
    /// (i.e. borrowed through Steam Family Sharing).
    #[serde(default)]
    pub is_family_shared: bool,
    /// Whether the game appears to require an online connection to play, inferred
    /// from its PICS store categories (online multiplayer with no single-player
    /// support). `None` means it hasn't been determined yet — this is only
    /// populated on demand (e.g. `gaki-cli list --online`) because it requires a
    /// per-app PICS fetch. See `steam_client::category_online_required` (`library` feature).
    #[serde(default)]
    pub online_required: Option<bool>,
    /// Platform whose depot is installed locally (`"windows"`, `"linux"` or
    /// `"macos"`), determined from the files on disk. `None` when the game isn't
    /// installed or the platform couldn't be determined. Lets a driver (e.g.
    /// Heroic) tell a native-Linux game (run directly) from a Windows game (run
    /// through Proton) without re-deriving it.
    #[serde(default)]
    pub platform: Option<String>,
    /// Bytes on disk, from the appmanifest's `SizeOnDisk`; `None` when the
    /// game isn't installed or the manifest doesn't say.
    #[serde(default)]
    pub size_on_disk: Option<u64>,
}

/// The games of a library, as cached.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GameLibrary {
    /// The games.
    pub games: Vec<LibraryGame>,
}

/// Per-DLC status for a base game, combining account ownership with the local
/// install/enable state recorded in the base game's appmanifest.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DlcState {
    /// The DLC's app ID.
    pub app_id: u32,
    /// The account holds a license for this DLC (an app ownership ticket was issued).
    pub owned: bool,
    /// The DLC's content is present on disk (its depots are recorded in the base
    /// game's appmanifest, tagged with this DLC's appid).
    pub installed: bool,
    /// The DLC is listed in the base game's `DisabledDLC`, so Steam treats it as off.
    pub disabled: bool,
}

/// Which CPU architecture an executable is built for.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum ExecutableArchitecture {
    /// Not determined.
    #[default]
    Unknown,
    /// 32-bit x86.
    X86,
    /// 64-bit x86.
    X86_64,
}

/// The platform whose depots are installed.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum DepotPlatform {
    /// Native Linux.
    Linux,
    /// Windows, run through Proton.
    Windows,
}

/// A depot manifest chosen for an app, with the app info it was chosen from.
pub struct ManifestSelection {
    /// The app.
    pub app_id: u32,
    /// The depot.
    pub depot_id: u32,
    /// The manifest.
    pub manifest_id: u64,
    /// The app's info, as VDF text.
    pub appinfo_vdf: String,
}

/// What Steam Guard asks for to finish signing in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SteamGuardReq {
    /// A code sent by email.
    EmailCode {
        /// The address's domain, as a hint where to look.
        domain_hint: String,
    },
    /// A code from the Steam Mobile authenticator.
    DeviceCode,
    /// Approval in the Steam Mobile app.
    DeviceConfirmation,
}

/// A progress event from the QR login flow, handed to the caller's callback.
#[derive(Debug, Clone, Copy)]
pub enum QrEvent<'a> {
    /// A challenge URL to render as a QR code — emitted initially and again each
    /// time Steam rotates or regenerates the code.
    Challenge(&'a str),
    /// The code was scanned in the Steam Mobile app; Steam is now awaiting the
    /// user's approval. Emitted once per session.
    Scanned,
}

/// Where a download stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DownloadProgressState {
    /// Waiting to start.
    #[default]
    Queued,
    /// Downloading files.
    Downloading,
    /// Checking the files.
    Verifying,
    /// Relocating an installed game's files between library folders.
    Moving,
    /// Done.
    Completed,
    /// Stopped by an error.
    Failed,
}

/// A download's progress, as reported to the caller.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DownloadProgress {
    /// Where it stands.
    pub state: DownloadProgressState,
    /// Bytes downloaded across the whole app (all depots).
    pub bytes_downloaded: u64,
    /// Total bytes for the whole app (all selected depots).
    pub total_bytes: u64,
    /// The file being handled, or the message of a queued, finished or failed download.
    pub current_file: String,
    /// The depot currently being downloaded (0 when not applicable).
    pub depot_id: u32,
    /// Bytes downloaded for the current depot only.
    pub depot_bytes_downloaded: u64,
    /// Total bytes for the current depot only.
    pub depot_total_bytes: u64,
    /// Bytes reused from disk (resume).
    pub reused_bytes: u64,
    /// `Failed` only: why, when known.
    pub error_kind: Option<crate::core::error::ErrorKind>,
}

impl DownloadProgress {
    /// Initial `Queued` message.
    pub fn queued(msg: impl Into<String>) -> Self {
        Self {
            state: DownloadProgressState::Queued,
            current_file: msg.into(),
            ..Default::default()
        }
    }

    /// Terminal `Completed` message.
    pub fn completed(msg: impl Into<String>) -> Self {
        Self {
            state: DownloadProgressState::Completed,
            bytes_downloaded: 1,
            total_bytes: 1,
            current_file: msg.into(),
            ..Default::default()
        }
    }

    /// Terminal `Failed` message.
    pub fn failed(msg: impl Into<String>) -> Self {
        let msg = msg.into();
        Self {
            state: DownloadProgressState::Failed,
            error_kind: crate::core::error::message_kind(&msg),
            current_file: msg,
            ..Default::default()
        }
    }

    /// Terminal `Failed` for an error.
    pub fn failed_with(context: &str, err: &anyhow::Error) -> Self {
        let kind = crate::core::error::classify(err).kind;
        Self {
            state: DownloadProgressState::Failed,
            current_file: format!("{context}: {err:#}"),
            error_kind: (kind != crate::core::error::ErrorKind::Unknown).then_some(kind),
            ..Default::default()
        }
    }
}

/// The state of the running download, shared with whoever shows it.
#[derive(Clone, Default)]
pub struct DownloadState {
    /// A download is running.
    pub is_downloading: bool,
    /// It is paused.
    pub is_paused: bool,
    /// The app being downloaded.
    pub app_id: u32,
    /// Its name.
    pub app_name: String,
    /// Total bytes for the whole app (all selected depots).
    pub total_bytes: u64,
    /// Bytes downloaded across the whole app (all depots).
    pub downloaded_bytes: u64,
    /// Part of that reused from disk.
    pub reused_bytes: u64,
    /// What it is doing, in words.
    pub status_text: String,
    /// Depot currently being downloaded.
    pub depot_id: u32,
    /// Total bytes for the current depot.
    pub depot_total_bytes: u64,
    /// Bytes downloaded for the current depot.
    pub depot_downloaded_bytes: u64,
    /// Set to stop the download.
    pub abort_signal: Arc<AtomicBool>,
    /// Where the files land, once known.
    pub install_dir: Option<std::path::PathBuf>,
}

impl DownloadState {
    /// Reset counters for a new operation.
    pub fn begin(&mut self, app_id: u32, app_name: String, total_bytes: u64, status_text: String) {
        self.is_downloading = true;
        self.app_id = app_id;
        self.app_name = app_name;
        self.downloaded_bytes = 0;
        self.reused_bytes = 0;
        self.total_bytes = total_bytes;
        self.depot_id = 0;
        self.depot_downloaded_bytes = 0;
        self.depot_total_bytes = 0;
        self.status_text = status_text;
    }

    /// Mark the operation finished with `status_text`.
    pub fn finish(&mut self, status_text: &str) {
        self.is_downloading = false;
        self.status_text = status_text.to_string();
    }
}

/// Distinguishes a standalone Workshop item from a collection (a Workshop entry
/// whose "content" is a list of member item ids rather than downloadable files).
#[derive(Debug, Clone, Copy, serde::Serialize, PartialEq)]
pub enum WorkshopItemKind {
    /// A Workshop item with content of its own.
    Item,
    /// A collection of other items.
    Collection,
}

/// Metadata for a single Steam Workshop published file, distilled from
/// `PublishedFile.GetDetails`. For SteamPipe-backed items `hcontent_file` is the
/// manifest gid used to download content; legacy UGC items instead expose a
/// `file_url`. Collections carry their member ids in `children` and have no
/// content of their own.
#[derive(Debug, Clone, serde::Serialize)]
pub struct WorkshopItem {
    /// `publishedfileid`.
    pub id: u64,
    /// `consumer_appid` — the game this item belongs to.
    pub app_id: u32,
    /// The creator's SteamID64 (`creator`). Needed to address the item's comment
    /// thread; `0` if Steam didn't report it.
    pub creator: u64,
    /// The item's title.
    pub title: String,
    /// SteamPipe manifest gid; `0` for legacy/collection entries.
    pub hcontent_file: u64,
    /// Legacy UGC download URL; empty when the item is SteamPipe-backed.
    pub file_url: String,
    /// Its size in bytes.
    pub file_size: u64,
    /// When it was last updated (Unix seconds).
    pub time_updated: i64,
    /// Item or collection.
    pub kind: WorkshopItemKind,
    /// Collection member ids (empty for plain items).
    pub children: Vec<u64>,
}

/// A Workshop item recorded as installed in `appworkshop_<appid>.acf` (local
/// on-disk state, independent of the live Steam metadata in [`WorkshopItem`]).
#[derive(Debug, Clone, serde::Serialize)]
pub struct WorkshopInstalledInfo {
    /// The item's ID (`publishedfileid`).
    pub id: u64,
    /// The installed content manifest gid (`hcontent_file`). Comparing this to the
    /// item's current `hcontent_file` tells you whether an update is available.
    pub manifest_id: u64,
    /// Its size on disk in bytes.
    pub size: u64,
    /// When the installed content was updated (Unix seconds).
    pub time_updated: i64,
}

/// A single comment on a Workshop item's comment thread.
#[derive(Debug, Clone, serde::Serialize)]
pub struct WorkshopComment {
    /// `gidcomment` — the comment's unique id.
    pub id: u64,
    /// The author's SteamID64.
    pub author: u64,
    /// When it was posted (Unix seconds).
    pub timestamp: i64,
    /// The comment's text.
    pub text: String,
    /// Its upvotes.
    pub upvotes: i32,
}

/// One page of `PublishedFile.QueryFiles` results (browse/search). `next_cursor`
/// is fed back as the `cursor` for the following page; an empty/repeated cursor
/// means there are no more results.
#[derive(Debug, Clone, serde::Serialize)]
pub struct WorkshopQueryPage {
    /// The items on this page.
    pub items: Vec<WorkshopItem>,
    /// Total matching items across all pages (as reported by Steam).
    pub total: u32,
    /// The cursor for the next page.
    pub next_cursor: String,
}

/// Which build a launch entry runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaunchTarget {
    /// The native Linux build.
    NativeLinux,
    /// The Windows build, through Proton.
    WindowsProton,
}

/// One launch entry from an app's PICS `config/launch` section.
#[derive(Debug, Clone)]
pub struct LaunchInfo {
    /// The app.
    pub app_id: u32,
    /// The entry's ID in the section.
    pub id: String,
    /// Its description, as Steam shows it in the launch menu.
    pub description: String,
    /// The executable, relative to the install directory.
    pub executable: String,
    /// Its arguments.
    pub arguments: String,
    /// The working directory, relative to the install directory.
    pub workingdir: Option<String>,
    /// Which build it runs.
    pub target: LaunchTarget,
}
