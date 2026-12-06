//! The depots overlay and, with the `depot` feature, its file view: a
//! depot's manifest entries, a filter, a branch switch and single-file
//! downloads. Every fetch runs on a thread; the tick adopts the results
//! ([`Browser::poll_depots`]), so the UI never waits on Steam.
//!
//! ```text
//! ╭Depots (2)────────────────────────────────────────────╮
//! │▶ 0  0 B                                              │
//! │  0  0 B                                              │
//! │                                                      │
//! │[Enter] files  [Z] SteamDB  [Esc] close               │
//! ╰──────────────────────────────────────────────────────╯
//! ```

pub mod view;
pub mod view_model;

use ratatui::crossterm::event::KeyCode;

use crate::app::browser::Browser;
pub use crate::app::browser::job::Load;
#[cfg(feature = "depot")]
use crate::app::browser::job::Slot;
use crate::app::steam;
use crate::keymap::{Key, OverlayAction as O};
use crate::screens::{common, own};

/// The depots overlay's state.
#[derive(Default)]
pub struct DepotsView {
    /// The game the overlay was opened for.
    pub app_id: i32,
    /// The depots, loading or loaded.
    pub list: Load<Vec<steam::Depot>>,
    /// Highlighted depot.
    pub selected: usize,
    /// The open file view, if any.
    #[cfg(feature = "depot")]
    pub files: Option<files::FilesView>,
    /// The directory the last download went to (this session).
    #[cfg(feature = "depot")]
    pub save_dir: Option<String>,
    /// A running download: the file name, and its result (the saved path).
    #[cfg(feature = "depot")]
    pub download: Option<(String, Slot<std::path::PathBuf>)>,
}

impl DepotsView {
    fn depot_count(&self) -> usize {
        self.list.ready().map_or(0, Vec::len)
    }

    /// The highlighted depot.
    pub fn selected_depot(&self) -> Option<&steam::Depot> {
        self.list.ready()?.get(self.selected)
    }
}

impl Browser {
    /// Open the depots overlay for `app_id` at once; the list loads in the
    /// background.
    pub fn open_depots(&mut self, app_id: i32) {
        self.depots.app_id = app_id;
        self.depots.list = Load::start(move || steam::depots(app_id));
        self.depots.selected = 0;
        #[cfg(feature = "depot")]
        {
            self.depots.files = None;
        }
        self.show_depots = true;
    }

    /// Close the depots overlay and drop its contents. A running download
    /// keeps going and reports in the status bar.
    pub fn close_depots(&mut self) {
        self.show_depots = false;
        self.depots.list = Load::default();
        self.depots.selected = 0;
        #[cfg(feature = "depot")]
        {
            self.depots.files = None;
        }
    }

    /// Highlight the next depot (clamped).
    pub fn depots_next(&mut self) {
        if self.depots.selected + 1 < self.depots.depot_count() {
            self.depots.selected += 1;
        }
    }

    /// Highlight the previous depot (clamped).
    pub fn depots_previous(&mut self) {
        self.depots.selected = self.depots.selected.saturating_sub(1);
    }

    /// Adopt finished depot fetches and downloads. Cheap while nothing has
    /// finished; run on every tick.
    pub fn poll_depots(&mut self) {
        if self.depots.list.poll() {
            let max = self.depots.depot_count().saturating_sub(1);
            self.depots.selected = self.depots.selected.min(max);
        }
        #[cfg(feature = "depot")]
        self.poll_depot_files();
    }
}

#[cfg(feature = "depot")]
pub mod files;

#[cfg(test)]
mod tests;

/// Keys in the depots overlay (the file view's when it's open): files, SteamDB, move,
/// close.
pub(crate) fn key(browser: &mut Browser, key: Key) {
    let input = key.code;
    #[cfg(feature = "depot")]
    if browser.depots.files.is_some() {
        files_key(browser, key);
        return;
    }
    // Depots overlay: Esc/q close, j/k move, Enter opens the files,
    // Z opens the depot's manifest history on SteamDB.
    use crate::keymap::DepotsAction as D;
    match own::<D>(key, None) {
        _ if input == KeyCode::Esc => browser.close_depots(),
        Some(D::SteamDb) => {
            if let Some(depot) = browser.depots.selected_depot() {
                let id = depot.id as i32;
                browser.open_link(crate::app::browser::Link::SteamDbDepot, id);
            }
        }
        #[cfg(feature = "depot")]
        Some(D::Files) => browser.open_depot_files(),
        #[cfg(not(feature = "depot"))]
        Some(D::Files) => {}
        None => match common(key) {
            Some(O::Close) => browser.close_depots(),
            Some(O::Down) => browser.depots_next(),
            Some(O::Up) => browser.depots_previous(),
            _ => {}
        },
    }
}

/// Keys in the depot file view. With a prompt open they type into it;
/// otherwise Esc/q go back to the depot list.
#[cfg(feature = "depot")]
/// Keys in a depot's file view: the prompt takes its own keys; otherwise download,
/// filter, branch, move, back.
fn files_key(browser: &mut Browser, key: Key) {
    let input = key.code;
    if browser.depot_input_open() {
        match input {
            KeyCode::Esc => browser.cancel_depot_input(),
            KeyCode::Char('\n') | KeyCode::Enter => browser.submit_depot_input(),
            KeyCode::Backspace => browser.depot_input_pop(),
            KeyCode::Char(c) => browser.depot_input_push(c),
            _ => {}
        }
        return;
    }
    use crate::keymap::DepotFilesAction as F;
    match own::<F>(key, None) {
        _ if input == KeyCode::Esc => browser.close_depot_files(),
        Some(F::Filter) => browser.begin_depot_filter(),
        Some(F::Branch) => browser.begin_depot_branch(),
        Some(F::Download) => browser.begin_depot_download(),
        None => match common(key) {
            Some(O::Close) => browser.close_depot_files(),
            Some(O::Down) => browser.depot_files_move(1),
            Some(O::Up) => browser.depot_files_move(-1),
            Some(O::PageDown) => browser.depot_files_move(10),
            Some(O::PageUp) => browser.depot_files_move(-10),
            _ => {}
        },
    }
}
