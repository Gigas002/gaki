//! The install location picker: the library folders a game can go into, with their
//! drive's free space and whether the game fits; up and down pick one, the install key
//! starts the install there (not when it doesn't fit). Its state is
//! `app::browser::install`'s.
//!
//! ```text
//! ╭Install into which library?  ([↑/↓] choose  [Enter] install  [Esc] cancel)╮
//! │Needs 8 GB on disk                                                        │
//! │                                                                          │
//! │  /home/f/.local/share/Steam  steam  (50 GB free)                         │
//! │▶ /mnt/games  gaki  (5 GB free)  ✗ not enough space                       │
//! │                                                                          │
//! ╰──────────────────────────────────────────────────────────────────────────╯
//! ```

pub mod view;
pub mod view_model;

use ratatui::crossterm::event::KeyCode;

use crate::app::AppResult;
use crate::app::browser::Browser;
use crate::app::client::Client;
use crate::keymap::{Key, OverlayAction as O};
use crate::screens::{common, own};

/// Keys in the install location picker: install into the highlighted library when the
/// game fits, move, cancel.
pub(crate) fn key(browser: &mut Browser, client: &Client, key: Key) -> AppResult {
    let input = key.code;
    // Install-location picker: Up/Down choose a library,
    // Enter installs the selected game into it, Esc cancels.
    use crate::keymap::InstallPickerAction as Ip;
    match own::<Ip>(key, None) {
        _ if input == KeyCode::Esc => browser.close_install_picker(),
        None => match common(key) {
            Some(O::Close) => browser.close_install_picker(),
            Some(O::Down) => browser.install_picker_next(),
            Some(O::Up) => browser.install_picker_previous(),
            _ => {}
        },
        Some(Ip::Install) => {
            if !browser.selected_library_fits() {
                // Not enough room — keep the picker open so
                // another drive can be chosen.
                browser.notice = Some("Not enough space on that drive — pick another.".to_string());
            } else {
                if let (Some(game), Some(library)) =
                    (browser.selected(), browser.selected_install_library())
                {
                    let control = browser.begin_install(game.id, Some(library.clone()));
                    client.install(&game, control, Some(library))?;
                }
                browser.close_install_picker();
            }
        }
    }
    Ok(())
}
