//! The help overlay (`?`): every key binding this build has, in two columns,
//! scrolled.
//!
//! ```text
//! ╭Help — j/k scroll · Esc/q/? close─────────────────────────────────────╮
//! │Navigation                            R              running games    │
//! │  j / ↓          move down            Y              store (price, pl…│
//! │  k / ↑          move up              J              steam store (sea…│
//! │  g              jump to top          X              installs, backlo…│
//! │  G              jump to bottom       W              workshop (status…│
//! ╰──────────────────────────────────────────────────────────────────────╯
//! ```

pub mod view;
pub mod view_model;

use ratatui::crossterm::event::KeyCode;

use crate::app::browser::Browser;
use crate::keymap::{Key, OverlayAction as O};
use crate::screens::common;

impl Browser {
    /// Scroll the help overlay down by one row (clamped to the last row).
    pub fn help_scroll_down(&mut self) {
        let max = view_model::row_count().saturating_sub(1);
        if self.help_scroll < max {
            self.help_scroll += 1;
        }
    }

    /// Scroll the help overlay up by one row (clamped).
    pub fn help_scroll_up(&mut self) {
        self.help_scroll = self.help_scroll.saturating_sub(1);
    }
}

/// Keys in the help overlay: close, scroll.
pub(crate) fn key(browser: &mut Browser, key: Key) {
    let input = key.code;
    // Help overlay: Esc/q/? close, j/k scroll.
    match common(key) {
        _ if matches!(input, KeyCode::Esc | KeyCode::Char('?')) => {
            browser.show_help = false;
        }
        Some(O::Close) => browser.show_help = false,
        Some(O::Down) => browser.help_scroll_down(),
        Some(O::Up) => browser.help_scroll_up(),
        _ => {}
    }
}
