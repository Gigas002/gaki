//! The library's yes/no prompts about the highlighted game: install it now (it isn't
//! installed), or uninstall it. `y` confirms, any other key cancels.
//!
//! ```text
//! ╭Confirm───────────────────────────────────────╮
//! │Ferris Quest: The Very Long Subtitle Of A Game│
//! │                                              │
//! │           [y] confirm   [n] cancel           │
//! │                                              │
//! ╰──────────────────────────────────────────────╯
//! ```

pub mod view;
pub mod view_model;

#[cfg(feature = "install")]
use ratatui::crossterm::event::KeyCode;

#[cfg(feature = "install")]
use crate::app::AppResult;
#[cfg(feature = "install")]
use crate::app::browser::Browser;
#[cfg(feature = "install")]
use crate::app::client::Client;
#[cfg(feature = "install")]
use crate::keymap::Key;

#[cfg(feature = "install")]
/// Keys in the install prompt: `y` opens the install location picker for the game.
pub(crate) fn install_key(browser: &mut Browser, client: &Client, key: Key) -> AppResult {
    let input = key.code;
    // "Not installed — install now?" prompt: y opens the
    // install-location picker for the game, anything cancels.
    match input {
        KeyCode::Char('y') | KeyCode::Char('Y') => {
            browser.confirm_install = false;
            if let Some(game) = browser.selected() {
                crate::app::keys::shared::install(browser, client, &game)?;
            }
        }
        _ => browser.confirm_install = false,
    }
    Ok(())
}

#[cfg(feature = "install")]
/// Keys in the uninstall prompt: `y` starts uninstalling the game in the background.
pub(crate) fn uninstall_key(browser: &mut Browser, key: Key) {
    let input = key.code;
    // Uninstall confirmation prompt: y confirms, anything else cancels.
    match input {
        KeyCode::Char('y') | KeyCode::Char('Y') => {
            // In the background: deleting a big game takes a while.
            // The finished job refreshes the game's install state,
            // or puts the error in the status bar.
            if let Some(id) = browser.selected().map(|game| game.id) {
                browser.start_uninstall(id);
            }
            browser.confirm_uninstall = false;
        }
        _ => browser.confirm_uninstall = false,
    }
}
