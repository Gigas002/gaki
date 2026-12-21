//! The Game info overlay (`n`): the selected game's full store record
//! (Details), its DRM tickets and files on disk (Checks), and saving its
//! artwork (Artwork). Everything loads in the background.
//!
//! ```text
//! ╭Game info · Portal 2──────────────────────────────────────────╮
//! │ Details   Checks   Artwork                                   │
//! │                                                              │
//! │Portal 2  game · app 620                                      │
//! │                                                              │
//! │Developers        Valve                                       │
//! │Price             $9.99 [US]                                  │
//! │Platforms         windows, linux                              │
//! │DLC               2                                           │
//! │Media             0 screenshots, 0 trailers                   │
//! │                                                              │
//! │[Tab] tab  [j/k] scroll  [Esc] close                          │
//! ╰──────────────────────────────────────────────────────────────╯
//! ```

pub mod view;
pub mod view_model;

use ratatui::crossterm::event::KeyCode;

use crate::app::browser::Browser;
use crate::app::browser::job::Load;
use crate::app::steam;
use crate::keymap::{Key, OverlayAction as O};
use crate::screens::{common, own};
use crate::utils::xdg;

/// The overlay's tabs.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum InfoTab {
    /// The store's record.
    #[default]
    Details,
    /// The DRM and files checks.
    Checks,
    /// Saving the artwork.
    Artwork,
}

impl InfoTab {
    /// The tabs, in order.
    pub const ALL: [InfoTab; 3] = [InfoTab::Details, InfoTab::Checks, InfoTab::Artwork];

    /// The tab's title.
    pub fn label(self) -> &'static str {
        match self {
            InfoTab::Details => "Details",
            InfoTab::Checks => "Checks",
            InfoTab::Artwork => "Artwork",
        }
    }

    fn step(self, forward: bool) -> InfoTab {
        let i = InfoTab::ALL.iter().position(|t| *t == self).unwrap_or(0);
        let n = InfoTab::ALL.len();
        InfoTab::ALL[if forward {
            (i + 1) % n
        } else {
            (i + n - 1) % n
        }]
    }
}

/// The overlay's state.
pub struct GameInfoView {
    /// The game.
    pub app_id: i32,
    /// Its name.
    pub name: String,
    /// The tab shown.
    pub tab: InfoTab,
    /// The shown tab's scroll, in rows.
    pub scroll: u16,
    /// The store's record, loading or loaded.
    pub details: Load<steam::GameInfo>,
    /// Run the first time Checks is shown, and on `r`.
    pub drm: Option<Load<steam::DrmResult>>,
    /// The files check, run with the DRM check.
    #[cfg(feature = "install")]
    pub files: Option<Load<steam::FilesCheck>>,
    /// Where `s` saves the artwork.
    pub save_dir: String,
    /// The folder prompt's text while editing it (`o`).
    pub dir_input: Option<String>,
    /// The artwork being saved, or what saving did.
    pub saving: Option<Load<Vec<steam::SavedImage>>>,
}

impl GameInfoView {
    /// A view over already-loaded details (tests, previews).
    pub fn with_details(app_id: i32, name: &str, details: steam::GameInfo) -> Self {
        Self {
            app_id,
            name: name.to_string(),
            tab: InfoTab::Details,
            scroll: 0,
            details: Load::Ready(details),
            drm: None,
            #[cfg(feature = "install")]
            files: None,
            save_dir: xdg::user_dir("PICTURES", "Pictures"),
            dir_input: None,
            saving: None,
        }
    }

    fn run_checks(&mut self) {
        let id = self.app_id;
        self.drm = Some(Load::start(move || steam::drm_check(id)));
        #[cfg(feature = "install")]
        {
            self.files = Some(Load::start(move || steam::files_check(id)));
        }
    }
}

impl Browser {
    /// Open the overlay for a game; its store record loads in the background.
    pub fn open_game_info(&mut self, app_id: i32, name: &str) {
        let mut view = GameInfoView::with_details(app_id, name, placeholder());
        view.details = Load::start(move || steam::game_info(app_id));
        self.game_info = Some(view);
    }

    /// Close the Game info overlay.
    pub fn close_game_info(&mut self) {
        self.game_info = None;
    }

    /// `Tab` / `Shift-Tab`. The checks run the first time Checks is shown.
    pub fn game_info_tab(&mut self, forward: bool) {
        let Some(view) = &mut self.game_info else {
            return;
        };
        view.tab = view.tab.step(forward);
        view.scroll = 0;
        if view.tab == InfoTab::Checks && view.drm.is_none() {
            view.run_checks();
        }
    }

    /// Scroll the shown tab by `delta` rows.
    pub fn game_info_scroll(&mut self, delta: i16) {
        if let Some(view) = &mut self.game_info {
            view.scroll = view.scroll.saturating_add_signed(delta);
        }
    }

    /// `r` in Checks: check again.
    pub fn rerun_game_checks(&mut self) {
        if let Some(view) = &mut self.game_info
            && !view.drm.as_ref().is_some_and(Load::is_loading)
        {
            view.run_checks();
        }
    }

    /// `o` in Artwork: edit the folder.
    pub fn begin_artwork_dir(&mut self) {
        if let Some(view) = &mut self.game_info {
            view.dir_input = Some(view.save_dir.clone());
        }
    }

    /// Type `c` into the folder prompt.
    pub fn artwork_dir_push(&mut self, c: char) {
        if let Some(text) = self.game_info.as_mut().and_then(|v| v.dir_input.as_mut()) {
            text.push(c);
        }
    }

    /// Delete the folder prompt's last character.
    pub fn artwork_dir_pop(&mut self) {
        if let Some(text) = self.game_info.as_mut().and_then(|v| v.dir_input.as_mut()) {
            text.pop();
        }
    }

    /// Close the folder prompt without saving.
    pub fn cancel_artwork_dir(&mut self) {
        if let Some(view) = &mut self.game_info {
            view.dir_input = None;
        }
    }

    /// `Enter` in the folder prompt: save there from now on; empty text keeps the folder.
    pub fn commit_artwork_dir(&mut self) {
        if let Some(view) = &mut self.game_info
            && let Some(text) = view.dir_input.take()
            && !text.trim().is_empty()
        {
            view.save_dir = text.trim().to_string();
        }
    }

    /// `s` in Artwork: save the images into the folder, in the background.
    /// Existing files are left alone.
    pub fn save_game_artwork(&mut self) {
        let Some(view) = &mut self.game_info else {
            return;
        };
        if view.saving.as_ref().is_some_and(Load::is_loading) {
            return;
        }
        let home = gaki_core::core::config::home_dir().unwrap_or_default();
        let dir = xdg::expand_dir(&view.save_dir, &home);
        let id = view.app_id;
        view.saving = Some(Load::start(move || steam::save_artwork(id, dir)));
    }

    /// Adopt finished loads. Called once per tick.
    pub fn poll_game_info(&mut self) {
        let Some(view) = &mut self.game_info else {
            return;
        };
        view.details.poll();
        if let Some(drm) = &mut view.drm {
            drm.poll();
        }
        #[cfg(feature = "install")]
        if let Some(files) = &mut view.files {
            files.poll();
        }
        if let Some(saving) = &mut view.saving {
            saving.poll();
        }
    }
}

/// An empty record, replaced as soon as the real one loads.
fn placeholder() -> steam::GameInfo {
    steam::GameInfo {
        details: Default::default(),
        extended: None,
        dlc_count: 0,
    }
}

#[cfg(test)]
mod tests;

/// The Game info overlay: `Tab` switches tabs, `j`/`k` and `PgUp`/`PgDn`
/// scroll, `r` re-runs the checks, `s` saves the artwork and `o` edits its
/// folder (a prompt).
/// Keys in the Game info overlay: the folder prompt takes its own keys; otherwise the
/// shown tab's actions, tabs, scroll, close.
pub(crate) fn key(browser: &mut Browser, key: Key) {
    use crate::keymap::GameInfoAction as G;
    let input = key.code;
    let Some(view) = &browser.game_info else {
        return;
    };
    if view.dir_input.is_some() {
        match input {
            KeyCode::Esc => browser.cancel_artwork_dir(),
            KeyCode::Char('\n') | KeyCode::Enter => browser.commit_artwork_dir(),
            KeyCode::Backspace => browser.artwork_dir_pop(),
            KeyCode::Char(c) => browser.artwork_dir_push(c),
            _ => {}
        }
        return;
    }
    let group = match view.tab {
        InfoTab::Details => "details",
        InfoTab::Checks => "checks",
        InfoTab::Artwork => "artwork",
    };
    match own::<G>(key, Some(group)) {
        _ if input == KeyCode::Esc => browser.close_game_info(),
        Some(G::CheckAgain) => browser.rerun_game_checks(),
        Some(G::SaveArtwork) => browser.save_game_artwork(),
        Some(G::ArtworkFolder) => browser.begin_artwork_dir(),
        None => match common(key) {
            Some(O::Close) => browser.close_game_info(),
            Some(O::NextTab) => browser.game_info_tab(true),
            Some(O::PreviousTab) => browser.game_info_tab(false),
            Some(O::Down) => browser.game_info_scroll(1),
            Some(O::Up) => browser.game_info_scroll(-1),
            Some(O::PageDown) => browser.game_info_scroll(10),
            Some(O::PageUp) => browser.game_info_scroll(-10),
            None => {}
        },
    }
}
