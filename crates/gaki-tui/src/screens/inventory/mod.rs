//! The inventory overlay: the highlighted game's inventory, a row per stack; `j`/`k`
//! scroll, `Esc`/`q` close.
//!
//! ```text
//! ╭Inventory (5)─────────────────────────────────────────╮
//! │Hat 0                                                 │
//! │Hat 1                                                 │
//! │Hat 2                                                 │
//! │Hat 3                                                 │
//! │Hat 4                                                 │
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
    /// Fetch the inventory for `app_id` (blocking) and open the overlay. A fetch
    /// error simply opens an empty overlay ("No inventory items.").
    pub fn open_inventory(&mut self, app_id: i32) {
        self.inventory = steam::inventory(app_id).unwrap_or_default();
        self.inv_scroll = 0;
        self.show_inventory = true;
    }

    /// Close the inventory overlay and drop its data.
    pub fn close_inventory(&mut self) {
        self.show_inventory = false;
        self.inventory = Vec::new();
        self.inv_scroll = 0;
    }

    /// Scroll the inventory overlay down by one row (clamped).
    pub fn inv_scroll_down(&mut self) {
        let max = self.inventory.len().saturating_sub(1);
        if self.inv_scroll < max {
            self.inv_scroll += 1;
        }
    }

    /// Scroll the inventory overlay up by one row (clamped).
    pub fn inv_scroll_up(&mut self) {
        self.inv_scroll = self.inv_scroll.saturating_sub(1);
    }
}

/// Keys in the inventory overlay: `Esc`/close shut it, up and down scroll.
pub(crate) fn key(browser: &mut Browser, key: Key) {
    let input = key.code;
    // Inventory overlay: Esc/q close, j/k scroll.
    match common(key) {
        _ if input == KeyCode::Esc => browser.close_inventory(),
        Some(O::Close) => browser.close_inventory(),
        Some(O::Down) => browser.inv_scroll_down(),
        Some(O::Up) => browser.inv_scroll_up(),
        _ => {}
    }
}
