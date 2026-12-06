//! The "Play as…" overlay: the ways the highlighted game can start (native, or the
//! Windows build under a Steam mode), the default marked, the unavailable ones dimmed
//! with what they miss; up and down pick one, the launch key starts it.
//!
//! ```text
//! ╭Play as…────────────────────────────────────╮
//! │▶   (missing: unavailable)                  │
//! │    (missing: unavailable)                  │
//! │                                            │
//! │pick one                                    │
//! │                                            │
//! ╰────────────────────────────────────────────╯
//! ```

pub mod view;
pub mod view_model;

use ratatui::crossterm::event::KeyCode;

use crate::app::AppResult;
use crate::app::browser::Browser;
use crate::app::client::Client;
use crate::app::steam;
use crate::keymap::{Key, OverlayAction as O};
use crate::screens::{common, own};

impl Browser {
    /// Fetch the game's launch targets and open the
    /// overlay, highlighting the target plain `play` would pick.
    pub fn open_launch_targets(&mut self, app_id: i32) {
        self.launch_targets_status.clear();
        self.launch_targets = match steam::launch_targets(app_id) {
            Ok(targets) => targets,
            Err(e) => {
                self.launch_targets_status = format!("Failed: {e}");
                Vec::new()
            }
        };
        self.launch_targets_index = self
            .launch_targets
            .iter()
            .position(|t| t.default)
            .unwrap_or(0);
        self.show_launch_targets = true;
    }

    /// Close the Launch options overlay.
    pub fn close_launch_targets(&mut self) {
        self.show_launch_targets = false;
        self.launch_targets.clear();
        self.launch_targets_index = 0;
        self.launch_targets_status.clear();
    }

    /// Highlight the next target, wrapping around.
    pub fn launch_targets_next(&mut self) {
        if !self.launch_targets.is_empty() {
            self.launch_targets_index = (self.launch_targets_index + 1) % self.launch_targets.len();
        }
    }

    /// Highlight the previous target, wrapping around.
    pub fn launch_targets_previous(&mut self) {
        if !self.launch_targets.is_empty() {
            self.launch_targets_index = if self.launch_targets_index == 0 {
                self.launch_targets.len() - 1
            } else {
                self.launch_targets_index - 1
            };
        }
    }

    /// The `play` options for the highlighted target, or `None` (with a status
    /// explaining why) when it cannot be launched.
    pub fn selected_launch_target(&mut self) -> Option<steam::PlayOpts> {
        let target = self.launch_targets.get(self.launch_targets_index)?;
        if !target.available {
            let missing = target.missing.as_deref().unwrap_or("unknown");
            self.launch_targets_status = format!("Unavailable (missing: {missing}).");
            return None;
        }
        Some(target.play_opts())
    }
}

/// Keys in the "Play as…" overlay: launch the highlighted target, move, close.
pub(crate) fn key(browser: &mut Browser, client: &Client, key: Key) -> AppResult {
    let input = key.code;
    use crate::keymap::LaunchTargetsAction as Lt;
    match own::<Lt>(key, None) {
        _ if input == KeyCode::Esc => browser.close_launch_targets(),
        Some(Lt::Launch) => {
            if let Some(opts) = browser.selected_launch_target() {
                browser.close_launch_targets();
                if let Some(game) = browser.selected() {
                    client.run_with(&game, opts)?;
                }
            }
        }
        None => match common(key) {
            Some(O::Close) => browser.close_launch_targets(),
            Some(O::Down) => browser.launch_targets_next(),
            Some(O::Up) => browser.launch_targets_previous(),
            _ => {}
        },
    }
    Ok(())
}
