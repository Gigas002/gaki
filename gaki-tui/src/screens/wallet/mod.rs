//! The wallet overlay: the Steam Wallet's balance and country; any key closes it.
//!
//! ```text
//! ╭Steam Wallet — press any key to close╮
//! │                                     │
//! │             12.34 EUR               │
//! │                                     │
//! │                DE                   │
//! ╰─────────────────────────────────────╯
//! ```

pub mod view;
pub mod view_model;

use crate::app::browser::Browser;
use crate::app::steam;
use crate::utils::error::TuiError;

impl Browser {
    /// Fetch the Steam Wallet balance and open the overlay.
    /// Blocking; returns the backend error if the call fails.
    pub fn open_wallet(&mut self) -> Result<(), TuiError> {
        self.wallet_info = Some(steam::wallet()?);
        self.show_wallet = true;
        Ok(())
    }
}

/// Any key closes the wallet overlay.
pub(crate) fn key(browser: &mut Browser) {
    browser.show_wallet = false;
}
