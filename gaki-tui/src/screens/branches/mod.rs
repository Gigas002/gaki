//! The branches overlay: the highlighted game's beta branches, the active one marked;
//! up and down pick one, the switch key moves the install to it, `Esc`/`q` close.
//!
//! ```text
//! ╭Branches ([Enter] switch)─────────────────────╮
//! │  public                                      │
//! │▶ beta                                        │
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
use crate::utils::error::TuiError;

impl Browser {
    /// Fetch the beta branches for `app_id` and open the overlay (blocking);
    /// the selection resets to the first row.
    pub fn open_branches(&mut self, app_id: i32) -> Result<(), TuiError> {
        self.branches = steam::branches(app_id)?;
        self.branch_app_id = app_id;
        self.branch_index = 0;
        self.show_branches = true;
        Ok(())
    }

    /// Close the branches overlay and drop its contents.
    pub fn close_branches(&mut self) {
        self.show_branches = false;
        self.branches.clear();
        self.branch_index = 0;
    }

    /// The app id the branches overlay was opened for.
    pub fn branch_app_id(&self) -> i32 {
        self.branch_app_id
    }

    /// The highlighted branch entry, if any.
    pub fn selected_branch(&self) -> Option<&steam::Branch> {
        self.branches.get(self.branch_index)
    }

    /// Highlight the next branch, wrapping around.
    pub fn branch_next(&mut self) {
        if self.branches.is_empty() {
            self.branch_index = 0;
            return;
        }
        self.branch_index = (self.branch_index + 1) % self.branches.len();
    }

    /// Highlight the previous branch, wrapping around.
    pub fn branch_previous(&mut self) {
        if self.branches.is_empty() {
            self.branch_index = 0;
            return;
        }
        self.branch_index = if self.branch_index == 0 {
            self.branches.len() - 1
        } else {
            self.branch_index - 1
        };
    }
}

/// Keys in the branches overlay: switch to the highlighted branch, move, close.
pub(crate) fn key(browser: &mut Browser, key: Key) {
    let input = key.code;
    // Branches overlay: navigate and switch to the highlighted branch.
    use crate::keymap::BranchesAction as Br;
    match own::<Br>(key, None) {
        _ if input == KeyCode::Esc => browser.close_branches(),
        Some(Br::Switch) => {
            if let Some(branch) = browser.selected_branch() {
                let _ = steam::set_branch(browser.branch_app_id(), &branch.name);
                browser.close_branches();
            }
        }
        None => match common(key) {
            Some(O::Close) => browser.close_branches(),
            Some(O::Down) => browser.branch_next(),
            Some(O::Up) => browser.branch_previous(),
            _ => {}
        },
    }
}
