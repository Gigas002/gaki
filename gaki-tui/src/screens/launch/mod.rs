//! The launch options overlay: the highlighted game's launch options, a row each
//! with the command and the systems it's for; `j`/`k` scroll, `Esc`/`q` close.
//!
//! ```text
//! ╭Launch options (3)────────────────────────────────────╮
//! │Option 0  bin/game0.exe -mode 0  [any]                │
//! │Option 1  bin/game1.exe -mode 1  [any]                │
//! │Option 2  bin/game2.exe -mode 2  [any]                │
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
    /// Fetch the launch options for `app_id` (blocking) and open the overlay. A
    /// fetch error simply opens an empty overlay ("No launch options.").
    pub fn open_launch(&mut self, app_id: i32) {
        self.launch_options = steam::launch_options(app_id).unwrap_or_default();
        self.launch_scroll = 0;
        self.show_launch = true;
    }

    /// Close the launch-options overlay and drop its data.
    pub fn close_launch(&mut self) {
        self.show_launch = false;
        self.launch_options = Vec::new();
        self.launch_scroll = 0;
    }

    /// Scroll the launch-options overlay down by one row (clamped).
    pub fn launch_scroll_down(&mut self) {
        let max = self.launch_options.len().saturating_sub(1);
        if self.launch_scroll < max {
            self.launch_scroll += 1;
        }
    }

    /// Scroll the launch-options overlay up by one row (clamped).
    pub fn launch_scroll_up(&mut self) {
        self.launch_scroll = self.launch_scroll.saturating_sub(1);
    }
}

/// Keys in the launch options overlay: `Esc`/close shut it, up and down scroll.
pub(crate) fn key(browser: &mut Browser, key: Key) {
    let input = key.code;
    // Launch-options overlay: Esc/q close, j/k scroll.
    match common(key) {
        _ if input == KeyCode::Esc => browser.close_launch(),
        Some(O::Close) => browser.close_launch(),
        Some(O::Down) => browser.launch_scroll_down(),
        Some(O::Up) => browser.launch_scroll_up(),
        _ => {}
    }
}
