//! The versions and pinning overlay: whether the highlighted game's updates are held,
//! and each depot's manifest (pinned ones marked); keys pin or unpin the game,
//! downgrade the highlighted depot to a manifest id typed in, or open SteamDB.
//!
//! ```text
//! ╭Versions & pinning──────────────────────────────────────╮
//! │Version pin: not pinned                                 │
//! │                                                        │
//! │▶ 0  manifest 0  0 B                                    │
//! │  0  manifest 0  0 B                                    │
//! │                                                        │
//! │pinned                                                  │
//! │                                                        │
//! ╰────────────────────────────────────────────────────────╯
//! ```

pub mod view;
pub mod view_model;

#[cfg(test)]
mod tests;

use std::sync::Arc;
use std::thread;

use ratatui::crossterm::event::KeyCode;

use crate::app::browser::Browser;
use crate::app::steam;
use crate::keymap::{Key, OverlayAction as O};
use crate::screens::{common, own};

impl Browser {
    /// Fetch the game's per-depot current manifests and pin/install state and
    /// open the overlay. A fetch error simply opens an empty overlay.
    pub fn open_versions(&mut self, app_id: i32) {
        self.versions_manifests = steam::manifests(app_id, None).unwrap_or_default();
        self.versions_available = steam::available(app_id).ok();
        self.versions_index = 0;
        self.versions_app_id = app_id;
        self.versions_status.clear();
        self.versions_input = None;
        self.show_versions = true;
    }

    /// Close the versions overlay and drop its contents.
    pub fn close_versions(&mut self) {
        self.show_versions = false;
        self.versions_manifests.clear();
        self.versions_available = None;
        self.versions_index = 0;
        self.versions_input = None;
    }

    /// The game the overlay is for.
    pub fn versions_app_id(&self) -> i32 {
        self.versions_app_id
    }

    /// The highlighted depot.
    pub fn selected_manifest(&self) -> Option<&steam::DepotManifestInfo> {
        self.versions_manifests.get(self.versions_index)
    }

    /// Highlight the next depot, wrapping around.
    pub fn versions_next(&mut self) {
        if self.versions_manifests.is_empty() {
            self.versions_index = 0;
            return;
        }
        self.versions_index = (self.versions_index + 1) % self.versions_manifests.len();
    }

    /// Highlight the previous depot, wrapping around.
    pub fn versions_previous(&mut self) {
        if self.versions_manifests.is_empty() {
            self.versions_index = 0;
            return;
        }
        self.versions_index = if self.versions_index == 0 {
            self.versions_manifests.len() - 1
        } else {
            self.versions_index - 1
        };
    }

    fn refresh_available(&mut self) {
        self.versions_available = steam::available(self.versions_app_id).ok();
    }

    /// Whether the game is currently pinned (so its updates are held).
    pub fn is_pinned(&self) -> bool {
        self.versions_available
            .as_ref()
            .map(|a| a.pinned)
            .unwrap_or(false)
    }

    /// Pin the game at its currently-installed depot versions.
    pub fn pin_current(&mut self) {
        self.versions_status = match steam::pin(self.versions_app_id) {
            Ok(p) => format!(
                "Pinned {} depot(s) at the installed version.",
                p.manifests.len()
            ),
            Err(e) => format!("Pin failed: {e}"),
        };
        self.refresh_available();
    }

    /// Clear the game's pin so it updates normally again.
    pub fn unpin_current(&mut self) {
        self.versions_status = match steam::unpin(self.versions_app_id) {
            Ok(true) => "Unpinned — updates re-enabled.".to_string(),
            Ok(false) => "Was not pinned.".to_string(),
            Err(e) => format!("Unpin failed: {e}"),
        };
        self.refresh_available();
    }

    /// Start prompting for a manifest id to downgrade the highlighted depot to.
    pub fn begin_downgrade_input(&mut self) {
        if self.selected_manifest().is_some() {
            self.versions_input = Some(String::new());
        }
    }

    /// Type the digit `c` into the manifest prompt; other characters are ignored.
    pub fn versions_input_push(&mut self, c: char) {
        if c.is_ascii_digit()
            && let Some(s) = self.versions_input.as_mut()
        {
            s.push(c);
        }
    }

    /// Delete the manifest prompt's last digit.
    pub fn versions_input_pop(&mut self) {
        if let Some(s) = self.versions_input.as_mut() {
            s.pop();
        }
    }

    /// Close the manifest prompt without downgrading.
    pub fn cancel_downgrade_input(&mut self) {
        self.versions_input = None;
    }

    /// Kick off a downgrade of the highlighted depot to the typed manifest id on
    /// a worker thread. Progress streams into `versions_busy` (shown in the
    /// overlay); the download runs off the UI thread so the TUI stays responsive.
    pub fn start_downgrade(&mut self) {
        let Some(depot) = self.selected_manifest().map(|m| m.depot_id) else {
            return;
        };
        let Some(text) = self.versions_input.take() else {
            return;
        };
        let Ok(manifest) = text.trim().parse::<u64>() else {
            self.versions_status = "Invalid manifest id.".to_string();
            return;
        };
        let app_id = self.versions_app_id;
        let busy = Arc::clone(&self.versions_busy);
        self.versions_status = format!("Downgrading depot {depot} → manifest {manifest}…");
        thread::spawn(move || {
            steam::downgrade(app_id, &[(depot, manifest)], None, false, false, busy);
        });
    }

    /// The current downgrade worker status, if one is in flight (or just finished).
    /// A lock poisoned by a downgrade thread that panicked reads as none, rather than
    /// panicking the draw.
    pub fn downgrade_busy_text(&self) -> Option<String> {
        self.versions_busy
            .lock()
            .ok()?
            .as_ref()
            .map(|s| s.state.clone())
    }
}

/// Keys in the versions overlay: the manifest id prompt takes its own keys; otherwise
/// pin, unpin, downgrade, SteamDB, move, close.
pub(crate) fn key(browser: &mut Browser, key: Key) {
    let input = key.code;
    // Versions & pinning overlay. When prompting for a
    // downgrade manifest id, keys edit that input instead.
    if browser.versions_input.is_some() {
        match input {
            KeyCode::Esc => browser.cancel_downgrade_input(),
            KeyCode::Char('\n') | KeyCode::Enter => browser.start_downgrade(),
            KeyCode::Backspace => browser.versions_input_pop(),
            KeyCode::Char(c) => browser.versions_input_push(c),
            _ => {}
        }
    } else {
        use crate::keymap::VersionsAction as V;
        match own::<V>(key, None) {
            _ if input == KeyCode::Esc => browser.close_versions(),
            Some(V::Pin) => browser.pin_current(),
            Some(V::Unpin) => browser.unpin_current(),
            Some(V::Downgrade) => browser.begin_downgrade_input(),
            Some(V::SteamDb) => {
                if let Some(m) = browser.selected_manifest() {
                    let id = m.depot_id as i32;
                    browser.open_link(crate::app::browser::Link::SteamDbDepot, id);
                }
            }
            None => match common(key) {
                Some(O::Close) => browser.close_versions(),
                Some(O::Down) => browser.versions_next(),
                Some(O::Up) => browser.versions_previous(),
                _ => {}
            },
        }
    }
}
