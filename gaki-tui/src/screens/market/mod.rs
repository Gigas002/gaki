//! The market listings overlay: the account's active listings and buy orders, a row
//! each; `j`/`k` scroll, `Esc`/`q` close.
//!
//! ```text
//! ╭Market listings (2)───────────────────────────────────╮
//! │  0.00  []                                            │
//! │  0.00  []                                            │
//! │                                                      │
//! ╰──────────────────────────────────────────────────────╯
//! ```

pub mod view;
pub mod view_model;

use ratatui::crossterm::event::KeyCode;

use crate::app::browser::Browser;
use crate::app::steam;
use crate::keymap::{Key, OverlayAction as O};
use crate::screens::common;

impl Browser {
    /// Fetch the account's market listings (blocking) and open the overlay. A
    /// fetch error simply opens an empty overlay ("No active listings.").
    pub fn open_market(&mut self) {
        self.market = steam::market_listings().unwrap_or_default();
        self.market_scroll = 0;
        self.show_market = true;
    }

    /// Close the market overlay and drop its data.
    pub fn close_market(&mut self) {
        self.show_market = false;
        self.market = Vec::new();
        self.market_scroll = 0;
    }

    /// Scroll the market overlay down by one row (clamped).
    pub fn market_scroll_down(&mut self) {
        let max = self.market.len().saturating_sub(1);
        if self.market_scroll < max {
            self.market_scroll += 1;
        }
    }

    /// Scroll the market overlay up by one row (clamped).
    pub fn market_scroll_up(&mut self) {
        self.market_scroll = self.market_scroll.saturating_sub(1);
    }
}

/// Keys in the market listings overlay: `Esc`/close shut it, up and down scroll.
pub(crate) fn key(browser: &mut Browser, key: Key) {
    let input = key.code;
    // Market listings overlay: Esc/q close, j/k scroll.
    match common(key) {
        _ if input == KeyCode::Esc => browser.close_market(),
        Some(O::Close) => browser.close_market(),
        Some(O::Down) => browser.market_scroll_down(),
        Some(O::Up) => browser.market_scroll_up(),
        _ => {}
    }
}
