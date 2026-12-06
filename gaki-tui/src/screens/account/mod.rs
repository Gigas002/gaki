//! The account overlay: who is logged in; the log-out key signs out of Steam and goes
//! back to the login screen, any other key closes it.
//!
//! ```text
//! ╭Account ([o] log out — any other key closes)──────────────╮
//! │Player           Ferris                                   │
//! │Login            ferris                                   │
//! │SteamID          76561198000000001                        │
//! │Country          JP                                       │
//! │Email            f***@example.org (validated)             │
//! │Devices          3                                        │
//! │VAC bans         0                                        │
//! │                                                          │
//! ╰──────────────────────────────────────────────────────────╯
//! ```

pub mod view;
pub mod view_model;

use crate::app::browser::Browser;
use crate::app::steam;
use crate::app::{App, Mode};
use crate::keymap::Key;
use crate::screens::own;
use crate::utils::error::TuiError;

impl Browser {
    /// Fetch the logged-in account and open the overlay.
    /// Blocking; returns the backend error if the call fails.
    pub fn open_account(&mut self) -> Result<(), TuiError> {
        self.account_info = Some(steam::account()?);
        self.show_account = true;
        Ok(())
    }
}

/// Keys in the account overlay: the log-out key signs out, any other closes.
pub(crate) fn key(app: &mut App, browser: &mut Browser, key: Key) {
    // `o` logs out of Steam; any other key dismisses the overlay.
    match own::<crate::keymap::AccountAction>(key, None) {
        Some(crate::keymap::AccountAction::LogOut) => {
            let _ = steam::logout();
            browser.show_account = false;
            app.mode = Mode::Login;
        }
        _ => browser.show_account = false,
    }
}
