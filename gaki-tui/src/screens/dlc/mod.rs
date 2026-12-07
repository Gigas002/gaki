//! The DLC overlay: the highlighted game's DLC with what state each is in; up and down
//! pick one, the enable and disable keys switch it, `Esc`/`q` close.
//!
//! ```text
//! ╭DLC ([e] enable  [x] disable)─────────────────────────╮
//! │▶ Soundtrack  [installed]                             │
//! │  App 622  [not owned]                                │
//! │                                                      │
//! ╰──────────────────────────────────────────────────────╯
//! ```

pub mod view;
pub mod view_model;

use ratatui::crossterm::event::KeyCode;

use crate::app::browser::Browser;
use crate::app::steam;
use crate::keymap::{Key, OverlayAction as O};
use crate::screens::{common, own};
use crate::utils::error::TuiError;

impl Browser {
    /// Fetch the DLC for `app_id` and open the overlay (blocking); the
    /// selection resets to the first row.
    pub fn open_dlc(&mut self, app_id: i32) -> Result<(), TuiError> {
        self.dlc = steam::dlc(app_id)?;
        self.dlc_app_id = app_id;
        self.dlc_index = 0;
        self.show_dlc = true;
        Ok(())
    }

    /// Close the DLC overlay and drop its contents.
    pub fn close_dlc(&mut self) {
        self.show_dlc = false;
        self.dlc.clear();
        self.dlc_index = 0;
    }

    /// The highlighted DLC entry, if any.
    pub fn selected_dlc(&self) -> Option<&steam::Dlc> {
        self.dlc.get(self.dlc_index)
    }

    /// Highlight the next DLC, wrapping around.
    pub fn dlc_next(&mut self) {
        if self.dlc.is_empty() {
            self.dlc_index = 0;
            return;
        }
        self.dlc_index = (self.dlc_index + 1) % self.dlc.len();
    }

    /// Highlight the previous DLC, wrapping around.
    pub fn dlc_previous(&mut self) {
        if self.dlc.is_empty() {
            self.dlc_index = 0;
            return;
        }
        self.dlc_index = if self.dlc_index == 0 {
            self.dlc.len() - 1
        } else {
            self.dlc_index - 1
        };
    }

    /// Re-fetch the open overlay's DLC after a toggle, keeping the selection in
    /// range.
    pub fn refresh_dlc(&mut self) -> Result<(), TuiError> {
        self.dlc = steam::dlc(self.dlc_app_id)?;
        if self.dlc.is_empty() {
            self.dlc_index = 0;
        } else if self.dlc_index >= self.dlc.len() {
            self.dlc_index = self.dlc.len() - 1;
        }
        Ok(())
    }
}

/// Keys in the DLC overlay: enable or disable the highlighted DLC, move, close.
pub(crate) fn key(browser: &mut Browser, key: Key) {
    let input = key.code;
    // DLC overlay: navigate and toggle the highlighted DLC.
    use crate::keymap::DlcAction as Dl;
    match own::<Dl>(key, None) {
        _ if input == KeyCode::Esc => browser.close_dlc(),
        Some(action) => {
            if let Some(entry) = browser.selected_dlc() {
                let _ = steam::set_dlc(entry.app_id as i32, action == Dl::Enable);
                let _ = browser.refresh_dlc();
            }
        }
        None => match common(key) {
            Some(O::Close) => browser.close_dlc(),
            Some(O::Down) => browser.dlc_next(),
            Some(O::Up) => browser.dlc_previous(),
            _ => {}
        },
    }
}
