//! The achievements overlay: the highlighted game's achievements, with how many are
//! unlocked; `j`/`k` scroll, `Esc`/`q` close.
//!
//! ```text
//! ╭Achievements (10 unlocked / 30)─────────────────────────╮
//! │○ Achievement 2 (3.0%)                                  │
//! │✓ Achievement 3 (4.5%)                                  │
//! │○ Achievement 4 (6.0%)                                  │
//! │○ Achievement 5 (hidden) (7.5%)                         │
//! │✓ Achievement 6 (9.0%)                                  │
//! │○ Achievement 7 (10.5%)                                 │
//! │○ Achievement 8 (12.0%)                                 │
//! │✓ Achievement 9 (13.5%)                                 │
//! │○ Achievement 10 (hidden) (15.0%)                       │
//! │○ Achievement 11 (16.5%)                                │
//! │✓ Achievement 12 (18.0%)                                │
//! │○ Achievement 13 (19.5%)                                │
//! │○ Achievement 14 (21.0%)                                │
//! │✓ Achievement 15 (22.5%)                                │
//! │○ Achievement 16 (24.0%)                                │
//! │○ Achievement 17 (25.5%)                                │
//! │✓ Achievement 18 (27.0%)                                │
//! │○ Achievement 19 (28.5%)                                │
//! ╰────────────────────────────────────────────────────────╯
//! ```

pub mod view;
pub mod view_model;

use ratatui::crossterm::event::KeyCode;

use crate::app::browser::Browser;
use crate::app::steam;
use crate::keymap::{Key, OverlayAction as O};
use crate::screens::common;

impl Browser {
    /// Fetch the selected game's achievements (blocking) and open the overlay.
    /// A fetch error simply opens an empty overlay ("No achievements.").
    pub fn open_achievements(&mut self) {
        let Some(game) = self.selected() else {
            return;
        };
        self.achievements = steam::achievements(game.id).unwrap_or_default();
        self.ach_scroll = 0;
        self.show_achievements = true;
    }

    /// Close the achievements overlay and drop its data.
    pub fn close_achievements(&mut self) {
        self.show_achievements = false;
        self.achievements = Vec::new();
        self.ach_scroll = 0;
    }

    /// Scroll the achievements overlay down by one row (clamped).
    pub fn ach_scroll_down(&mut self) {
        let max = self.achievements.len().saturating_sub(1);
        if self.ach_scroll < max {
            self.ach_scroll += 1;
        }
    }

    /// Scroll the achievements overlay up by one row (clamped).
    pub fn ach_scroll_up(&mut self) {
        self.ach_scroll = self.ach_scroll.saturating_sub(1);
    }
}

/// Keys in the achievements overlay: `Esc`/close shut it, up and down scroll.
pub(crate) fn key(browser: &mut Browser, key: Key) {
    let input = key.code;
    // Achievements overlay: Esc/q close, j/k scroll.
    match common(key) {
        _ if input == KeyCode::Esc => browser.close_achievements(),
        Some(O::Close) => browser.close_achievements(),
        Some(O::Down) => browser.ach_scroll_down(),
        Some(O::Up) => browser.ach_scroll_up(),
        _ => {}
    }
}
