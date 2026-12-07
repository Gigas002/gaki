//! The running games overlay: the games gaki launched that still run, with their
//! pids; up and down pick one, the stop key ends it, `Esc`/`q` close.
//!
//! ```text
//! ╭Running ([s] stop)────────────────────────────╮
//! │▶ Portal 2  pid 4242                          │
//! │                                              │
//! ╰──────────────────────────────────────────────╯
//! ```

pub mod view;
pub mod view_model;

use ratatui::crossterm::event::KeyCode;

use crate::app::browser::Browser;
use crate::app::steam;
use crate::keymap::{Key, OverlayAction as O};
use crate::screens::{common, own};

impl Browser {
    /// Fetch the games gaki currently has running (blocking) and open the
    /// overlay. A fetch error simply opens an empty overlay ("No games
    /// running."); the selection resets to the first row.
    pub fn open_running(&mut self) {
        self.running = steam::running().unwrap_or_default();
        self.running_index = 0;
        self.show_running = true;
    }

    /// Close the running overlay and drop its contents.
    pub fn close_running(&mut self) {
        self.show_running = false;
        self.running.clear();
        self.running_index = 0;
    }

    /// The highlighted running game, if any.
    pub fn selected_running(&self) -> Option<&steam::RunningGame> {
        self.running.get(self.running_index)
    }

    /// Highlight the next game, wrapping around.
    pub fn running_next(&mut self) {
        if self.running.is_empty() {
            self.running_index = 0;
            return;
        }
        self.running_index = (self.running_index + 1) % self.running.len();
    }

    /// Highlight the previous game, wrapping around.
    pub fn running_previous(&mut self) {
        if self.running.is_empty() {
            self.running_index = 0;
            return;
        }
        self.running_index = if self.running_index == 0 {
            self.running.len() - 1
        } else {
            self.running_index - 1
        };
    }

    /// Re-fetch the running games after a stop, keeping the selection in range.
    pub fn refresh_running(&mut self) {
        self.running = steam::running().unwrap_or_default();
        if self.running.is_empty() {
            self.running_index = 0;
        } else if self.running_index >= self.running.len() {
            self.running_index = self.running.len() - 1;
        }
    }
}

/// Keys in the running games overlay: stop the highlighted game, move, close.
pub(crate) fn key(browser: &mut Browser, key: Key) {
    let input = key.code;
    // Running overlay: navigate and stop the highlighted game.
    use crate::keymap::RunningAction as Ru;
    match own::<Ru>(key, None) {
        _ if input == KeyCode::Esc => browser.close_running(),
        Some(Ru::Stop) => {
            if let Some(r) = browser.selected_running() {
                let _ = steam::stop(r.app_id as i32);
                browser.refresh_running();
            }
        }
        None => match common(key) {
            Some(O::Close) => browser.close_running(),
            Some(O::Down) => browser.running_next(),
            Some(O::Up) => browser.running_previous(),
            _ => {}
        },
    }
}
