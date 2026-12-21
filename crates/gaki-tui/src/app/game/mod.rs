pub mod protondb;
pub mod status;

use std::thread;

use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::app::game::status::GameStatus;
use crate::app::steam::{self, LibraryGame, StoreInfo};
use crate::utils::{error::TuiError, stateful::Named};

use crate::config::Config;

use serde::{Deserialize, Serialize};

/// What kind of app a library entry is; the list shows the types `allowed_games`
/// names (by default `Game` and `DLC`).
#[derive(PartialEq, Debug, Serialize, Deserialize, Clone)]
pub enum GameType {
    /// A game.
    Game,
    /// Downloadable content.
    DLC,
    /// A driver.
    Driver,

    // Other types, default hidden
    /// An application.
    Application,
    /// A configuration.
    Config,
    /// A demo.
    Demo,
    /// A tool.
    Tool,
    /// Anything else.
    Unknown,
}

/// A game in the library, as the TUI shows it.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Game {
    /// The app ID.
    pub id: i32,
    /// Its name.
    pub name: String,
    /// The developer, until the store info arrives.
    pub developer: String,
    /// The store page.
    pub homepage: String,
    /// The publisher, until the store info arrives.
    pub publisher: String,
    /// What kind of app it is.
    pub game_type: GameType,
    /// The wide header image, the detail pane's background.
    pub icon_url: Option<String>,
    /// Portrait box/cover art (`assets.capsule`, e.g. `library_600x900.jpg`) —
    /// distinct from the wide `icon_url` used as the detail-pane background.
    #[serde(default)]
    pub cover_url: Option<String>,

    // Install state, sourced. Serialized into the games
    // cache so the install status survives a cache round-trip (the live
    // `status` cell below is not serialized).
    /// Whether it is installed.
    #[serde(default)]
    pub installed: bool,
    /// Where it is installed.
    #[serde(default)]
    pub install_dir: String,
    /// Steam has a newer build.
    #[serde(default)]
    pub update_available: bool,
    /// Its size on disk, in bytes.
    #[serde(default)]
    pub size: f64,

    // Playtime from the library listing; cached with the game.
    /// Total minutes played; `None` for games not licensed to this account.
    #[serde(default)]
    pub playtime_minutes: Option<u32>,
    /// Minutes played in the last two weeks.
    #[serde(default)]
    pub playtime_2weeks_minutes: Option<u32>,
    /// When the account last played the game (Unix seconds).
    #[serde(default)]
    pub last_played: Option<u64>,

    #[serde(skip)]
    proton_tier: Arc<Mutex<Option<String>>>,
    // Lazily-fetched store metadata (developer/publisher/description).
    // `info_requested` guards against re-starting the fetch.
    #[serde(skip)]
    info: Arc<Mutex<Option<StoreInfo>>>,
    #[serde(skip)]
    info_requested: Arc<AtomicBool>,
    #[serde(skip)]
    status: Arc<Mutex<Option<GameStatus>>>,
}

impl Game {
    /// Build a `Game` from one library entry. Developer/publisher
    /// aren't in the library listing, so they start as `-` and are filled in
    /// lazily on selection via [`Game::query_info`].
    pub fn from_library(entry: LibraryGame) -> Game {
        let icon_url = entry.assets.as_ref().and_then(|a| {
            a.header
                .clone()
                .or_else(|| a.capsule.clone())
                .or_else(|| a.hero.clone())
        });
        // The cover art proper is the portrait library capsule (600x900).
        let cover_url = entry
            .assets
            .as_ref()
            .and_then(|a| a.capsule.clone().or_else(|| a.header.clone()));
        Game {
            id: entry.app_id as i32,
            name: entry.name,
            developer: "-".to_string(),
            homepage: entry.store_url.unwrap_or_default(),
            publisher: "-".to_string(),
            // The library listing doesn't carry an app type; default to `Game`
            // so entries aren't hidden by the `allowed_games` filter.
            game_type: GameType::Game,
            icon_url,
            cover_url,
            installed: entry.is_installed,
            install_dir: entry.install_path.unwrap_or_default(),
            update_available: entry.update_available,
            size: entry.size_on_disk.unwrap_or(0) as f64,
            playtime_minutes: entry.playtime_minutes,
            playtime_2weeks_minutes: entry.playtime_2weeks_minutes,
            last_played: entry.last_played,
            proton_tier: Arc::new(Mutex::new(None)),
            info: Arc::new(Mutex::new(None)),
            info_requested: Arc::new(AtomicBool::new(false)),
            status: Arc::new(Mutex::new(None)),
        }
    }

    /// Fetch the ProtonDB rating in the background, once.
    pub fn query_proton(&self) {
        let guard = match self.proton_tier.lock() {
            Ok(mut tier) => {
                if (*tier).is_none() {
                    *tier = Some("-".to_string());
                    true
                } else {
                    false
                }
            }
            Err(_) => false,
        };
        if guard {
            let reference = self.proton_tier.clone();
            let id = self.id;
            thread::spawn(move || {
                if let Some(response) = protondb::ProtonData::get(id)
                    && let Ok(mut status) = reference.lock()
                {
                    *status = Some(response.format());
                }
            });
        }
    }

    /// The ProtonDB rating; `-` until it arrives.
    pub fn get_proton(&self) -> String {
        self.proton_tier
            .lock()
            .ok()
            .and_then(|status| status.clone())
            .unwrap_or_else(|| "-".to_string())
    }

    /// Lazily fetch store metadata (developer/publisher/description) the first
    /// time a game is inspected. Mirrors [`Game::query_proton`]'s fire-and-forget
    /// pattern so the UI never blocks on the store lookup.
    pub fn query_info(&self) {
        if self.info_requested.swap(true, Ordering::SeqCst) {
            return;
        }
        let reference = self.info.clone();
        let id = self.id;
        thread::spawn(move || {
            if let Ok(info) = steam::fetch_info(id)
                && let Ok(mut slot) = reference.lock()
            {
                *slot = Some(info);
            }
        });
    }

    /// The developers, from the store info when it has arrived.
    pub fn get_developer(&self) -> String {
        if let Ok(guard) = self.info.lock()
            && let Some(info) = &*guard
            && !info.developers.is_empty()
        {
            return info.developers.join(", ");
        }
        self.developer.clone()
    }

    /// The publishers, from the store info when it has arrived.
    pub fn get_publisher(&self) -> String {
        if let Ok(guard) = self.info.lock()
            && let Some(info) = &*guard
            && !info.publishers.is_empty()
        {
            return info.publishers.join(", ");
        }
        self.publisher.clone()
    }

    /// The store description; empty until it arrives.
    pub fn get_description(&self) -> String {
        if let Ok(guard) = self.info.lock()
            && let Some(info) = &*guard
        {
            return info.description.clone();
        }
        String::new()
    }

    /// Whether this game is one of the favourites.
    pub fn is_favourite(&self) -> bool {
        crate::app::marks::is_favourite(self.id)
    }

    /// The raw display name (no favourite marker), for sorting.
    pub fn raw_name(&self) -> &str {
        &self.name
    }

    /// Current install/run status. Prefers a live status set by an in-flight
    /// install/launch; otherwise derives one from the cached install fields so
    /// the listing reflects installed-vs-uninstalled after a cache reload.
    pub fn get_status(&self) -> Option<GameStatus> {
        if let Ok(guard) = self.status.lock()
            && let Some(live) = &*guard
        {
            return Some(live.clone());
        }
        let state = if !self.installed {
            "uninstalled"
        } else if self.update_available {
            "update available"
        } else {
            "installed"
        };
        Some(GameStatus {
            state: state.to_string(),
            installdir: self.install_dir.clone(),
            size: self.size,
        })
    }

    /// Set the live status.
    pub fn update_status(self, new_status: GameStatus) {
        if let Ok(mut status) = self.status.lock() {
            *status = Some(new_status);
        }
    }

    /// `game` with `maybe_status` as its live status.
    pub fn move_with_status(game: Game, maybe_status: Option<GameStatus>) -> Game {
        Game {
            status: Arc::new(Mutex::new(maybe_status)),
            ..game
        }
    }

    /// The live status's cell, for a job to update.
    pub fn status_counter(&self) -> Arc<Mutex<Option<GameStatus>>> {
        self.status.clone()
    }
}

/// Fetch the full library and map it into `Game`s.
pub fn load_library() -> Result<Vec<Game>, TuiError> {
    let entries = steam::fetch_library()?;
    Ok(entries.into_iter().map(Game::from_library).collect())
}

impl Named for Game {
    fn get_name(&self) -> String {
        if crate::app::marks::is_favourite(self.id) {
            format!("♡ {}", self.name.clone())
        } else {
            self.name.clone()
        }
    }

    fn is_valid(&self) -> bool {
        let config = Config::cached();
        !crate::app::marks::is_hidden(self.id) && config.allowed_games.contains(&self.game_type)
    }
}
